#!/bin/bash
# Synthetic fixtures (scripts/panthor-run-summary-fixtures/), not board logs.
set -u
here=$(cd "$(dirname "$0")" && pwd)
py="python3 -I $here/panthor-run-summary.py"
d=$here/panthor-run-summary-fixtures
fail=0
check() { if [ "$2" = 0 ]; then echo "ok $1"; else echo "FAIL $1"; fail=1; fi; }

run() { # name want-exit want-word probe fences implicit [reason-regex]
    out=$($py --probe "$d/$4.txt" --fences "$d/$5.txt" --implicit "$d/$6.txt" 2>/dev/null); rc=$?
    [ $rc = "$2" ] && echo "$out" | grep -q "^PANTHOR_RUN_VERDICT $3 ${7:-}"
    check "$1 -> $3 (exit $2)" $?
}
run pass 0 PASS probe-pass fences-pass implicit-pass
run fail 1 FAIL probe-pass fences-fail implicit-pass ".*F3b FAIL accepted"
run probe-blocked 3 BLOCKED probe-blocked fences-pass implicit-pass ".*timeout-hold BLOCKED"
run not-panthor 3 BLOCKED probe-pass fences-vgem implicit-pass "fence source was vgem"
run missing-scenario 1 FAIL probe-pass fences-missing implicit-pass ".*F3a (fence-error) not run"
run no-output 3 BLOCKED probe-pass fences-nooutput implicit-pass "no connected output"
out=$($py --probe "$d/probe-pass.txt" --fences "$d/fences-nooutput.txt" --implicit "$d/implicit-pass.txt")
echo "$out" | grep -q '^| F1 | fence-hold | FAIL | BLOCKED | no connected output |'; check "no-output row: harness FAIL, counted BLOCKED" $?
echo "$out" | grep -q '^PANTHOR_RUN_VERDICT BLOCKED no connected output (harness prints FAIL, counted as BLOCKED)'; check "no-output verdict names FAIL" $?
echo "$out" | grep -E 'BLOCKED' | grep -v 'FAIL' | grep -v '^|' | grep -qv '^PANTHOR_RUN_VERDICT'; [ $? != 0 ]; check "no BLOCKED line without FAIL" $?
run hold-limit 3 BLOCKED probe-pass fences-holdlimit implicit-pass "F1 BLOCKED .*limit"

out=$($py --fences "$d/fences-pass.txt" --implicit "$d/implicit-pass.txt")
echo "$out" | grep -q "probe | hold | not run"; check "absent probe shown as not run" $?
echo "$out" | grep -q "^PANTHOR_RUN_VERDICT FAIL .*probe hold not run"; check "absent probe is FAIL" $?
out=$($py --probe "$d/probe-pass.txt" --fences "$d/fences-pass.txt" --implicit "$d/implicit-pass.txt")
[ "$(echo "$out" | grep -c '^PANTHOR_RUN_VERDICT')" = 1 ]; check "one verdict line" $?
echo "$out" | tail -n 1 | grep -q '^PANTHOR_RUN_VERDICT '; check "verdict is last line" $?
echo "$out" | grep -q '^| F1 | fence-hold | PASS |'; check "table row" $?

$py >/dev/null 2>&1; [ $? = 2 ]; check "no log exits 2" $?
$py --probe "$d/missing.txt" >/dev/null 2>&1; [ $? = 2 ]; check "unreadable exits 2" $?
$py --bad >/dev/null 2>&1; [ $? = 2 ]; check "option exits 2" $?

# mapping= and timeout-hold diagnostic words
out=$($py --probe "$d/probe-timeout-words.txt" --fences "$d/fences-pass.txt" --implicit "$d/implicit-pass.txt"); rc=$?
[ $rc = 0 ] && echo "$out" | grep -q "^PANTHOR_RUN_VERDICT PASS "; check "single mapping tagged -> PASS" $?
echo "$out" | grep -q "submitted_point=2 before_submit=1 after_signal=2 read_status=0 mapping=cached"; check "timeout words kept" $?
echo "$out" | grep -q "^probe mapping="; [ $? != 0 ]; check "single mapping: no per-mapping split" $?
out=$($py --probe "$d/probe-mapping.txt" --fences "$d/fences-pass.txt" --implicit "$d/implicit-pass.txt"); rc=$?
[ $rc = 1 ] && echo "$out" | grep -q "^PANTHOR_RUN_VERDICT FAIL .*probe timeout-hold FAIL"; check "two mappings judged on cached" $?
echo "$out" | grep -q "^probe mapping=cached"; check "cached summary" $?
echo "$out" | grep -q "^probe mapping=uncached"; check "uncached summary" $?
echo "$out" | grep -q "timeout-hold | PASS | PASS | held_ms=4000 mapping=uncached"; check "uncached row kept" $?
[ "$(echo "$out" | grep -c '^PANTHOR_RUN_VERDICT')" = 1 ]; check "two mappings: one verdict" $?
exit $fail
