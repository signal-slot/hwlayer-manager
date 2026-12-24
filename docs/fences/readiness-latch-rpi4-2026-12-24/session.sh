#!/bin/sh
# F5 readiness-latch session on the Raspberry Pi 4 (run as root via sudo -n).
W=$1; cd "$W" || exit 2
O=$W/out; mkdir -p $O
H=5000; L=2500; R=1500,4000,7000
envf=$O/environment.txt
{ date -u; uname -r; uptime
  for c in /sys/class/drm/card? /sys/class/drm/renderD*; do echo "$(basename $c) driver=$(basename $(readlink $c/device/driver))"; done
  for c in /sys/class/drm/card*-*; do echo "$(basename $c) status=$(cat $c/status) enabled=$(cat $c/enabled)"; done
  echo "boot-target $(systemctl get-default)"
  echo "getty@tty1 $(systemctl is-active getty@tty1.service)"
  echo "lsmod md5=$(lsmod | md5sum | cut -d' ' -f1) lines=$(lsmod | wc -l)"
  echo "dmesg_lines_before $(dmesg | wc -l)"
  echo "drm-harness sha256 $(sha256sum ./drm-harness | cut -d' ' -f1)"
} > $envf 2>&1
dmesg | grep -E -i 'v3d|Resetting GPU' > $O/dmesg-before.txt
: > $O/exit-status.txt
./drm-harness fence-caps --device /dev/dri/card1 > $O/fence-caps.txt 2>&1; echo "fence-caps $?" >> $O/exit-status.txt
sh ./display-guard.sh detect > $O/detect-before.txt 2>&1; echo "detect $?" >> $O/exit-status.txt
sh ./display-guard.sh run --drm-master /tmp/$(basename $W)-guard-v.state -- \
  ./drm-harness readiness-latch --device /dev/dri/card1 --fence-source v3d --hold-ms $H \
  --latch-timeout-ms $L --readiness-timeout-ms $R --trace $O/readiness-latch-trace.txt \
  > $O/readiness-latch.txt 2>&1; echo "readiness-latch $?" >> $O/exit-status.txt
sh ./display-guard.sh run --drm-master /tmp/$(basename $W)-guard-f.state -- \
  ./drm-harness fence-timeout --device /dev/dri/card1 --fence-source v3d --hold-ms $H \
  --latch-timeout-ms $L > $O/fence-timeout.txt 2>&1; echo "fence-timeout $?" >> $O/exit-status.txt
sh ./check-fence-order.sh $O/readiness-latch.txt > $O/fence-order.txt 2>&1; echo "exit=$?" >> $O/fence-order.txt
dmesg | grep -E -i 'v3d|Resetting GPU' > $O/dmesg-after.txt
diff $O/dmesg-before.txt $O/dmesg-after.txt > $O/dmesg-diff.txt
{ date -u; uptime; echo "dmesg_lines_after $(dmesg | wc -l)"; } >> $envf
rm -f /tmp/$(basename $W)-guard-*.state
{ echo "connectors after:"; for c in /sys/class/drm/card*-*; do echo "$(basename $c) status=$(cat $c/status) enabled=$(cat $c/enabled)"; done
  echo "getty@tty1 $(systemctl is-active getty@tty1.service)"
  echo "lsmod md5=$(lsmod | md5sum | cut -d" " -f1) lines=$(lsmod | wc -l)"
  sh ./display-guard.sh detect; echo "detect-after exit=$?"; } > $O/after.txt 2>&1
chown -R 1000:1000 $O
