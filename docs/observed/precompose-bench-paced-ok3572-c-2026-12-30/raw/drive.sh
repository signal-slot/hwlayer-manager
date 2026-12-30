#!/bin/sh
# Driver on the board: eight sets (2 cores x gap 0/16667 us x default/performance
# governor) of 5 runs each. One run is one invocation of the repository runner
# (--runs 1), and the sets are interleaved: each of the 5 rounds holds one run of
# every set, in a different order, so a temperature drift does not coincide with
# one setting. Run from its own mktemp directory, which holds drm-harness and the
# two scripts. The runner and its sampler are on cpu4 (policy4), outside both
# benchmarked cpufreq policies.
cd "$(dirname "$0")" || exit 1
SIZES=256x256,640x360,960x540
PATHS=shadow-frame,shadow-frame-heapsrc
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
    pin=; gap=
    case $setting in
        g0-def) ;;
        g16667-def) gap="--gap-us 16667" ;;
        g0-perf) pin=--pin-governor ;;
        g16667-perf) pin=--pin-governor; gap="--gap-us 16667" ;;
    esac
    l=$core-$setting-r$r
    state start >state-$l.txt
    taskset -c 4 sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out \
        --label $l --runs 1 --cpu $cpu --interval 0.2 $pin -- --device /dev/dri/card0 \
        --soc rockchip,rk3572 --sizes $SIZES --paths $PATHS $gap >$l.out 2>&1
    rc=$?
    state end >>state-$l.txt
    echo "$l runner_exit=$rc date=$(date -u)" >>progress.txt
    [ $rc -eq 0 ] || { echo "failed $l" >DONE; exit 1; }
}
r=1
for order in "g0-def g16667-def g16667-perf g0-perf" \
             "g16667-perf g0-perf g0-def g16667-def" \
             "g16667-def g0-perf g0-def g16667-perf" \
             "g0-perf g16667-perf g16667-def g0-def" \
             "g16667-def g0-def g0-perf g16667-perf"; do
    if [ $((r % 2)) -eq 1 ]; then cores="a53 a73"; else cores="a73 a53"; fi
    for core in $cores; do
        for s in $order; do onerun $r $core $s; done
    done
    r=$((r + 1))
done
echo ok >DONE
