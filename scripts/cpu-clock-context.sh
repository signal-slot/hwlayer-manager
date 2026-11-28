#!/bin/sh
# cpu-clock-context.sh - cpufreq governor, frequency and thermal context lines.
#
# Usage: cpu-clock-context.sh [--sysfs DIR]
#   DIR defaults to /sys. Read-only: nothing is ever written to sysfs.
# Output: '# date: <ISO8601>' then 'CONTEXT key=value' lines.
# A missing or unreadable file gives 'CONTEXT key=not available'.
# These lines are run context, not metrics.

root=/sys
while [ $# -gt 0 ]; do
    case $1 in
    --sysfs)
        [ $# -ge 2 ] || { echo "cpu-clock-context: --sysfs needs a directory" >&2; exit 2; }
        root=$2; shift 2 ;;
    -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
    *) echo "cpu-clock-context: unknown argument: $1" >&2; exit 2 ;;
    esac
done

# read_val FILE -> first line of FILE, or "not available"
read_val() {
    v=
    if [ -f "$1" ] && [ -r "$1" ]; then
        IFS= read -r v < "$1" 2>/dev/null || true
    fi
    [ -n "$v" ] || v="not available"
    printf '%s' "$v"
}

# sanitise a zone type into a key-safe token
clean() { printf '%s' "$1" | tr -c 'A-Za-z0-9._-' '_'; }

echo "# date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"

found=0
for d in "$root"/devices/system/cpu/cpu[0-9]*; do
    [ -d "$d" ] || continue
    n=${d##*/cpu}
    found=1
    cf=$d/cpufreq
    echo "CONTEXT cpu$n.governor=$(read_val "$cf/scaling_governor")"
    echo "CONTEXT cpu$n.cur_freq_kHz=$(read_val "$cf/scaling_cur_freq")"
    echo "CONTEXT cpu$n.min_freq_kHz=$(read_val "$cf/cpuinfo_min_freq")"
    echo "CONTEXT cpu$n.max_freq_kHz=$(read_val "$cf/cpuinfo_max_freq")"
done
[ "$found" = 1 ] || echo "CONTEXT cpu=not available"

found=0
for z in "$root"/class/thermal/thermal_zone[0-9]*; do
    [ -d "$z" ] || continue
    found=1
    t=$(read_val "$z/type")
    if [ "$t" = "not available" ]; then k=${z##*/}; else k=$(clean "$t"); fi
    echo "CONTEXT thermal.$k.temp_mC=$(read_val "$z/temp")"
done
[ "$found" = 1 ] || echo "CONTEXT thermal=not available"
