#!/bin/sh
# drm-holders.sh: list processes holding DRM device nodes open (read only).
# Usage: drm-holders.sh [--proc DIR] [--debugfs DIR]
set -u
PROC=/proc
DEBUGFS=/sys/kernel/debug/dri
while [ $# -gt 0 ]; do
    case $1 in
        --proc) [ $# -ge 2 ] || { echo "drm-holders: --proc needs a dir" >&2; exit 64; }; PROC=$2; shift 2 ;;
        --debugfs) [ $# -ge 2 ] || { echo "drm-holders: --debugfs needs a dir" >&2; exit 64; }; DEBUGFS=$2; shift 2 ;;
        -h|--help) echo "usage: drm-holders.sh [--proc DIR] [--debugfs DIR]"; exit 0 ;;
        *) echo "drm-holders: unknown option $1" >&2; exit 64 ;;
    esac
done

now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
found=0
unreadable=0

for p in "$PROC"/[0-9]*; do
    [ -d "$p" ] || continue
    pid=$(basename "$p")
    if [ ! -r "$p/fd" ] || [ ! -x "$p/fd" ]; then
        unreadable=$((unreadable + 1))
        continue
    fi
    comm=
    [ -r "$p/comm" ] && read -r comm < "$p/comm"
    [ -n "$comm" ] || comm='?'
    seen=" "
    for fd in "$p"/fd/*; do
        [ -L "$fd" ] || continue
        tgt=$(readlink "$fd" 2>/dev/null) || continue
        case $tgt in
            */dev/dri/card[0-9]*|*/dev/dri/renderD[0-9]*) node=$(basename "$tgt") ;;
            *) continue ;;
        esac
        case $seen in *" $node "*) continue ;; esac
        seen="$seen$node "
        echo "HOLDER date=$now node=$node pid=$pid comm=$comm"
        found=1
    done
done

[ "$found" -eq 1 ] || echo "HOLDER none"
if [ "$unreadable" -gt 0 ]; then
    echo "# note: $unreadable process fd directories not readable (same user or root needed to see them)"
fi

nclients=0
if [ -d "$DEBUGFS" ] && [ -r "$DEBUGFS" ]; then
    for c in "$DEBUGFS"/*/clients; do
        [ -f "$c" ] || continue
        dev=$(basename "$(dirname "$c")")
        if [ ! -r "$c" ]; then
            echo "# note: $dev/clients not readable"
            continue
        fi
        # rows: command pid dev master a uid magic (master column is y/n)
        while IFS= read -r row; do
            echo "CLIENT dri=$dev $row"
            nclients=$((nclients + 1))
        done < "$c"
    done
fi
if [ "$nclients" -eq 0 ]; then
    echo "# note: DRM debugfs clients not readable or absent (needs root and mounted debugfs)"
fi
exit 0
