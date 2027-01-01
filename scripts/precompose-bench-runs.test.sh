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

# The opt-in one-frame path with the overlay copied to heap first: shadow-frame-copysrc's five lines.
py "$tool" "$fx/good-copysrc-1.log" "$fx/good-copysrc-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "copysrc set exits 0" || bad "copysrc set rc $rc"
for row in "-refresh 3.060 3.000-3.120 1.48" "-source 5.100 5.000-5.200 2.46" "-blend 1.020 1.000-1.040 0.49" \
    "-copy 4.080 4.000-4.160 1.97" "total 14.280 14.000-14.560 6.89"; do
    set -- $row
    p=shadow-frame-copysrc$1; [ "$1" = total ] && p=shadow-frame-copysrc
    grep -qF "| full | $p | 2073600 | 2 | $2 | $3 | 3.92 | $4 | n/a | n/a |" "$root/out" \
        && ok "$p row" || bad "$p row"
done
grep -q '^Verdict: OK, 2 runs, 1 cases$' "$root/out" && ok "copysrc verdict" || bad "copysrc verdict"
sed 's/path=shadow-frame-copysrc-source /path=shadow-frame-source /' "$fx/good-copysrc-2.log" > "$root/near.log"
py "$tool" "$fx/good-copysrc-1.log" "$root/near.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$root/out" ] && grep -q 'unknown path shadow-frame-source' "$root/err" \
    && ok "copysrc near miss refused" || bad "copysrc near miss (rc $rc)"

# The opt-in mapping and direct paths: map's three lines, direct and direct-heapsrc.
py "$tool" "$fx/good-map-direct-1.log" "$fx/good-map-direct-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "map and direct set exits 0" || bad "map and direct set rc $rc"
for row in "map-unmap 0.041 0.040-0.042 0.02" "map-touch 0.061 0.060-0.062 0.03" "map 0.102 0.100-0.104 0.05" \
    "direct 4.080 4.000-4.160 1.97" "direct-heapsrc 1.020 1.000-1.040 0.49"; do
    set -- $row
    grep -qF "| full | $1 | 2073600 | 2 | $2 | $3 | 3.92 | $4 | n/a | n/a |" "$root/out" \
        && ok "$1 row" || bad "$1 row"
done
grep -q '^Verdict: OK, 2 runs, 1 cases$' "$root/out" && ok "map and direct verdict" || bad "map and direct verdict"

# Paced logs (--gap-us): the caption names the gap, the rows are those without it.
py "$tool" "$fx/good-gap-1.log" "$fx/good-gap-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "paced set exits 0" || bad "paced set rc $rc"
head -n 1 "$root/out" | grep -q '^Table: .* over 2 runs, observed .*Z, paced: gap_us=2000 (idle sleep before each iteration)$' \
    && ok "paced caption" || bad "paced caption"
py "$tool" "$fx/good-frame-1.log" "$fx/good-frame-2.log" > "$root/plain"
grep -q 'gap_us' "$root/plain" && bad "back-to-back output names a gap" || ok "back-to-back output names no gap"
sed 1d "$root/plain" > "$root/plain-rows"; sed 1d "$root/out" > "$root/paced-rows"
cmp -s "$root/plain-rows" "$root/paced-rows" && ok "paced rows unchanged" || bad "paced rows"
# A paced and a back-to-back log are not one set, in either order.
py "$tool" "$fx/good-gap-1.log" "$fx/good-frame-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$root/out" ] && grep -q 'has no gap_us (back to back) but .* has gap_us=2000' "$root/err" \
    && ok "paced then back-to-back refused" || bad "paced then back-to-back (rc $rc)"
py "$tool" "$fx/good-frame-1.log" "$fx/good-gap-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$root/out" ] && grep -q 'has gap_us=2000 but .* has no gap_us' "$root/err" \
    && ok "back-to-back then paced refused" || bad "back-to-back then paced (rc $rc)"

for pair in mismatch:"differs from" missing:"appears in only one" path:"unknown path" malformed:"malformed BENCH line" \
    opt-in-path:"unknown path shadow-refresh-read" frame-path:"unknown path shadow-frame-heap" \
    map-path:"unknown path direct-heap" gap:"has gap_us=5000 but .* has gap_us=2000"; do
    n=${pair%%:*}; why=${pair#*:}
    py "$tool" "$fx/bad-$n-a.log" "$fx/bad-$n-b.log" > "$root/out" 2> "$root/err"; rc=$?
    if [ $rc -eq 1 ] && grep -q "$why" "$root/err" && [ ! -s "$root/out" ]; then
        ok "bad-$n refused: $why"
    else
        bad "bad-$n (rc $rc)"
    fi
done
# --pair-cases: case names as the harness prints them, with the path at the end.
py "$tool" "$fx/good-suffixed-1.log" "$fx/good-suffixed-2.log" > "$root/plain" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "suffixed set exits 0 without the flag" || bad "suffixed set rc $rc"
[ "$(grep -c '^| 64x64-.*| n/a | n/a |$' "$root/plain")" -eq 10 ] && ok "no ratios without the flag" || bad "ratios without the flag"
py "$tool" --pair-cases "$fx/good-suffixed-1.log" "$fx/good-suffixed-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && ok "suffixed set exits 0 with the flag" || bad "paired set rc $rc"
# opaque has every partner; premul100 has no shadow row; premul25 has no blend+sync row.
for row in "opaque-blend+sync blend+sync 0.50 0.25" "opaque-heap heap 0.50 0.25" \
    "opaque-shadow-blend shadow-blend 0.50 0.25" "opaque-shadow-copy shadow-copy 0.50 0.25" \
    "opaque-shadow shadow 0.50 0.25" "premul100-blend+sync blend+sync n/a 0.20" "premul100-heap heap n/a 0.20" \
    "premul25-heap heap n/a n/a" "premul25-shadow shadow n/a n/a"; do
    set -- $row
    grep -F "| 64x64-$1 | $2 |" "$root/out" | grep -qF "| $3 | $4 |" && ok "paired $1 row" || bad "paired $1 row"
done
grep -q '^Verdict: OK, 2 runs, 10 cases$' "$root/out" && ok "paired verdict" || bad "paired verdict"
# Only the two ratio columns may differ.
sed 's/ [^|]* | [^|]* |$//' "$root/plain" > "$root/plain-cut"; sed 's/ [^|]* | [^|]* |$//' "$root/out" > "$root/paired-cut"
cmp -s "$root/plain-cut" "$root/paired-cut" && ok "flag changes only the ratios" || bad "flag changes more than the ratios"
py "$tool" "$fx/good-suffixed-1.log" "$fx/good-suffixed-2.log" --pair-cases > "$root/last" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && cmp -s "$root/out" "$root/last" && ok "flag after the logs" || bad "flag after the logs (rc $rc)"
# A name without the suffix is its own key, so shared-name logs print as before.
py "$tool" "$fx/good-shadow-1.log" "$fx/good-shadow-2.log" > "$root/plain"
py "$tool" --pair-cases "$fx/good-shadow-1.log" "$fx/good-shadow-2.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 0 ] && cmp -s "$root/plain" "$root/out" && ok "shared names unchanged by the flag" || bad "shared names (rc $rc)"
# Two rows with one pairing key and path: refused with the flag only.
py "$tool" --pair-cases "$fx/bad-duplicate-key-a.log" "$fx/bad-duplicate-key-b.log" > "$root/out" 2> "$root/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$root/out" ] && grep -q 'duplicate pairing key 64x64-opaque path shadow' "$root/err" \
    && ok "duplicate key refused" || bad "duplicate key (rc $rc)"
py "$tool" "$fx/bad-duplicate-key-a.log" "$fx/bad-duplicate-key-b.log" > /dev/null 2>&1; [ $? -eq 0 ] \
    && ok "duplicate key accepted without the flag" || bad "duplicate key without the flag"

for flag in --pair --pair-cases=1 -p --help; do
    py "$tool" "$flag" "$fx/good-suffixed-1.log" "$fx/good-suffixed-2.log" > "$root/out" 2> "$root/err"; rc=$?
    [ $rc -eq 2 ] && [ ! -s "$root/out" ] && grep -q '^usage: ' "$root/err" \
        && ok "unknown flag $flag exits 2" || bad "unknown flag $flag (rc $rc)"
done
py "$tool" --pair-cases "$fx/good-suffixed-1.log" > /dev/null 2>&1; [ $? -eq 2 ] && ok "flag with one log exits 2" || bad "flag with one log"

py "$tool" "$fx/good-1.log" > /dev/null 2>&1; [ $? -eq 2 ] && ok "one log exits 2" || bad "one log"
py "$tool" > /dev/null 2>&1; [ $? -eq 2 ] && ok "usage exits 2" || bad "usage"
py "$tool" "$fx/good-1.log" "$root/nonexistent" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing file exits 2" || bad "missing file"

[ $fail -eq 0 ] && echo "all passed" || echo "FAILED"
exit $fail
