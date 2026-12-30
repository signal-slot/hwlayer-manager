#!/bin/sh
# Synthetic logs only: not a board measurement.
set -u
here=$(cd "$(dirname "$0")" && pwd)
py="python3 -I $here/frame-interval-metrics.py"
t=$(mktemp -d) || exit 1
trap 'rm -rf "$t"' EXIT
fail=0

lat() {
    printf 'CETRACE v=1 ev=latched seq=%s t=%s at=%s out=0 sub=%s tev=%s\n' "$1" "$2" "$2" "$1" "$2"
}

{
    echo "# date: 2026-01-02"
    echo "CETRACE v=1 ev=hdr src=linux clock=monotonic_ns freq_hz=1000000000 t0=0"
    lat 1 1000000000
    lat 2 1016000000
    lat 3 1033000000
    lat 4 1083000000
    lat 5 1100000000
} > "$t/ok.log"

cat > "$t/ok.exp" <<'X'
RUN date=2026-01-02 tool=frame-interval-metrics refresh_hz=60 late_factor=1.5
METRIC id=FI-1.median name="latched-to-latched interval median" unit=ms value=17.000000
METRIC id=FI-1.p95 name="latched-to-latched interval p95" unit=ms value=50.000000
METRIC id=FI-1.max name="latched-to-latched interval max" unit=ms value=50.000000
METRIC id=FI-2.late name="late frames (interval > late-factor x refresh period)" value=1
METRIC id=FI-2.intervals name="latched-to-latched intervals" value=4
X

$py --refresh-hz 60 "$t/ok.log" > "$t/out" 2> "$t/err"
rc=$?
[ $rc -eq 0 ] || { echo "FAIL ok rc=$rc"; fail=1; }
cmp -s "$t/out" "$t/ok.exp" || { echo "FAIL ok output"; diff "$t/ok.exp" "$t/out"; fail=1; }

$py --refresh-hz 60 --late-factor 3 < "$t/ok.log" | grep -q 'FI-2.late.*value=0$' ||
    { echo "FAIL late-factor/stdin"; fail=1; }

{ echo "RUN date=2026-01-02 side=linux top_format=YUYV"; cat "$t/ok.log"; } > "$t/yuv.log"
sed '1s/$/ top_format=YUYV/' "$t/ok.exp" > "$t/yuv.exp"
$py --refresh-hz 60 "$t/yuv.log" | cmp -s - "$t/yuv.exp" || { echo "FAIL top_format"; fail=1; }

grep -v '^# date' "$t/ok.log" > "$t/nodate.log"
$py --refresh-hz 60 "$t/nodate.log" > "$t/out" 2> "$t/err"
rc=$?
if [ $rc -eq 2 ] && [ ! -s "$t/out" ] && grep -q date "$t/err"; then :; else
    echo "FAIL nodate rc=$rc"; fail=1
fi

{ echo "# date: 2026-01-02"; lat 1 5; } > "$t/one.log"
$py --refresh-hz 60 "$t/one.log" > "$t/out" 2> "$t/err"
rc=$?
if [ $rc -eq 2 ] && [ -s "$t/err" ]; then :; else echo "FAIL one latch rc=$rc"; fail=1; fi

$py "$t/ok.log" > /dev/null 2>&1
[ $? -eq 2 ] || { echo "FAIL missing --refresh-hz"; fail=1; }

[ $fail -eq 0 ] && echo "frame-interval-metrics: ok"
exit $fail
