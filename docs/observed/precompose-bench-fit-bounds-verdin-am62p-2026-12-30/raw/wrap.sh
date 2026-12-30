#!/bin/sh
# usage: wrap.sh  (in the temporary directory on the board, started on cpu1-3)
# Pins the governor with sudo, runs precompose-bench-board-run.sh as the session
# user, restores the governor on every exit and samples the display client.
cd "$(dirname "$0")" || exit 1
C=./precompose-board-conditions.sh
mkdir -p out
cat /sys/devices/system/cpu/cpufreq/policy0/stats/time_in_state >out/time-in-state-before.txt 2>&1
sampler=
restored=0
finish() {
    [ -z "$sampler" ] || kill "$sampler" 2>/dev/null
    if [ "$restored" = 0 ]; then
        sudo -n sh $C restore out/state.txt >out/restore.txt 2>&1
        echo "rc $?" >>out/restore.txt
        restored=1
    fi
}
trap finish EXIT
trap 'exit 1' HUP INT TERM
sudo -n sh $C pin 0 out/state.txt >out/pin.txt 2>&1
# display client load: epoch, pid, utime+stime ticks, last cpu
( P=$(pgrep -x shader-effects | head -n 1); while :; do
    awk -v t="$(date +%s)" -v p="$P" '{sub(/^.*\) /,""); print t, p, $12+$13, $37}' "/proc/$P/stat"
    sleep 10
  done ) >out/demo-load.txt 2>&1 &
sampler=$!
sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out --label a53 --cpu 0 -- \
    --device /dev/dri/card0 --soc ti,am62p5 --output 1920x1080 \
    --sizes 288x162,320x180,352x198,384x216,512x288,576x324,640x360,720x405 \
    --paths shadow-frame,shadow-frame-heapsrc
echo "rc $?" >out/runner-exit.txt
cat /sys/devices/system/cpu/cpufreq/policy0/stats/time_in_state >out/time-in-state-after-pinned.txt 2>&1
sh $C snapshot >out/snap-after-pinned.txt
finish
sh $C snapshot >out/snap-after-restore.txt
echo done >out/WRAP.DONE
