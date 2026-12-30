#!/bin/sh
# observe.sh <prefix>: time, governor, display clients, throttle flag, load, uname, DRM state.
# Needs passwordless sudo to read other processes' descriptors and debugfs.
p=$1
date -u +%Y-%m-%dT%H:%M:%SZ >"$p-date.txt"
cat /sys/devices/system/cpu/cpufreq/policy0/scaling_governor >"$p-governor.txt"
for d in /proc/[0-9]*; do
    sudo -n ls -l "$d/fd" 2>/dev/null | grep -q /dev/dri/ && echo "${d#/proc/} $(cat "$d/comm")"
done >"$p-drm-clients.txt"
vcgencmd get_throttled >"$p-throttled.txt"
cat /proc/loadavg >"$p-loadavg.txt"
uname -r >"$p-uname.txt"
sudo -n cat /sys/kernel/debug/dri/1/state | grep -E "^crtc|^connector|mode: .1920|fb=[1-9]|allocated by|crtc=crtc" >"$p-drm-state.txt"
