#!/bin/sh
# tonly.sh W : one display stop, kernel TEST_ONLY of each scene's advice, restore
W=$1; cd $W || exit 3
chmod +x driver_real liftoff-crosscheck
echo "STEP date-utc $(date -u +%FT%TZ)"
echo "STEP dmesg-lines-before $(dmesg | wc -l)"
echo "STEP detect"; sh display-guard.sh detect
echo "STEP stop"; sh display-guard.sh stop $W/guard.state; echo "stop exit=$?"
sleep 2
echo "STEP is-active-after-stop"; systemctl is-active display-manager weston-graphical-session seatd-weston
echo "STEP dri-holders-after-stop"; H=$(ls -l /proc/[0-9]*/fd 2>/dev/null | grep -c '/dev/dri/'); echo "dri fd links: $H"
echo "STEP crtc-enabled $(cat /sys/class/drm/card0-HDMI-A-1/enabled)"
for s in a-egl-fullscreen b-shm-window c-shm-terminal d-translucent-panel e-two-windows f-video-nv12; do
  ./driver_real --device /dev/dri/card0 $s-modeset.xcheck > liftoff-$s.out 2> driver-$s.err; d=$?
  ./liftoff-crosscheck real $s.xcheck --device /dev/dri/card0 --liftoff liftoff-$s.out --iterations 100 --out result-$s.txt 2> crosscheck-$s.err; c=$?
  echo "STEP scene $s driver_real exit=$d crosscheck exit=$c"
done
echo "STEP restore"; sh display-guard.sh restore $W/guard.state; echo "restore exit=$?"
sleep 3
echo "STEP is-active-after-restore"; systemctl is-active display-manager weston-graphical-session seatd-weston
echo "STEP crtc-enabled $(cat /sys/class/drm/card0-HDMI-A-1/enabled)"
echo "STEP dmesg-lines-after $(dmesg | wc -l)"
dmesg | tail -n 30 | grep -iE 'drm|ltdc|stm|hdmi|adv7535|dsi|error|fail' | sed 's/^/dmesg: /'
echo "STEP done"
