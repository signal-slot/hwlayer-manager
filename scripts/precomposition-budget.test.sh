#!/bin/sh
# Self-test for precomposition-budget.py. Run: sh scripts/precomposition-budget.test.sh
# Apart from the rows marked "page", ALL NUMBERS ARE SYNTHETIC.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/precomposition-budget.py
root=$(mktemp -d "${TMPDIR:-.}/precomposition-budget-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# v VALUE [UNIT]: an inferred term.
v() { printf '{"value": %s, "unit": "%s", "tag": "inferred"}' "$1" "${2:-ms}"; }
# obs VALUE DATE: an observed term in ms.
obs() { printf '{"value": %s, "unit": "ms", "tag": "observed", "date": "%s"}' "$1" "$2"; }
src() { printf '{"value": %s, "unit": "ms", "tag": "read from source"}' "$1"; }
NM='"not measured"'
# scen NAME PRODUCER ONE_CPU TERMS: one scenario in $root/in.json
scen() {
    printf '{"scenarios": [{"name": "%s", "producer": "%s", "one_cpu": %s, "terms": {%s}}]}\n' \
        "$1" "$2" "$3" "$4" >"$root/in.json"
}
run() { python3 -I "$tool" "$@" >"$root/out" 2>"$root/err"; rc=$?; }
# cell ROWNAME COLUMN: the text of that column in that row of $root/out.
cell() {
    awk -F' [|] ' -v n="$1" -v c="$2" '
        { sub(/^[|] /, ""); sub(/ [|]$/, "") }
        $1 == "scenario" { for (i = 1; i <= NF; i++) if ($i == c) k = i }
        $1 == n && k { print $k }' "$root/out"
}
is() { # test-name row column want
    got=$(cell "$2" "$3")
    [ "$got" = "$4" ] && ok "$1" || bad "$1: got '$got', want '$4'"
}
refused() { # name want-rc reason
    if [ "$rc" -eq "$2" ] && grep -q -e "$3" "$root/err" && [ ! -s "$root/out" ]; then
        ok "$1"
    else
        bad "$1 (rc $rc): $(cat "$root/err")"
    fi
}

# Full terms, producer redraws the released buffer: r = d + p.
full="\"T\": $(obs 16 2026-01-02), \"t_blend\": $(obs 5 2026-01-01), \"g\": $(src 1), \"d\": $(src 0.5), \"p\": $(src 3), \"e\": $(src 0.25), \"m_pre\": $(src 0.25), \"m_post\": $(src 0.5), \"c\": $(src 0.5)"
scen full released true "$full"
run "$root/in.json"
[ $rc -eq 0 ] && ok "full terms exit 0" || bad "full terms rc $rc: $(cat "$root/err")"
is "full: latch" full "latch condition" "left 10.000; margin 5.000; fits"
is "full: one CPU" full "one-CPU condition" "left 11.500; margin 6.500; fits"
is "full: time left is the smaller" full "time left for the blend" "10.000"
is "full: margin" full margin "5.000"
is "full: verdict" full verdict "fits"
is "full: weakest tag" full "tag (weakest input)" "read from source"
is "full: nothing missing" full "not measured" "none"
is "full: released has no r" full r "n/a"

# All observed: the dates are kept.
allobs="\"T\": $(obs 16 2026-01-02), \"t_blend\": $(obs 16 2026-01-01)"
for t in g d p e m_pre m_post c; do
    allobs="$allobs, \"$t\": $(obs 0 2026-01-01)"
done
scen allobs released true "$allobs"
run "$root/in.json"
is "observed tag with dates" allobs "tag (weakest input)" "observed 2026-01-01, 2026-01-02"
is "equality fits" allobs verdict "fits"

# One missing term: upper bound, named, no fits.
scen missing released true "$(echo "$full" | sed 's/"g": {[^}]*}/"g": "not measured"/')"
run "$root/in.json"
is "missing: bound" missing "time left for the blend" "upper bound 11.000"
is "missing: margin bound" missing margin "upper bound 6.000"
is "missing: no verdict" missing verdict "no verdict"
is "missing: named" missing "not measured" "g"
is "missing: term cell" missing g "not measured"
is "missing: complete condition says no fits either" missing "one-CPU condition" \
    "left upper bound 11.500; margin upper bound 6.500; no verdict"
grep -Eq '(;|[|]) fits' "$root/out" && bad "missing: no fits anywhere" || ok "missing: no fits anywhere"

# Ranges: worst and best case; producer draws in advance.
range='{"min": 2, "max": 9, "unit": "ms", "tag": "inferred"}'
adv="\"T\": $(v 16), \"t_blend\": $range, \"g\": $(v 1), \"d\": $(v 1), \"r\": $range, \"p\": $(v 3), \"e\": $(v 0), \"m_pre\": $(v 0), \"m_post\": $(v 0), \"c\": $(v 0)"
scen adv advance true "$adv"
run "$root/in.json"
is "range: term cell" adv r "2.000 to 9.000"
is "advance: max(d, r)" adv "latch condition" "left worst 6.000, best 13.000; margin worst -3.000, best 11.000; depends on the range"
is "range: overall" adv "time left for the blend" "worst 6.000, best 13.000"
is "range: verdict" adv verdict "depends on the range"
is "range: weakest tag" adv "tag (weakest input)" "inferred"

# r below d: d decides. Not one CPU: p is not needed and condition 2 is n/a.
scen other advance false "\"T\": $(v 16), \"t_blend\": $(v 5), \"g\": $(v 1), \"d\": $(v 4), \"r\": $(v 1), \"e\": $(v 0), \"m_pre\": $(v 0), \"m_post\": $(v 0), \"c\": $(v 0)"
run "$root/in.json"
is "advance: d above r" other "time left for the blend" "11.000"
is "advance, other core: no condition 2" other "one-CPU condition" "n/a (not one CPU)"
is "advance, other core: p unused" other p "n/a"

# max(d, r) with one side missing still subtracts the known one.
scen halfmax advance false "\"T\": $(v 16), \"t_blend\": $(v 5), \"g\": $(v 1), \"d\": $NM, \"r\": $(v 4), \"e\": $(v 0), \"m_pre\": $(v 0), \"m_post\": $(v 0), \"c\": $(v 0)"
run "$root/in.json"
is "advance: known side of max" halfmax "time left for the blend" "upper bound 11.000"

# Known terms already exceed the period, although t_blend alone does not.
scen over released true "\"T\": $(v 16), \"t_blend\": $(v 10), \"g\": $NM, \"d\": $NM, \"p\": $(v 7), \"e\": $NM, \"m_pre\": $NM, \"m_post\": $NM, \"c\": $NM"
run "$root/in.json"
is "over: does not fit" over verdict "does not fit"
is "over: bound" over margin "upper bound -1.000"

# t_blend missing: no margin; still 'does not fit' when the rest exceeds T.
scen noblend released true "\"T\": $(v 16), \"t_blend\": $NM, \"g\": $(v 1), \"d\": $NM, \"p\": $(v 17), \"e\": $NM, \"m_pre\": $NM, \"m_post\": $NM, \"c\": $NM"
run "$root/in.json"
is "no t_blend: does not fit" noblend verdict "does not fit"
is "no t_blend: no margin" noblend margin "n/a"

# T missing: nothing to bound.
scen noT released true "\"T\": $NM, \"t_blend\": $(v 5), \"g\": $NM, \"d\": $NM, \"p\": $NM, \"e\": $NM, \"m_pre\": $NM, \"m_post\": $NM, \"c\": $NM"
run "$root/in.json"
is "no T: n/a" noT "time left for the blend" "n/a"
is "no T: no verdict" noT verdict "no verdict"

# Mixed units: 16 ms - 500 us - 250000 ns - 93.7 us = 15.1563 ms.
scen units released true "\"T\": $(v 16), \"t_blend\": $(v 5000 us), \"g\": $(v 500 us), \"d\": $(v 250000 ns), \"p\": $(v 0), \"e\": $(v 93.7 us), \"m_pre\": $(v 0 ns), \"m_post\": $(v 0), \"c\": $(v 1 ns)"
run "$root/in.json"
is "mixed units: left" units "time left for the blend" "15.156299"
is "mixed units: margin" units margin "10.156299"

# An upper bound is rounded up, never down.
scen ceil released true "\"T\": $(v 16), \"t_blend\": $(v 1), \"g\": $(v 0.0004 ns), \"d\": $NM, \"p\": $NM, \"e\": $NM, \"m_pre\": $NM, \"m_post\": $NM, \"c\": $NM"
run "$root/in.json"
is "bound rounds up" ceil "time left for the blend" "upper bound 16.000"

# Page rows (docs/precomposition-latch-budget.md section 4). Every open term is
# not measured, so the margin's upper bound is the page's "left".
page() { # name T T-date t_blend
    printf '{"name": "%s", "producer": "released", "one_cpu": true, "terms": {"T": %s, "t_blend": %s, "g": %s, "d": %s, "p": %s, "e": %s, "m_pre": %s, "m_post": %s, "c": %s}}' \
        "$1" "$(obs "$2" "$3")" "$(obs "$4" 2026-12-30)" \
        "$NM" "$NM" "$NM" "$NM" "$NM" "$NM" "$NM"
}
printf '{"scenarios": [%s, %s, %s]}\n' \
    "$(page pi5-mapped 16.667 2026-11-29 98.113)" \
    "$(page x2-mapped 16.667 2026-12-24 122.012)" \
    "$(page pi5-one-frame-heap 16.667 2026-11-29 6.031)" >"$root/in.json"
run "$root/in.json"
# page: -81.4, -105.3, 10.6
is "page: Pi 5 mapped" pi5-mapped margin "upper bound -81.446"
is "page: Pi 5 mapped verdict" pi5-mapped verdict "does not fit"
is "page: X2 mapped" x2-mapped margin "upper bound -105.345"
is "page: Pi 5 one frame, heap" pi5-one-frame-heap margin "upper bound 10.636"
is "page: heap gets no fits" pi5-one-frame-heap verdict "no verdict"

# The committed example, and two files at once.
run "$here/precomposition-budget-example.json" "$root/in.json"
[ $rc -eq 0 ] && ok "example exits 0" || bad "example rc $rc: $(cat "$root/err")"
is "example: RT1170" "RT1170 cm7, RK055 panel" "time left for the blend" \
    "upper bound worst 16.035, best 17.041"
[ "$(grep -c '^|' "$root/out")" -eq 7 ] && ok "one row per scenario" || bad "row count"

# A pipe in a name stays inside its cell.
scen 'a|b' released true "$full"
run "$root/in.json"
grep -Fq '| a\|b |' "$root/out" && ok "pipe escaped" || bad "pipe escaped"

# Refused inputs.
scen x released true "$(echo "$full" | sed 's/, "c": {[^}]*}//')"
run "$root/in.json"
refused "absent term" 1 'term(s) c absent'
scen x advance true "$full"
run "$root/in.json"
refused "advance without r" 1 'term(s) r absent'
scen x released true "$full, \"r\": $(v 1)"
run "$root/in.json"
refused "r with released" 1 'do not give r'
scen x released true "$full, \"m\": $(v 1)"
run "$root/in.json"
refused "unknown term" 1 'unknown term'
scen x released true "$full, \"c\": $(v 1)"
run "$root/in.json"
refused "duplicate term" 1 'duplicate key'
for bad_c in "$(v -1)" "$(v 1 s)" '{"value": 1, "unit": "ms", "tag": "observed"}' \
    '{"value": 1, "unit": "ms", "tag": "observed", "date": "2026-13-01"}' \
    '{"value": 1, "unit": "ms", "tag": "guess"}' '{"value": 1, "unit": "ms"}' \
    '{"min": 2, "max": 1, "unit": "ms", "tag": "inferred"}' "$(v NaN)" \
    "$(v true)" "$(v '"1"')" "$(v 1e999999999)" '0'; do
    scen x released true "$(echo "$full" | sed 's/, "c": {[^}]*}//'), \"c\": $bad_c"
    run "$root/in.json"
    refused "bad term $bad_c" 1 'precomposition-budget'
done
scen x released true "$(echo "$full" | sed "s/\"T\": {[^}]*}/\"T\": $(v 0)/")"
run "$root/in.json"
refused "zero period" 1 'T must be above 0'
printf '{"scenarios": []}\n' >"$root/in.json"
run "$root/in.json"
refused "no scenarios" 1 'at least one'
echo 'not json' >"$root/in.json"
run "$root/in.json"
refused "not JSON" 1 'not JSON'
run "$root/absent.json"
refused "unreadable file" 2 'absent.json'
run
refused "no arguments" 2 'usage'

[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
