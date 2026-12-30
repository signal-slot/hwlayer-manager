#!/bin/sh
# run in the task's own directory on the board
cd "$(dirname "$0")" || exit 1
clients() { pgrep -a -x 'weston|labwc|wayfire|Xorg|Xwayland|sway|cage|kwin_wayland|gnome-shell|lightdm|drm-harness' || echo none; }
thr() { vcgencmd get_throttled 2>/dev/null || echo get_throttled=NA; }
{ echo "date=$(date -u +%Y-%m-%dT%H:%M:%SZ)"; thr; echo "governor_cpu2=$(cat /sys/devices/system/cpu/cpu2/cpufreq/scaling_governor)"; echo "clients:"; clients; } >cond-before.txt
# display clients other than the bench itself, checked during the set
( while :; do
    n=$(pgrep -c -x 'weston|labwc|wayfire|Xorg|Xwayland|sway|cage|kwin_wayland|gnome-shell|lightdm')
    echo "$(date +%s) display_clients=$n $(thr)"
    sleep 30
  done ) >cond-during.txt 2>/dev/null &
W=$!
taskset -p -c 0 $W >/dev/null 2>&1
sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out --label a72 --cpu 2 --pin-governor -- \
    --device /dev/dri/card1 --soc raspberrypi,4-model-b --output 1920x1080 \
    --sizes 64x64,256x256,1920x120,960x540,1920x1080 \
    --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc
echo "runner_exit=$?" >runner-exit.txt
kill $W; wait $W 2>/dev/null
{ echo "date=$(date -u +%Y-%m-%dT%H:%M:%SZ)"; thr; echo "governor_cpu2=$(cat /sys/devices/system/cpu/cpu2/cpufreq/scaling_governor)"; echo "clients:"; clients; } >cond-after.txt
touch SESSION.DONE
