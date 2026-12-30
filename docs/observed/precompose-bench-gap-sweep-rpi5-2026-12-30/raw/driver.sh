#!/bin/sh
# driver.sh: five sets, one after the other, in the directory of
# this script, all under the governor as found. Needs passwordless sudo for
# observe.sh only (read-only).
cd "$(dirname "$0")" || exit 2
args="--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc"
gov=/sys/devices/system/cpu/cpufreq/policy0/scaling_governor
for set in gap0 gap2000 gap4000 gap8000 gap16667; do
    case $set in gap0) gap= ;; *) gap="--gap-us ${set#gap}" ;; esac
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
