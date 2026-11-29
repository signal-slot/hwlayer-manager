#!/bin/sh
# Test for trace-extra-metrics.py with synthetic fixtures. Run: sh scripts/trace-extra-metrics.test.sh
here=$(cd "$(dirname "$0")" && pwd)
fx=$here/testdata/trace-extra-metrics
py="python3 -I $here/trace-extra-metrics.py"
fail=0
ok() { echo "ok - $1"; }
bad() { echo "not ok - $1"; fail=1; }

exp=$(cat <<'EOF'
RUN date=2026-01-01 side=linux tool=trace-extra-metrics variant=none
METRIC id=X-1.latched name="latched frames" unit=frames value=3 variant=none
METRIC id=X-1.unreleased name="latched frames without released" unit=frames value=1 variant=none
METRIC id=X-1.count name="latched-to-released count" unit=frames value=2 variant=none
METRIC id=X-1.median name="latched-to-released median" unit=ms value=25.748500 variant=none
METRIC id=X-1.p95 name="latched-to-released p95" unit=ms value=33.998000 variant=none
METRIC id=X-1.max name="latched-to-released max" unit=ms value=33.998000 variant=none
EOF
)
out=$(timeout 20 $py "$fx/ok.log" 2>&1)
[ "$out" = "$exp" ] && ok exact-output || { bad exact-output; echo "$out"; }

out=$(timeout 20 $py < "$fx/ok.log" 2>&1)
[ "$out" = "$exp" ] && ok stdin || bad stdin

out=$(timeout 20 $py --variant plane-alpha "$fx/ok.log" 2>&1)
n=$(echo "$out" | wc -l)
m=$(echo "$out" | grep -c ' variant=plane-alpha$')
[ "$n" = 7 ] && [ "$m" = 7 ] && ok variant-tag || bad variant-tag

expb=$(cat <<'EOF'
RUN date=2026-01-02 side=linux tool=trace-extra-metrics variant=none
METRIC id=X-1.latched name="latched frames" unit=frames value=3 variant=none
METRIC id=X-1.unreleased name="latched frames without released" unit=frames value=1 variant=none
METRIC id=X-1.count name="latched-to-released count" unit=frames value=3 variant=none
METRIC id=X-1.median name="latched-to-released median" unit=ms value=17.100000 variant=none
METRIC id=X-1.p95 name="latched-to-released p95" unit=ms value=17.200000 variant=none
METRIC id=X-1.max name="latched-to-released max" unit=ms value=17.200000 variant=none
EOF
)
out=$(timeout 20 $py "$fx/b.log" 2>&1)
[ "$out" = "$expb" ] && ok board-metrics-b-uses-latched-t || { bad board-metrics-b-uses-latched-t; echo "$out"; }

for c in nodate nolatched; do
    timeout 20 $py "$fx/$c.log" >/dev/null 2>"${TMPDIR:-.}/tem.$$"
    rc=$?
    if [ $rc = 2 ] && [ -s "${TMPDIR:-.}/tem.$$" ]; then ok "refuse-$c"; else bad "refuse-$c (rc=$rc)"; fi
    rm -f "${TMPDIR:-.}/tem.$$"
done
exit $fail
