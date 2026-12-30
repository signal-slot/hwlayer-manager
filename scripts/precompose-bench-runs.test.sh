#!/bin/sh
# Self-test for precompose-bench-runs.py. Run: sh scripts/precompose-bench-runs.test.sh
# ALL FIXTURES ARE SYNTHETIC: made-up numbers, not a board run.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/precompose-bench-runs.py
fx=$here/precompose-bench-runs-fixtures
root=$(mktemp -d "${TMPDIR:-/tmp}/precompose-bench-runs-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

py "$tool" "$fx/good-1.log" "$fx/good-2.log" "$fx/good-3.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "good set exits 0" || bad "good set rc $rc"
grep -q '^Table: precompose-bench over 3 runs, observed 2026-12-25T10:01:00Z to 2026-12-25T10:03:00Z' "$root/out" \
    && ok "caption" || bad "caption"
grep -q '| full | blend+sync | 2073600 | 3 | 10.000 | 9.800-10.400 | 6.00 | 4.82 | n/a | 0.25 |' "$root/out" \
    && ok "blend+sync row" || bad "blend+sync row"
grep -q '^Verdict: OK, 3 runs, 1 cases$' "$root/out" && ok "verdict" || bad "verdict"

py "$tool" "$fx/good-shadow-1.log" "$fx/good-shadow-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "shadow set exits 0" || bad "shadow set rc $rc"
grep -q '| full | shadow | 2073600 | 2 | 5.100 | 5.000-5.200 | 3.92 | 2.46 | 0.50 | 0.25 |' "$root/out" \
    && ok "shadow row" || bad "shadow row"

# The opt-in paths (only with --paths): shadow-heapsrc's three lines and shadow-refresh.
py "$tool" "$fx/good-opt-in-1.log" "$fx/good-opt-in-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "opt-in set exits 0" || bad "opt-in set rc $rc"
grep -q '| full | shadow-heapsrc-blend | 2073600 | 2 | 2.050 | 2.000-2.100 | 4.88 | 0.99 | 0.50 | n/a |' "$root/out" \
    && ok "shadow-heapsrc-blend row" || bad "shadow-heapsrc-blend row"
grep -q '| full | shadow-heapsrc-copy | 2073600 | 2 | 2.040 | 2.000-2.080 | 3.92 | 0.98 | 0.50 | n/a |' "$root/out" \
    && ok "shadow-heapsrc-copy row" || bad "shadow-heapsrc-copy row"
grep -q '| full | shadow-heapsrc | 2073600 | 2 | 4.100 | 4.000-4.200 | 4.88 | 1.98 | 0.50 | n/a |' "$root/out" \
    && ok "shadow-heapsrc row" || bad "shadow-heapsrc row"
grep -q '| full | shadow-refresh | 2073600 | 2 | 3.060 | 3.000-3.120 | 3.92 | 1.48 | 0.50 | n/a |' "$root/out" \
    && ok "shadow-refresh row" || bad "shadow-refresh row"
grep -q '^Verdict: OK, 2 runs, 1 cases$' "$root/out" && ok "opt-in verdict" || bad "opt-in verdict"

# The opt-in one-frame paths: shadow-frame's and shadow-frame-heapsrc's four lines each.
py "$tool" "$fx/good-frame-1.log" "$fx/good-frame-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "one-frame set exits 0" || bad "one-frame set rc $rc"
for row in "refresh 3.060 3.000-3.120 1.48" "blend 2.040 2.000-2.080 0.98" "copy 4.080 4.000-4.160 1.97" \
    "total 9.282 9.100-9.464 4.48" "heapsrc-refresh 3.060 3.000-3.120 1.48" \
    "heapsrc-blend 1.020 1.000-1.040 0.49" "heapsrc-copy 4.080 4.000-4.160 1.97" \
    "heapsrc 8.262 8.100-8.424 3.98"; do
    set -- $row
    p=shadow-frame-$1; [ "$1" = total ] && p=shadow-frame
    grep -qF "| full | $p | 2073600 | 2 | $2 | $3 | 3.92 | $4 | n/a | n/a |" "$root/out" \
        && ok "$p row" || bad "$p row"
done
grep -q '^Verdict: OK, 2 runs, 1 cases$' "$root/out" && ok "one-frame verdict" || bad "one-frame verdict"

for pair in mismatch:"differs from" missing:"appears in only one" path:"unknown path" malformed:"malformed BENCH line" \
    opt-in-path:"unknown path shadow-refresh-read" frame-path:"unknown path shadow-frame-heap"; do
    n=${pair%%:*}; why=${pair#*:}
    py "$tool" "$fx/bad-$n-a.log" "$fx/bad-$n-b.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "$why" "$root/err" && [ ! -s "$root/out" ]; then
        ok "bad-$n refused: $why"
    else
        bad "bad-$n (rc $rc)"
    fi
done
py "$tool" "$fx/good-1.log" > /dev/null 2>&1; [ $? -eq 2 ] && ok "one log exits 2" || bad "one log"
py "$tool" > /dev/null 2>&1; [ $? -eq 2 ] && ok "usage exits 2" || bad "usage"
py "$tool" "$fx/good-1.log" "$root/nonexistent" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing file exits 2" || bad "missing file"

[ $fail -eq 0 ] && echo "all passed" || echo "FAILED"
exit $fail
