#!/bin/sh
# drm-card-select.sh - print the /dev/dri/cardN path of a DRM card chosen by
# driver name or by its /dev/dri/by-path link, never by a fixed card number.
#
#   drm-card-select.sh --by-path NAME  [--sysfs ROOT] [--dev ROOT]
#   drm-card-select.sh --driver NAME   [--sysfs ROOT] [--dev ROOT]
#
# Exit: 0 one match (path on stdout), 1 none, 3 more than one, 2 usage error.
# See drm-card-select-README.md. POSIX sh; needs only readlink, basename, sed.

sysfs=/sys
dev=/dev
bypath=
driver=

usage() {
    echo "usage: $0 (--by-path NAME | --driver NAME) [--sysfs ROOT] [--dev ROOT]" >&2
    exit 2
}

while [ $# -gt 0 ]; do
    [ $# -ge 2 ] || usage
    case $1 in
    --by-path) bypath=$2 ;;
    --driver) driver=$2 ;;
    --sysfs) sysfs=$2 ;;
    --dev) dev=$2 ;;
    *) usage ;;
    esac
    shift 2
done
if [ -n "$bypath" ] && [ -n "$driver" ]; then usage; fi
if [ -z "$bypath" ] && [ -z "$driver" ]; then usage; fi

if [ -n "$bypath" ]; then
    case $bypath in */* | . | ..) usage ;; esac
    link=$dev/dri/by-path/$bypath
    [ -L "$link" ] || exit 1
    card=$(basename "$(readlink "$link")")
    case $card in card[0-9]*) ;; *) exit 1 ;; esac
    [ -e "$dev/dri/$card" ] || exit 1
    echo "$dev/dri/$card"
    exit 0
fi

count=0
found=
for d in "$sysfs"/class/drm/card[0-9]*; do
    [ -e "$d" ] || continue
    name=$(basename "$d")
    case $name in card*[!0-9]*) continue ;; esac # skip cardN-<connector>
    drv=
    if [ -L "$d/device/driver" ]; then
        drv=$(basename "$(readlink "$d/device/driver")")
    elif [ -f "$d/device/uevent" ]; then
        drv=$(sed -n 's/^DRIVER=//p' "$d/device/uevent" | head -n 1)
    fi
    if [ "$drv" = "$driver" ]; then
        count=$((count + 1))
        found=$name
    fi
done
[ "$count" -ge 1 ] || exit 1
if [ "$count" -ne 1 ]; then
    echo "drm-card-select: driver '$driver' matches $count cards" >&2
    exit 3
fi
echo "$dev/dri/$found"
