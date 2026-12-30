#!/bin/sh
# driver.sh (second session, five sizes): five sets, one after the other, in the directory of
# this script, all under the governor as found. Needs passwordless sudo for
# observe.sh only (read-only).
cd "$(dirname "$0")" || exit 2
args="--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc"
gov=/sys/devices/system/cpu/cpufreq/policy0/scaling_governor
for set in full-gap0 full-gap2000 full-gap4000 full-gap8000 full-gap16667; do
    case $set in full-gap0) gap= ;; *) gap="--gap-us ${set#full-gap}" ;; esac
    sh ./observe.sh "obs-$set-before"
    taskset -c 0,1,3 sh ./precompose-bench-board-run.sh --harness ./drm-harness \
        --out "out-$set" --label "$set" --cpu 2 --runs 5 --interval 1 -- $args $gap \
        >"$set.out" 2>&1
    rc=$?
    sh ./observe.sh "obs-$set-after"
    echo "$set exit=$rc governor=$(cat $gov)" >>driver.log
    [ "$rc" -eq 0 ] || break
done
echo done >DRIVER.DONE
