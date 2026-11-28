#!/bin/sh
# x2-display-state.sh - read-only display-state record of the Armadillo-X2.
# Run ON the board. See x2-display-state-README.md.
#   x2-display-state.sh [--root DIR] snapshot FILE
#   x2-display-state.sh [--root DIR] compare BEFORE AFTER
#       one line per difference, then SAME or DIFFERENT; exit 0 / 1
# Tools are found through PATH; a missing tool is recorded as "... unavailable".
# Only reads. Writes only FILE. The host name is never recorded.
set -u
ROOT=
while [ $# -gt 0 ]; do
    case $1 in
    --root) [ $# -ge 2 ] || { echo "--root needs DIR" >&2; exit 2; }; ROOT=${2%/}; shift 2 ;;
    *) break ;;
    esac
done
usage() { echo "usage: $0 [--root DIR] snapshot FILE | compare BEFORE AFTER" >&2; exit 2; }
[ $# -ge 1 ] || usage
have() { command -v "$1" >/dev/null 2>&1; }

units() {
    if ! have systemctl; then echo "unit systemctl unavailable"; return; fi
    if out=$(systemctl list-units --all --plain --no-legend --no-pager --type=service 2>/dev/null); then
        printf '%s\n' "$out" | awk '{print $1, $3}' |
            grep -Ei '^[^ ]*(display-manager|weston|gdm|lightdm|sddm|seatd)[^ ]* active$' | sed 's/^/unit /'
    else
        echo "unit systemctl unavailable"
    fi
}

containers() {
    if ! have podman; then echo "container podman unavailable"; return; fi
    if out=$(podman ps --format '{{.Names}} {{.Status}}' 2>/dev/null); then
        # Status carries a changing "Up 5 minutes"; keep only its first word.
        printf '%s\n' "$out" | awk 'NF {print "container", $1, $2}'
    else
        echo "container podman unavailable"
    fi
}

comm_of() { c=$(cat "$ROOT/proc/$1/comm" 2>/dev/null) && printf '%s' "$c" || printf '?'; }

dri_users() {
    set -- "$ROOT"/dev/dri/*
    [ -e "$1" ] || { echo "dri none"; return; }
    if have fuser; then
        for n in "$@"; do
            pids=$(fuser "$n" 2>/dev/null | tr -c '0-9\n' ' ')
            for p in $pids; do echo "dri ${n#"$ROOT"} $(comm_of "$p")"; done
        done
    elif [ -d "$ROOT/proc" ]; then
        for f in "$ROOT"/proc/[0-9]*/fd/*; do
            [ -L "$f" ] || continue
            t=$(readlink "$f" 2>/dev/null) || continue
            case $t in /dev/dri/*) p=${f#"$ROOT"/proc/}; echo "dri $t $(comm_of "${p%%/*}")" ;; esac
        done
    else
        echo "dri unavailable"
    fi
}

kernel() {
    if [ -r "$ROOT/proc/sys/kernel/osrelease" ]; then echo "kernel $(cat "$ROOT/proc/sys/kernel/osrelease")"
    elif have uname; then echo "kernel $(uname -r)"; else echo "kernel unavailable"; fi
    # boot-id changes on reboot; the uptime itself is informational only.
    if [ -r "$ROOT/proc/sys/kernel/random/boot_id" ]; then echo "boot $(cat "$ROOT/proc/sys/kernel/random/boot_id")"; fi
    if [ -r "$ROOT/proc/uptime" ]; then echo "info uptime-seconds $(cut -d. -f1 "$ROOT/proc/uptime" | cut -d' ' -f1)"; fi
}

case $1 in
snapshot)
    [ $# -eq 2 ] || usage
    { units; containers; dri_users; kernel; } | LC_ALL=C sort -u >"$2" || exit 1
    ;;
compare)
    [ $# -eq 3 ] || usage
    [ -r "$2" ] && [ -r "$3" ] || { echo "cannot read input" >&2; exit 2; }
    d=$(mktemp -d "${TMPDIR:-/tmp}/x2ds.XXXXXX") || exit 2
    trap 'rm -rf "$d"' EXIT
    grep -v '^info ' "$2" | LC_ALL=C sort -u >"$d/a"
    grep -v '^info ' "$3" | LC_ALL=C sort -u >"$d/b"
    LC_ALL=C comm -23 "$d/a" "$d/b" | sed 's/^/only-before: /' >"$d/out"
    LC_ALL=C comm -13 "$d/a" "$d/b" | sed 's/^/only-after: /' >>"$d/out"
    if [ -s "$d/out" ]; then cat "$d/out"; echo DIFFERENT; exit 1; fi
    echo SAME
    ;;
*) usage ;;
esac
