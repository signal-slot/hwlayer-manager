#!/bin/sh
# Self-test for drm-state-parse.py. Host only, fixtures are read from source.
d=$(cd "$(dirname "$0")" && pwd)
P="python3 -I $d/drm-state-parse.py"
F=$d/drm-state-parse-fixtures
fail=0
ck() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: got [$2] want [$3]"; fail=1; fi; }

ck lines "$($P $F/afbc-and-linear.state)" "$(cat $F/expected-lines.txt)"
ck stdin "$($P < $F/afbc-and-linear.state | wc -l)" 3

o=$($P --expect Cluster0-win0=AFBC --expect 31=0x800000000000052 --expect Esmart0-win0=LINEAR --expect Cluster1-win0=NONE $F/afbc-and-linear.state | grep -c '^STATE-CHECK: PASS')
ck pass4 "$o" 4

$P --expect Esmart0-win0=AFBC $F/afbc-and-linear.state | grep -q '^STATE-CHECK: FAIL'
ck fail-reported "$?" 0
$P --expect Esmart0-win0=AFBC $F/afbc-and-linear.state >/dev/null; ck fail-exit "$?" 1
$P --expect Cluster1-win0=AFBC $F/afbc-and-linear.state | grep -q 'FAIL.*no framebuffer'
ck nofb-fail "$?" 0
$P --expect Nope=AFBC $F/afbc-and-linear.state | grep -q 'FAIL.*not found'
ck missing-plane "$?" 0
$P --expect Cluster0-win0=0x800000000000041 $F/afbc-and-linear.state >/dev/null; ck wrong-mod-exit "$?" 1

ck name16 "$($P $F/afbc-16x16-uncompressed.state | grep -o 'AFBC_[^)]*')" "AFBC_16x16|USM"
ck rot "$($P $F/afbc-16x16-uncompressed.state | grep -o 'rotation=.*')" "rotation=0x3 (rotate-0|rotate-90)"

j=$($P --json --expect Cluster0-win0=AFBC $F/afbc-and-linear.state 2>/dev/null | python3 -I -c 'import json,sys;d=json.load(sys.stdin);p=d["planes"][0];print(p["modifier"],p["modifier_name"],p["fb"],p["size"],d["checks"][0]["pass"])')
ck json "$j" "576460752303423570 AFBC_32x8|YTR|SPARSE 71 [1280, 720] True"

echo "" | $P >/dev/null 2>&1; ck empty-exit "$?" 1
$P /nonexistent >/dev/null 2>&1; ck nofile-exit "$?" 2

[ $fail = 0 ] && echo "drm-state-parse tests: PASS" || echo "drm-state-parse tests: FAIL"
exit $fail
