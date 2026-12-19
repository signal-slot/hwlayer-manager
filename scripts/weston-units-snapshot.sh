#!/bin/sh
# weston-units-snapshot.sh - read-only snapshot/compare of the Weston units.
# Run ON the board. See weston-units-snapshot-README.md.
#   weston-units-snapshot.sh [--root DIR] snapshot FILE [UNIT...]
#   weston-units-snapshot.sh [--root DIR] compare BEFORE AFTER   (SAME, or diff and exit 1)
# Default units: weston seatd-weston weston-graphical-session greetd.
# --root DIR is a root prefix for /proc and /run (default: empty, the real /).
# Read-only: nothing is written but FILE.
set -u
ROOT=
while [ $# -gt 0 ]; do
    case $1 in
    --root) [ $# -ge 2 ] || { echo "--root needs DIR" >&2; exit 2; }; ROOT=${2%/}; shift 2 ;;
    *) break ;;
    esac
done
usage() { echo "usage: $0 [--root DIR] snapshot FILE [UNIT...] | compare BEFORE AFTER" >&2; exit 2; }
[ $# -ge 1 ] || usage
cmd=$1; shift

have_systemctl() { command -v systemctl >/dev/null 2>&1; }

unitprop() { # unit property -> value, or fail
    systemctl show -p "$2" --value -- "$1" 2>/dev/null
}

unitlines() {
    u=$1
    if ! have_systemctl; then
        echo "unit $u unavailable"
        return
    fi
    load=$(unitprop "$u" LoadState) || { echo "unit $u unavailable"; return; }
    if [ "$load" = not-found ]; then
        echo "unit $u missing"
        return
    fi
    for p in ActiveState SubState UnitFileState; do
        v=$(unitprop "$u" "$p") || v=
        echo "unit $u $p ${v:-unavailable}"
    done
}

drilines() {
    if [ ! -d "$ROOT/proc" ]; then
        echo "dri-holder unavailable"
        return
    fi
    found=0
    for fd in "$ROOT"/proc/[0-9]*/fd/*; do
        [ -L "$fd" ] || continue
        t=$(readlink "$fd" 2>/dev/null) || continue
        case $t in
        /dev/dri/card*|/dev/dri/renderD*) ;;
        *) continue ;;
        esac
        p=${fd%/fd/*}
        n=$(tr -d '\n' <"$p/comm" 2>/dev/null) || n=
        echo "dri-holder ${n:-unknown}"
        found=1
    done
    [ $found = 1 ] || echo "dri-holder none"
}

runlines() {
    if [ ! -d "$ROOT/run/user" ]; then
        echo "run-user unavailable"
        return
    fi
    found=0
    for e in "$ROOT"/run/user/*/*; do
        [ -e "$e" ] || [ -L "$e" ] || continue
        b=${e##*/}
        case $b in
        wayland-*|*weston*) echo "run-user $b"; found=1 ;;
        esac
    done
    [ $found = 1 ] || echo "run-user none"
}

body() {
    for u in "$@"; do unitlines "$u"; done
    if have_systemctl && t=$(systemctl get-default 2>/dev/null); then
        echo "default-target $t"
    else
        echo "default-target unavailable"
    fi
    drilines
    runlines
}

case $cmd in
snapshot)
    [ $# -ge 1 ] || usage
    out=$1; shift
    [ $# -gt 0 ] || set -- weston seatd-weston weston-graphical-session greetd
    body "$@" | LC_ALL=C sort -u >"$out" || exit 1
    ;;
compare)
    [ $# -eq 2 ] || usage
    if diff -u "$1" "$2"; then echo SAME; else exit 1; fi
    ;;
*) usage ;;
esac
