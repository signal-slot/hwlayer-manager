# time, boot id and uptime (boot time = now - uptime)
date -u '+now: %Y-%m-%dT%H:%M:%SZ'
echo "uptime-s: $(cut -d' ' -f1 /proc/uptime)"
echo "boot_id: $(cat /proc/sys/kernel/random/boot_id)"
uname -srm
# init system and what starts weston
ls -l /sbin/init /etc/inittab 2>&1; ps -o pid,ppid,comm -p 1
command -v systemctl || echo "no systemctl"
ls -l /etc/init.d/ 2>&1
grep -n -i weston /etc/inittab /etc/init.d/* /etc/rc* /etc/profile* 2>/dev/null
sed -n '1,80p' /etc/init.d/S49weston
ls -l /etc/rc*.d /etc/runlevels 2>&1 | grep -i weston || echo "no weston rc link"
# enable state (SysV: the script is executable and named S*)
stat -c '%A %n' /etc/init.d/S49weston
# process: start time, parent, user, command, start time vs boot
ps -o pid,ppid,user,lstart,etime,args -e 2>/dev/null | grep -E 'weston|tee ' | grep -v grep || echo "(no weston/tee process)"
for p in $(pidof weston); do
  echo "weston pid $p: ppid=$(awk '{print $4}' /proc/$p/stat) starttime-ticks=$(awk '{print $22}' /proc/$p/stat) clk_tck=$(getconf CLK_TCK)"
  cat /proc/$p/cmdline | tr '\0' ' '; echo
done
# boot-log lines about weston and DRM (first part of the log, with timestamps)
dmesg | grep -i -E 'weston|drm|vop|rockchip-drm|hdmi|dsi|panel|mali|gpu|fbcon' | head -n 120
dmesg | grep -i -E 'weston' || echo "no weston line in dmesg"
# user-space logs: weston and init
ls -l /var/log/ 2>&1
sed -n '1,120p' /var/log/weston.log 2>&1
tail -n 60 /var/log/messages 2>&1
# DRM master and who has the DRM node open
ls -l /dev/dri/ 2>&1
for p in /proc/[0-9]*; do ls -l $p/fd 2>/dev/null | grep -q '/dev/dri/' && echo "dri-open: $(basename $p) $(cat $p/comm)"; done
command -v fuser >/dev/null && fuser -v /dev/dri/card0 2>&1
command -v lsof >/dev/null && lsof /dev/dri/card0 2>&1
cat /sys/kernel/debug/dri/0/clients 2>&1      # lists clients with a "master" column, if debugfs is mounted
# CRTC and connector state (the same debugfs read as the earlier pages)
cat /sys/kernel/debug/dri/0/state 2>&1 | grep -E 'crtc\[|enable=|active=' 
for c in /sys/class/drm/card*-*; do [ -e "$c/status" ] && echo "$(basename $c): $(cat $c/status) enabled=$(cat $c/enabled 2>/dev/null)"; done
