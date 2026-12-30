#!/bin/sh
# run-sets.sh <dir>: eight precompose-bench sets, one after the other (A76, then
# A55; on each: back to back and --gap-us 16667, with the governor as found and
# then with performance). Each set is started detached with
# precompose-bench-board-run.sh and waited for.
cd "$1" || exit 1
SIZES=64x64,256x256,1920x120,960x540,1920x1080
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
govs >governors-session-before.txt
one() { # label cpu pin-option gap-option
    clients >clients-$1-before.txt
    idle $2 >cpuidle-$1-before.txt
    nohup setsid taskset -c 6 sh ./precompose-bench-board-run.sh --harness ./drm-harness \
        --out out --label $1 --cpu $2 $3 --runs 5 --interval 0.5 -- \
        --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes $SIZES --paths $PATHS $4 \
        >$1.runner.out 2>&1 </dev/null &
    n=0
    while [ ! -f out/$1.DONE ]; do
        sleep 10
        n=$((n + 1))
        if [ $n -eq 6 ]; then
            clients >clients-$1-during.txt
            govs >governors-$1-during.txt
        fi
        [ $n -lt 360 ] || { echo "timeout $1" >&2; exit 1; }
    done
    idle $2 >cpuidle-$1-after.txt
    clients >clients-$1-after.txt
    govs >governors-$1-after.txt
    grep -q '^status=ok' out/$1.DONE || { echo "set $1 failed" >&2; exit 1; }
}
for c in a76:4 a55:0; do
    n=${c%:*}
    cpu=${c#*:}
    one $n-b2b-asfound $cpu "" ""
    one $n-gap-asfound $cpu "" "--gap-us 16667"
    one $n-b2b-perf $cpu --pin-governor ""
    one $n-gap-perf $cpu --pin-governor "--gap-us 16667"
done
touch ALLDONE
