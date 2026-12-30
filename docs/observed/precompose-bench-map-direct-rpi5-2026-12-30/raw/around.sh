#!/bin/sh
# around.sh before|after: what the runner does not record (display clients, DRM state, throttle).
w=$1
for p in /proc/[0-9]*; do
    sudo -n ls -l "$p/fd" 2>/dev/null | grep -q /dev/dri/ && echo "${p#/proc/} $(cat "$p/comm")"
done >drm-clients-$w.txt
sudo -n cat /sys/kernel/debug/dri/1/state | grep -E "^crtc|^connector|mode: .1920|fb=[1-9]|allocated by|crtc=crtc" >drm-state-$w.txt
vcgencmd get_throttled >throttled-$w.txt
sudo -n dmesg | grep -ci undervoltage >undervoltage-lines-$w.txt
cat /proc/loadavg >loadavg-$w.txt
cat /sys/devices/system/cpu/cpufreq/policy0/scaling_governor >governor-$w.txt
uname -r >uname.txt
