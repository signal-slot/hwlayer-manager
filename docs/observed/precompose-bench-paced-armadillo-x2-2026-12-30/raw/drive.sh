#!/bin/sh
# Driver on the board: four sets (gap 0 / 16667 us x governor as found /
# performance) of 5 runs each. One run is one invocation of the repository runner
# (--runs 1), and the sets are interleaved: each of the 5 rounds holds one run of
# every set, in a different order, so a temperature drift does not coincide with
# one setting. Run from its own mktemp directory, which holds drm-harness and the
# two scripts. The board has no taskset: nothing is pinned to a core; --cpu 0 only
# names the policy that is pinned and whose clock is sampled.
cd "$(dirname "$0")" || exit 1
ARGS="--device /dev/dri/card1 --soc fsl,imx8mp --sizes 64x64,256x256,1920x120,1920x1080,960x540 --paths shadow-frame,shadow-frame-heapsrc"
CF=/sys/devices/system/cpu/cpufreq/policy0
state() {
    echo "$1 date=$(date -u) loadavg=$(cut -d' ' -f1-3 /proc/loadavg)"
    n=0
    for p in /proc/[0-9]*; do
        if ls -l $p/fd 2>/dev/null | grep -q '/dev/dri/'; then
            echo "$1 dri_client=$(cat $p/comm 2>/dev/null)"; n=$((n + 1))
        fi
    done
    echo "$1 dri_clients=$n"
    echo "$1 governor=$(cat $CF/scaling_governor) cur_freq=$(cat $CF/scaling_cur_freq) total_trans=$(cat $CF/stats/total_trans)"
    sed "s/^/$1 time_in_state /" $CF/stats/time_in_state
    for c in /sys/devices/system/cpu/cpu[0-9]*; do
        for s in $c/cpuidle/state*; do
            [ -d $s ] || continue
            echo "$1 cpuidle ${c##*/} $(cat $s/name) usage=$(cat $s/usage) time_us=$(cat $s/time)"
        done
    done
    for z in /sys/class/thermal/thermal_zone*; do
        echo "$1 temp $(cat $z/type) $(cat $z/temp)"
    done
}
onerun() { # round setting
    r=$1; setting=$2; pin=; gap=
    case $setting in
        g0-def) ;;
        g16667-def) gap="--gap-us 16667" ;;
        g0-perf) pin=--pin-governor ;;
        g16667-perf) pin=--pin-governor; gap="--gap-us 16667" ;;
    esac
    l=$setting-r$r
    state start >state-$l.txt
    sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out \
        --label $l --runs 1 --cpu 0 --interval 1 $pin -- $ARGS $gap >$l.out 2>&1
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
    for s in $order; do onerun $r $s; done
    r=$((r + 1))
done
echo ok >DONE
