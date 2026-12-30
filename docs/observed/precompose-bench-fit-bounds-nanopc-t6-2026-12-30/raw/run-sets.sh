#!/bin/sh
# run-sets.sh <dir>: four precompose-bench sets, one after the other, each
# started detached with precompose-bench-board-run.sh and waited for.
cd "$1" || exit 1
A76=640x360,800x450,960x540,1280x720,1600x900
A55=384x216,512x288,640x360,800x450,960x540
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
one() { # label cpu sizes paths pin-option
    clients >clients-$1-before.txt
    nohup setsid taskset -c 6 sh ./precompose-bench-board-run.sh --harness ./drm-harness \
        --out out --label $1 --cpu $2 $5 --runs 5 --interval 0.5 -- \
        --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes $3 --paths $4 \
        >$1.runner.out 2>&1 </dev/null &
    n=0
    while [ ! -f out/$1.DONE ]; do
        sleep 10
        n=$((n + 1))
        [ $n -ne 6 ] || clients >clients-$1-during.txt
        [ $n -lt 360 ] || { echo "timeout $1" >&2; exit 1; }
    done
    clients >clients-$1-after.txt
    govs >governors-$1-after.txt
    grep -q '^status=ok' out/$1.DONE || { echo "set $1 failed" >&2; exit 1; }
}
one a76-perf 4 $A76 blend+sync,shadow-frame,shadow-frame-heapsrc --pin-governor
one a76-asfound 4 $A76 shadow-frame,shadow-frame-heapsrc ""
one a55-perf 0 $A55 blend+sync,shadow-frame,shadow-frame-heapsrc --pin-governor
one a55-asfound 0 $A55 shadow-frame,shadow-frame-heapsrc ""
touch ALLDONE
