#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Tests for check-readiness-log.sh with the logs in fixtures/ (pass, fail,
# truncated, missing RESULT) and variants of the pass log made here.
# usage: sh check-readiness-log.test.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-readiness-log.sh
data=$here/fixtures
fails=0

work=$(mktemp -d "${TMPDIR:-/tmp}/readiness-log.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

expect() { # name want_rc pattern log
	out=$(sh "$script" "$4" 2>&1)
	rc=$?
	if [ "$rc" -ne "$2" ] || ! printf '%s\n' "$out" | grep -qE -- "$3"; then
		echo "FAIL $1 (rc=$rc): $out"
		fails=$((fails + 1))
	else
		echo "pass $1"
	fi
}

expect pass 0 '^VERDICT PASS$' "$data/pass.log"
expect fail 1 '^VERDICT FAIL: run failed, scene 4 5 6 7, FAIL lines 1$' "$data/fail.log"
expect truncated 3 '^VERDICT INCOMPLETE: no RESULT line, log ends before scene 4 5 6 7$' \
	"$data/truncated.log"
expect truncated-note 3 '^note: malformed TIME line ignored: TIME 4 ' "$data/truncated.log"
expect missing-result 3 '^VERDICT INCOMPLETE: no RESULT line$' "$data/missing-result.log"

# CRLF line ends, as a serial capture has them: same verdict.
sed 's/$/\r/' "$data/pass.log" > "$work/crlf.log"
expect crlf 0 '^VERDICT PASS$' "$work/crlf.log"

# A trace copy taken mid-line leaves a partial line before the full one.
awk '/^SCENE 2 /{print substr($0, 1, 20)} {print}' "$data/pass.log" > "$work/partial.log"
expect partial-line 0 '^VERDICT PASS$' "$work/partial.log"
expect partial-line-note 0 '^note: malformed SCENE line ignored: SCENE 2 ' "$work/partial.log"

# A RESULT line cut short counts as no RESULT line.
sed 's/^RESULT PASS.*/RESULT PA/' "$data/pass.log" > "$work/short-result.log"
expect short-result 3 '^VERDICT INCOMPLETE: no RESULT line$' "$work/short-result.log"

# RESULT PASS with a failed scene contradicts itself.
sed 's/^\(SCENE 6 timeout: .*\): ok$/\1: FAIL/' "$data/pass.log" > "$work/contradict.log"
expect pass-with-failed-scene 1 'RESULT PASS contradicts' "$work/contradict.log"

# RESULT PASS with a SCENE line missing.
grep -v '^SCENE 5 ' "$data/pass.log" > "$work/noscene.log"
expect missing-scene 1 '^VERDICT FAIL: RESULT line but no SCENE line for scene 5$' "$work/noscene.log"

# A TIME line whose ns do not match its cycles at assumed_hz.
sed 's/^\(TIME 3 ready-thread set-to-wake: .* ns min\) [0-9]*/\1 1/' "$data/pass.log" > "$work/ns.log"
expect ns-mismatch 1 'fail time 3 ready-thread set-to-wake: ns do not match cycles at assumed_hz' \
	"$work/ns.log"

# A TIME line whose count is not the repetitions, in a scene that ended ok.
sed 's/^\(TIME 2 ready-isr set-to-write: count\) 32/\1 31/' "$data/pass.log" > "$work/count.log"
expect wrong-count 1 'fail time 2 ready-isr set-to-write: count 31 \(reps 32\)' "$work/count.log"

# A missing TIME line.
grep -v '^TIME 6 ' "$data/pass.log" > "$work/notime.log"
expect missing-time 1 'fail time 6 timeout present-to-dropped: no TIME line' "$work/notime.log"

# No CLOCK line.
grep -v '^CLOCK ' "$data/pass.log" > "$work/noclock.log"
expect no-clock 1 '^fail no well-formed CLOCK line$' "$work/noclock.log"

# Scenes out of order, and a scene with the wrong name.
awk '/^SCENE 2 /{held=$0; next} {print} /^SCENE 3 /{print held}' "$data/pass.log" > "$work/order.log"
expect out-of-order 1 '^fail SCENE lines out of order$' "$work/order.log"
sed 's/^SCENE 7 after:/SCENE 7 later:/' "$data/pass.log" > "$work/name.log"
expect wrong-name 1 'fail scene line with unknown number or name' "$work/name.log"

# PMU lines (synthetic fixture pass-pmu.log: the QEMU log plus made-up PMU lines).
expect pmu-pass 0 '^ok PMU enable line, overhead 2, calib 3, spans 9$' "$data/pass-pmu.log"
expect pmu-absent-note 0 '^note: no PMU lines' "$data/pass.log"
sed 's/pmcntenset 0x80000000/pmcntenset 0x00000000/' "$data/pass-pmu.log" > "$work/refused.log"
expect pmu-refused 0 'PMCNTENSET bit 31 clear' "$work/refused.log"
sed 's/^\(PMU span 2 ready-isr set-to-wake: count\) 32/\1 31/' "$data/pass-pmu.log" > "$work/pcount.log"
expect pmu-span-count 1 'fail PMU span 2 set-to-wake: count differs' "$work/pcount.log"
sed 's/^\(PMU overhead pmccntr: pairs 1024 min\) 2/\1 9/' "$data/pass-pmu.log" > "$work/ovh.log"
expect pmu-overhead-order 1 'fail PMU overhead min above median' "$work/ovh.log"
sed 's/^\(PMU calib 2: busy_wait_us 10000 ticks25\) 250001/\1 0/' "$data/pass-pmu.log" > "$work/cal.log"
expect pmu-calib-zero 1 'fail PMU calib with a zero delta' "$work/cal.log"
sed 's/^PMU enable pmcr .*/PMU enable pmcr 0x4/' "$data/pass-pmu.log" > "$work/mal.log"
expect pmu-malformed 0 '^note: malformed PMU line ignored' "$work/mal.log"

# Usage and an unreadable log.
out=$(sh "$script" 2>&1)
rc=$?
if [ "$rc" -ne 2 ]; then
	echo "FAIL usage without arguments (rc=$rc): $out"
	fails=$((fails + 1))
else
	echo "pass usage-without-arguments"
fi
expect missing-log 2 'cannot read' "$work/nonexistent.log"

if [ "$fails" -ne 0 ]; then
	echo "$fails failure(s)"
	exit 1
fi
echo "all passed"
