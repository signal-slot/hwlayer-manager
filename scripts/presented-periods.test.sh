#!/bin/sh
# Self-test of presented-periods.py on synthetic logs.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }
run() { # expected-exit args...
    want=$1; shift
    got=0
    python3 -I "$here/presented-periods.py" "$@" >"$tmp/out" 2>"$tmp/err" || got=$?
    [ "$got" = "$want" ] || { cat "$tmp/out" "$tmp/err" >&2; fail "exit $got, want $want: $*"; }
}
has() { grep -qxF -- "$1" "$tmp/out" || { cat "$tmp/out" >&2; fail "no line: $1"; }; }
rec() { # submission flip_ns flip_sequence [extra]
    echo "frame_times step=rotate submission=$1 commit_start_ns=1 commit_us=5 flip_clock=monotonic flip_ns=$2 flip_sequence=$3 latency_us=9${4:+ $4}"
}
# R = 10000 us, so one period is 10000000 ns.
R="--refresh-us 10000"

# Agreement over two runs, extra fields, other lines, CRLF.
{
    echo 'harness version=0 args="x"'
    echo 'compose submission=1 result=ok mode=direct path="a b"'
    rec 1 1000000000 100
    rec 2 1080000000 108 'mode=shadow path="x y=1"'
    rec 3 1160010000 116 | sed 's/$/\r/'
    echo 'VERDICT rotate PASS'
    rec 1 5000000000 900
    rec 2 5090000000 909
} >"$tmp/agree.log"
run 0 $R "$tmp/agree.log"
has 'Periods (value: frames): 8: 2, 9: 1'
has 'Median periods: 8'
has 'Sequence difference minus periods (value: frames): 0: 3'
has 'Frames with a distance above 0.10 periods: 0'
has 'Verdict: agree'
grep -q 'modeset frame (2)' "$tmp/out" || fail "modeset count"

# Constant offset of 1.
{ rec 1 1000000000 100; rec 2 1080000000 109; rec 3 1160000000 118; } >"$tmp/one.log"
run 0 $R "$tmp/one.log"
has 'Sequence difference minus periods (value: frames): 1: 2'
has 'Verdict: constant offset 1'

# Mixed offsets, within one log and over two logs.
{ rec 1 1000000000 100; rec 2 1080000000 108; rec 3 1160000000 117; } >"$tmp/mixed.log"
run 0 $R "$tmp/mixed.log"
has 'Sequence difference minus periods (value: frames): 0: 1, 1: 1'
has 'Verdict: mixed'
run 0 $R "$tmp/agree.log" "$tmp/one.log"
has 'Verdict: mixed'

# The sequence wraps at 32 bits.
{ rec 1 1000000000 4294967290; rec 2 1080000000 2; rec 3 1160000000 10; } >"$tmp/wrap.log"
run 0 $R "$tmp/wrap.log"
has 'Sequence difference minus periods (value: frames): 0: 2'
has 'Verdict: agree'

# A missing flip and a missing record: no interval spans them.
{
    rec 1 1000000000 100; rec 2 1080000000 108; rec 3 - -; rec 4 1240000000 124
    rec 5 1320000000 132; rec 7 1480000000 148; rec 8 1560000000 156
} >"$tmp/missing.log"
run 0 $R "$tmp/missing.log"
has 'Periods (value: frames): 8: 3'
has '- not compared: 2 frames: flip_ns=- in this frame or the previous one'
has '- not compared: 1 frames: no frame_times record of the previous submission'
has 'Verdict: agree'

# A distance above the limit is listed and stays in the verdict.
{ rec 1 1000000000 100; rec 2 1082000000 108; } >"$tmp/far.log"
run 0 $R "$tmp/far.log"
has 'Frames with a distance above 0.10 periods: 1'
has "- $tmp/far.log run 1 submission 2: flip to flip 82000000 ns, periods 8, distance 0.2000, offset 0"
has 'Verdict: agree'

# Refused logs: exit 1, a reason, nothing on stdout.
refuse() { # reason
    run 1 $R "$tmp/agree.log" "$tmp/bad.log"
    [ ! -s "$tmp/out" ] || fail "output for a bad log: $1"
    grep -qF -- "$1" "$tmp/err" || { cat "$tmp/err" >&2; fail "reason: $1"; }
}
echo 'frame_times step=rotate submission' >"$tmp/bad.log"; refuse 'malformed frame_times record'
rec 1 5 1 'flip_ns=6' >"$tmp/bad.log"; refuse 'flip_ns= given twice'
rec 1 abc 1 >"$tmp/bad.log"; refuse 'flip_ns=abc is not an unsigned integer'
rec 1 5 4294967296 >"$tmp/bad.log"; refuse 'does not fit 32 bits'
echo 'frame_times submission=1 commit_us=5 flip_ns=5 flip_sequence=7' >"$tmp/bad.log"; refuse 'no latency_us='
rec 0 5 1 >"$tmp/bad.log"; refuse 'submission=0'
echo 'VERDICT rotate PASS' >"$tmp/bad.log"; refuse 'no frame_times record'
rec 1 5 1 >"$tmp/bad.log"
run 1 $R "$tmp/bad.log"
grep -q 'no steady frame' "$tmp/err" || fail "only a modeset frame"

# Usage errors: exit 2.
run 2
run 2 "$tmp/agree.log"
run 2 $R
run 2 --refresh-us 0 "$tmp/agree.log"
run 2 --refresh-us x "$tmp/agree.log"
run 2 $R $R "$tmp/agree.log"
run 2 $R --nope "$tmp/agree.log"
run 2 $R "$tmp/absent.log"

echo "presented-periods self-test: ok"
