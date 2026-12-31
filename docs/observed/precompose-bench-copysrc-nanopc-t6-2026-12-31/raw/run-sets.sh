#!/bin/sh
# run-sets.sh <dir>: four precompose-bench sets, one after the other (A76 cpu4,
# then A55 cpu0; on each: governor as found, then performance). Each set is
# started detached with precompose-bench-board-run.sh and waited for.
cd "$1" || exit 1
SIZES=64x64,256x256,1920x120,960x540,1920x1080
PATHS=shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc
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
govs >governors-session-before.txt
one() { # label cpu pin-option
    clients >clients-$1-before.txt
    nohup setsid taskset -c 6 sh ./precompose-bench-board-run.sh --harness ./drm-harness \
        --out out --label $1 --cpu $2 $3 --runs 5 --interval 0.5 -- \
        --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes $SIZES --paths $PATHS \
        >$1.runner.out 2>&1 </dev/null &
    waited=0
    while [ ! -f out/$1.DONE ]; do
        sleep 10
        waited=$((waited + 1))
        if [ $waited -eq 6 ]; then
            clients >clients-$1-during.txt
            govs >governors-$1-during.txt
        fi
        [ $waited -lt 360 ] || { echo "timeout $1" >&2; exit 1; }
    done
    clients >clients-$1-after.txt
    govs >governors-$1-after.txt
    grep -q '^status=ok' out/$1.DONE || { echo "set $1 failed" >&2; exit 1; }
}
for c in a76:4 a55:0; do
    core=${c%:*}
    cpu=${c#*:}
    one $core-asfound $cpu ""
    one $core-perf $cpu --pin-governor
done
touch ALLDONE
