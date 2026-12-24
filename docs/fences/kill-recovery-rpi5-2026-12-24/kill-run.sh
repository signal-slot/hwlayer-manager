#!/bin/sh
# Board-side helper for the Q7 kill-during-hold run on v3d (Raspberry Pi 5,
# vc4 display on card1, v3d on card0/renderD128). Adapted from
# docs/fences/kill-recovery-ok3572-c-2026-12-24/kill-run.sh and the NanoPC-T6
# helper: --fence-source v3d, the vc4 card and its debugfs (dri/1), v3d's
# software debugfs lists (dri/0 clients, bo_stats; no register read), no
# kbase or sw_sync reads (this kernel has no debugfs sync/). Run as root:
#   kill-run.sh W NAME HOLD_MS KILL_AFTER_MS
# Starts `display-guard.sh run --drm-master STATE -- drm-harness fence-hold
# --fence-source v3d --hold-ms HOLD_MS` in the background, waits for
# label=fence-hold-start, then for the file W/go-NAME or KILL_AFTER_MS ms
# (by /proc/uptime), whichever comes first, saves the harness's fd list and
# sends kill -9 to its pid. 200 ms later it saves the killed process's
# state, wchan and kernel stack (every thread). It polls the DRM debugfs
# plane state every ~20 ms (1500 reads, each stamped before and after) and
# whether the harness is still alive every 10 ms (up to ~40 s). With
# SECOND_DURING=1 it starts a second commit (fresh process, two-planes
# --seconds 1, under timeout 40) right after the kill. After all that it
# runs one more second commit the same way.
W=$1; N=$2; H=$3; K=$4
cd "$W" || exit 2
O=$W/out/$N; mkdir -p "$W/out"
D=/dev/dri/card1; C=HDMI-A-1
up() { cut -d' ' -f1 /proc/uptime; }
st() { grep -E '^plane\[|fb=|allocated by' /sys/kernel/debug/dri/1/state | tr '\n' ' '; }
v3d() { echo "== v3d clients"; cat /sys/kernel/debug/dri/0/clients; echo "== v3d bo_stats"; cat /sys/kernel/debug/dri/0/bo_stats; }
echo "# date -u $(date -u)" > "$O.log"
echo "before uptime=$(up) state: $(st)" >> "$O.log"
./display-guard.sh run --drm-master "/tmp/kr-guard-$N.state" -- \
  ./drm-harness --device $D --connector $C --profile generic \
  --fence-source v3d --hold-ms "$H" fence-hold > "$O.txt" 2>&1 &
gpid=$!
pid=
while [ -z "$pid" ]; do pid=$(pidof drm-harness); kill -0 $gpid 2>/dev/null || break; sleep 0.005; done
echo "harness pid_seen uptime=$(up)" >> "$O.log"
while ! grep -q "label=fence-hold-start " "$O.txt"; do kill -0 "$pid" 2>/dev/null || { echo "harness ended before hold" >> "$O.log"; break; }; sleep 0.005; done
echo "hold-start seen uptime=$(up)" >> "$O.log"
echo "during uptime=$(up) state: $(st)" >> "$O.log"
{ echo "uptime=$(up)"; v3d; } > "$O-before-kill-v3d.txt" 2>&1
t0=$(up); i=0
while [ ! -e "$W/go-$N" ] && awk -v a="$(up)" -v b="$t0" -v k="$K" 'BEGIN{exit !((a-b)*1000 < k)}'; do sleep 0.01; i=$((i+1)); done
ls -l /proc/$pid/fd > "$O-fd.txt" 2>&1
echo "kill-9 uptime=$(up) date=$(date -u +%H:%M:%S.%N) waited_ticks=$i go=$([ -e "$W/go-$N" ] && echo yes || echo no)" >> "$O.log"
kill -9 "$pid"
( sleep 0.2; { echo "uptime=$(up)"; grep State /proc/$pid/status; echo "wchan=$(cat /proc/$pid/wchan)"; cat /proc/$pid/stack; for t in /proc/$pid/task/*; do echo "task $t"; cat $t/stack; done; ls -l /proc/$pid/fd; v3d; } > "$O-stack.txt" 2>&1 ) &
( k=0; while [ $k -lt 1500 ]; do a=$(up); s=$(st); echo "statepoll start=$a end=$(up) state: $s"; sleep 0.02; k=$((k+1)); done > "$O-state.txt" 2>&1 ) &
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
  a=$(kill -0 "$pid" 2>/dev/null && echo alive || echo gone)
  [ "$a" != "$la" ] && { echo "poll uptime=$(up) harness=$a" >> "$O.log"; la=$a; }
  [ "$a" = gone ] && break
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
