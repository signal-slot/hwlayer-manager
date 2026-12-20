#!/bin/sh
# Test for scripts/check-coexistence-page.sh against the two fixtures in
# tests/fixtures/coexistence-page/: the good page must pass, the bad page
# (no lease record, no "State after" section) must fail with FAIL lines.
# A wider fixture suite lives in scripts/check-coexistence-page.test.sh.
set -u
here=$(cd "$(dirname "$0")" && pwd)
top=$(cd "$here/.." && pwd)
script=$top/scripts/check-coexistence-page.sh
fx=$top/tests/fixtures/coexistence-page
fails=0

out=$(sh "$script" "$fx/good.md" 2>&1); rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -qE '^(ok|PASS) '; then
    echo "pass good-fixture"
else
    echo "FAIL good-fixture (rc=$rc): $out"
    fails=$((fails + 1))
fi

out=$(sh "$script" "$fx/bad.md" 2>&1); rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -q '^FAIL '; then
    echo "pass bad-fixture"
else
    echo "FAIL bad-fixture (rc=$rc): $out"
    fails=$((fails + 1))
fi

# both pages in one run: the good one still reports ok, the bad one sets the
# non-zero exit status
out=$(sh "$script" "$fx/good.md" "$fx/bad.md" 2>&1); rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -qE '^(ok|PASS) ' &&
   printf '%s\n' "$out" | grep -q '^FAIL '; then
    echo "pass mixed"
else
    echo "FAIL mixed (rc=$rc): $out"
    fails=$((fails + 1))
fi

[ "$fails" -eq 0 ] && echo "all passed"
[ "$fails" -eq 0 ]