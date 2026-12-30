#!/bin/sh
# driver.sh: two sets in one session, one after the other, in the directory of
# this script. Needs passwordless sudo (observe.sh, and the pinned set).
cd "$(dirname "$0")" || exit 2
args="--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc"
gov=/sys/devices/system/cpu/cpufreq/policy0/scaling_governor
for set in asfound performance; do
    sh ./observe.sh "obs-$set-before"
    case $set in
        performance)
            sudo -n taskset -c 0,1,3 sh ./precompose-bench-board-run.sh --harness ./as-user.sh \
                --out "out-$set" --label "$set" --cpu 2 --runs 5 --interval 1 --pin-governor -- $args \
                >"$set.out" 2>&1 ;;
        *)
            taskset -c 0,1,3 sh ./precompose-bench-board-run.sh --harness ./drm-harness \
                --out "out-$set" --label "$set" --cpu 2 --runs 5 --interval 1 -- $args \
                >"$set.out" 2>&1 ;;
    esac
    rc=$?
    sh ./observe.sh "obs-$set-after"
    echo "$set exit=$rc governor=$(cat $gov)" >>driver.log
    [ "$rc" -eq 0 ] || break
done
echo done >DRIVER.DONE
