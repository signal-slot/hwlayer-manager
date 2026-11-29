#!/bin/sh
# Fixture-only self-test for drm-info.sh. Never reads the host's /sys or /dev/dri.
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d) || exit 1
trap 'rm -rf "$T"' EXIT
fail=0
ok() { grep -qxF "$2" "$1" || { echo "FAIL: missing: $2"; fail=1; }; }

S=$T/sys
D=$T/dbg
mkdir -p "$S/class/drm/card0/device" "$S/bus/platform/drivers/vc4" \
    "$S/class/drm/card0-HDMI-A-1" "$S/class/drm/card0-HDMI-A-2" "$D/dri/0"
ln -s ../../../../bus/platform/drivers/vc4 "$S/class/drm/card0/device/driver"
echo connected > "$S/class/drm/card0-HDMI-A-1/status"
echo enabled > "$S/class/drm/card0-HDMI-A-1/enabled"
printf '1920x1080\n1280x720\n' > "$S/class/drm/card0-HDMI-A-1/modes"
echo disconnected > "$S/class/drm/card0-HDMI-A-2/status"
echo disabled > "$S/class/drm/card0-HDMI-A-2/enabled"
: > "$S/class/drm/card0-HDMI-A-2/modes"
printf 'crtc[60]: crtc-0\n\tenable=1\n\tactive=1\n\tmode: "1920x1080": 60 148500 1920 2008 2052 2200 1080 1084 1089 1125 0x48 0x5\n' > "$D/dri/0/state"

SYSFS_ROOT=$S DEBUGFS_ROOT=$D timeout 20 sh "$here/drm-info.sh" > "$T/a" || { echo "FAIL: exit"; fail=1; }
grep -q '^# date: [0-9]\{4\}-[0-9][0-9]-[0-9][0-9]T[0-9:]*Z$' "$T/a" || { echo "FAIL: date"; fail=1; }
ok "$T/a" "INFO kernel=$(uname -r)"
ok "$T/a" "INFO card=card0 driver=vc4"
ok "$T/a" "INFO connector=HDMI-A-1 status=connected enabled=enabled mode=1920x1080"
ok "$T/a" "INFO connector=HDMI-A-2 status=disconnected enabled=disabled"
ok "$T/a" "INFO active_mode=1920x1080 vrefresh=60"
if grep -q 'not available' "$T/a"; then echo "FAIL: unexpected not available"; fail=1; fi

SYSFS_ROOT=$S DEBUGFS_ROOT=$T/none timeout 20 sh "$here/drm-info.sh" > "$T/b" || { echo "FAIL: exit b"; fail=1; }
ok "$T/b" "INFO refresh=not available (no debugfs)"
if grep -q active_mode "$T/b"; then echo "FAIL: guessed refresh"; fail=1; fi

[ $fail = 0 ] && echo "drm-info test: ok"
exit $fail
