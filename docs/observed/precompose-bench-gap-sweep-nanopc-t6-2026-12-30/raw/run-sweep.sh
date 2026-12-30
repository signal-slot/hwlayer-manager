#!/bin/sh
# run-sweep.sh <dir>: idle-gap sweep of precompose-bench, governor as found.
# 5 rounds; in each round first the A76 core (cpu4), then the A55 core (cpu0),
# one run of every gap, the gap order rotated by one place per round. Each run is
# one precompose-bench-board-run.sh set of 1 run, waited for.
cd "$1" || exit 1
trap 'echo "exit=$?" >ENDED' EXIT
SIZES=64x64,256x256,1920x120,960x540
PATHS=shadow-frame,shadow-frame-heapsrc
clients() {
    date -u
    echo "display-manager: $(systemctl is-active display-manager 2>&1)"
    echo "holders of DRM nodes:"
    fuser -v /dev/dri/card0 /dev/dri/card1 /dev/dri/renderD128 2>&1
    echo "loadavg: $(cat /proc/loadavg)"
    echo "top processes:"
    ps -eo comm,pcpu,psr --sort=-pcpu | head -n 8
}
govs() {
    for d in /sys/devices/system/cpu/cpufreq/policy*; do
        echo "${d##*/} $(cat $d/scaling_governor)"
    done
}
idle() { # cpu: read-only cpuidle counters
    date -u
    for d in /sys/devices/system/cpu/cpu$1/cpuidle/state*; do
        echo "cpu$1 ${d##*/} $(cat $d/name) usage=$(cat $d/usage) time_us=$(cat $d/time)"
    done
}
one() { # label cpu gap
    opt=
    [ "$3" = 0 ] || opt="--gap-us $3"
    sleep 5
    clients >clients-$1-before.txt
    govs >governors-$1-before.txt
    idle $2 >cpuidle-$1-before.txt
    nohup setsid taskset -c 6 sh ./precompose-bench-board-run.sh --harness ./drm-harness \
        --out out --label $1 --cpu $2 --runs 1 --interval 0.5 -- \
        --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes $SIZES --paths $PATHS $opt \
        >$1.runner.out 2>&1 </dev/null &
    waited=0
    while [ ! -f out/$1.DONE ]; do
        sleep 2
        waited=$((waited + 1))
        [ $waited -ne 8 ] || clients >clients-$1-during.txt
        [ $waited -lt 600 ] || { echo "timeout $1" >&2; exit 1; }
    done
    idle $2 >cpuidle-$1-after.txt
    clients >clients-$1-after.txt
    govs >governors-$1-after.txt
    grep -q '^status=ok' out/$1.DONE || { echo "set $1 failed" >&2; exit 1; }
    echo "$(date -u +%H:%M:%SZ) done $1" >>progress.txt
}
govs >governors-session-before.txt
for round in 1 2 3 4 5; do
    case $round in
        1) gaps="0 1000 4000 8000 12000 16667" ;;
        2) gaps="1000 4000 8000 12000 16667 0" ;;
        3) gaps="4000 8000 12000 16667 0 1000" ;;
        4) gaps="8000 12000 16667 0 1000 4000" ;;
        5) gaps="12000 16667 0 1000 4000 8000" ;;
    esac
    for core in a76:4 a55:0; do
        name=${core%:*}
        cpu=${core#*:}
        for gap in $gaps; do
            one $name-g$gap-r$round $cpu $gap
        done
    done
done
govs >governors-session-after.txt
