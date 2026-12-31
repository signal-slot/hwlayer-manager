#!/bin/sh
# Driver on the board: four sets (2 cores x default/performance governor) of 5
# runs each. One run is one invocation of the repository runner (--runs 1), and
# the sets are interleaved: each of the 5 rounds holds one run of every set, in a
# different order, so a temperature drift does not coincide with one setting. Run
# from its own mktemp directory, which holds drm-harness and the two scripts. The
# runner and its sampler are on cpu4 (policy4), outside both benchmarked cpufreq
# policies.
cd "$(dirname "$0")" || exit 1
SIZES=64x64,256x256,1920x120,960x540,1920x1080
PATHS=shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc
CF=/sys/devices/system/cpu/cpufreq
weston() {
    for p in /proc/[0-9]*; do
        [ "$(cat $p/comm 2>/dev/null)" = weston ] || continue
        awk '{printf "weston_running=1 utime_ticks=%s stime_ticks=%s\n", $14, $15}' $p/stat
        return
    done
    echo weston_running=0
}
state() {
    echo "$1 date=$(date -u) loadavg=$(cut -d' ' -f1-3 /proc/loadavg)"
    weston
    for p in 0 4 6; do
        echo "$1 policy$p governor=$(cat $CF/policy$p/scaling_governor) total_trans=$(cat $CF/policy$p/stats/total_trans)"
        sed "s/^/$1 policy$p time_in_state /" $CF/policy$p/stats/time_in_state
    done
}
onerun() { # round core setting
    r=$1; core=$2; setting=$3
    case $core in a53) cpu=0 ;; a73) cpu=6 ;; esac
    pin=
    case $setting in perf) pin=--pin-governor ;; esac
    l=$core-$setting-r$r
    state start >state-$l.txt
    taskset -c 4 sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out \
        --label $l --runs 1 --cpu $cpu --interval 0.2 $pin -- --device /dev/dri/card0 \
        --soc rockchip,rk3572 --sizes $SIZES --paths $PATHS >$l.out 2>&1
    rc=$?
    state end >>state-$l.txt
    echo "$l runner_exit=$rc date=$(date -u)" >>progress.txt
    [ $rc -eq 0 ] || { echo "failed $l" >DONE; exit 1; }
}
r=1
for order in "a53-def a53-perf a73-def a73-perf" \
             "a73-perf a73-def a53-perf a53-def" \
             "a53-perf a73-perf a53-def a73-def" \
             "a73-def a53-def a73-perf a53-perf" \
             "a53-def a73-perf a73-def a53-perf"; do
    for s in $order; do onerun $r ${s%-*} ${s#*-}; done
    r=$((r + 1))
done
echo ok >DONE
