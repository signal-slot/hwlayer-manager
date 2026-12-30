#!/bin/sh
# usage: runner.sh  (in the temporary directory on the board)
cd "$(dirname "$0")" || exit 1
C=./precompose-board-conditions.sh
SIZES=64x64,256x256,1920x120,960x540,1920x1080
PATHS=shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc
mkdir -p out
samplers=
restored=0
finish() {
    [ -z "$samplers" ] || kill $samplers 2>/dev/null
    if [ "$restored" = 0 ]; then
        sudo -n sh $C restore out/state.txt >out/restore.txt 2>&1
        echo "rc $?" >>out/restore.txt
        restored=1
    fi
}
trap finish EXIT
trap 'exit 1' HUP INT TERM
demo() { pgrep -x shader-effects | head -n 1; }
sh $C snapshot >out/snap-before.txt
sudo -n sh $C pin 0 out/state.txt >out/pin.txt 2>&1
# demo load: epoch, pid, utime+stime ticks, last cpu
( P=$(demo); while :; do
    awk -v t="$(date +%s)" -v p="$P" '{sub(/^.*\) /,""); print t, p, $12+$13, $37}' /proc/$P/stat
    sleep 10
  done ) >out/demo.txt 2>&1 &
samplers=$!
for set in A B; do
    opt=
    [ $set = A ] && opt="--output 1920x1080"
    for n in 1 2 3 4 5; do
        l=$set-run$n
        taskset -c 1-3 sh $C sample 0 1 out/freq-$l.txt &
        s=$!
        echo "start $(date -u +%H:%M:%S)" >out/run-$l.meta
        taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc ti,am62p5 \
            --sizes $SIZES --paths $PATHS $opt >out/bench-a53-$l.log 2>out/bench-a53-$l.err
        rc=$?
        { echo "exit $rc"; echo "end $(date -u +%H:%M:%S)"; } >>out/run-$l.meta
        kill $s 2>/dev/null
        wait $s 2>/dev/null
    done
done
sh $C snapshot >out/snap-after-pinned.txt
finish
sh $C snapshot >out/snap-after.txt
echo done >out/DONE
