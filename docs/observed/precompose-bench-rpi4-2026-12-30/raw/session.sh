#!/bin/sh
# run in the task's own directory on the board
cd "$(dirname "$0")" || exit 1
C=./precompose-board-conditions.sh
P=shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc
S=64x64,256x256,1920x120,960x540,1920x1080
clients() { pgrep -a -x 'weston|labwc|wayfire|Xorg|Xwayland|sway|cage|kwin_wayland|gnome-shell|lightdm|drm-harness' || echo none; }
thr() { vcgencmd get_throttled 2>/dev/null || echo get_throttled=NA; }
{ sh $C snapshot; thr; echo "clients:"; clients; } > snap-before.txt
sh $C pin 2 state.txt > pin.txt
taskset -c 0 sh $C sample 2 1 samples.txt &
SP=$!
for n in 1 2 3 4 5; do
  for set in a b; do
    extra=; [ $set = a ] && extra='--output 1920x1080'
    { echo "set=$set run=$n"; echo "start=$(date -u +%Y-%m-%dT%H:%M:%SZ) epoch=$(date +%s)"
      echo "clients_before:"; clients
      echo "governor=$(cat /sys/devices/system/cpu/cpu2/cpufreq/scaling_governor)"
      echo "cmd=taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b $extra --sizes $S --paths $P"; } > run-$set$n.meta
    taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b $extra --sizes $S --paths $P > bench-$set-run$n.log 2> bench-$set-run$n.err
    rc=$?
    { echo "exit=$rc"; echo "end=$(date -u +%Y-%m-%dT%H:%M:%SZ) epoch=$(date +%s)"; thr; } >> run-$set$n.meta
  done
done
kill $SP; wait $SP 2>/dev/null
sh $C restore state.txt > restore.txt
{ sh $C snapshot; thr; echo "clients:"; clients; } > snap-after.txt
touch DONE
