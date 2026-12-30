# read-only state of the board
date -u
uptime
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "${p##*/} $(cat $p/scaling_governor) $(cat $p/scaling_cur_freq)"; done
for z in /sys/class/thermal/thermal_zone*; do echo "$(cat $z/type) $(cat $z/temp)"; done
echo "status=$(cat /sys/class/drm/card0-LVDS-1/status) mode=$(head -n 1 /sys/class/drm/card0-LVDS-1/modes)"
docker ps --format "{{.Names}} {{.Status}}"
docker inspect -f "slint-fx-demo started={{.State.StartedAt}} restarts={{.RestartCount}}" slint-fx-demo
pgrep -x shader-effects >/dev/null && echo "shader-effects running"
