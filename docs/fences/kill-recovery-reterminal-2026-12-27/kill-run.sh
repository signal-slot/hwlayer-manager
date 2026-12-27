#!/bin/sh
# Board-side helper for the Q7 kill-during-hold run on v3d (reTerminal, CM4,
# BCM2711: vc4 display on card0 with debugfs dri/0, v3d on card1/renderD128
# with debugfs dri/1). Adapted from
# ../kill-recovery-rpi5-2026-12-24/kill-run.sh and
# ../kill-recovery-rpi4-2026-12-24/kill-run.sh: the reTerminal's card numbers,
# HDMI-A-1 (the connector the KVM captures), plane state reads under
# timeout 2 for planes with a CRTC only, the harness's /proc state letter
# polled every 10 ms (Z or gone = finished exiting), D-state task stacks.
# No v3d register read. Run as root:
#   kill-run.sh W NAME HOLD_MS KILL_AFTER_MS
# Starts `display-guard.sh run --drm-master STATE -- drm-harness fence-hold
# --fence-source v3d --hold-ms HOLD_MS` in the background, waits for
# label=fence-hold-start, then for the file W/go-NAME or KILL_AFTER_MS ms
# (by /proc/uptime), whichever comes first, saves the harness's fd list and
# sends kill -9 to its pid. 200 ms later it saves the killed process's
# state, wchan, kernel stack, the D-state tasks and their stacks, and the
# v3d client list. It polls the plane state every ~50 ms for POLL_S seconds
# (default 30). With SECOND_DURING=1 a second commit (fresh process,
# two-planes --seconds 1, under timeout 40) starts right after the kill.
# After all that one more second commit runs the same way.
W=$1; N=$2; H=$3; K=$4; P=${POLL_S:-30}
cd "$W" || exit 2
O=$W/out/$N; mkdir -p "$W/out"
D=/dev/dri/card0; C=HDMI-A-1
up() { cut -d' ' -f1 /proc/uptime; }
st() { timeout 2 cat /sys/kernel/debug/dri/0/state 2>&1 | awk '
  /^plane\[/ { if (p != "" && c != "crtc=(null)") printf "%s %s %s %s; ", p, c, f, a; p=$1; c=""; f=""; a=""; next }
  /^[a-z]/ { if (p != "" && c != "crtc=(null)") printf "%s %s %s %s; ", p, c, f, a; p=""; next }
  p != "" && /^\tcrtc=/ { c=$1 } p != "" && /^\tfb=/ { f=$1 }
  p != "" && /allocated by/ { sub(/^[ \t]+/, ""); a=$0 }
  END { if (p != "" && c != "crtc=(null)") printf "%s %s %s %s; ", p, c, f, a }'; echo "rc=$?"; }
dst() { ps -eo pid,stat,wchan:32,comm | awk 'NR==1 || $2 ~ /^D/'; }
v3d() { echo "== v3d clients"; timeout 2 cat /sys/kernel/debug/dri/1/clients; echo "== v3d bo_stats"; timeout 2 cat /sys/kernel/debug/dri/1/bo_stats; }
echo "# date -u $(date -u)" > "$O.log"
echo "before uptime=$(up) state: $(st)" >> "$O.log"
./display-guard.sh run --drm-master "/tmp/kr-guard-$N.state" -- \
  ./drm-harness --device $D --connector $C --profile generic \
  --fence-source v3d --hold-ms "$H" fence-hold > "$O.txt" 2>&1 &
gpid=$!
pid=
while [ -z "$pid" ]; do pid=$(pidof drm-harness); kill -0 $gpid 2>/dev/null || break; sleep 0.005; done
echo "harness pid=$pid uptime=$(up)" >> "$O.log"
while ! grep -q "label=fence-hold-start " "$O.txt"; do kill -0 "$pid" 2>/dev/null || { echo "harness ended before hold" >> "$O.log"; break; }; sleep 0.005; done
echo "hold-start seen uptime=$(up)" >> "$O.log"
echo "during uptime=$(up) state: $(st)" >> "$O.log"
{ echo "uptime=$(up)"; v3d; } > "$O-before-kill-v3d.txt" 2>&1
t0=$(up); i=0
while [ ! -e "$W/go-$N" ] && awk -v a="$(up)" -v b="$t0" -v k="$K" 'BEGIN{exit !((a-b)*1000 < k)}'; do sleep 0.01; i=$((i+1)); done
ls -l /proc/$pid/fd > "$O-fd.txt" 2>&1
echo "kill-9 uptime=$(up) date=$(date -u +%H:%M:%S.%N) waited_ticks=$i go=$([ -e "$W/go-$N" ] && echo yes || echo no)" >> "$O.log"
kill -9 "$pid"
( sleep 0.2; { echo "uptime=$(up)"; grep State /proc/$pid/status; echo "wchan=$(cat /proc/$pid/wchan)"; cat /proc/$pid/stack; for t in /proc/$pid/task/*; do echo "task $t"; cat $t/stack; done; ls -l /proc/$pid/fd; echo "== D-state tasks"; dst; for t in $(ps -eo pid,stat | awk '$2 ~ /^D/ {print $1}'); do echo "== stack of $t $(cat /proc/$t/comm)"; cat /proc/$t/stack; done; v3d; } > "$O-stack.txt" 2>&1 ) &
( t1=$(up); while awk -v a="$(up)" -v b="$t1" -v p="$P" 'BEGIN{exit !((a-b) < p)}'; do a=$(up); s=$(st); echo "statepoll start=$a end=$(up) state: $s"; sleep 0.05; done > "$O-state.txt" 2>&1 ) &
spid=$!
if [ "${SECOND_DURING:-0}" = 1 ]; then
  ( echo "second-during start uptime=$(up)" >> "$O.log"
    timeout 40 ./drm-harness --device $D --connector $C --profile generic \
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
wait $gpid; echo "guard exit=$? uptime=$(up)" >> "$O.log"
wait $spid
[ -n "${sdpid:-}" ] && wait $sdpid
{ echo "uptime=$(up)"; v3d; } > "$O-after-v3d.txt" 2>&1
echo "second-commit start uptime=$(up)" >> "$O.log"
timeout 40 ./drm-harness --device $D --connector $C --profile generic \
  two-planes --seconds 1 > "$O-second.txt" 2>&1
echo "second-commit exit=$? end uptime=$(up)" >> "$O.log"
echo "after uptime=$(up) state: $(st)" >> "$O.log"
echo "# date -u $(date -u)" >> "$O.log"
echo "done" >> "$O.log"
