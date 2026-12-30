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

# The opt-in paths (only with --paths): shadow-heapsrc's three lines and shadow-refresh.
py "$tool" "$fx/good-opt-in.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "opt-in input exits 0" || bad "opt-in input rc $rc"
grep -q '| 256x256-opaque-shadow-heapsrc-blend | 256x256 | 256x256 | 65536 | shadow-heapsrc-blend | 655360 | 600000-900000 | 10.00 |' "$root/out" \
    && ok "shadow-heapsrc-blend row" || bad "shadow-heapsrc-blend row"
grep -q '| 256x256-opaque-shadow-heapsrc-copy | 256x256 | 256x256 | 65536 | shadow-heapsrc-copy | 2621440 | 2500000-3000000 | 40.00 |' "$root/out" \
    && ok "shadow-heapsrc-copy row" || bad "shadow-heapsrc-copy row"
grep -q '| 256x256-opaque-shadow-heapsrc | 256x256 | 256x256 | 65536 | shadow-heapsrc | 3276800 | 3200000-4000000 | 50.00 |' "$root/out" \
    && ok "shadow-heapsrc row" || bad "shadow-heapsrc row"
grep -q '| 256x256-premul25-shadow-refresh | 256x256 | 256x256 | 65536 | shadow-refresh | 1966080 | 1900000-2500000 | 30.00 |' "$root/out" \
    && ok "shadow-refresh row" || bad "shadow-refresh row"
grep -q '^Verdict: OK, 7 cases' "$root/out" && ok "opt-in verdict line" || bad "opt-in verdict line"
# Near misses of the opt-in names are refused.
for near in 's/path=shadow-heapsrc /path=shadow-heap /' 's/path=shadow-refresh /path=refresh /' \
    's/path=shadow-heapsrc-copy /path=shadow-heapsrc+copy /'; do
    sed "$near" "$fx/good-opt-in.log" > "$root/near.log"
    py "$tool" "$root/near.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "malformed BENCH line" "$root/err" && [ ! -s "$root/out" ]; then
        ok "near miss refused: $near"
    else
        bad "near miss $near (rc $rc)"
    fi
done

# The opt-in one-frame paths: shadow-frame's and shadow-frame-heapsrc's four lines each.
py "$tool" "$fx/good-frame.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "one-frame input exits 0" || bad "one-frame input rc $rc"
for row in "refresh 1966080 1900000-2500000 120.00" "blend 327680 300000-500000 20.00" \
    "copy 2621440 2500000-3000000 160.00" "total 4915200 4800000-5900000 300.00" \
    "heapsrc-refresh 1966080 1900000-2500000 120.00" "heapsrc-blend 163840 150000-300000 10.00" \
    "heapsrc-copy 2621440 2500000-3000000 160.00" "heapsrc 4751360 4600000-5700000 290.00"; do
    set -- $row
    p=shadow-frame-$1; [ "$1" = total ] && p=shadow-frame
    grep -qF "| 256x256-premul25-$p | 256x256 | 256x256 | 16384 | $p | $2 | $3 | $4 |" "$root/out" \
        && ok "$p row" || bad "$p row"
done
grep -q '^Verdict: OK, 8 cases' "$root/out" && ok "one-frame verdict line" || bad "one-frame verdict line"
# Each of the eight names is matched whole: a longer or shorter one is refused.
for near in 's/path=shadow-frame /path=shadow-frames /' 's/path=shadow-frame-refresh /path=frame-refresh /' \
    's/path=shadow-frame-heapsrc /path=shadow-frame-heap /' \
    's/path=shadow-frame-heapsrc-copy /path=shadow-frame-copy-heapsrc /'; do
    sed "$near" "$fx/good-frame.log" > "$root/near.log"
    py "$tool" "$root/near.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "malformed BENCH line" "$root/err" && [ ! -s "$root/out" ]; then
        ok "near miss refused: $near"
    else
        bad "near miss $near (rc $rc)"
    fi
done

# The opt-in one-frame path with the overlay copied to heap first: shadow-frame-copysrc's five lines.
py "$tool" "$fx/good-copysrc.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "copysrc input exits 0" || bad "copysrc input rc $rc"
for row in "-refresh 1966080 1900000-2500000 120.00" "-source 1802240 1800000-2400000 110.00" \
    "-blend 163840 150000-300000 10.00" "-copy 2621440 2500000-3000000 160.00" \
    "total 6553600 6400000-8100000 400.00"; do
    set -- $row
    p=shadow-frame-copysrc$1; [ "$1" = total ] && p=shadow-frame-copysrc
    grep -qF "| 256x256-premul25-$p | 256x256 | 256x256 | 16384 | $p | $2 | $3 | $4 |" "$root/out" \
        && ok "$p row" || bad "$p row"
done
grep -q '^Verdict: OK, 5 cases' "$root/out" && ok "copysrc verdict line" || bad "copysrc verdict line"
for near in 's/path=shadow-frame-copysrc /path=shadow-frame-copysource /' \
    's/path=shadow-frame-copysrc-source /path=shadow-frame-source /' \
    's/path=shadow-frame-copysrc-source /path=shadow-frame-copysrc-src /'; do
    sed "$near" "$fx/good-copysrc.log" > "$root/near.log"
    py "$tool" "$root/near.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "malformed BENCH line" "$root/err" && [ ! -s "$root/out" ]; then
        ok "near miss refused: $near"
    else
        bad "near miss $near (rc $rc)"
    fi
done

# The opt-in mapping and direct paths: map's three lines, direct and direct-heapsrc (opaque only).
py "$tool" "$fx/good-map-direct.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "map and direct input exits 0" || bad "map and direct input rc $rc"
for row in "opaque map-unmap 32768 30000-90000 0.50" "opaque map-touch 65536 60000-120000 1.00" \
    "opaque map 98304 90000-200000 1.50" "opaque direct 1310720 1200000-1800000 20.00" \
    "opaque direct-heapsrc 327680 300000-500000 5.00" "premul25 map 98304 90000-200000 1.50"; do
    set -- $row
    grep -qF "| 256x256-$1-$2 | 256x256 | 256x256 | 65536 | $2 | $3 | $4 | $5 |" "$root/out" \
        && ok "$1 $2 row" || bad "$1 $2 row"
done
grep -q '^Verdict: OK, 8 cases' "$root/out" && ok "map and direct verdict line" || bad "map and direct verdict line"
for near in 's/path=map /path=maps /' 's/path=map-unmap /path=unmap /' 's/path=map-touch /path=map-fault /' \
    's/path=direct /path=direct-copy /' 's/path=direct-heapsrc /path=direct-heap /'; do
    sed "$near" "$fx/good-map-direct.log" > "$root/near.log"
    py "$tool" "$root/near.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "malformed BENCH line" "$root/err" && [ ! -s "$root/out" ]; then
        ok "near miss refused: $near"
    else
        bad "near miss $near (rc $rc)"
    fi
done

# A paced log (--gap-us): the caption names the gap, the rows are those of the same log without it.
py "$tool" "$fx/good-gap.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "paced input exits 0" || bad "paced input rc $rc"
head -n 1 "$root/out" | grep -qF ', 100 iterations per case, paced: gap_us=2000 (idle sleep before each iteration).' \
    && ok "paced caption" || bad "paced caption"
py "$tool" "$fx/good-frame.log" > "$root/plain"
grep -q 'gap_us' "$root/plain" && bad "back-to-back output names a gap" || ok "back-to-back output names no gap"
sed 1d "$root/plain" > "$root/plain-rows"; sed 1d "$root/out" > "$root/paced-rows"
cmp -s "$root/plain-rows" "$root/paced-rows" && ok "paced rows unchanged" || bad "paced rows"
for near in 's/gap_us=2000/gap_us=2ms/' 's/gap_us=2000/gap_us=/' 's/gap_us=2000/gap=2000/' \
    's/iterations=100 gap_us=2000/gap_us=2000 iterations=100/'; do
    sed "$near" "$fx/good-gap.log" > "$root/near.log"
    py "$tool" "$root/near.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "malformed header" "$root/err" && [ ! -s "$root/out" ]; then
        ok "near miss refused: $near"
    else
        bad "near miss $near (rc $rc)"
    fi
done

for pair in no-header:"missing PRECOMPOSE-BENCH header" no-end:"missing BENCH-END" \
    duplicate:"duplicate case" zero-covered:"zero covered" non-numeric:"malformed BENCH line" \
    count:"BENCH-END cases=3" order:"ns_min <= ns_median" path:"malformed BENCH line" \
    opt-in-path:"line 3: malformed BENCH line" frame-path:"line 3: malformed BENCH line" \
    map-path:"line 3: malformed BENCH line" gap:"line 1: malformed header"; do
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
