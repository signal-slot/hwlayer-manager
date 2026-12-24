#!/bin/sh
# Board-side helper for the Q7 kill-during-hold run on v3d (Raspberry Pi 4,
# BCM2711: display on vc4 card1, v3d render node renderD128). Adapted from
# ../kill-recovery-ok3572-c-2026-12-24/kill-run.sh: v3d source, card1 and
# HDMI-A-1, the vc4 debugfs state (dri/1), no kbase or sw_sync reads (this
# kernel has no debugfs sync/info). Run it as root under display-guard:
#   display-guard.sh run --drm-master STATE -- sh kill-run.sh W NAME HOLD_MS KILL_AFTER_MS
# Starts `drm-harness fence-hold --fence-source v3d --hold-ms HOLD_MS` in the
# background, waits for label=fence-hold-start, then KILL_AFTER_MS ms (by
# /proc/uptime) or the file W/go-NAME, saves the harness's fd list and sends
# kill -9 to its pid. 200 ms later it saves the killed process's state,
# wchan, kernel stack and fds, the D-state tasks and their kernel stacks, and
# the v3d debugfs client list (which files still have the render node
# open). It polls the vc4 debugfs plane state (only planes with a CRTC; each read under timeout 2,
# stamped before and after) every ~50 ms for POLL_S seconds (default 30),
# and the harness's /proc state letter every 10 ms (a zombie, Z, has
# finished exiting; kill -0 would still succeed on it). With SECOND_DURING=1 a
# second commit (fresh process, two-planes --seconds 1, timeout 30) starts
# right after the kill. After all that one more second commit runs the same
# way.
W=$1; N=$2; H=$3; K=$4; P=${POLL_S:-30}
cd "$W" || exit 2
O=$W/out/$N; mkdir -p "$W/out"
D=/dev/dri/card1; C=HDMI-A-1
up() { cut -d' ' -f1 /proc/uptime; }
st() { timeout 2 cat /sys/kernel/debug/dri/1/state 2>&1 | awk '
  /^plane\[/ { if (p != "" && c != "crtc=(null)") printf "%s %s %s %s; ", p, c, f, a; p=$1; c=""; f=""; a=""; next }
  /^[a-z]/ { if (p != "" && c != "crtc=(null)") printf "%s %s %s %s; ", p, c, f, a; p=""; next }
  p != "" && /^\tcrtc=/ { c=$1 } p != "" && /^\tfb=/ { f=$1 }
  p != "" && /allocated by/ { sub(/^[ \t]+/, ""); a=$0 }
  END { if (p != "" && c != "crtc=(null)") printf "%s %s %s %s; ", p, c, f, a }'; echo "rc=$?"; }
dst() { ps -eo pid,stat,wchan:32,comm | awk 'NR==1 || $2 ~ /^D/'; }
echo "# date -u $(date -u)" > "$O.log"
echo "before uptime=$(up) state: $(st)" >> "$O.log"
./drm-harness --device $D --connector $C --profile generic \
  --fence-source v3d --hold-ms "$H" fence-hold > "$O.txt" 2>&1 &
pid=$!
echo "harness pid=$pid uptime=$(up)" >> "$O.log"
while ! grep -q "label=fence-hold-start " "$O.txt"; do kill -0 "$pid" 2>/dev/null || { echo "harness ended before hold" >> "$O.log"; break; }; sleep 0.005; done
echo "hold-start seen uptime=$(up)" >> "$O.log"
echo "during uptime=$(up) state: $(st)" >> "$O.log"
t0=$(up); i=0
while [ ! -e "$W/go-$N" ] && awk -v a="$(up)" -v b="$t0" -v k="$K" 'BEGIN{exit !((a-b)*1000 < k)}'; do sleep 0.01; i=$((i+1)); done
ls -l /proc/$pid/fd > "$O-fd.txt" 2>&1
echo "kill-9 uptime=$(up) date=$(date -u +%H:%M:%S.%N) waited_ticks=$i go=$([ -e "$W/go-$N" ] && echo yes || echo no)" >> "$O.log"
kill -9 "$pid"
( sleep 0.2; { echo "uptime=$(up)"; grep State /proc/$pid/status; echo "wchan=$(cat /proc/$pid/wchan)"; cat /proc/$pid/stack; ls -l /proc/$pid/fd; echo "== D-state tasks"; dst; for t in $(ps -eo pid,stat | awk '$2 ~ /^D/ {print $1}'); do echo "== stack of $t $(cat /proc/$t/comm)"; cat /proc/$t/stack; done; echo "== v3d clients"; timeout 2 cat /sys/kernel/debug/dri/0/clients; } > "$O-stack.txt" 2>&1 ) &
( t1=$(up); while awk -v a="$(up)" -v b="$t1" -v p="$P" 'BEGIN{exit !((a-b) < p)}'; do a=$(up); s=$(st); echo "statepoll start=$a end=$(up) state: $s"; sleep 0.05; done > "$O-state.txt" 2>&1 ) &
spid=$!
( k=0; while [ $k -lt 6 ]; do sleep 2.5; echo "== uptime=$(up)"; dst; k=$((k+1)); done > "$O-dstate.txt" 2>&1 ) &
dpid=$!
if [ "${SECOND_DURING:-0}" = 1 ]; then
  ( echo "second-during start uptime=$(up)" >> "$O.log"
    timeout 30 ./drm-harness --device $D --connector $C --profile generic \
      two-planes --seconds 1 > "$O-second-during.txt" 2>&1
    echo "second-during exit=$? end uptime=$(up)" >> "$O.log" ) &
  sdpid=$!
fi
j=0; la=
while [ $j -lt 4000 ]; do
  a=$(awk '{print $3}' /proc/$pid/stat 2>/dev/null); a=${a:-gone}
  [ "$a" != "$la" ] && { echo "poll uptime=$(up) harness=$a" >> "$O.log"; la=$a; }
  case $a in Z|X|gone) break ;; esac
  sleep 0.01; j=$((j+1))
done
wait $pid; echo "harness wait status=$? uptime=$(up)" >> "$O.log"
wait $spid
wait $dpid
[ -n "${sdpid:-}" ] && wait $sdpid
echo "second-commit start uptime=$(up)" >> "$O.log"
timeout 30 ./drm-harness --device $D --connector $C --profile generic \
  two-planes --seconds 1 > "$O-second.txt" 2>&1
echo "second-commit exit=$? end uptime=$(up)" >> "$O.log"
echo "after uptime=$(up) state: $(st)" >> "$O.log"
echo "# date -u $(date -u)" >> "$O.log"
