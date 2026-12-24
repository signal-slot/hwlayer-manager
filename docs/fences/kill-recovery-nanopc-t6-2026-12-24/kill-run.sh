#!/bin/sh
# Board-side helper for the Q7 kill-during-hold comparison on panthor.
# Usage: kill-run.sh W NAME HOLD_MS KILL_AFTER_MS
# Runs `drm-harness fence-hold --fence-source panthor --hold-ms HOLD_MS` under
# display-guard run --drm-master, waits for label=fence-hold-start, then waits
# for the file W/go-NAME or KILL_AFTER_MS ms, whichever comes first, sends
# kill -9 to drm-harness. It saves the harness's fd list before the kill and
# its kernel stack 200 ms after, polls the DRM debugfs state every ~20 ms
# (300 reads) and whether the harness is still alive every 10 ms. With
# SECOND_DURING=1 it starts a second commit (fresh process, two-planes, under
# timeout 20) right after the kill. After all that it runs one more second
# commit the same way.
W=$1; N=$2; H=$3; K=$4
cd "$W" || exit 2
O=$W/out/$N; mkdir -p "$W/out"
up() { cut -d' ' -f1 /proc/uptime; }
st() { grep -E '^plane\[|fb=|allocated by' /sys/kernel/debug/dri/0/state | tr '\n' ' '; }
echo "# date -u $(date -u)" > "$O.log"
echo "before uptime=$(up) state: $(st)" >> "$O.log"
./display-guard.sh run --drm-master "/tmp/kr-guard-$N.state" -- \
  ./drm-harness fence-hold --fence-source panthor --hold-ms "$H" > "$O.txt" 2>&1 &
gpid=$!
pid=
while [ -z "$pid" ]; do pid=$(pidof drm-harness); kill -0 $gpid 2>/dev/null || break; sleep 0.005; done
echo "harness pid_seen uptime=$(up)" >> "$O.log"
while ! grep -q "label=fence-hold-start " "$O.txt"; do kill -0 "$pid" 2>/dev/null || { echo "harness ended before hold" >> "$O.log"; break; }; sleep 0.005; done
echo "hold-start seen uptime=$(up)" >> "$O.log"
echo "during uptime=$(up) state: $(st)" >> "$O.log"
i=0; lim=$((K/10))
while [ ! -e "$W/go-$N" ] && [ $i -lt $lim ]; do sleep 0.01; i=$((i+1)); done
echo "kill-9 uptime=$(up) date=$(date -u +%H:%M:%S.%N) waited_ticks=$i go=$([ -e "$W/go-$N" ] && echo yes || echo no)" >> "$O.log"
ls -l /proc/$pid/fd > "$O-fd.txt" 2>&1
kill -9 "$pid"
( sleep 0.2; { echo "uptime=$(up)"; grep State /proc/$pid/status; echo "wchan=$(cat /proc/$pid/wchan)"; cat /proc/$pid/stack; for t in /proc/$pid/task/*; do echo "task $t"; cat $t/stack; done; } > "$O-stack.txt" 2>&1 ) &
( k=0; while [ $k -lt 300 ]; do echo "statepoll uptime=$(up) state: $(st)"; sleep 0.02; k=$((k+1)); done > "$O-state.txt" 2>&1 ) &
spid=$!
if [ "${SECOND_DURING:-0}" = 1 ]; then
  ( echo "second-during start uptime=$(up)" >> "$O.log"
    timeout 20 ./display-guard.sh run --drm-master "/tmp/kr-guard3-$N.state" -- \
      ./drm-harness two-planes --seconds 1 > "$O-second-during.txt" 2>&1
    echo "second-during exit=$? end uptime=$(up)" >> "$O.log" ) &
  sdpid=$!
fi
j=0; la=
while [ $j -lt 1000 ]; do
  a=$(kill -0 "$pid" 2>/dev/null && echo alive || echo gone)
  [ "$a" != "$la" ] && { echo "poll uptime=$(up) harness=$a" >> "$O.log"; la=$a; }
  [ "$a" = gone ] && break
  sleep 0.01; j=$((j+1))
done
wait $spid
[ -n "${sdpid:-}" ] && wait $sdpid
wait $gpid; echo "guard exit=$? uptime=$(up)" >> "$O.log"
echo "second-commit start uptime=$(up)" >> "$O.log"
timeout 20 ./display-guard.sh run --drm-master "/tmp/kr-guard2-$N.state" -- \
  ./drm-harness two-planes --seconds 1 > "$O-second.txt" 2>&1
echo "second-commit exit=$? end uptime=$(up)" >> "$O.log"
echo "after uptime=$(up) state: $(st)" >> "$O.log"
echo "# date -u $(date -u)" >> "$O.log"
