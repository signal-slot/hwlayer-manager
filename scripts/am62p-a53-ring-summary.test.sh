#!/bin/sh
# Self-test for am62p-a53-ring-summary.py. Run: sh scripts/am62p-a53-ring-summary.test.sh
# ALL FIXTURES BELOW ARE SYNTHETIC: made-up numbers, not a board run.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-a53-ring-summary.py
root=$(mktemp -d "${TMPDIR:-/tmp}/ring-summary-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

# SYNTHETIC run log
cat > "$root/run.log" <<'X'
trace: BEGIN hwlayer-manager board test am62p_r5f_m3_03_link (synthetic fixture)
trace: SHARED off=0x00010000 size=4096 attr=noncacheable
trace: LAT dir=a2r mode=busy basis=rt i=0 cyc=400 us=1.00
trace: LAT dir=a2r mode=busy basis=rt i=1 cyc=800 us=2.00
trace: LAT dir=a2r mode=busy basis=rt i=2 cyc=600 us=1.50
trace: LAT dir=a2r mode=vsync basis=rt i=0 cyc=1000 us=2.50
trace: LAT dir=r2a mode=busy basis=rt i=0 cyc=500 us=1.25
trace: LAT dir=r2a mode=busy basis=rt i=1 cyc=700 us=1.75
trace: LAT dir=r2a mode=vsync basis=rt i=0 cyc=2000 us=5.00
trace: PIXELS app=0 a53=0x0badf00d r5f=0x0badf00d ok
trace: PIXELS app=1 a53=0x12345678 r5f=0x12345678 ok
trace: RESULT PASS (synthetic)
X
# SYNTHETIC producer log
cat > "$root/prod.log" <<'X'
PROD 100 pixsum 0 1 sum=0x0badf00d
PROD 200 push 0 2
PROD 300 evt 0 2
PROD summary sent=2 recv=1 beat=7 status=ok
X

py "$tool" "$root/run.log" "$root/prod.log" > "$root/out" 2>&1; rc=$?
[ $rc -eq 0 ] && ok "complete run exits 0" || bad "complete run rc $rc"
grep -q '| a2r | busy | rt | 3 | 400 | 600 | 800 | 1 | 1.50 | 2 |' "$root/out" && ok "a2r busy min/median/max/count" || bad "a2r busy row"
grep -q 'not an M3 pass' "$root/out" && ok "caveat: not a display result" || bad "caveat"
grep -q 'inferred' "$root/out" && ok "one-way inferred caveat" || bad "inferred caveat"
grep -q 'RESULT PASS' "$root/out" && ok "RESULT shown" || bad "RESULT shown"

sed 's/r5f=0x12345678 ok/r5f=0x12345679 FAIL/' "$root/run.log" > "$root/r1"
py "$tool" "$root/r1" "$root/prod.log" > "$root/out" 2>&1; rc=$?
[ $rc -eq 1 ] && grep -q 'PIXELS app 1 FAIL' "$root/out" && ok "pixel FAIL exits 1" || bad "pixel FAIL rc $rc"

grep -v 'dir=r2a mode=vsync' "$root/run.log" > "$root/r2"
py "$tool" "$root/r2" "$root/prod.log" > /dev/null 2>&1; [ $? -eq 1 ] && ok "missing LAT group exits 1" || bad "missing LAT"
grep -v '^trace: SHARED' "$root/run.log" > "$root/r3"
py "$tool" "$root/r3" "$root/prod.log" > /dev/null 2>&1; [ $? -eq 1 ] && ok "missing SHARED exits 1" || bad "missing SHARED"
grep -v 'RESULT' "$root/run.log" > "$root/r4"
py "$tool" "$root/r4" "$root/prod.log" > /dev/null 2>&1; [ $? -eq 1 ] && ok "missing RESULT exits 1" || bad "missing RESULT"
grep -v 'summary' "$root/prod.log" > "$root/p1"
py "$tool" "$root/run.log" "$root/p1" > /dev/null 2>&1; [ $? -eq 1 ] && ok "missing PROD summary exits 1" || bad "missing PROD summary"
sed 's/sum=0x0badf00d/sum=0x00000001/' "$root/prod.log" > "$root/p2"
py "$tool" "$root/run.log" "$root/p2" > /dev/null 2>&1; [ $? -eq 1 ] && ok "producer sum mismatch exits 1" || bad "sum mismatch"

py "$tool" > /dev/null 2>&1; [ $? -eq 2 ] && ok "no args: exit 2" || bad "no args"
py "$tool" "$root/run.log" > /dev/null 2>&1; [ $? -eq 2 ] && ok "one arg: exit 2" || bad "one arg"
py "$tool" "$root/nope" "$root/prod.log" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing file: exit 2" || bad "missing file"

[ $fail -eq 0 ] && echo "all ok" || echo "FAILED"
exit $fail
