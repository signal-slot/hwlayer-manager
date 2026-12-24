#!/bin/sh
# Board-side helper for the Q7 kill-during-hold run on pvr-sw (Verdin AM62P,
# Torizon, tidss card0, LVDS-1). Adapted from
# docs/fences/kill-recovery-ok3572-c-2026-12-24/kill-run.sh:
#   - --fence-source pvr-sw instead of kbase-kcpu, connector LVDS-1;
#   - no kbase (mali0) reads; the sync debugfs is read only where present
#     (this kernel has no /sys/kernel/debug/sync, so the files say "absent");
#   - the helper runs as root (sudo) so it can read debugfs and
#     /proc/<pid>/stack; the harness itself is started with setpriv as the
#     ordinary lease user (uid/gid 1000, its groups), as on the earlier
#     AM62P pages. setpriv execs, so $! is the harness's own pid;
#   - besides the plane state it keeps the CRTC block of dri/0/state, and it
#     lists tasks in D state after the kill.
# Run it with the demo container stopped (the earlier AM62P pages stop
# slint-fx-demo by hand; display-guard prints "none" there):
#   sudo display-guard.sh run --drm-master STATE -- sh kill-run.sh W NAME HOLD_MS KILL_AFTER_MS
# Starts `drm-harness fence-hold --fence-source pvr-sw --hold-ms HOLD_MS` in
# the background, waits for label=fence-hold-start, then for the file
# W/go-NAME or KILL_AFTER_MS ms (by /proc/uptime), whichever comes first,
# saves the harness's fd list and sends kill -9 to its pid. 200 ms later it
# saves the killed process's state, wchan and kernel stack; it polls the DRM
# debugfs plane state every ~20 ms (300 reads, each read stamped before and
# after) and whether the harness is still alive every 10 ms. With
# SECOND_DURING=1 it starts a second commit (fresh process, two-planes
# --seconds 1, under timeout 30) right after the kill. After all that it
# runs one more second commit the same way.
W=$1; N=$2; H=$3; K=$4
cd "$W" || exit 2
O=$W/out/$N; mkdir -p "$W/out"
D=/dev/dri/card0; C=LVDS-1
AS="setpriv --reuid=1000 --regid=1000 --init-groups"
up() { cut -d' ' -f1 /proc/uptime; }
st() { grep -E '^plane\[|fb=|allocated by|^crtc\[|active=|enable=' /sys/kernel/debug/dri/0/state | tr '\n' ' '; }
sy() { if [ -e /sys/kernel/debug/sync/info ]; then cat /sys/kernel/debug/sync/info; else echo "sync debugfs absent"; fi; }
dst() { for p in /proc/[0-9]*; do s=$(sed -n 's/^State:[[:space:]]*\(.\).*/\1/p' "$p/status" 2>/dev/null); [ "$s" = D ] && echo "D pid=${p#/proc/} comm=$(cat "$p/comm" 2>/dev/null) wchan=$(cat "$p/wchan" 2>/dev/null)"; done; echo "D-scan done"; }
echo "# date -u $(date -u)" > "$O.log"
echo "before uptime=$(up) state: $(st)" >> "$O.log"
$AS ./drm-harness --device $D --connector $C --profile generic \
  --fence-source pvr-sw --hold-ms "$H" fence-hold > "$O.txt" 2>&1 &
pid=$!
echo "harness pid=$pid uptime=$(up) comm=$(cat /proc/$pid/comm 2>/dev/null)" >> "$O.log"
while ! grep -q "label=fence-hold-start " "$O.txt"; do kill -0 "$pid" 2>/dev/null || { echo "harness ended before hold" >> "$O.log"; break; }; sleep 0.005; done
echo "hold-start seen uptime=$(up) comm=$(cat /proc/$pid/comm 2>/dev/null) uid=$(awk '/^Uid:/{print $2}' /proc/$pid/status 2>/dev/null)" >> "$O.log"
echo "during uptime=$(up) state: $(st)" >> "$O.log"
{ echo "uptime=$(up)"; sy; grep State /proc/$pid/status; echo "wchan=$(cat /proc/$pid/wchan)"; } > "$O-before-kill-sync.txt" 2>&1
t0=$(up); i=0
while [ ! -e "$W/go-$N" ] && awk -v a="$(up)" -v b="$t0" -v k="$K" 'BEGIN{exit !((a-b)*1000 < k)}'; do sleep 0.01; i=$((i+1)); done
ls -l /proc/$pid/fd > "$O-fd.txt" 2>&1
echo "kill-9 uptime=$(up) date=$(date -u +%H:%M:%S.%N) waited_ticks=$i go=$([ -e "$W/go-$N" ] && echo yes || echo no)" >> "$O.log"
kill -9 "$pid"
( sleep 0.2; { echo "uptime=$(up)"; grep State /proc/$pid/status; echo "wchan=$(cat /proc/$pid/wchan)"; cat /proc/$pid/stack; ls -l /proc/$pid/fd; echo "== sync"; sy; echo "== D-state tasks"; dst; } > "$O-stack.txt" 2>&1 ) &
( k=0; while [ $k -lt 300 ]; do a=$(up); s=$(st); echo "statepoll start=$a end=$(up) state: $s"; sleep 0.02; k=$((k+1)); done > "$O-state.txt" 2>&1 ) &
spid=$!
if [ "${SECOND_DURING:-0}" = 1 ]; then
  ( echo "second-during start uptime=$(up)" >> "$O.log"
    timeout 30 $AS ./drm-harness --device $D --connector $C --profile generic \
      two-planes --seconds 1 > "$O-second-during.txt" 2>&1
    echo "second-during exit=$? end uptime=$(up)" >> "$O.log" ) &
  sdpid=$!
fi
j=0; la=
while [ $j -lt 3000 ]; do
  a=$(kill -0 "$pid" 2>/dev/null && echo alive || echo gone)
  [ "$a" != "$la" ] && { echo "poll uptime=$(up) harness=$a" >> "$O.log"; la=$a; }
  [ "$a" = gone ] && break
  sleep 0.01; j=$((j+1))
done
wait $pid; echo "harness wait status=$? uptime=$(up)" >> "$O.log"
wait $spid
[ -n "${sdpid:-}" ] && wait $sdpid
{ echo "uptime=$(up)"; sy; echo "== D-state tasks"; dst; } > "$O-after-sync.txt" 2>&1
echo "second-commit start uptime=$(up)" >> "$O.log"
timeout 30 $AS ./drm-harness --device $D --connector $C --profile generic \
  two-planes --seconds 1 > "$O-second.txt" 2>&1
echo "second-commit exit=$? end uptime=$(up)" >> "$O.log"
echo "after uptime=$(up) state: $(st)" >> "$O.log"
echo "# date -u $(date -u)" >> "$O.log"
