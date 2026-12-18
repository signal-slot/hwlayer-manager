#!/bin/sh
# Read-only board state for docs/liftoff-board-timing-ok3572-c-2026-12-18.md
# (the 2026-12-15 conditions.sh plus boot id and weston's parent and start
# offset, docs/liftoff-ok3572-c-weston-boot-notes.md section 4). Run on the
# host as: ssh "$BOARD_SSH" -- sh -s < conditions.sh
# It changes nothing on the board: sysfs, debugfs, /proc, ps, dmesg | wc and ls only.
echo "date: $(date -u '+%Y-%m-%dT%H:%M:%SZ')"
echo "kernel: $(uname -srm)"
echo "uptime: $(cut -d' ' -f1 /proc/uptime) s"
echo "boot_id: $(cat /proc/sys/kernel/random/boot_id)"
echo "loadavg: $(cat /proc/loadavg)"
for p in /sys/devices/system/cpu/cpufreq/policy*; do
    echo "cpufreq $(basename "$p"): governor=$(cat "$p/scaling_governor") min=$(cat "$p/scaling_min_freq") max=$(cat "$p/scaling_max_freq") cur=$(cat "$p/scaling_cur_freq") cpus=$(cat "$p/related_cpus")"
done
echo "pidof weston: $(pidof weston)"
for p in $(pidof weston); do
    echo "weston pid $p: ppid=$(awk '{print $4}' /proc/$p/stat) start-ticks-after-boot=$(awk '{print $22}' /proc/$p/stat)"
done
echo "display processes:"
ps -o pid,ppid,args | grep -E 'weston|tee /var/log|driver_real|liftoff-crosscheck|Xorg|cage|sway' | grep -v grep || echo "  (none)"
echo "/dev/dri: $(ls /dev/dri | tr '\n' ' ')"
for c in /sys/class/drm/card*-*; do
    [ -e "$c/status" ] || continue
    echo "connector $(basename "$c"): $(cat "$c/status") enabled=$(cat "$c/enabled" 2>/dev/null) first-mode=$(head -n 1 "$c/modes" 2>/dev/null)"
done
s=/sys/kernel/debug/dri/0/state
if [ -r "$s" ]; then
    echo "debugfs state (crtc and plane lines):"
    grep -E '^(crtc|plane)\[|^[[:space:]]+(enable|active|crtc|fb|normalized-zpos|crtc-pos)=' "$s"
else
    echo "debugfs state: not readable"
fi
echo "dmesg lines: $(dmesg | wc -l)"
echo "/tmp entries: $(ls -A /tmp | tr '\n' ' ')"
echo "liftoff-board dirs in /tmp: $(ls -d /tmp/liftoff-board.* 2>/dev/null | wc -l)"
echo "guard dirs in /tmp: $(ls -d /tmp/lg.* 2>/dev/null | wc -l)"
echo "lsmod lines: $(lsmod | wc -l)"
echo "lsmod:"
lsmod
echo "root free: $(df -h / | tail -n 1)"
