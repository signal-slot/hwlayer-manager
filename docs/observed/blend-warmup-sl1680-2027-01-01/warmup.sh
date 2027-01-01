#!/bin/sh
# Driver of the warm-up session. Runs on the board in its own scratch directory.
cd "$(dirname "$0")" || exit 2
pol=/sys/devices/system/cpu/cpufreq/policy0
temp=/sys/class/thermal/thermal_zone0/temp
pwm=/sys/class/pwm/pwmchip0/pwm2/duty_cycle
gov0=$(cat $pol/scaling_governor)

setgov() {
    docker run --rm --pull never --network none \
        -v /sys/devices/system/cpu/cpufreq:/cf torizon/debian-sl1680:4 \
        sh -c "echo $1 > /cf/policy0/scaling_governor" </dev/null
    echo "setgov $1 exit=$? readback=$(cat $pol/scaling_governor) date=$(date -u +%H:%M:%SZ)"
}
state() {
    echo "uptime=$(cut -d' ' -f1 /proc/uptime) date=$(date -u +%Y-%m-%dT%H:%M:%SZ) governor=$(cat $pol/scaling_governor) freq=$(cat $pol/scaling_cur_freq) temp=$(cat $temp) fan_duty_ns=$(cat $pwm 2>/dev/null || echo NA) total_trans=$(cat $pol/stats/total_trans) time_in_state=$(tr ' \n' ':,' < $pol/stats/time_in_state)"
}
inventory() {
    echo "## $1"
    state
    echo "uptime_since=$(uptime -s)"
    echo "governor_file=$(stat -c '%A:%U' $pol/scaling_governor)"
    echo "display_guard_detect:"; sh ./display-guard.sh detect; echo "display_guard_exit=$?"
    docker ps -a --format '{{.Names}} {{.State}}' | sort
    echo "modules=$(lsmod | awk 'NR>1{print $1}' | sort | sha256sum | cut -c1-16) count=$(lsmod | awk 'NR>1' | wc -l)"
    for c in /sys/class/drm/card*-*; do echo "${c##*/} $(cat $c/status) $(cat $c/enabled)"; done
    echo "cooling_devices=$(ls /sys/class/thermal | grep -c cooling_device)"
    echo "dmesg_thermal_lines=$(dmesg | grep -ciE 'thermal|thrott')"
    echo "loadavg=$(cat /proc/loadavg)"
    echo "fanctl_processes=$(pgrep -fc '[f]anctl.sh')"
}
sampler() {
    while :; do
        echo "$(cut -d' ' -f1 /proc/uptime) $(cat $pol/scaling_cur_freq) $(cat $temp) $(cat $pwm 2>/dev/null || echo NA) $(cat $pol/scaling_governor)"
        sleep "$1"
    done >> sample.txt
}
idle() { # <name> <seconds>
    echo "idle $1 start $(state)"
    sleep "$2"
    echo "idle $1 end $(state)"
}
bench() { # <name>
    echo "$1 before $(state)"
    taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 --paths blend >$1.log 2>$1.err
    rc=$?
    echo "$1 after exit=$rc $(state)"
}
run() { # <name>
    echo "$1 before $(state)"
    taskset -c 3 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate >$1.log 2>$1.err
    rc=$?
    echo "$1 after exit=$rc $(state)"
}
cleanup() {
    [ -n "$sp" ] && kill "$sp" 2>/dev/null
    [ "$(cat $pol/scaling_governor)" = "$gov0" ] || setgov "$gov0"
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP
taskset -pc 0 $$ >/dev/null

inventory before
sampler 2 & sp=$!
idle idle1 600
setgov performance
[ "$(cat $pol/scaling_governor)" = performance ] || { echo "PIN failed"; exit 1; }
bench bench-a1
i=1; while [ $i -le 20 ]; do run run-a$(printf %02d $i); i=$((i+1)); done
bench bench-a2
setgov "$gov0"
idle idle2 600
setgov performance
bench bench-b1
i=1; while [ $i -le 5 ]; do run run-b$(printf %02d $i); i=$((i+1)); done
bench bench-b2
setgov "$gov0"
kill $sp; sp=
inventory after
echo DONE
