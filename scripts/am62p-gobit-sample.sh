#!/bin/sh
# am62p-gobit-sample.sh - READ-ONLY sampler of the AM62P DSS video-port GO bit.
#
# Run from the host:
#   ssh <board> sh -s < scripts/am62p-gobit-sample.sh [ADDR] [COUNT]
# One line per sample on stdout:
#   GOSAMPLE <monotonic-ns> <0x%08x register value>
# Anything about the run itself goes to stderr, so `> gobits.txt` keeps the
# trace clean.
#
# READ-ONLY: this script only reads a register (devmem <addr> 32, or
# devmem2 <addr> w). It never writes a register, never installs anything and
# writes no files. If neither devmem nor devmem2 exists, or /dev/mem cannot be
# read, or a read fails, it prints `GOSAMPLE SKIP: <reason>` and exits 0, as
# scripts/am62p-dss-regdump.sh does with `REGDUMP SKIP:`.
#
# The GO bit is DISPC_VP_CONTROL bit 5, one per video port: Linux's
# dispc_vp_go_busy()/dispc_vp_go() read and write GENMASK(5, 5) of
# DISPC_VP_CONTROL (docs/am62p-dss-gobit-source.md, tidss_dispc.c:1155-1164,
# read from source). The value here is the whole register;
# scripts/am62p-gobit-stats.py picks the bit out.
#
# NOT RUN ON A BOARD. The default address is the one scripts/
# am62p-dss-regdump.sh reads for `VP0 CONTROL` (read from that file, not
# observed on hardware): vp1 at 0x3020a000 (docs/am62p-dss-source.md,
# DSS0 at 0x30200000 + 0xa000) plus DISPC_VP_CONTROL at 0x04
# (tidss_dispc_regs.h @ v6.6). The same environment overrides work here as
# there, and reach the board only through `ssh <board> env DSS_BASE_VP0=...`:
#   ssh <board> env DSS_BASE_VP0=0x3020b000 sh -s < scripts/am62p-gobit-sample.sh
# The regdump offsets are themselves unchecked (see its README); until that is
# settled a sample of this register is a pointer, not evidence.
#
# Resolution: every sample forks one process (the read tool) and, when the
# clock is /proc/uptime, runs one shell builtin read. At busybox speed that is
# milliseconds per sample, so a GO set period shorter than the interval cannot
# be resolved. scripts/am62p-gobit-stats.py prints the interval of a captured
# trace and states the bound it puts on every figure.

# Defaults, the same names and values as scripts/am62p-dss-regdump.sh.
BASE_VP0=${DSS_BASE_VP0:-0x3020a000}
OFF_VP_CONTROL=${DSS_OFF_VP_CONTROL:-0x04}
DEFAULT_ADDR=$(printf '0x%x' $((BASE_VP0 + OFF_VP_CONTROL)))
DEFAULT_COUNT=4000
MAX_COUNT=10000000

usage() {
    echo "usage: ssh <board> sh -s < scripts/am62p-gobit-sample.sh [ADDR] [COUNT]" >&2
    echo "  ADDR   register address to sample (default $DEFAULT_ADDR, VP0 CONTROL)" >&2
    echo "  COUNT  number of samples (default $DEFAULT_COUNT)" >&2
}

skip() { echo "GOSAMPLE SKIP: $1"; exit 0; }

case $# in
    0) ADDR=$DEFAULT_ADDR; COUNT=$DEFAULT_COUNT ;;
    1) ADDR=$1; COUNT=$DEFAULT_COUNT ;;
    2) ADDR=$1; COUNT=$2 ;;
    *) usage; exit 2 ;;
esac

case $ADDR in
    0x[0-9a-fA-F]*) ;;
    *) echo "am62p-gobit-sample: ADDR '$ADDR' is not 0x..." >&2; usage; exit 2 ;;
esac
case $COUNT in
    ''|*[!0-9]*)
        echo "am62p-gobit-sample: COUNT '$COUNT' is not a whole number" >&2
        usage; exit 2 ;;
esac
[ "$COUNT" -gt 0 ] || { echo "am62p-gobit-sample: COUNT must be above 0" >&2; usage; exit 2; }
[ "$COUNT" -le "$MAX_COUNT" ] || {
    echo "am62p-gobit-sample: COUNT above $MAX_COUNT is refused" >&2; exit 2; }

TOOL=
if command -v devmem >/dev/null 2>&1; then
    TOOL=devmem
elif command -v devmem2 >/dev/null 2>&1; then
    TOOL=devmem2
else
    skip "neither devmem nor devmem2 found"
fi
[ -r /dev/mem ] || skip "/dev/mem is not readable"

# Clock. GOSAMPLE_CLOCK picks one: uptime, date, or auto (the default).
#
# auto takes the finer of the two, and the finer is usually `date +%s%N`.
# Linux prints /proc/uptime to centiseconds, so on a loop that samples every
# millisecond most consecutive stamps would be equal and the resolution would
# be 10 ms, most of a frame. `date +%s%N` is nanoseconds, at the cost of being
# a wall clock: an NTP step can move it backwards, and the parser counts those
# samples as out of order. Force the monotonic one with
#   ssh <board> env GOSAMPLE_CLOCK=uptime sh -s < scripts/am62p-gobit-sample.sh
# A date without nanosecond support prints a literal 'N', so its output is
# checked for digits before it is used.
CLOCK=
date_ns() {
    t=$(date +%s%N 2>/dev/null) || return 1
    case $t in
        ''|*[!0-9]*) return 1 ;;
    esac
    return 0
}
case ${GOSAMPLE_CLOCK:-auto} in
    auto)
        if date_ns; then CLOCK=date; elif [ -r /proc/uptime ]; then CLOCK=uptime; fi ;;
    uptime) [ -r /proc/uptime ] && CLOCK=uptime ;;
    date) date_ns && CLOCK=date ;;
    *) echo "am62p-gobit-sample: GOSAMPLE_CLOCK is uptime, date or auto" >&2; exit 2 ;;
esac
[ -n "$CLOCK" ] || skip "no clock: GOSAMPLE_CLOCK=${GOSAMPLE_CLOCK:-auto}, /proc/uptime unreadable and date has no nanoseconds"

# now_ns: put the current time in ns in NOW. Read only, no fork.
now_ns() {
    if [ "$CLOCK" = uptime ]; then
        # The first field is "seconds.fraction"; the second is the idle time
        # and is dropped. Split on the dot by hand: setting IFS for the read
        # would also stop the line splitting on spaces, and `read` is a
        # special builtin, so an assignment in front of it would stick.
        read -r up idle < /proc/uptime || [ -n "${up-}" ] || return 1
        case $up in
            *.*) ;;
            *) return 1 ;;
        esac
        u=${up%.*}
        frac=${up#*.}
        case ${u}${frac} in
            ''|*[!0-9]*) return 1 ;;
        esac
        # The fraction becomes exactly 9 digits: pad short, drop the excess.
        while [ "${#frac}" -lt 9 ]; do frac="${frac}0"; done
        while [ "${#frac}" -gt 9 ]; do frac="${frac%?}"; done
        # Leading zeros would read as octal, so drop them.
        while [ "${#frac}" -gt 1 ] && [ "${frac#0}" != "$frac" ]; do frac="${frac#0}"; done
        NOW=$((u * 1000000000 + frac))
    else
        NOW=$(date +%s%N 2>/dev/null) || return 1
        case $NOW in
            ''|*[!0-9]*) return 1 ;;
        esac
    fi
    return 0
}

# rd ADDR -> prints 0x%08x; returns 1 on failure. Read only.
rd() {
    if [ "$TOOL" = devmem ]; then
        v=$(devmem "$1" 32 2>/dev/null) || return 1
    else
        v=$(devmem2 "$1" w 2>/dev/null) || return 1
        v=${v##*: }
    fi
    case $v in
        0x*|0X*) ;;
        *) return 1 ;;
    esac
    v=${v#0[xX]}
    # Hex digits only, and at most 8: a longer word would overflow the shell's
    # arithmetic and take the whole sampler down mid-trace.
    case $v in
        ''|*[!0-9a-fA-F]*) return 1 ;;
    esac
    [ ${#v} -le 8 ] || return 1
    printf '0x%08x\n' "$((0x$v))" 2>/dev/null
}

# The first read is the probe: failing here means the register is unreachable.
now_ns || skip "cannot read the clock ($CLOCK)"
val=$(rd "$ADDR") || skip "cannot read $ADDR through /dev/mem ($TOOL failed at the first read)"

echo "# am62p-gobit-sample: $ADDR, $TOOL, clock $CLOCK, $COUNT samples" >&2

n=0
while [ "$n" -lt "$COUNT" ]; do
    now_ns || skip "cannot read the clock ($CLOCK) at sample $n"
    t=$NOW
    val=$(rd "$ADDR") || skip "read of $ADDR failed at sample $n ($TOOL)"
    echo "GOSAMPLE $t $val"
    n=$((n + 1))
done
exit 0