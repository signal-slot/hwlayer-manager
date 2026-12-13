#!/bin/bash
# Synthetic fixtures (scripts/release-producer-summary-fixtures/), not board logs.
set -u
here=$(cd "$(dirname "$0")" && pwd)
py="python3 -I $here/release-producer-summary.py"
d=$here/release-producer-summary-fixtures
fail=0
check() { if [ "$2" = 0 ]; then echo "ok $1"; else echo "FAIL $1"; fail=1; fi; }

run() { # fixture want-exit want-verdict-word
    out=$($py "$d/$1.txt" 2>/dev/null); rc=$?
    [ $rc = "$2" ] && echo "$out" | grep -q "^RELEASE_PRODUCER_VERDICT $3 "
    check "$1 -> $3 (exit $2)" $?
}
run pass 0 PASS
run unsignalled 1 FAIL
run doublefence 1 FAIL
run doublerelease 1 FAIL
run nofences 3 BLOCKED
run blocked 3 BLOCKED
run scenariofail 1 FAIL
run pending 0 PASS
run earlynone 0 PASS

out=$($py "$d/pass.txt")
echo "$out" | grep -q "release_fences_passed_on=3 fences_received=3 received_signalled_on_receipt=2 waits=2 waits_signalled=2 waits_unsignalled=0 wait_us_max=250 wait_us_median=250 unwaited=1 "
check "pass counts" $?
[ "$(echo "$out" | grep -c '^RELEASE_PRODUCER_VERDICT')" = 1 ]; check "one verdict line" $?
$py "$d/unsignalled.txt" | grep -q "waits_unsignalled=1"; check "unsignalled counted" $?
$py "$d/doublefence.txt" | grep -q "double_fence=1"; check "double fence counted" $?
$py "$d/doublerelease.txt" | grep -q "double_release=1"; check "double release counted" $?

out=$($py "$d/pending.txt")
echo "$out" | grep -q " received_pending_on_receipt=2 waits_on_pending=2 pending_wait_us_max=1500 pending_wait_us_median=1500 early_release=on early_releases=5$"
check "pending counts" $?
echo "$out" | grep -q "^RELEASE_PRODUCER_VERDICT PASS [^;]*$"; check "pending reason has no suffix" $?
out=$($py "$d/earlynone.txt")
echo "$out" | grep -q "received_pending_on_receipt=0 waits_on_pending=0 pending_wait_us_max=none pending_wait_us_median=none "
check "earlynone counts" $?
echo "$out" | grep -q "^RELEASE_PRODUCER_VERDICT PASS .*; no fence pending on receipt$"; check "earlynone suffix" $?
out=$($py "$d/pass.txt")
echo "$out" | grep -q "received_pending_on_receipt=1 waits_on_pending=unknown pending_wait_us_max=none pending_wait_us_median=none early_release=unknown early_releases=unknown$"
check "old log: unknown, not 0" $?
echo "$out" | grep -q "^RELEASE_PRODUCER_VERDICT PASS .*unwaited$"; check "old log reason unchanged" $?
$py "$d/pass.txt" | grep -q "fences_received=3 received_signalled_on_receipt=2 waits=2 .* scenario_verdicts=rotate:PASS received_pending_on_receipt"
check "old fields keep their order" $?

$py "$d/garbage.txt" >/dev/null 2>&1; [ $? = 2 ]; check "garbage exits 2" $?
$py "$d/missing.txt" >/dev/null 2>&1; [ $? = 2 ]; check "unreadable exits 2" $?
$py <"$d/pass.txt" >/dev/null; [ $? = 0 ]; check "stdin" $?
$py --bad >/dev/null 2>&1; [ $? = 2 ]; check "option exits 2" $?
exit $fail
