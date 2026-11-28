#!/bin/sh
# Self-test for drm-card-select.sh on a fake sysfs and dev tree.
here=$(cd "$(dirname "$0")" && pwd)
sel=$here/drm-card-select.sh
base=$TMPDIR
[ -n "$base" ] || base=/tmp
t=$(mktemp -d "$base/drm-card-select.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
S=$t/sys
D=$t/dev
mkdir -p "$S/class/drm" "$S/drivers/imx-lcdifv3" "$S/drivers/etnaviv" "$D/dri/by-path"
mk() { # name kind driver
    mkdir -p "$S/class/drm/$1/device"
    case $2 in
    link) ln -s "$S/drivers/$3" "$S/class/drm/$1/device/driver" ;;
    uevent) printf 'DRIVER=%s\nOF_NAME=x\n' "$3" >"$S/class/drm/$1/device/uevent" ;;
    esac
    : >"$D/dri/$1"
}
mk card0 link etnaviv
mk card1 link imx-lcdifv3
mk card2 uevent vkms
mk card3 uevent vkms
mkdir -p "$S/class/drm/card1-HDMI-A-1/device"
ln -s "$S/drivers/imx-lcdifv3" "$S/class/drm/card1-HDMI-A-1/device/driver"
ln -s ../card1 "$D/dri/by-path/platform-display-subsystem-card"
ln -s ../card9 "$D/dri/by-path/platform-dangling-card"
ln -s ../renderD128 "$D/dri/by-path/platform-x-render"

check() { # label want-rc want-out args...
    l=$1
    wr=$2
    wo=$3
    shift 3
    out=$(sh "$sel" "$@" --sysfs "$S" --dev "$D" 2>/dev/null)
    rc=$?
    if [ "$rc" != "$wr" ] || [ "$out" != "$wo" ]; then
        echo "FAIL $l: rc=$rc out=$out"
        fail=1
    else
        echo "ok $l"
    fi
}
check driver-link 0 "$D/dri/card1" --driver imx-lcdifv3
check driver-link-other 0 "$D/dri/card0" --driver etnaviv
check driver-none 1 "" --driver nosuch
check driver-ambiguous-uevent 3 "" --driver vkms
check by-path 0 "$D/dri/card1" --by-path platform-display-subsystem-card
check by-path-missing 1 "" --by-path platform-nosuch-card
check by-path-dangling 1 "" --by-path platform-dangling-card
check by-path-not-card 1 "" --by-path platform-x-render
check by-path-slash 2 "" --by-path ../x
check usage-none 2 ""
check usage-both 2 "" --driver a --by-path b
check usage-badopt 2 "" --frob x
check usage-missing-arg 2 "" --driver
[ $fail = 0 ] && echo "all passed"
exit $fail
