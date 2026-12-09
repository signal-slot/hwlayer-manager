#!/bin/sh
# Fixture test: scenario-report.py shows each row's `trace:` counts, shows
# nothing extra without them, and shows a malformed record verbatim.
# Run: sh scripts/scenario-report-trace.test.sh

here=$(cd "$(dirname "$0")" && pwd)
rep=$here/scenario-report.py
fx=$here/testdata/scenario-report-trace
T=$(mktemp -d) || exit 2
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
t() { d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }

# exit 3 (rows missing a host time or absent) is expected for these partial logs
for n in counts none malformed; do
	python3 -I "$rep" --board x "$fx/$n.log" > "$T/$n.md" 2>/dev/null
	t "$n: output matches" cmp "$T/$n.md" "$fx/$n.expected.md"
done

t "counts: A1 shows its counts" grep -q '^| A1 | PASS | .*; trace: commit=60 latched=60 released=59 dropped=0 device_lost=0 lines=121 |$' "$T/counts.md"
t "counts: A4 differs from A1" grep -q '^| A4 | PASS | .*; trace: commit=30 latched=29 released=29 dropped=1 ' "$T/counts.md"
t "counts: blocked row shows trace: none" grep -q '^| A3 | .*; trace: none (blocked) |$' "$T/counts.md"
t "counts: one trace per row" test "$(grep -c 'trace: ' "$T/counts.md")" -eq 4
t "none: no trace text" test "$(grep -c 'trace' "$T/none.md")" -eq 0
t "malformed: bad record shown verbatim" grep -q '^| A1 | .*; trace: commit=60 latched=sixty released=59 dropped=0; trace invalid: 1 malformed |$' "$T/malformed.md"
t "malformed: valid row not flagged" test "$(grep -c 'invalid' "$T/malformed.md")" -eq 1
t "counts: no invalid flag" test "$(grep -c 'invalid' "$T/counts.md")" -eq 0
t "malformed: valid row still shown" grep -q '^| A2 | .*; trace: commit=120 latched=120 ' "$T/malformed.md"

[ $fail -eq 0 ] && echo "all ok"
exit $fail
