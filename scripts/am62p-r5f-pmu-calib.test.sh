#!/bin/sh
# Host test for am62p-r5f-pmu-calib.py with synthetic fixtures. No board.
here=$(cd "$(dirname "$0")" && pwd)
S=$here/am62p-r5f-pmu-calib.py
D=$here/testdata/am62p-r5f-pmu-calib
fail=0
run() { python3 -I "$S" "$@" 2>&1; }
check() { # name expected-rc pattern args...
	n=$1; rc=$2; pat=$3; shift 3
	out=$(run "$@"); got=$?
	if [ "$got" != "$rc" ]; then echo "FAIL $n: rc $got, want $rc"; echo "$out"; fail=1; return; fi
	if [ -n "$pat" ] && ! printf '%s\n' "$out" | grep -Eq "$pat"; then
		echo "FAIL $n: no match for $pat"; echo "$out"; fail=1; return; fi
	echo "ok $n"
}
check good 0 'spread=0\.0[0-9]+ %' "$D/good.csv"
check good-fcore 0 'f_core mean=500[0-9]{6} Hz' "$D/good.csv"
check good-nolag 0 'flagged 0 of 2' "$D/good.csv"
check kv 0 'ready .*ok' "$D/good.kv"
check stdin 0 'flagged 0 of' - < "$D/good.csv"
check overflow 0 'wrapped .*OVERFLOW' "$D/overflow.csv"
check overflow-cal 0 'excluded cal2 .*overflow set' "$D/overflow.csv"
check overflow-strict 1 'OVERFLOW' --strict "$D/overflow.csv"
check disagree 0 'stopped_in_wfi .*DISAGREE' "$D/disagree.csv"
check disagree-fine 0 'fine +[0-9].* ok$' "$D/disagree.csv"
check disagree-strict 1 '' --strict "$D/disagree.csv"
check tol-wide 0 'flagged 0 of' --tolerance 90 "$D/disagree.csv"
check bad-int 2 'not an integer' "$D/bad-int.csv"
check bad-overflow 2 'must be 0 or 1' "$D/bad-overflow.kv"
check bad-fields 2 'fields, header has' "$D/bad-fields.csv"
check no-cal 2 'no usable calibration' "$D/nocal.csv"
check bad-ref0 2 'below 1' "$D/bad-ref0.kv"
check missing-file 2 'error' "$D/does-not-exist"
check empty 2 'no usable calibration' /dev/null
check bad-opt 2 '' --tolerance -1 "$D/good.csv"
# overhead handling: default from kind=overhead rows is min 12; span own overhead 10
out=$(run "$D/good.csv"); printf '%s\n' "$out" | grep -Eq 'ready +5000000 +250000 +12 ' || { echo "FAIL overhead default"; fail=1; }
printf '%s\n' "$out" | grep -Eq 'timeout +25000000 +1250000 +10 ' || { echo "FAIL overhead own"; fail=1; }
[ $fail = 0 ] && echo "PASS" || { echo "FAILED"; exit 1; }
