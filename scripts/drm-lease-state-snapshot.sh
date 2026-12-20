#!/bin/sh
# Read-only DRM lease state snapshot. See drm-lease-state-snapshot-README.md.
# usage: drm-lease-state-snapshot.sh [ROOT [WORKDIR]]   (env: DLM_RUNTIME_PATH)
ROOT=${1:-}
WORK=${2:-}
RT=${DLM_RUNTIME_PATH:-$WORK}

echo "=== date"
date -u

echo "=== processes"
for d in "$ROOT"/proc/[0-9]*; do
    [ -r "$d/comm" ] || continue
    pid=${d##*/}
    comm=$(cat "$d/comm" 2>/dev/null)
    args=$(tr '\0' ' ' < "$d/cmdline" 2>/dev/null)
    case "$comm $args" in
        *weston*|*drm-lease-manager*|*drm-harness*)
            echo "pid=$pid comm=$comm args=${args% }" ;;
    esac
done

echo "=== connectors"
for c in "$ROOT"/sys/class/drm/card0-*; do
    [ -d "$c" ] || continue
    st=$(cat "$c/status" 2>/dev/null)
    en=$(cat "$c/enabled" 2>/dev/null)
    echo "${c##*/} status=$st enabled=$en"
done

echo "=== debugfs state"
S="$ROOT/sys/kernel/debug/dri/0/state"
if [ -r "$S" ]; then
    awk '
    /^(crtc|plane)\[/ { print; next }
    /^[ \t]+(enable|active|fb|crtc-pos|allocated by)[ ]*=/ {
        sub(/^[ \t]+/, "\t"); print; next }
    ' "$S"
else
    echo "unavailable"
fi

echo "=== clients"
C="$ROOT/sys/kernel/debug/dri/0/clients"
if [ -r "$C" ]; then cat "$C"; else echo "unavailable"; fi

echo "=== holders"
found=0
for l in "$ROOT"/proc/[0-9]*/fd/*; do
    [ -L "$l" ] || continue
    t=$(readlink "$l" 2>/dev/null)
    case "$t" in
        */dev/dri/card0|/dev/dri/card0)
            p=${l#"$ROOT"/proc/}; pid=${p%%/*}
            comm=$(cat "$ROOT/proc/$pid/comm" 2>/dev/null)
            echo "HOLDER pid=$pid comm=$comm fd=${l##*/}"
            found=1 ;;
    esac
done
[ $found = 1 ] || echo "none"

echo "=== dlm sockets"
if [ -z "$RT" ]; then
    echo "DLM_RUNTIME_PATH not set"
else
    echo "path=$RT"
    n=0
    for s in "$ROOT$RT"/*; do
        [ -S "$s" ] || continue
        echo "socket ${s##*/}"; n=1
    done
    [ $n = 1 ] || echo "none"
fi
exit 0
