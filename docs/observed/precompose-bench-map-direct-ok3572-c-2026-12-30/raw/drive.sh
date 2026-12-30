#!/bin/sh
# Driver on the board: two sets of precompose-bench-board-run.sh, A53 (cpu0) then
# A73 (cpu6). Run from its own mktemp directory, which holds drm-harness and the
# two scripts. Weston is only observed, never stopped.
cd "$(dirname "$0")" || exit 1
PATHSEL=blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc
SIZES=64x64,256x256,1920x120,960x540,1920x1080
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
    state start >"display-$core.txt"
    sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out --label "$core" \
        --cpu "$cpu" --pin-governor -- --device /dev/dri/card0 --soc rockchip,rk3572 \
        --sizes "$SIZES" --paths "$PATHSEL" >"runner-$core.txt" 2>&1
    echo "runner_exit=$?" >>"display-$core.txt"
    state end >>"display-$core.txt"
done
echo done >DONE
