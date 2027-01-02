#!/bin/sh
# Self-test of presented-modes-vs-bench.py on synthetic logs, not board results.
set -u
script=$(cd "$(dirname "$0")" && pwd)/presented-modes-vs-bench.py
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
cd "$tmp" || exit 1
fails=0

# presented FILE PIXELS EXTRA BLEND...: submission 1 is the first BLEND.
presented() {
    file=$1 px=$2 extra=$3
    shift 3
    sub=0
    echo 'harness version=0.0.0 scenario=rotate args="--precompose rotate"' >"$file"
    for us in "$@"; do
        sub=$((sub + 1))
        echo "compose submission=$sub destination=0 destination_buffer=1 blended=1 pixels=$px blend_us=$us result=ok$extra" >>"$file"
    done
    echo 'rotate_result frames=4 dropped=0' >>"$file"
}

# bench FILE DIRECT_NS: covered 1000; the map line counts the rectangle, 4000.
bench() {
    cat >"$1" <<END
PRECOMPOSE-BENCH v1 date=2026-01-02T03:04:05Z soc=synthetic output=1920x1080 format=XR24 iterations=10
BENCH case=a-direct dst=1x1 src=1x1 covered=1000 path=direct ns_min=1 ns_median=$2 ns_max=99000000
BENCH case=a-map dst=1x1 src=1x1 covered=4000 path=map ns_min=1 ns_median=500000 ns_max=99000000
BENCH-END cases=2
END
}

run() { python3 -I "$script" "$@" >out 2>err; rc=$?; }
fail() { echo "FAIL: $1"; cat out err; fails=$((fails + 1)); }
has() { grep -qF -- "$2" out || fail "$1: missing $2"; }
refused() { # NAME STATUS REASON ARGS...
    name=$1 want=$2 reason=$3
    shift 3
    run "$@"
    [ "$rc" = "$want" ] || fail "$name: exit $rc, not $want"
    [ -s out ] && fail "$name: stdout not empty"
    grep -qF -- "$reason" err || fail "$name: stderr lacks $reason"
}

presented p1 1000 '' 9999999 2000 2200 2400     # median 2200
presented p2 1000 '' 9999999 2600 2600 2600     # median 2600
presented p3 1000 '' 9999999 3000 3000 3000     # median 3000
presented q1 500 ' mode=direct path=direct other="a b"' 1 900 900 900
bench b1 1000000
bench b2 2000000
bench b3 4000000
A="--group A --presented p1 p2 p3 --bench b1 b2 b3 --case a --path direct"

run $A
[ "$rc" = 0 ] || fail "good group: exit $rc"
has "good group" '| A | 3 / 3 | 2600.0 | a direct | 2000.0 | +600.0 | 1.300 | 1000 | 1000 |'
has caption 'A CPU blend is not hardware composition and never counts toward M1, M2 or M3.'
has caption 'ratios and sums are inferred'
has caption 'logs dated 2026-01-02'

run $A --group B --presented p1 --bench b1 --case a --path direct
[ "$rc" = 0 ] || fail "two groups: exit $rc"
has "two groups" '| A | 3 / 3 | 2600.0 |'
has "two groups" '| B | 1 / 1 | 2200.0 | a direct | 1000.0 | +1200.0 | 2.200 |'

Q="--group Q --presented q1 --bench b1 --case a --path direct"
refused mismatch 1 'presented pixels=500, bench covered=1000' $A $Q
run --per-pixel $Q
[ "$rc" = 0 ] || fail "scaling: exit $rc"
has scaling '| 900.0 | a direct | 500.0 (scaled per pixel, inferred) | +400.0 | 1.800 | 500 | 1000 |'

run $A --add-path map
[ "$rc" = 0 ] || fail "added path: exit $rc"
has "added path" '| a direct+map | 2500.0 (sum, inferred) | +100.0 | 1.040 | 1000 | 1000 |'
refused "scaled map" 1 'not per pixel' --per-pixel $Q --add-path map
refused "no such path" 1 'no BENCH case=a-blend path=blend' \
    --group A --presented p1 --bench b1 --case a --path blend

presented m1 1000 ' mode=direct path=direct' 1 5 5
presented m2 1000 ' mode=shadow-s1 path=shadow-s1' 1 5 5
M="--bench b1 --case a --path direct"
refused "mixed modes" 1 'mode= differs: direct, shadow-s1' --group M --presented m1 m2 $M
refused "mode on some" 1 'mode= differs' --group M --presented p1 m1 $M

sed 's/blend_us=2000/blend_us=oops/' p1 >bad
refused "malformed presented log" 1 'blend_us= is missing or not a number' --group X --presented bad $M
grep -v rotate_result p1 >cut
refused "cut log" 1 'rotate_result' --group X --presented cut $M
grep -v BENCH-END b1 >badbench
refused "malformed bench log" 1 'no BENCH-END' --group X --presented p1 --bench badbench --case a --path direct

refused usage 2 'usage:'
refused "missing option" 2 'no --path' --group X --presented p1 --bench b1 --case a
refused unreadable 2 'cannot read' --group X --presented nothing $M

[ "$fails" = 0 ] || { echo "$fails failures"; exit 1; }
echo "OK"
