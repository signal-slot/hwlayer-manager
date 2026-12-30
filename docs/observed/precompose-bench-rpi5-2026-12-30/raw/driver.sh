#!/bin/sh
# Runs in the board temporary directory: conditions, pin, 5 bench runs on cpu 2, restore.
cd "$1" || exit 1
C=./precompose-board-conditions.sh
clients() {
    for p in /proc/[0-9]*; do
        sudo -n ls -l "$p/fd" 2>/dev/null | grep -q /dev/dri/ && echo "${p#/proc/} $(cat "$p/comm")"
    done
}
sampler=
cleanup() {
    [ -z "$sampler" ] || kill "$sampler" 2>/dev/null
    sudo -n sh $C restore state.txt >restore.txt 2>&1
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
sh $C snapshot >snap-before.txt
vcgencmd get_throttled >throttled-before.txt
cat /proc/loadavg >loadavg-before.txt
clients >drm-clients-before.txt
sudo -n cat /sys/kernel/debug/dri/1/state | grep -E "^crtc|^connector|mode: .1920|fb=[1-9]|allocated by|crtc=crtc" >drm-state.txt
uname -r >uname.txt
sudo -n sh $C pin 2 state.txt >pin.txt 2>&1
sh $C snapshot >snap-pinned.txt
taskset -c 0 sh $C sample 2 0.5 sample.txt &
sampler=$!
: >runs-times.txt
for n in 1 2 3 4 5; do
    s=$(date -u +%H:%M:%S)
    taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,5-model-b \
        --sizes 64x64,256x256,1920x120,960x540,1920x1080 \
        --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc >run-$n.log 2>run-$n.err
    rc=$?
    echo "run-$n start=$s end=$(date -u +%H:%M:%S) exit=$rc" >>runs-times.txt
done
sh $C snapshot >snap-end.txt
kill "$sampler"; wait "$sampler" 2>/dev/null; sampler=
cleanup
trap - EXIT
sh $C snapshot >snap-after.txt
vcgencmd get_throttled >throttled-after.txt
clients >drm-clients-after.txt
echo done >done.flag
