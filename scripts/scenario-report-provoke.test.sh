#!/bin/sh
# Fixture test: scenario-report.py rows for `board-scenarios.sh --provoke` runs.
# Run: sh scripts/scenario-report-provoke.test.sh

here=$(cd "$(dirname "$0")" && pwd)
rep=$here/scenario-report.py
fx=$here/testdata/scenario-report-provoke
T=$(mktemp -d) || exit 2
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
t() { d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }

python3 -I "$rep" --board x "$fx/provoke-pass-fail.log" > "$T/p.md" 2>/dev/null
python3 -I "$rep" --board x "$fx/no-provoke.log" > "$T/n.md" 2>/dev/null

t "PASS pending-loss row" grep -q '^| provoke-pending-loss | PASS | 2026-12-08T10:03:16Z | observed | .*host_seconds=30; dropped_device_lost=2; trace: dropped_device_lost=2 commit=9 lines=21 |$' "$T/p.md"
t "FAIL latch-timeout row" grep -q '^| provoke-latch-timeout | FAIL | 2026-12-08T10:03:47Z | observed | .*host_end=2026-12-08T10:04:07Z host_seconds=20; exit status 1; no latch_timeout' "$T/p.md"
t "rows A1-A6 still present" test "$(grep -c '^| A[1-6] | PASS' "$T/p.md")" -eq 6
t "no-provoke log: no provoke rows" test "$(grep -c provoke "$T/n.md")" -eq 0
t "no-provoke log: output unchanged" cmp "$T/n.md" "$fx/no-provoke.expected.md"
t "provoked rows are the only difference" test "$(diff "$T/n.md" "$T/p.md" | grep -c '^<')" -eq 0

[ $fail -eq 0 ] && echo "all ok"
exit $fail
