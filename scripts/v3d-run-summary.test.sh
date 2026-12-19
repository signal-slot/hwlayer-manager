#!/bin/bash
# Synthetic fixtures (scripts/v3d-run-summary-fixtures/), not board logs.
set -u
here=$(cd "$(dirname "$0")" && pwd)
py="python3 -I $here/v3d-run-summary.py"
d=$here/v3d-run-summary-fixtures
fail=0
check() { if [ "$2" = 0 ]; then echo "ok $1"; else echo "FAIL $1"; fail=1; fi; }

run() { # name want-exit want-word probe fences implicit [reason-regex]
    out=$($py --probe "$d/$4.txt" --fences "$d/$5.txt" --implicit "$d/$6.txt" 2>/dev/null); rc=$?
    [ $rc = "$2" ] && echo "$out" | grep -q "^V3D_RUN_VERDICT $3 ${7:-}"
    check "$1 -> $3 (exit $2)" $?
}
run pass 0 PASS probe-pass fences-pass implicit-pass "v3d source, 8 probe checks and 7 scenarios PASS"
run fail 1 FAIL probe-pass fences-fail implicit-pass ".*F3b FAIL accepted"
run probe-fail 1 FAIL probe-fail fences-pass implicit-pass ".*probe cpu-release FAIL signalled=no"
run probe-blocked 3 BLOCKED probe-blocked fences-pass implicit-pass ".*cpu-release BLOCKED reason=v3d-self-test-failed-release"
run not-v3d 3 BLOCKED probe-pass fences-vgem implicit-pass "fence source was vgem, not v3d"
run missing-scenario 1 FAIL probe-pass fences-missing implicit-pass ".*F3a (fence-error) not run"
run no-output 3 BLOCKED probe-pass fences-nooutput implicit-pass "no connected output [(]harness prints FAIL, counted as BLOCKED[)]"
out=$($py --probe "$d/probe-pass.txt" --fences "$d/fences-nooutput.txt" --implicit "$d/implicit-pass.txt")
echo "$out" | grep -q '^| F1 | fence-hold | FAIL | BLOCKED | no connected output |'; check "no-output row: harness FAIL, counted BLOCKED" $?
run hold-limit 3 BLOCKED probe-pass fences-holdlimit implicit-pass "F1 BLOCKED .*10000 ms"

out=$($py --fences "$d/fences-pass.txt" --implicit "$d/implicit-pass.txt")
echo "$out" | grep -q "probe | ident | not run"; check "absent probe shown as not run" $?
echo "$out" | grep -q "^V3D_RUN_VERDICT FAIL .*probe ident not run"; check "absent probe is FAIL" $?
out=$($py --probe "$d/probe-pass.txt" --fences "$d/fences-pass.txt" --implicit "$d/implicit-pass.txt")
[ "$(echo "$out" | grep -c 'VERDICT')" = 1 ]; check "one verdict line" $?
echo "$out" | tail -n 1 | grep -q '^V3D_RUN_VERDICT '; check "verdict is last line" $?
echo "$out" | grep -q '^| F1 | fence-hold | PASS | PASS |'; check "table row" $?
echo "$out" | grep -q '^| probe | stall-status | PASS | PASS | error_ms=1100 status=-125 resets=1 |'; check "probe row keeps details" $?
echo "$out" | grep -qi 'panthor'; [ $? != 0 ]; check "no panthor wording" $?

$py >/dev/null 2>&1; [ $? = 2 ]; check "no log exits 2" $?
$py --probe "$d/missing.txt" >/dev/null 2>&1; [ $? = 2 ]; check "unreadable exits 2" $?
$py --bad 2>&1 >/dev/null | grep -q '^usage: v3d-run-summary.py'; check "usage names v3d" $?
exit $fail
