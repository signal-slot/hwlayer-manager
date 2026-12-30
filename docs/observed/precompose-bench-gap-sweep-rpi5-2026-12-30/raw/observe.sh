#!/bin/sh
# observe.sh <prefix>: time, governor, clock, temperature, time_in_state,
# cpuidle, display clients, throttle flag, load, uname, DRM state.
# Needs passwordless sudo to read other processes' descriptors and debugfs.
p=$1
cpu=/sys/devices/system/cpu
date -u +%Y-%m-%dT%H:%M:%SZ >"$p-date.txt"
cat $cpu/cpufreq/policy0/scaling_governor >"$p-governor.txt"
cat $cpu/cpufreq/policy0/scaling_cur_freq >"$p-clock.txt"
cat /sys/class/thermal/thermal_zone0/temp >"$p-temp.txt"
cat $cpu/cpufreq/policy0/stats/time_in_state >"$p-time_in_state.txt"
{
    echo "current_driver=$(cat $cpu/cpuidle/current_driver)"
    for d in $cpu/cpu[0-9]*/cpuidle/state*; do
        if [ -d "$d" ]; then
            echo "${d#$cpu/} name=$(cat "$d/name") usage=$(cat "$d/usage") time=$(cat "$d/time")"
        fi
    done
    echo "states_listed_end"
} >"$p-cpuidle.txt"
for d in /proc/[0-9]*; do
    sudo -n ls -l "$d/fd" 2>/dev/null | grep -q /dev/dri/ && echo "${d#/proc/} $(cat "$d/comm")"
done >"$p-drm-clients.txt"
grep -r . $cpu/cpufreq/ondemand/ >"$p-ondemand.txt"
vcgencmd get_throttled >"$p-throttled.txt"
cat /proc/loadavg >"$p-loadavg.txt"
uname -r >"$p-uname.txt"
sudo -n cat /sys/kernel/debug/dri/1/state | grep -E "^crtc|^connector|mode: .1920|fb=[1-9]|allocated by|crtc=crtc" >"$p-drm-state.txt"
echo "dmesg_undervoltage_lines=$(sudo -n dmesg | grep -ci undervoltage)" >"$p-undervoltage.txt"
