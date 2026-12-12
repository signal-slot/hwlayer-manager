#!/bin/sh
# Host test for am62p-r5f-readiness-summary.py with synthetic fixtures. No board.
here=$(cd "$(dirname "$0")" && pwd)
S=$here/am62p-r5f-readiness-summary.py
D=$here/testdata/am62p-r5f-readiness-summary
fail=0
check() { # name expected-rc pattern args...
	n=$1; rc=$2; pat=$3; shift 3
	out=$(python3 -I "$S" "$@" 2>&1); got=$?
	if [ "$got" != "$rc" ]; then echo "FAIL $n: rc $got, want $rc"; echo "$out"; fail=1; return; fi
	if [ -n "$pat" ] && ! printf '%s\n' "$out" | grep -Eq "$pat"; then
		echo "FAIL $n: no match for $pat"; echo "$out"; fail=1; return; fi
	echo "ok $n"
}
check three 0 'ready +ready-isr +set-to-wake +3 +4700 +6500 +7000' "$D/run1.log" "$D/run2.log" "$D/run3.log"
check three-us 0 'ready-isr +set-to-wake +3 .* 5\.875 +8\.125 +8\.750' "$D/run1.log" "$D/run2.log" "$D/run3.log"
check missing-line 0 'ready-thread +set-to-wake +2 .*MISSING-IN-1-RUN' "$D/run1.log" "$D/run2.log" "$D/run3.log"
check timeout 0 'timeout +timeout +present-to-dropped +3 +40000000' "$D/run1.log" "$D/run2.log" "$D/run3.log"
check no-ticks 0 'NO-TICKS' "$D/run1.log"
check ticks-cal 0 'ready-isr .*150/203/215 .*ok' "$D/ticks1.log"
check cal-src 0 'calibration from CAL lines' "$D/ticks1.log"
check clock-src 0 'calibration from CLOCK line' "$D/run1.log"
check overflow 0 'OVERFLOW' "$D/ovf.log"
check no-cal 0 'no microseconds \(no CAL or CLOCK' "$D/ovf.log"
check no-result 1 'run1 noresult.log: - +MISSING-RESULT' "$D/noresult.log"
check partial 1 'INCOMPLETE' "$D/partial.log"
check partial-note 1 'RESULT line cut short' "$D/partial.log"
check mixed 1 'INCOMPLETE: 1 log' "$D/run1.log" "$D/noresult.log"
check fail-result 0 'RESULT per run' "$D/run1.log"
check pmu-enable 0 'run1 enable: pmcr 0x41002011 pmcntenset 0x80000000' "$D/pmu-pass.log"
check pmu-fcore 0 'run1 f_core_hz \(PMU calib, 3 line\(s\)\): min 800009600 max 800009600 median 800009600; CLOCK measured_hz 37594193' "$D/pmu-pass.log"
check pmu-overhead 0 'run1 overhead pmccntr: min 2 median 2 pmu_cycles \(not subtracted\)' "$D/pmu-pass.log"
check pmu-ovh-col 0 'ready-isr +set-to-wake +1 +4776 +6558 +6888 +2 ' "$D/pmu-pass.log"
check pmu-span 0 'PMU span lines: 9;' "$D/pmu-pass.log"
check pmu-ok-noflag 0 '^  run1 PMU span' "$D/pmu-pass.log"
check pmu-bit31 0 'run1 FLAG PMCNTENSET-BIT31-CLEAR' "$D/pmu-bit31-clear.log"
check span-ticks 0 'timeout +timeout +present-to-dropped .*1245492/1262038/1288458 +49\.8197 +50\.4815 +51\.5383' "$D/pmu-span-board.log"
check span-ticks-ready 0 'ready-isr +set-to-wake .*84/86/96 +0\.0034' "$D/pmu-span-board.log"
check span-header 0 'ticks25 min/med/max +ms min' "$D/pmu-span-board.log"
check span-no-flag 0 'ready-isr +set-to-wake .*NO-OVF-INFO' "$D/pmu-span-board.log"
if python3 -I "$S" "$D/pmu-span-board.log" | grep -q 'NO-TICKS'; then echo "FAIL span-ticks: NO-TICKS present"; fail=1; else echo "ok span-no-no-ticks"; fi
if python3 -I "$S" "$D/run1.log" | grep -q 'ticks25 min/med/max'; then echo "FAIL run1: new columns without span lines"; fail=1; else echo "ok no-span-no-columns"; fi
check usage 2 'usage' 
check badfile 2 'error:' "$D/nonexistent.log"
if python3 -I "$S" "$D/pmu-pass.log" | grep -q 'FLAG'; then echo "FAIL pmu-pass: unexpected FLAG"; fail=1; else echo "ok pmu-pass-noflag"; fi
[ $fail = 0 ] && echo PASS || { echo FAILED; exit 1; }
