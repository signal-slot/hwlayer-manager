#!/bin/sh
# am62p-state-snapshot.sh - read-only snapshot/compare of Verdin AM62P state.
# Run ON the board. See am62p-state-snapshot-README.md.
#   am62p-state-snapshot.sh [--root DIR] snapshot FILE
#   am62p-state-snapshot.sh [--root DIR] compare BEFORE AFTER   (SAME or diff; 1 on difference)
# --root DIR is the optional root prefix (default: empty, the real /); the test
# uses it for a fixture tree. Read-only: nothing is written but FILE.
# Besides services, drivers and connectors, the snapshot records:
#   m4boot       the U-Boot variable, read with fw_printenv (read only);
#                "unavailable" if the tool is missing or fails
#   remoteproc   name, state and firmware name of every remoteproc instance
#   fwpath       the firmware_class path parameter
#   fwfile       size and sha256 of files in /lib/firmware and in the fwpath
#                directory that match STATE_FW_GLOBS or that a remoteproc names
#                as its firmware
# A difference in any line is a restore failure (compare exits 1).
# STATE_SYSTEMCTL / STATE_DOCKER override the systemctl / docker commands.
# STATE_FW_PRINTENV overrides fw_printenv. STATE_FW_GLOBS: space separated
# patterns of firmware file names (default "*am62p*r5f* *r5f* *zephyr*").
set -u
ROOT=
while [ $# -gt 0 ]; do
    case $1 in
    --root) [ $# -ge 2 ] || { echo "--root needs DIR" >&2; exit 2; }; ROOT=${2%/}; shift 2 ;;
    *) break ;;
    esac
done
SYSTEMCTL=${STATE_SYSTEMCTL:-systemctl}
DOCKER=${STATE_DOCKER:-docker}
FWPRINTENV=${STATE_FW_PRINTENV:-fw_printenv}
FWGLOBS=${STATE_FW_GLOBS:-*am62p*r5f* *r5f* *zephyr*}
FMT='{{.Names}}'
usage() { echo "usage: $0 [--root DIR] snapshot FILE | compare BEFORE AFTER" >&2; exit 2; }
[ $# -ge 1 ] || usage

rd() { [ -r "$1" ] && tr -d '\n' <"$1" || printf '?'; }

fwlist() {
    fwp=$(rd "$ROOT/sys/module/firmware_class/parameters/path")
    [ "$fwp" = '?' ] && fwp=
    echo "fwpath ${fwp:-empty}"
    dirs="$ROOT/lib/firmware"
    [ -n "$fwp" ] && dirs="$dirs $ROOT$fwp"
    names=
    for d in "$ROOT"/sys/class/remoteproc/remoteproc*; do
        [ -f "$d/firmware" ] && names="$names $(rd "$d/firmware")"
    done
    for dir in $dirs; do
        [ -d "$dir" ] || continue
        for f in "$dir"/*; do
            [ -f "$f" ] || continue
            b=${f##*/}
            hit=0
            for g in $FWGLOBS; do
                case $b in $g) hit=1 ;; esac
            done
            for n in $names; do [ "$b" = "$n" ] && hit=1; done
            [ $hit = 1 ] || continue
            shown=$(printf '%s' "$f" | sed "s|^$ROOT||")
            echo "fwfile $shown $(wc -c <"$f" | tr -d ' ') $(sha256sum <"$f" | cut -d' ' -f1)"
        done
    done
}

body() {
    if command -v "$FWPRINTENV" >/dev/null 2>&1 && v=$("$FWPRINTENV" m4boot 2>/dev/null); then
        echo "m4boot ${v#m4boot=}"
    else
        echo "m4boot unavailable"
    fi
    fwlist
    for d in "$ROOT"/sys/class/remoteproc/remoteproc*; do
        [ -d "$d" ] || continue
        echo "remoteproc name=$(rd "$d/name") state=$(rd "$d/state") firmware=$(rd "$d/firmware")"
    done
    # Bound devices per driver; the leading hex unit address is dropped.
    for d in "$ROOT"/sys/bus/platform/drivers/*; do
        [ -d "$d" ] || continue
        n=${d##*/}
        case $n in
        *tidss*|*dss*|*panel*|*bridge*|*lvds*|*dsi*|*remoteproc*|*rproc*) ;;
        *) continue ;;
        esac
        found=0
        for l in "$d"/*; do
            [ -L "$l" ] || continue
            b=${l##*/}
            [ "$b" = module ] && continue
            echo "driver $n bound $(printf '%s' "$b" | sed 's/^[0-9a-fA-F]*\.//')"
            found=1
        done
        [ $found = 1 ] || echo "driver $n bound none"
    done
    $SYSTEMCTL list-units --all --plain --no-legend --no-pager --type=service 2>/dev/null |
        awk '{print $1, $3}' | grep -Ei '^[^ ]*(docker|weston|portainer|display|tidss|wayland|cog)[^ ]* ' |
        sed 's/^/unit /'
    if names=$($DOCKER ps --format "$FMT" 2>/dev/null); then
        if [ -z "$names" ]; then echo "container none"; else printf '%s\n' "$names" | sed 's/^/container /'; fi
    else
        echo "container docker-unreachable"
    fi
    for c in "$ROOT"/sys/class/drm/card*-*; do
        [ -d "$c" ] || continue
        echo "connector $(printf '%s' "${c##*/}" | sed 's/^card[0-9]*-//') $(rd "$c/status")"
    done
    if [ -r "$ROOT/proc/cmdline" ]; then
        for w in $(cat "$ROOT/proc/cmdline"); do
            case $w in ostree=*) echo "boot $w" ;; esac
        done
    fi
    if [ -r "$ROOT/etc/os-release" ]; then
        grep -E '^(ID|VARIANT_ID|VERSION_ID|BUILD_ID)=' "$ROOT/etc/os-release" | sed 's/^/os /'
    fi
}

case $1 in
snapshot)
    [ $# -eq 2 ] || usage
    body | LC_ALL=C sort >"$2" || exit 1
    ;;
compare)
    [ $# -eq 3 ] || usage
    if diff -u "$2" "$3"; then echo SAME; else exit 1; fi
    ;;
*) usage ;;
esac
