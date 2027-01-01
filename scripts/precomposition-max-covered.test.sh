#!/bin/sh
# Self-test for precomposition-max-covered.py.
# Run: sh scripts/precomposition-max-covered.test.sh
# Apart from the committed example, ALL NUMBERS ARE SYNTHETIC.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/precomposition-max-covered.py
budget=$here/precomposition-budget.py
root=$(mktemp -d "${TMPDIR:-.}/precomposition-max-covered-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# v VALUE [UNIT]: an inferred term. r MIN MAX [UNIT]: an inferred range.
v() { printf '{"value": %s, "unit": "%s", "tag": "inferred"}' "$1" "${2:-ms}"; }
r() { printf '{"min": %s, "max": %s, "unit": "%s", "tag": "inferred"}' "$1" "$2" "${3:-ms}"; }
obs() { printf '{"value": %s, "unit": "ms", "tag": "observed", "date": "%s"}' "$1" "$2"; }
NM='"not measured"'
# scen NAME PRODUCER ONE_CPU TERMS COST [FRAME]: one scenario in $root/in.json
frame='{"width": 1000, "height": 1000}'
scen() {
    printf '{"scenarios": [{"name": "%s", "producer": "%s", "one_cpu": %s, "frame": %s, "cost": {%s}, "terms": {%s}}]}\n' \
        "$1" "$2" "$3" "${6:-$frame}" "$5" "$4" >"$root/in.json"
}
run() { python3 -I "$tool" "$@" >"$root/out" 2>"$root/err"; rc=$?; }
# cell FILE ROWNAME COLUMN: the text of that column in that row.
cell() {
    awk -F' [|] ' -v n="$2" -v c="$3" '
        { sub(/^[|] /, ""); sub(/ [|]$/, "") }
        $1 == "scenario" { for (i = 1; i <= NF; i++) if ($i == c) k = i }
        $1 == n && k { print $k }' "$1"
}
is() { # test-name row column want
    got=$(cell "$root/out" "$2" "$3")
    [ "$got" = "$4" ] && ok "$1" || bad "$1: got '$got', want '$4'"
}
refused() { # name want-rc reason
    if [ "$rc" -eq "$2" ] && grep -q -e "$3" "$root/err" && [ ! -s "$root/out" ]; then
        ok "$1"
    else
        bad "$1 (rc $rc): $(cat "$root/err")"
    fi
}
W='covered pixels, worst case'
B='covered pixels, best case'
TL='time left for the blend (ms)'

# verdict NAME PRODUCER ONE_CPU TERMS T_BLEND_NS: the budget script's verdict.
verdict() {
    printf '{"scenarios": [{"name": "%s", "producer": "%s", "one_cpu": %s, "terms": {%s, "t_blend": %s}}]}\n' \
        "$1" "$2" "$3" "$4" "$(v "$5" ns)" >"$root/budget.json"
    python3 -I "$budget" "$root/budget.json" >"$root/budget.out" || return 1
    cell "$root/budget.out" "$1" verdict
}
# edge NAME PRODUCER ONE_CPU TERMS FIXED_NS PIXEL_NS: the printed worst-case
# area, fed back to the budget script, fits; one pixel more does not.
edge() {
    n=$(cell "$root/out" "$1" "$W")
    case $n in ''|*[!0-9]*) bad "$1: edge: no count, got '$n'"; return ;; esac
    t=$(python3 -I -c 'import sys; from decimal import Decimal as D
f, p, n = map(D, sys.argv[1:]); print(f + n * p, f + (n + 1) * p)' "$5" "$6" "$n")
    at=$(verdict "$1" "$2" "$3" "$4" "${t% *}")
    over=$(verdict "$1" "$2" "$3" "$4" "${t#* }")
    [ "$at" = fits ] && ok "$1: $n pixels fit" || bad "$1: $n pixels: '$at'"
    case $over in
    'does not fit'|'depends on the range') ok "$1: one pixel more does not" ;;
    *) bad "$1: one pixel more: '$over'" ;;
    esac
}

# All terms known. Released, one CPU: latch leaves 16 - 1 - 0.5 - 3 - 1 = 10.5
# ms, one-CPU 16 - 3 - 1 = 12; the smaller counts. 10.5 ms / 7 ns = 1500000.
known="\"T\": $(v 16), \"g\": $(v 1), \"d\": $(v 0.5), \"p\": $(v 3), \"e\": $(v 0.25), \"m_pre\": $(v 0.25), \"m_post\": $(v 0.25), \"c\": $(v 0.25)"
scen known released true "$known" "\"per_pixel\": $(v 7 ns)"
run "$root/in.json"
[ $rc -eq 0 ] && ok "known exits 0" || bad "known rc $rc: $(cat "$root/err")"
is "known: time left" known "$TL" "10.500"
is "known: worst" known "$W" "1500000"
is "known: best" known "$B" "1500000"
is "known: share" known "share of frame, worst case" "150.0%"
is "known: tag" known "tag (weakest input)" "inferred"
is "known: nothing missing" known "not measured" "none"
is "known: no fixed cost" known "fixed cost per call (ms)" "none given"
edge known released true "$known" 0 7

# A fixed cost, and a quotient that is not whole: (10500000 - 1000) / 13.
scen fixed released true "$known" "\"per_pixel\": $(v 13 ns), \"per_call\": $(v 1 us)"
run "$root/in.json"
is "fixed: worst, rounded down" fixed "$W" "807615"
is "fixed: share rounded down" fixed "share of frame, worst case" "80.7%"
edge fixed released true "$known" 1000 13

# The one-CPU condition binds: advance, latch 16 - 1 - 2 = 13, one CPU 16 - 9 = 7.
adv="\"T\": $(v 16), \"g\": $(v 1), \"d\": $(v 1), \"r\": $(v 2), \"p\": $(v 9), \"e\": $(v 0), \"m_pre\": $(v 0), \"m_post\": $(v 0), \"c\": $(v 0)"
scen onecpu advance true "$adv" "\"per_pixel\": $(v 10 ns)"
run "$root/in.json"
is "one CPU binds" onecpu "$W" "700000"
edge onecpu advance true "$adv" 0 10

# Ranges in the terms and the costs: worst 16 - 3 = 13 ms, (13000000 - 2000)/20;
# best 17 - 1 = 16 ms, (16000000 - 1000)/10.
range="\"T\": $(r 16 17), \"g\": $(r 1 3), \"d\": $(v 0), \"p\": $(v 0), \"e\": $(v 0), \"m_pre\": $(v 0), \"m_post\": $(v 0), \"c\": $(v 0)"
scen range released true "$range" "\"per_pixel\": $(r 10 20 ns), \"per_call\": $(r 1 2 us)"
run "$root/in.json"
is "range: time left" range "$TL" "worst 13.000, best 16.000"
is "range: cost" range "cost per covered pixel (ns)" "10 to 20"
is "range: worst" range "$W" "649900"
is "range: best" range "$B" "1599900"
is "range: share best" range "share of frame, best case" "159.9%"
edge range released true "$range" 2000 20

# Weakest tag is over terms and costs, with dates.
allobs="\"T\": $(obs 16 2026-01-02)"
for t in g d p e m_pre m_post c; do
    allobs="$allobs, \"$t\": $(obs 0 2026-01-01)"
done
scen allobs released true "$allobs" '"per_pixel": {"value": 16, "unit": "ns", "tag": "observed", "date": "2026-01-03"}'
run "$root/in.json"
is "observed dates" allobs "tag (weakest input)" "observed 2026-01-01, 2026-01-02, 2026-01-03"
scen weak released true "$allobs" "\"per_pixel\": $(v 16 ns)"
run "$root/in.json"
is "cost tag is the weakest" weak "tag (weakest input)" "inferred"

# A term not measured: upper bound everywhere, named; 11.5 ms / 7 ns.
scen missing released true "$(echo "$known" | sed 's/"g": {[^}]*}/"g": "not measured"/')" "\"per_pixel\": $(v 7 ns)"
run "$root/in.json"
is "missing: time" missing "$TL" "upper bound 11.500"
is "missing: worst" missing "$W" "upper bound 1642857"
is "missing: best" missing "$B" "upper bound 1642857"
is "missing: share rounded up" missing "share of frame, worst case" "upper bound 164.3%"
is "missing: named" missing "not measured" "g"
grep -q 'fits' "$root/out" && bad "missing: nothing says fits" || ok "missing: nothing says fits"

scen nocall released true "$known" "\"per_pixel\": $(v 7 ns), \"per_call\": $NM"
run "$root/in.json"
is "per_call not measured: bound" nocall "$W" "upper bound 1500000"
is "per_call not measured: named" nocall "not measured" "per_call"
scen nopixel released true "$known" "\"per_pixel\": $NM"
run "$root/in.json"
is "per_pixel not measured: no count" nopixel "$W" "n/a"
is "per_pixel not measured: named" nopixel "not measured" "per_pixel"
scen noT released true "$(echo "$known" | sed 's/"T": {[^}]*}/"T": "not measured"/')" "\"per_pixel\": $(v 7 ns)"
run "$root/in.json"
is "no T: time" noT "$TL" "n/a"
is "no T: count" noT "$W" "n/a"

# Zero time left, negative time left, and a time left below the fixed cost.
none="\"g\": $(v 0), \"d\": $(v 0), \"e\": $(v 0), \"m_pre\": $(v 0), \"m_post\": $(v 0), \"c\": $(v 0)"
for p in 16 20; do
    scen zero released true "\"T\": $(v 16), \"p\": $(v $p), $none" "\"per_pixel\": $(v 7 ns)"
    run "$root/in.json"
    is "p $p of 16: worst 0" zero "$W" "0"
    is "p $p of 16: best 0" zero "$B" "0"
    is "p $p of 16: share" zero "share of frame, best case" "0.0%"
done
scen below released true "\"T\": $(v 16), \"p\": $(v 15), $none" "\"per_pixel\": $(v 7 ns), \"per_call\": $(v 2)"
run "$root/in.json"
is "below fixed cost: 0" below "$W" "0"
scen equal released true "\"T\": $(v 16), \"p\": $(v 14), $none" "\"per_pixel\": $(v 7 ns), \"per_call\": $(v 2)"
run "$root/in.json"
is "equal to fixed cost: 0" equal "$W" "0"
scen part released true "\"T\": $(v 16), \"p\": $(v 15), $none" "\"per_pixel\": $(v 7 ns), \"per_call\": $(r 0.5 2)"
run "$root/in.json"
is "fixed above worst only: worst" part "$W" "0"
is "fixed above worst only: best" part "$B" "71428"

# The committed example, and two files at once.
run "$here/precomposition-max-covered-example.json" "$root/in.json"
[ $rc -eq 0 ] && ok "example exits 0" || bad "example rc $rc: $(cat "$root/err")"
[ "$(grep -c '^|' "$root/out")" -eq 5 ] && ok "one row per scenario" || bad "row count"
rt='RT1170 cm7, RK055 panel, 360x640 opaque, SDRAM (inferred bounds, not a measurement)'
is "example: RT1170 worst" "$rt" "$W" "upper bound 88104"
is "example: RT1170 best" "$rt" "$B" "upper bound 505667"
is "example: RT1170 inferred" "$rt" "tag (weakest input)" "inferred"

# A pipe in a name stays inside its cell.
scen 'a|b' released true "$known" "\"per_pixel\": $(v 7 ns)"
run "$root/in.json"
grep -Fq '| a\|b |' "$root/out" && ok "pipe escaped" || bad "pipe escaped"

# Refused inputs.
px="\"per_pixel\": $(v 7 ns)"
scen x released true "$known, \"t_blend\": $(v 1)" "$px"
run "$root/in.json"
refused "t_blend given" 1 'not t_blend'
scen x released true "$(echo "$known" | sed 's/, "c": {[^}]*}//')" "$px"
run "$root/in.json"
refused "absent term" 1 'term(s) c absent'
for bad_cost in '' "\"per_call\": $(v 1)" "$px, \"per_frame\": $(v 1)" \
    "$px, $px" "\"per_pixel\": $(v 0 ns)" "\"per_pixel\": $(r 0 1 ns)" \
    "\"per_pixel\": $(v -1 ns)" "\"per_pixel\": 7" \
    '"per_pixel": {"value": 7, "unit": "ns"}' "\"per_pixel\": $(v 7 s)" \
    "$px, \"per_call\": 0" "$px, \"per_call\": $(r 2 1)" \
    "\"per_pixel\": $(v 1e-60 ns)"; do
    scen x released true "$known" "$bad_cost"
    run "$root/in.json"
    refused "bad cost {$bad_cost}" 1 'precomposition-max-covered'
done
for bad_frame in '[1, 2]' '{"width": 1}' '{"width": 0, "height": 1}' \
    '{"width": 1.5, "height": 1}' '{"width": "1", "height": 1}' \
    '{"width": 1, "height": 1e9}' '{"width": 1, "height": 1, "x": 1}'; do
    scen x released true "$known" "$px" "$bad_frame"
    run "$root/in.json"
    refused "bad frame $bad_frame" 1 'frame'
done
printf '{"scenarios": [{"name": "x", "producer": "released", "one_cpu": true, "terms": {%s}}]}\n' \
    "$known" >"$root/in.json"
run "$root/in.json"
refused "no frame or cost" 1 'frame, cost absent'
printf '{"scenarios": [1]}\n' >"$root/in.json"
run "$root/in.json"
refused "scenario not an object" 1 'want an object'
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
