#!/bin/sh
# Self-test for precompose-frame-fit.py. Run: sh scripts/precompose-frame-fit.test.sh
# ALL FIXTURES ARE SYNTHETIC: made-up numbers, not a board run.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/precompose-frame-fit.py
fx=$here/precompose-frame-fit-fixtures
root=$(mktemp -d "${TMPDIR:-.}/precompose-frame-fit-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
# run ARGS...: stdout in $root/out, stderr in $root/err, status in rc
run() { python3 -I "$tool" "$@" >"$root/out" 2>"$root/err"; rc=$?; }
has() { grep -Fxq -e "$2" "$root/out" && ok "$1" || bad "$1"; }
refused() { # name want-rc reason
    if [ "$rc" -eq "$2" ] && grep -q -e "$3" "$root/err" && [ ! -s "$root/out" ]; then
        ok "$1"
    else
        bad "$1 (rc $rc): $(cat "$root/err")"
    fi
}

run --refresh-hz 60 "$fx/good-1.log" "$fx/good-2.log" "$fx/good-3.log"
[ $rc -eq 0 ] && ok "good set exits 0" || bad "good set rc $rc"
has "caption" "Table: precompose-bench one-frame path (refresh, blend, copy) over 3 runs, observed 2026-12-30T10:01:00Z to 2026-12-30T10:03:00Z"
has "mapped row" "| 256x256 | 256x256 | opaque | mapped | 1.020 | 3.162 | 0.510 | 4.692 | 3.92 | 5.741 | 16.667 | yes | yes | 4.590 | +2.22 |"
has "clipped row, neither fits" "| 1920x1080 | 1024x600 | premul25 | mapped | 6.120 | 24.480 | 4.080 | 34.680 | 3.92 | 42.432 | 16.667 | no | no | 34.680 | +0.00 |"
has "heap row, median fits but max does not" "| 1920x1080 | 1024x600 | premul25 | heap | 6.120 | 4.080 | 4.080 | 14.280 | 3.92 | 17.472 | 16.667 | yes | no | 22.440 | -36.36 |"
has "fit line" "Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 256x256; opaque heap: 256x256; premul25 mapped: none; premul25 heap: 1920x1080."
has "inferred line" "Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3."

run --refresh-hz 250 "$fx/good-frame-only-1.log" "$fx/good-frame-only-2.log"
[ $rc -eq 0 ] && ok "frame-only set exits 0" || bad "frame-only set rc $rc"
has "no separate lines: n/a" "| 256x256 | 256x256 | opaque | mapped | 1.000 | 3.100 | 0.500 | 4.600 | 0.00 | 5.520 | 4.000 | no | no | n/a | n/a |"
has "period follows H" "| 256x256 | 256x256 | opaque | heap | 1.000 | 1.500 | 0.500 | 3.000 | 0.00 | 3.600 | 4.000 | yes | yes | n/a | n/a |"

# The mapping and direct lines are accepted and change nothing in the output.
python3 -I "$tool" --refresh-hz 60 "$fx/good-1.log" "$fx/good-2.log" >"$root/plain"
for i in 1 2; do
    {
        grep -v '^BENCH-END' "$fx/good-$i.log"
        for p in map-unmap map-touch map direct direct-heapsrc; do
            echo "BENCH case=256x256-opaque-$p dst=256x256 src=256x256 covered=65536 path=$p ns_min=1 ns_median=2 ns_max=3"
        done
        echo 'BENCH-END cases=31'
    } >"$root/extra-$i"
done
run --refresh-hz 60 "$root/extra-1" "$root/extra-2"
[ $rc -eq 0 ] && cmp -s "$root/plain" "$root/out" && ok "map and direct lines: same output" || bad "map and direct lines (rc $rc): $(cat "$root/err")"
sed 's/path=direct /path=direct-copy /' "$root/extra-1" >"$root/near"
run --refresh-hz 60 "$root/near" "$root/near"; refused "unknown direct path" 1 'unknown path direct-copy'

# shadow-frame-copysrc: five lines, one more column, its total and fit beside the other two.
c1=$fx/good-copysrc-1.log; c2=$fx/good-copysrc-2.log
run --refresh-hz 250 "$c1" "$c2"
[ $rc -eq 0 ] && ok "copysrc set exits 0" || bad "copysrc set rc $rc: $(cat "$root/err")"
has "copysrc caption" "Table: precompose-bench one-frame path (refresh, source, blend, copy) over 2 runs, observed 2026-12-30T11:00:00Z to 2026-12-30T11:01:00Z"
has "copysrc header" "| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |"
has "copysrc row" "| 256x256 | 256x256 | opaque | copysrc | 1.020 | 0.816 | 1.530 | 0.510 | 3.978 | 3.92 | 4.867 | 4.000 | yes | no | n/a | n/a |"
has "mapped row beside copysrc" "| 256x256 | 256x256 | opaque | mapped | 1.020 | n/a | 3.162 | 0.510 | 4.692 | 3.92 | 5.741 | 4.000 | no | no | n/a | n/a |"
has "copysrc fit line" "Sizes whose median total fits the frame period 4.000 ms (250 Hz), by size asked for: opaque mapped: none; opaque heap: 256x256; opaque copysrc: 256x256."
awk '/^\|/ { if (n && NF != n) exit 1; n = NF }' FS='|' "$root/out" && ok "copysrc table is even" || bad "copysrc table is even"
# Without its lines the same logs give the table without the column.
for i in 1 2; do sed '/copysrc/d;s/cases=13/cases=8/' "$fx/good-copysrc-$i.log" >"$root/without-$i"; done
run --refresh-hz 250 "$root/without-1" "$root/without-2"
[ $rc -eq 0 ] && ! grep -q 'copysrc\|shadow-frame source' "$root/out" && ok "no copysrc lines, no column" || bad "no copysrc lines, no column"
# The path alone, and a case without its overlay copy.
for i in 1 2; do sed '/^BENCH case/{/copysrc/!d;};s/cases=13/cases=5/' "$fx/good-copysrc-$i.log" >"$root/only-$i"; done
run --refresh-hz 250 "$root/only-1" "$root/only-2"
[ $rc -eq 0 ] && grep -q 'asked for: opaque copysrc: 256x256\.$' "$root/out" && ok "copysrc alone" || bad "copysrc alone (rc $rc)"
sed '/path=shadow-frame-copysrc-source /d;s/cases=13/cases=12/' "$c1" >"$root/nosource"
run --refresh-hz 60 "$root/nosource" "$root/nosource"
refused "copysrc without the overlay copy" 1 'copysrc-source is missing: .* as refresh, source, blend, copy and total'

# Paced logs (--gap-us): the caption and the fit line name the gap, nothing else changes.
for i in 1 2; do sed '1s/$/ gap_us=2000/' "$fx/good-$i.log" >"$root/gap-$i"; done
run --refresh-hz 60 "$root/gap-1" "$root/gap-2"
[ $rc -eq 0 ] && ok "paced set exits 0" || bad "paced set rc $rc: $(cat "$root/err")"
has "paced caption" "Table: precompose-bench one-frame path (refresh, blend, copy) over 2 runs, observed 2026-12-30T10:01:00Z to 2026-12-30T10:02:00Z, paced: gap_us=2000 (idle sleep before each iteration)"
grep -q '^Sizes whose median total fits .* by size asked for, gap_us=2000: ' "$root/out" && ok "paced fit line" || bad "paced fit line"
sed 's/, paced: gap_us=2000 (idle sleep before each iteration)$//; s/, gap_us=2000: /: /' "$root/out" >"$root/unlabelled"
cmp -s "$root/plain" "$root/unlabelled" && ok "paced rows unchanged" || bad "paced rows"

# The output satisfies the bench page checker's shadow-frame rule, with and without shadow-frame-copysrc.
page=$root/precompose-bench-synthetic-2026-12-30.md
for set in good good-copysrc; do
run --refresh-hz 60 "$fx/$set-1.log" "$fx/$set-2.log"
{
    printf '# Synthetic bench, 2026-12-30\n\n'
    printf 'observed 2026-12-30, inferred, not measured. Never counts toward M1, M2 or M3: never counts toward M1, M2 or M3.\n'
    printf 'governor not measured\ntemperature not measured\nmapping attribute not measured\n\n'
    sed 's/^Table: precompose-bench one-frame path ([a-z, ]*)/Table 1: one-frame blend/; s/over 2 runs, observed .*/over 2 runs, observed 2026-12-30./' "$root/out"
} >"$page"
out=$(sh "$here/check-precompose-page.sh" "$page") && ok "$set output passes check-precompose-page.sh" || bad "page check of $set: $out"
done

# Refused logs: exit 1, a reason, nothing on stdout.
g=$fx/good-frame-only-1.log
# variant NAME SED-SCRIPT: an edited copy of the good log in $root/NAME
variant() { sed "$2" "$g" >"$root/$1"; }
run --refresh-hz 60 "$fx/no-frame.log" "$fx/no-frame.log"; refused "no one-frame lines" 1 'no one-frame lines'
run --refresh-hz 60 "$fx/bad-path.log" "$fx/bad-path.log"; refused "unknown path" 1 'unknown path shadow-frame-cpy'
run --refresh-hz 60 "$fx/bad-missing-part.log" "$fx/bad-missing-part.log"; refused "missing part" 1 'shadow-frame-copy is missing'
variant soc 's/soc=synthetic/soc=other/'
run --refresh-hz 60 "$g" "$root/soc"; refused "soc differs" 1 'soc=other differs'
variant iter 's/iterations=100/iterations=50/'
run --refresh-hz 60 "$g" "$root/iter"; refused "iterations differ" 1 'iterations=50 differs'
variant gap '1s/$/ gap_us=2000/'
run --refresh-hz 60 "$g" "$root/gap"; refused "back to back and paced" 1 'has gap_us=2000 but .* has no gap_us (back to back)'
variant gap5 '1s/$/ gap_us=5000/'
run --refresh-hz 60 "$root/gap" "$root/gap5"; refused "gaps differ" 1 'has gap_us=5000 but .* has gap_us=2000'
variant gap0 '1s/$/ gap_us=0/'
run --refresh-hz 60 "$root/gap0" "$root/gap0"; refused "gap of 0 in the header" 1 'malformed header'
variant cov '2s/covered=65536/covered=65535/'
run --refresh-hz 60 "$g" "$root/cov"; refused "covered differs" 1 'covered pixels of .* differ'
variant dst 's/dst=256x256/dst=256x200/'
run --refresh-hz 60 "$g" "$root/dst"; refused "dst differs between runs" 1 'dst of .* differ'
variant dstone '2s/dst=256x256/dst=256x200/'
run --refresh-hz 60 "$root/dstone" "$root/dstone"; refused "dst differs inside a case" 1 'disagree on dst'
variant set '/heapsrc/d;s/cases=8/cases=4/'
run --refresh-hz 60 "$g" "$root/set"; refused "case sets differ" 1 'appears in only one'
variant name '2s/case=256x256-opaque-/case=full-/'
run --refresh-hz 60 "$g" "$root/name"; refused "case name of a one-frame line" 1 'is not <W>x<H>-<kind>-'
variant count 's/cases=8/cases=9/'
run --refresh-hz 60 "$g" "$root/count"; refused "case count" 1 'cases=9 but 8'
variant noend '/BENCH-END/d'
run --refresh-hz 60 "$g" "$root/noend"; refused "no end line" 1 'missing BENCH-END'
variant order '2s/ns_median=1000000/ns_median=1/'
run --refresh-hz 60 "$g" "$root/order"; refused "min above median" 1 'ns_min <= ns_median'
variant dup '2p;s/cases=8/cases=9/'
run --refresh-hz 60 "$g" "$root/dup"; refused "duplicate line" 1 'duplicate case'
variant junk '1a junk'
run --refresh-hz 60 "$g" "$root/junk"; refused "unrecognised line" 1 'unrecognised line'

# Usage and read errors: exit 2.
for args in "" "--refresh-hz 60" "--refresh-hz 60 $g" "$g $g" "--refresh-hz 0 $g $g" \
    "--refresh-hz nan $g $g" "--refresh-hz -60 $g $g" "--refresh-hz x $g $g" "--refresh-hz 60 $g $g --verbose"; do
    # shellcheck disable=SC2086
    run $args
    refused "usage: '${args%% /*}' ($rc)" 2 'usage'
done
run --refresh-hz 60 "$g" "$root/nonexistent"; refused "missing file exits 2" 2 'nonexistent'

[ $fail -eq 0 ] && echo "all passed" || echo "FAILED"
exit $fail
