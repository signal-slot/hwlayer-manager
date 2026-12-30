#!/bin/sh
# Driver on the board: two sets of 5 precompose-bench runs, one after the other.
# Run from its own mktemp directory, which holds drm-harness and the conditions script.
cd "$(dirname "$0")" || exit 1
C=./precompose-board-conditions.sh
PATHSEL=shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc
SIZES=64x64,256x256,1920x120,960x540,1920x1080
spid=
cleanup() {
    [ -n "$spid" ] && kill "$spid" 2>/dev/null && wait "$spid" 2>/dev/null
    spid=
    for s in state-a53 state-a73; do [ -f "$s" ] && sh $C restore "$s" >>restore-on-exit.txt; done
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
weston() {
    for p in /proc/[0-9]*; do
        [ "$(cat $p/comm 2>/dev/null)" = weston ] || continue
        awk '{printf "weston_running=1 utime_ticks=%s stime_ticks=%s\n", $14, $15}' $p/stat
        return
    done
    echo weston_running=0
}
state() { echo "$1 date=$(date -u) loadavg=$(cut -d' ' -f1-3 /proc/loadavg)"; weston; }
for set in a53:0 a73:6; do
    core=${set%:*}; cpu=${set#*:}
    sh $C snapshot >snapshot-$core-before.txt
    sh $C pin $cpu state-$core >pin-$core.txt
    sh $C snapshot >snapshot-$core-pinned.txt
    taskset -c 1 sh $C sample $cpu 1 samples-$core.txt &
    spid=$!
    for n in 1 2 3 4 5; do
        state start >>runs-$core-$n.txt
        taskset -c $cpu ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 \
            --sizes $SIZES --paths $PATHSEL >run-$core-$n.log 2>err-$core-$n.txt
        echo "exit=$?" >>runs-$core-$n.txt
        state end >>runs-$core-$n.txt
    done
    kill $spid; wait $spid 2>/dev/null; spid=
    sh $C snapshot >snapshot-$core-after.txt
    sh $C restore state-$core >restore-$core.txt
    mv state-$core state-$core.done
    sh $C snapshot >snapshot-$core-restored.txt
done
echo done >DONE
