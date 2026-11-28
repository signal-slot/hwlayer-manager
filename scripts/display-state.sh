#!/bin/sh
# display-state.sh - snapshot and compare a board's display stack.
# Observes only: never stops, starts or signals anything. See
# display-state-README.md.
#
#   display-state.sh snapshot
#   display-state.sh compare before.txt after.txt
set -u

usage() {
    echo "usage: $0 snapshot | compare BEFORE AFTER" >&2
    exit 2
}

snapshot() {
    echo "# date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "# sampler_pid: $$"
    echo "# format: display-state v1"
    holders=$(
        for d in /proc/[0-9]*; do
            pid=${d#/proc/}
            [ "$pid" = "$$" ] && continue
            if ! ls "$d/fd" >/dev/null 2>&1; then
                # unreadable (or vanished): count, do not fail
                [ -d "$d" ] && echo "SKIP"
                continue
            fi
            comm=$(cat "$d/comm" 2>/dev/null) || comm=unknown
            for fd in "$d"/fd/*; do
                t=$(readlink "$fd" 2>/dev/null) || continue
                case $t in
                /dev/dri/card* | /dev/dri/renderD*)
                    echo "holder: ${t#/dev/dri/} $comm"
                    ;;
                esac
            done
        done
    )
    skipped=$(printf '%s\n' "$holders" | grep -c '^SKIP$')
    echo "# skipped_unreadable: $skipped"
    printf '%s\n' "$holders" | grep '^holder: ' | LC_ALL=C sort | uniq -c |
        sed 's/^ *\([0-9][0-9]*\) holder: /holder: count=\1 /'
    for name in weston kmscube Xorg labwc wayfire \
        display-manager gdm sddm lightdm lxdm greetd; do
        st=unknown
        if command -v systemctl >/dev/null 2>&1; then
            st=$(systemctl is-active "$name" 2>/dev/null | head -n 1)
            [ -n "$st" ] || st=unknown
        fi
        echo "unit: $name $st"
    done
}

compare() {
    [ $# -eq 2 ] || usage
    for f in "$1" "$2"; do
        [ -r "$f" ] || { echo "cannot read $f" >&2; exit 2; }
    done
    a=$(mktemp) || exit 2
    b=$(mktemp) || exit 2
    trap 'rm -f "$a" "$b"' EXIT
    # '#' lines carry the date, the sampler PID and the count of unreadable
    # processes: informational, not compared.
    grep -v '^#' "$1" >"$a"
    grep -v '^#' "$2" >"$b"
    if diff -u "$a" "$b"; then
        exit 0
    fi
    exit 1
}

[ $# -ge 1 ] || usage
cmd=$1
shift
case $cmd in
snapshot) snapshot ;;
compare) compare "$@" ;;
*) usage ;;
esac
