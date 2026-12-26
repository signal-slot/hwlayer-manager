#!/bin/sh
# Self-test for precompose-bench-summary.py. Run: sh scripts/precompose-bench-summary.test.sh
# ALL FIXTURES ARE SYNTHETIC: made-up numbers, not a board run.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/precompose-bench-summary.py
fx=$here/precompose-bench-summary-fixtures
root=$(mktemp -d "${TMPDIR:-/tmp}/precompose-bench-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

py "$tool" "$fx/good.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "good input exits 0" || bad "good input rc $rc"
grep -q 'observed 2026-12-24T10:00:00Z' "$root/out" && ok "caption date from header" || bad "caption date"
grep -q '| full | 1920x1080 | 1920x1080 | 2073600 | blend | 10000000 | 9000000-12000000 | 4.82 |' "$root/out" \
    && ok "full row" || bad "full row"
grep -q '| quarter | 960x540 | 960x540 | 518400 | blend+sync | 2592000 | 2000000-3000000 | 5.00 |' "$root/out" \
    && ok "quarter row" || bad "quarter row"
grep -q '^Verdict: OK, 2 cases' "$root/out" && ok "verdict line" || bad "verdict line"

py "$tool" "$fx/good-heap.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "heap input exits 0" || bad "heap input rc $rc"
grep -q '| full-heap | 1920x1080 | 1920x1080 | 2073600 | heap | 2073600 | 2000000-3000000 | 1.00 |' "$root/out" \
    && ok "heap row" || bad "heap row"

py "$tool" "$fx/good-shadow.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "shadow input exits 0" || bad "shadow input rc $rc"
grep -q '| 256x256-opaque-shadow-blend | 256x256 | 256x256 | 65536 | shadow-blend | 1310720 | 1200000-1800000 | 20.00 |' "$root/out" \
    && ok "shadow-blend row" || bad "shadow-blend row"
grep -q '| 256x256-opaque-shadow-copy | 256x256 | 256x256 | 65536 | shadow-copy | 2621440 | 2500000-3000000 | 40.00 |' "$root/out" \
    && ok "shadow-copy row" || bad "shadow-copy row"
grep -q '| 256x256-opaque-shadow | 256x256 | 256x256 | 65536 | shadow | 3932160 | 3800000-4700000 | 60.00 |' "$root/out" \
    && ok "shadow row" || bad "shadow row"
grep -q '^Verdict: OK, 5 cases' "$root/out" && ok "shadow verdict line" || bad "shadow verdict line"
# Only the three shadow names are accepted: a near miss is refused.
sed 's/path=shadow-copy /path=shadow+copy /' "$fx/good-shadow.log" > "$root/near.log"
py "$tool" "$root/near.log" > "$root/out" 2> "$root/err"; rc=$?
if [ $rc -eq 1 ] && grep -q "malformed BENCH line" "$root/err" && [ ! -s "$root/out" ]; then
    ok "path=shadow+copy refused"
else
    bad "path=shadow+copy (rc $rc)"
fi

for pair in no-header:"missing PRECOMPOSE-BENCH header" no-end:"missing BENCH-END" \
    duplicate:"duplicate case" zero-covered:"zero covered" non-numeric:"malformed BENCH line" \
    count:"BENCH-END cases=3" order:"ns_min <= ns_median" path:"malformed BENCH line"; do
    n=${pair%%:*}; why=${pair#*:}
    py "$tool" "$fx/bad-$n.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "$why" "$root/err" && [ ! -s "$root/out" ]; then
        ok "bad-$n refused: $why"
    else
        bad "bad-$n (rc $rc)"
    fi
done
py "$tool" > /dev/null 2>&1; [ $? -eq 2 ] && ok "usage exits 2" || bad "usage"
py "$tool" "$root/nonexistent" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing file exits 2" || bad "missing file"

[ $fail -eq 0 ] && echo "all passed" || echo "FAILED"
exit $fail
