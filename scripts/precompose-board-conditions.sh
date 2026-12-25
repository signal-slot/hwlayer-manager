#!/bin/sh
# precompose-board-conditions.sh: record cpufreq governor, clock and temperature
# around a precompose-bench, pin the performance governor and restore it.
# POSIX sh (dash, busybox ash). Tools used: cat, printf, date, sleep, grep.
# Usage:
#   precompose-board-conditions.sh snapshot
#   precompose-board-conditions.sh pin <cpu> <statefile>
#   precompose-board-conditions.sh restore <statefile>
#   precompose-board-conditions.sh sample <cpu> <interval-seconds> <outfile>
# Sysfs root: /sys, or $PBC_SYSFS (tests).

root=${PBC_SYSFS:-/sys}
cpufreq=$root/devices/system/cpu/cpufreq
thermal=$root/class/thermal

# rd <file>: print the first line of file; fail if unreadable or empty.
rd() {
    v=
    { IFS= read -r v || [ -n "$v" ]; } 2>/dev/null <"$1" || return 1
    [ -n "$v" ] || return 1
    printf '%s\n' "$v"
}
# rdna <file>: like rd but prints NA when missing.
rdna() { rd "$1" || printf 'NA\n'; }

# policy_of <cpu>: set $pol to the cpufreq policy directory covering the cpu.
policy_of() {
    pol=
    for d in "$cpufreq"/policy*; do
        [ -d "$d" ] || continue
        rc=$(rd "$d/related_cpus") || rc=$(rd "$d/affected_cpus") || continue
        case " $rc " in *" $1 "*) pol=$d; return 0 ;; esac
    done
    if [ -d "$root/devices/system/cpu/cpu$1/cpufreq" ]; then
        pol=$root/devices/system/cpu/cpu$1/cpufreq
        return 0
    fi
    return 1
}

cmd_snapshot() {
    printf 'date=%s\n' "$(date -u)"
    for d in "$cpufreq"/policy*; do
        [ -d "$d" ] || continue
        n=${d##*/}
        printf '%s.related_cpus=%s\n' "$n" "$(rdna "$d/related_cpus")"
        printf '%s.scaling_governor=%s\n' "$n" "$(rdna "$d/scaling_governor")"
        printf '%s.scaling_available_governors=%s\n' "$n" "$(rdna "$d/scaling_available_governors")"
        printf '%s.scaling_cur_freq=%s\n' "$n" "$(rdna "$d/scaling_cur_freq")"
        if c=$(rd "$d/cpuinfo_cur_freq"); then
            printf '%s.cpuinfo_cur_freq=%s\n' "$n" "$c"
        fi
        printf '%s.scaling_min_freq=%s\n' "$n" "$(rdna "$d/scaling_min_freq")"
        printf '%s.scaling_max_freq=%s\n' "$n" "$(rdna "$d/scaling_max_freq")"
    done
    for z in "$thermal"/thermal_zone*; do
        [ -d "$z" ] || continue
        n=${z##*/}
        printf '%s.type=%s\n' "$n" "$(rdna "$z/type")"
        printf '%s.temp=%s\n' "$n" "$(rdna "$z/temp")"
    done
}

cmd_pin() {
    [ $# -eq 2 ] || { echo "usage: pin <cpu> <statefile>" >&2; return 2; }
    cpu=$1; st=$2
    if ! policy_of "$cpu"; then echo "PIN skipped no cpufreq policy for cpu $cpu"; return 0; fi
    g=$pol/scaling_governor
    cur=$(rd "$g") || { echo "PIN skipped cannot read scaling_governor"; return 0; }
    { printf 'policy=%s\ngovernor=%s\n' "$pol" "$cur" >"$st"; } 2>/dev/null ||
        { echo "PIN skipped cannot write statefile"; return 0; }
    avail=$(rd "$pol/scaling_available_governors") || avail=
    case " $avail " in
        *" performance "*) ;;
        *) echo "PIN skipped performance not in scaling_available_governors"; return 0 ;;
    esac
    if [ "$cur" = performance ]; then echo "PIN performance"; return 0; fi
    { printf 'performance\n' >"$g"; } 2>/dev/null ||
        { echo "PIN skipped scaling_governor not writable"; return 0; }
    now=$(rd "$g") || now=
    if [ "$now" = performance ]; then echo "PIN performance"
    else echo "PIN skipped write did not take effect"; fi
    return 0
}

cmd_restore() {
    [ $# -eq 1 ] || { echo "usage: restore <statefile>" >&2; return 2; }
    pol=; gov=
    while IFS= read -r line || [ -n "$line" ]; do
        case $line in
            policy=*) pol=${line#policy=} ;;
            governor=*) gov=${line#governor=} ;;
        esac
    done 2>/dev/null <"$1"
    if [ -z "$pol" ] || [ -z "$gov" ]; then echo "RESTORE failed"; return 1; fi
    now=$(rd "$pol/scaling_governor") || now=
    if [ "$now" != "$gov" ]; then
        { printf '%s\n' "$gov" >"$pol/scaling_governor"; } 2>/dev/null
        now=$(rd "$pol/scaling_governor") || now=
    fi
    if [ "$now" = "$gov" ]; then echo "RESTORE $gov ok"; return 0; fi
    echo "RESTORE failed"
    return 1
}

cmd_sample() {
    [ $# -eq 3 ] || { echo "usage: sample <cpu> <interval-seconds> <outfile>" >&2; return 2; }
    cpu=$1; iv=$2; out=$3
    policy_of "$cpu" || pol=
    while :; do
        f=NA
        if [ -n "$pol" ]; then
            f=$(rd "$pol/scaling_cur_freq") || f=$(rd "$pol/cpuinfo_cur_freq") || f=NA
        fi
        line="$(date +%s) $f"
        for z in "$thermal"/thermal_zone*; do
            [ -d "$z" ] || continue
            line="$line $(rdna "$z/temp")"
        done
        printf '%s\n' "$line" >>"$out" || return 1
        sleep "$iv"
    done
}

c=${1:-}
[ $# -gt 0 ] && shift
case $c in
    snapshot) cmd_snapshot ;;
    pin) cmd_pin "$@" ;;
    restore) cmd_restore "$@" ;;
    sample) cmd_sample "$@" ;;
    *) echo "usage: $0 snapshot | pin <cpu> <statefile> | restore <statefile> | sample <cpu> <interval-seconds> <outfile>" >&2; exit 2 ;;
esac
