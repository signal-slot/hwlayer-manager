#!/bin/sh
# compositor-proc-snapshot.sh - read-only compositor state snapshot for boards
# without systemd. Run ON the board. See compositor-proc-snapshot-README.md.
#   compositor-proc-snapshot.sh [--name NAME]...        snapshot to stdout
#   compositor-proc-snapshot.sh --compare A B           SAME (exit 0) or diff (exit 1)
# COMPOSITOR_SNAPSHOT_ROOT is a root prefix for /proc and /etc (default: real /).
set -u
ROOT=${COMPOSITOR_SNAPSHOT_ROOT:-}
ROOT=${ROOT%/}
NAMES=
usage() { echo "usage: $0 [--name NAME]... | --compare A B" >&2; exit 2; }

while [ $# -gt 0 ]; do
    case $1 in
    --name) [ $# -ge 2 ] || usage
        case $2 in ''|*[!A-Za-z0-9._+-]*) echo "bad --name" >&2; exit 2 ;; esac
        NAMES="$NAMES $2"; shift 2 ;;
    --compare) [ $# -eq 3 ] && [ "$NAMES" = "" ] || usage
        if diff -u "$2" "$3"; then echo SAME; exit 0; else exit 1; fi ;;
    *) usage ;;
    esac
done

# comm is truncated to 15 characters by the kernel
is_wanted() {
    c=$1
    case $c in weston*|sway*|Xorg|matchbox*) return 0 ;; esac
    for n in $NAMES; do
        [ "$c" = "$n" ] && return 0
        [ "$c" = "$(printf '%.15s' "$n")" ] && return 0
    done
    return 1
}

procs() {
    if [ ! -d "$ROOT/proc" ]; then echo "proc unavailable"; return; fi
    found=0
    for d in "$ROOT"/proc/[0-9]*; do
        [ -d "$d" ] || continue
        c=$(tr -d '\n' <"$d/comm" 2>/dev/null) || continue
        [ -n "$c" ] || continue
        if is_wanted "$c"; then echo "process $c"; found=1; fi
    done
    [ $found = 1 ] || echo "process none"
}

initd() {
    for n in weston sway Xorg matchbox $NAMES; do
        f=$ROOT/etc/init.d/$n
        if [ -f "$f" ]; then
            if [ -x "$f" ]; then st=executable; else st=not-executable; fi
            links=0
            for l in "$ROOT"/etc/rc*.d/S[0-9]*"$n"; do
                [ -L "$l" ] || [ -e "$l" ] && links=1
            done
            if [ $links = 1 ]; then en=start-link; else en=no-start-link; fi
            echo "initd $n $st $en"
        else
            echo "initd $n absent"
        fi
    done
}

dri() {
    if [ ! -d "$ROOT/proc" ]; then echo "dri-holder unavailable"; return; fi
    found=0
    for fd in "$ROOT"/proc/[0-9]*/fd/*; do
        [ -L "$fd" ] || continue
        t=$(readlink "$fd" 2>/dev/null) || continue
        case $t in
        /dev/dri/card*) k=card ;;
        /dev/dri/renderD*) k=render ;;
        *) continue ;;
        esac
        p=${fd%/fd/*}
        n=$(tr -d '\n' <"$p/comm" 2>/dev/null) || n=
        echo "dri-holder $k ${n:-unknown}"
        found=1
    done
    [ $found = 1 ] || echo "dri-holder none"
}

{ procs; initd; dri; } | LC_ALL=C sort
