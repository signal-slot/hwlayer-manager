#!/bin/sh
# Host test for scripts/m2-compare-traces.py with synthetic fixtures.
here=$(cd "$(dirname "$0")" && pwd)
py="$here/m2-compare-traces.py"
fx="$here/testdata/m2-compare-traces"
fail=0
check() { # name condition-exit
    if [ "$2" -eq 0 ]; then echo "ok   $1"; else echo "FAIL $1"; fail=1; fi
}
has() { printf '%s\n' "$out" | grep -qF -- "$1"; }

out=$(python3 -I "$py" "$fx/linux.trace" "$fx/m7.trace" 2>&1); rc=$?
check "normal exit 0" $((rc))
has "no hardware claim"; check "header disclaimer" $?
has "| frame count (latched) | frames | 3 | 2 |"; check "frame counts" $?
has "| commit-to-latch median | ms | 2.000000 | 0.020000 |"; check "latency median" $?
has "| latch interval min | ms | 16.000000 | 16.900000 |"; check "interval min" $?
has "| missed latches (committed, never latched) | frames | 1 | 0 |"; check "missed" $?

out=$(python3 -I "$py" "$fx/linux.trace" "$fx/nolatch.trace" 2>&1); rc=$?
check "missing metric exit 0" $((rc))
has "| commit-to-latch median | ms | 2.000000 | not measured |"; check "not measured latency" $?
has "| latch interval max | ms | 18.000000 | not measured |"; check "not measured interval" $?
has "| missed latches (committed, never latched) | frames | 1 | 2 |"; check "missed nolatch" $?

out=$(python3 -I "$py" "$fx/linux.trace" "$fx/bad.trace" 2>&1); rc=$?
[ "$rc" -eq 1 ]; check "malformed exit 1" $?
out=$(python3 -I "$py" "$fx/linux.trace" "$fx/nonexistent" 2>&1); rc=$?
[ "$rc" -eq 1 ]; check "unreadable exit 1" $?

out=$(python3 -I "$py" 2>&1); rc=$?
[ "$rc" -eq 2 ]; check "no args exit 2" $?
out=$(python3 -I "$py" a b c 2>&1); rc=$?
[ "$rc" -eq 2 ]; check "three args exit 2" $?

for f in "$fx"/*.trace; do
    head -1 "$f" | grep -q SYNTHETIC; check "synthetic label $(basename "$f")" $?
done
exit $fail
