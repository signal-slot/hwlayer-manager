#!/bin/sh
# Consistency test: for every sample log, the trace counts that
# scenario-report.py shows and the counts that `drm-harness trace-check`
# (the strict composition-trace parser) prints must be the same, and both
# tools must agree on whether the log is malformed.
#
# Each log is reduced to one normalized line by each tool:
#   none                                  no trace data
#   malformed                             the tool calls the log malformed
#   commit=N latched=N released=N dropped=N   counts (a report with several
#                                         rows joins one group per row with " / ")
# Any difference fails, unless the log is listed in EXPECTED below with both
# normalized lines; a listed log that now agrees, or differs in another way,
# also fails, so the list cannot go stale.
#
# FINDING: the two tools read different inputs.  scenario-report.py reads the
# per-row `trace: commit=.. latched=..` summary lines that board-scenarios.sh
# writes; it never reads raw CETRACE records.  trace-check reads CETRACE
# records only.  So no sample can satisfy both: the raw samples in
# trace-samples/ give the report `none`, and the report logs in
# scenario-report-trace/ give trace-check `none`.  Those are the expected
# differences below.  Neither tool is changed here.
#
# Skips (exit 0) when cargo is missing.
# Run: sh scripts/scenario-report-parser-consistency.test.sh

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
rep=$here/scenario-report.py
if ! command -v cargo >/dev/null 2>&1; then
	echo "SKIP: cargo not found; cannot build drm-harness trace-check"
	exit 0
fi
T=$(mktemp -d) || exit 2
trap 'rm -rf "$T"' EXIT
cd "$root" || exit 2
if ! cargo build -q -p composition-drm-harness 2>"$T/build.err"; then
	echo "FAIL: cargo build -p composition-drm-harness"
	cat "$T/build.err"
	exit 1
fi
h() { cargo run -q -p composition-drm-harness -- "$@"; }

# harness_side LOG: normalized trace-check result
harness_side() {
	if h trace-check "$1" >"$T/h.out" 2>"$T/h.err"; then
		echo "commit=$(awk '$2=="commit"{print $3}' "$T/h.out") latched=$(awk '$2=="latched"{print $3}' "$T/h.out") released=$(awk '$2=="released"{print $3}' "$T/h.out") dropped=$(awk '$2=="dropped"{print $3}' "$T/h.out")"
	elif grep -q 'no trace line' "$T/h.err"; then
		echo none
	elif grep -q 'malformed' "$T/h.err"; then
		echo malformed
	else
		echo "error: $(sed -n 1p "$T/h.err")"
	fi
}

# report_side LOG: normalized scenario-report.py result (exit 3 = empty rows, fine)
report_side() {
	python3 -I "$rep" --board x "$1" >"$T/r.md" 2>/dev/null
	if grep -q 'trace invalid' "$T/r.md"; then echo malformed; return; fi
	r=$(sed -n 's/.*; trace: \(commit=[^;|]*\).*/\1/p' "$T/r.md" |
		sed 's/ device_lost=[0-9]*//; s/ lines=[0-9]*//; s/ *$//' |
		awk '{ printf "%s%s", (NR>1 ? " / " : ""), $0 } END { print "" }')
	[ -n "$r" ] && echo "$r" || echo none
}

# EXPECTED: "file|harness side|report side", one per known difference.
EXPECTED="
trace-samples/bad-malformed-line.log|malformed|none
trace-samples/bad-missing-latch.log|commit=2 latched=1 released=1 dropped=0|none
trace-samples/bad-released-exceeds-commits.log|commit=2 latched=2 released=3 dropped=0|none
trace-samples/bad-unknown-event.log|malformed|none
trace-samples/bad-unknown-version.log|malformed|none
trace-samples/hold.log|commit=1 latched=1 released=0 dropped=0|none
trace-samples/latch-timeout.log|commit=2 latched=2 released=1 dropped=0|none
trace-samples/modeset.log|commit=3 latched=2 released=1 dropped=0|none
trace-samples/recovery.log|commit=4 latched=4 released=6 dropped=0|none
trace-samples/replaced.log|commit=2 latched=1 released=1 dropped=1|none
trace-samples/revoke.log|commit=4 latched=2 released=3 dropped=1|none
trace-samples/stop.log|commit=3 latched=2 released=1 dropped=0|none
scenario-report-trace/counts.log|none|commit=60 latched=60 released=59 dropped=0 / commit=120 latched=120 released=119 dropped=0 / commit=30 latched=29 released=29 dropped=1
scenario-report-trace/malformed.log|none|malformed
"

fail=0
n=0
for f in "$here"/testdata/trace-samples/*.log "$here"/testdata/scenario-report-trace/*.log; do
	rel=${f#"$here"/testdata/}
	case $rel in *.expected.md) continue ;; esac
	n=$((n + 1))
	hs=$(harness_side "$f")
	rs=$(report_side "$f")
	want="$rel|$hs|$rs"
	listed=$(printf '%s\n' "$EXPECTED" | grep -F -x -- "$want")
	listed_any=$(printf '%s\n' "$EXPECTED" | grep -F -- "$rel|")
	if [ "$hs" = "$rs" ]; then
		if [ -n "$listed_any" ]; then echo "FAIL $rel: agrees now but is listed as an expected difference"; fail=1
		else echo "ok   $rel: both say $hs"; fi
	elif [ -n "$listed" ]; then
		echo "ok   $rel: expected difference (harness: $hs; report: $rs)"
	else
		echo "FAIL $rel: harness: $hs; report: $rs"; fail=1
	fi
done
[ "$n" -gt 0 ] || { echo "FAIL: no sample logs found"; fail=1; }
[ $fail -eq 0 ] && echo "all ok ($n logs)"
exit $fail
