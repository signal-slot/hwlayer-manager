#!/bin/sh
# Fixture test: scenario-report.py with an A4 re-run beside an earlier A4 FAIL.
# Run: sh scripts/scenario-report-a4-rerun.test.sh
#
# The report has one row per scenario row, and a later run of a row replaces
# the earlier one (scenario-report-README.md). So "both runs" are checked as:
# each run alone, and the two together (later run only, no FAIL leftovers).

here=$(cd "$(dirname "$0")" && pwd)
rep=$here/scenario-report.py
fx=$here/testdata/scenario-report-a4-rerun
T=$(mktemp -d) || exit 2
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
t() { d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }

row() { grep '^| A4 |' "$1"; }

python3 -I "$rep" --board x "$fx/a4-fail.log" > "$T/f.md" 2>/dev/null
python3 -I "$rep" --board x "$fx/a4-pass.log" > "$T/p.md" 2>/dev/null
cp "$fx/board-scenarios.log" "$T/both.log"
python3 -I "$rep" --board x "$T/both.log" > "$T/b.md" 2>/dev/null

# First run alone: its own verdict, time, counts and trace failure.
t "FAIL run: verdict and time" grep -q '^| A4 | FAIL | 2026-12-01T09:00:00Z |' "$T/f.md"
t "FAIL run: own counts" grep -q 'released=7 dropped=0' "$T/f.md"
t "FAIL run: trace failure shown" grep -q 'trace failure: trace: released=7 expected 3' "$T/f.md"
t "FAIL run: reason shown" grep -q 'stale released counts' "$T/f.md"

# Second run alone: its own verdict, time and counts, no failure.
t "PASS run: verdict and time" grep -q '^| A4 | PASS | 2026-12-01T10:30:00Z |' "$T/p.md"
t "PASS run: own counts" grep -q 'released=3 dropped=0 device_lost=1 lines=21' "$T/p.md"
if row "$T/p.md" | grep -q 'trace failure'; then bad "PASS run alone has a failure"; else ok "PASS run alone: no failure"; fi

# Both in one log: the later run is the row; nothing of the FAIL attached.
t "both: one A4 row" test "$(grep -c '^| A4 |' "$T/b.md")" -eq 1
t "both: PASS verdict and its host time" grep -q '^| A4 | PASS | 2026-12-01T10:30:00Z |' "$T/b.md"
t "both: PASS counts" grep -q 'trace: commit=9 latched=6 released=3 dropped=0 device_lost=1 lines=21 |$' "$T/b.md"
if row "$T/b.md" | grep -Eq 'released=7|lines=25|trace failure|stale|09:00:00Z|host_seconds=40'; then
	bad "both: FAIL run's counts, reason or time attached to PASS"; row "$T/b.md"
else ok "both: nothing of the FAIL attached to the PASS"; fi

[ $fail -eq 0 ] && echo "all ok"
exit $fail
