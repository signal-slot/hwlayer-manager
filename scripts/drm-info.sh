#!/bin/sh
# drm-info.sh - kernel, DRM driver, connector, mode and refresh as dated lines.
# Read-only: reads sysfs (and debugfs if already readable). Never opens
# /dev/dri, never writes, never mounts debugfs. See drm-info-README.md.
SYSFS_ROOT=${SYSFS_ROOT:-/sys}
DEBUGFS_ROOT=${DEBUGFS_ROOT:-/sys/kernel/debug}

echo "# date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "INFO kernel=$(uname -r)"

first_line() {
    l=
    [ -r "$1" ] && IFS= read -r l < "$1"
    printf '%s' "$l"
}

have_refresh=0
for card in "$SYSFS_ROOT"/class/drm/card*; do
    [ -d "$card" ] || continue
    name=${card##*/}
    case $name in card*-*) continue ;; esac
    n=${name#card}
    drv=
    if [ -L "$card/device/driver" ]; then
        drv=$(readlink "$card/device/driver")
        drv=${drv##*/}
    fi
    echo "INFO card=$name driver=${drv:-unknown}"

    prefix="$name-"
    for conn in "$card"-*; do
        [ -d "$conn" ] || continue
        cname=${conn##*/}
        cname=${cname#$prefix}
        st=$(first_line "$conn/status")
        en=$(first_line "$conn/enabled")
        mode=$(first_line "$conn/modes")
        line="INFO connector=$cname status=${st:-unknown} enabled=${en:-unknown}"
        [ -n "$mode" ] && line="$line mode=$mode"
        echo "$line"
    done

    state="$DEBUGFS_ROOT/dri/$n/state"
    if [ -r "$state" ]; then
        # first active CRTC's mode line: mode: "WxH": VREFRESH CLOCK ...
        out=$(awk '
            /^crtc\[/ { act = 0 }
            /^[ \t]*active=1/ { act = 1 }
            /^[ \t]*mode: "/ && act && !done {
                s = $0; sub(/^[ \t]*mode: "/, "", s)
                m = s; sub(/".*/, "", m)
                r = s; sub(/^[^"]*":[ \t]*/, "", r); sub(/[ \t].*/, "", r)
                printf "INFO active_mode=%s vrefresh=%s\n", m, r; done = 1
            }' "$state" 2>/dev/null)
        if [ -n "$out" ]; then
            echo "$out"
            have_refresh=1
        fi
    fi
done

[ "$have_refresh" = 1 ] || echo "INFO refresh=not available (no debugfs)"
exit 0
