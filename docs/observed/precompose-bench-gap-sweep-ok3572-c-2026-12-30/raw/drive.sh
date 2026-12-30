#!/bin/sh
# Driver on the board: A73 (cpu6) first, then A53 (cpu0). Per core, five sets
# (gap 0, 2000, 4000, 8000, 16667 us) of 5 runs each, under the governor as
# found. One run is one call of the repository runner (--runs 1); each of the 5
# rounds holds one run of every set, in a rotating order, so that a temperature
# drift does not fall on one gap. Run from its own mktemp directory, which holds
# drm-harness and the two scripts. Runner, sampler and governor watcher are on
# cpu4 (policy4), outside both benchmarked cpufreq policies.
cd "$(dirname "$0")" || exit 1
SIZES=960x540,1920x1080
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
    echo "$1 cpuidle current_driver=$(cat /sys/devices/system/cpu/cpuidle/current_driver)"
    for c in 0 6; do
        if [ -d /sys/devices/system/cpu/cpu$c/cpuidle ]; then
            for s in /sys/devices/system/cpu/cpu$c/cpuidle/state*; do
                [ -d "$s" ] && echo "$1 cpu$c ${s##*/} name=$(cat $s/name) usage=$(cat $s/usage) time=$(cat $s/time)"
            done
        else
            echo "$1 cpu$c cpuidle=absent"
        fi
    done
    for p in 0 4 6; do
        echo "$1 policy$p governor=$(cat $CF/policy$p/scaling_governor) scaling_cur_freq=$(cat $CF/policy$p/scaling_cur_freq) total_trans=$(cat $CF/policy$p/stats/total_trans)"
        sed "s/^/$1 policy$p time_in_state /" $CF/policy$p/stats/time_in_state
    done
}
onerun() { # round core gap
    r=$1; core=$2; g=$3
    case $core in a53) cpu=0 ;; a73) cpu=6 ;; esac
    gap=
    [ "$g" -eq 0 ] || gap="--gap-us $g"
    l=$core-g$g-r$r
    state start >state-$l.txt
    taskset -c 4 sh -c 'while :; do echo "$(date +%s) policy0=$(cat '$CF'/policy0/scaling_governor) policy6=$(cat '$CF'/policy6/scaling_governor)"; sleep 5; done' >gov-$l.txt &
    wpid=$!
    taskset -c 4 sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out \
        --label $l --runs 1 --cpu $cpu --interval 0.2 -- --device /dev/dri/card0 \
        --soc rockchip,rk3572 --sizes $SIZES --paths $PATHS $gap >$l.out 2>&1
    rc=$?
    kill $wpid; wait $wpid 2>/dev/null
    state end >>state-$l.txt
    echo "$l runner_exit=$rc date=$(date -u)" >>progress.txt
    [ $rc -eq 0 ] || { echo "failed $l" >DONE; exit 1; }
}
for core in a73 a53; do
    r=1
    for order in "0 2000 4000 8000 16667" \
                 "4000 16667 0 2000 8000" \
                 "16667 8000 2000 0 4000" \
                 "2000 0 8000 4000 16667" \
                 "8000 4000 16667 2000 0"; do
        for g in $order; do onerun $r $core $g; done
        r=$((r + 1))
    done
done
echo ok >DONE
