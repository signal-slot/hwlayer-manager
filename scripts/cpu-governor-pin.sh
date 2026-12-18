#!/bin/sh
# cpu-governor-pin.sh - record, pin and always restore the cpufreq governor.
#
# Usage: cpu-governor-pin.sh [--sysfs DIR] record
#        cpu-governor-pin.sh [--sysfs DIR] pin [--governor G] --state FILE
#        cpu-governor-pin.sh [--sysfs DIR] restore --state FILE
#        cpu-governor-pin.sh [--sysfs DIR] run [--governor G] --state FILE -- CMD...
#   DIR defaults to /sys. G defaults to performance.
#   GOVERNOR_SUDO (e.g. "sudo -n") is prefixed to 'tee' for every write.
# Output: '# date: <ISO8601>' then 'GOVERNOR key=value', 'PIN ...', 'RESTORE ...'.
# A missing file gives 'not available'. No serial number or host identity is read.
# These lines are run context, not metrics.
# restore writes only the governor; min/max are never written, a moved value is a NOTE.
# Exit: 0 ok (also PIN not-allowed), 1 PIN fail / RESTORE FAIL, 2 usage;
#       'run' exits with the status of CMD.

root=/sys
gov=performance
state=
sub=

die() { echo "cpu-governor-pin: $*" >&2; exit 2; }

while [ $# -gt 0 ]; do
    case $1 in
    --sysfs) [ $# -ge 2 ] || die "--sysfs needs a directory"; root=$2; shift 2 ;;
    --governor) [ $# -ge 2 ] || die "--governor needs a value"; gov=$2; shift 2 ;;
    --state) [ $# -ge 2 ] || die "--state needs a file"; state=$2; shift 2 ;;
    -h|--help) sed -n '2,15p' "$0"; exit 0 ;;
    --) shift; break ;;
    record|pin|restore|run)
        [ -z "$sub" ] || die "unexpected argument: $1"
        sub=$1; shift ;;
    *) die "unknown argument: $1" ;;
    esac
done
[ -n "$sub" ] || die "need a subcommand: record|pin|restore|run"
case $sub in
pin|restore|run) [ -n "$state" ] || die "$sub needs --state FILE" ;;
esac
if [ "$sub" = run ] && [ $# -eq 0 ]; then die "run needs -- CMD..."; fi

pdir=$root/devices/system/cpu/cpufreq

read_val() {
    v=
    if [ -f "$1" ] && [ -r "$1" ]; then
        IFS= read -r v < "$1" 2>/dev/null || true
    fi
    [ -n "$v" ] || v="not available"
    printf '%s' "$v"
}

# write_val FILE VALUE: plain redirect, or via $GOVERNOR_SUDO tee.
write_val() {
    if [ -n "${GOVERNOR_SUDO:-}" ]; then
        # shellcheck disable=SC2086 # the prefix is a command with arguments
        printf '%s\n' "$2" | $GOVERNOR_SUDO tee "$1" >/dev/null 2>&1
    else
        { printf '%s\n' "$2" > "$1"; } 2>/dev/null
    fi
}

can_write() {
    [ -f "$1" ] || return 1
    [ -n "${GOVERNOR_SUDO:-}" ] && return 0
    [ -w "$1" ]
}

# set_read FILE VALUE -> write then read back; 0 when the value stuck.
set_read() {
    write_val "$1" "$2" || true
    [ "$(read_val "$1")" = "$2" ]
}

policies() {
    for d in "$pdir"/policy[0-9]*; do
        [ -d "$d" ] && printf '%s\n' "${d##*/}"
    done
}

echo "# date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"

do_record() {
    found=0
    for p in $(policies); do
        found=1
        d=$pdir/$p
        echo "GOVERNOR $p.governor=$(read_val "$d/scaling_governor")"
        echo "GOVERNOR $p.available_governors=$(read_val "$d/scaling_available_governors")"
        echo "GOVERNOR $p.min_freq_kHz=$(read_val "$d/scaling_min_freq")"
        echo "GOVERNOR $p.max_freq_kHz=$(read_val "$d/scaling_max_freq")"
        echo "GOVERNOR $p.cur_freq_kHz=$(read_val "$d/scaling_cur_freq")"
        echo "GOVERNOR $p.cpuinfo_min_freq_kHz=$(read_val "$d/cpuinfo_min_freq")"
        echo "GOVERNOR $p.cpuinfo_max_freq_kHz=$(read_val "$d/cpuinfo_max_freq")"
        echo "GOVERNOR $p.affected_cpus=$(read_val "$d/affected_cpus")"
    done
    [ "$found" = 1 ] || echo "GOVERNOR policy=not available"
    return 0
}

# restore_one POLICY GOV MIN MAX: writes the governor back every time (pin
# changes only the governor). scaling_min_freq/max_freq are never written: the
# script does not change them, and the kernel may move them on its own, so a
# write of the recorded value would leave a user frequency request behind. A
# value that differs from the record gives a 'NOTE ...' line. Output: NOTE lines
# and, on failure, a final 'FAIL <policy> <what>' line. Returns 1 on failure.
restore_one() {
    d=$pdir/$1
    bad=
    if [ "$2" != "not available" ]; then
        set_read "$d/scaling_governor" "$2" || bad="$bad governor"
    fi
    for kv in "min_freq:$3" "max_freq:$4"; do
        k=${kv%%:*}
        want=${kv#*:}
        [ "$want" != "not available" ] || continue
        now=$(read_val "$d/scaling_$k")
        [ "$now" = "$want" ] || echo "NOTE $1 $k moved since record (recorded $want, now $now); not written"
    done
    [ -z "$bad" ] || { printf 'FAIL %s%s\n' "$1" "$bad"; return 1; }
    return 0
}

# restore_report POLICY GOV MIN MAX PREFIX: prints NOTE lines as they are and
# failures as 'PREFIX <detail>'; returns 1 on failure.
restore_report() {
    rr=0
    out=$(restore_one "$1" "$2" "$3" "$4") || rr=1
    printf '%s\n' "$out" | while IFS= read -r l; do
        case $l in
        NOTE*) echo "$l" ;;
        FAIL\ *) echo "$5 ${l#FAIL }" ;;
        esac
    done
    return $rr
}

do_restore() {
    [ -f "$state" ] || { echo "RESTORE FAIL state file not found"; return 1; }
    rfail=0
    n=0
    while IFS='|' read -r p g mn mx; do
        case $p in policy[0-9]*) ;; *) continue ;; esac
        n=$((n + 1))
        restore_report "$p" "$g" "$mn" "$mx" "RESTORE FAIL" || rfail=1
    done < "$state"
    [ "$rfail" = 0 ] || return 1
    echo "RESTORE ok"
    return 0
}

do_pin() {
    # save first
    {
        echo "# cpu-governor-pin state v1: policy|governor|min|max"
        for p in $(policies); do
            d=$pdir/$p
            echo "$p|$(read_val "$d/scaling_governor")|$(read_val "$d/scaling_min_freq")|$(read_val "$d/scaling_max_freq")"
        done
    } > "$state" || { echo "PIN fail cannot write state file"; return 1; }

    pl=$(policies)
    if [ -z "$pl" ]; then
        echo "PIN not-allowed policy: no cpufreq policy"
        return 0
    fi
    # check every policy before writing any
    allowed=1
    for p in $pl; do
        d=$pdir/$p
        av=$(read_val "$d/scaling_available_governors")
        if [ "$av" = "not available" ]; then
            echo "PIN not-allowed $p: scaling_available_governors not available"; allowed=0
        elif ! case " $av " in *" $gov "*) true ;; *) false ;; esac; then
            echo "PIN not-allowed $p: governor $gov not in scaling_available_governors ($av)"; allowed=0
        elif ! can_write "$d/scaling_governor"; then
            echo "PIN not-allowed $p: scaling_governor not writable"; allowed=0
        fi
    done
    [ "$allowed" = 1 ] || return 0

    written=
    for p in $pl; do
        d=$pdir/$p
        if set_read "$d/scaling_governor" "$gov"; then
            echo "PIN ok $p=$gov"
            written="$written $p"
        else
            echo "PIN fail $p=$gov (read back $(read_val "$d/scaling_governor"))"
            written="$written $p"   # it may be half-written: roll it back too
            for q in $written; do
                while IFS='|' read -r sp sg smn smx; do
                    [ "$sp" = "$q" ] || continue
                    if restore_report "$sp" "$sg" "$smn" "$smx" "PIN rollback-FAIL"; then
                        echo "PIN rolled-back $q"
                    fi
                done < "$state"
            done
            return 1
        fi
    done
    return 0
}

case $sub in
record) do_record ;;
pin) do_pin ;;
restore) do_restore ;;
run)
    done_restore=0
    pid=
    finish() {
        if [ "$done_restore" = 0 ]; then
            done_restore=1
            do_restore || true
        fi
    }
    on_sig() {
        if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
        finish
        trap - EXIT
        exit "$1"
    }
    trap 'finish' EXIT
    trap 'on_sig 130' INT
    trap 'on_sig 143' TERM
    trap 'on_sig 129' HUP
    if ! do_pin; then
        finish
        exit 1
    fi
    "$@" <&0 &
    pid=$!
    rc=0
    wait "$pid" || rc=$?
    pid=
    finish
    trap - EXIT
    exit "$rc"
    ;;
esac
