#!/bin/sh
# Fixture test: scenario-report.py shows A4's pre_revoke_hold record.
# Run: sh scripts/scenario-report-prehold.test.sh

here=$(cd "$(dirname "$0")" && pwd)
rep=$here/scenario-report.py
fx=$here/testdata/scenario-report-prehold
T=$(mktemp -d) || exit 2
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
t() { d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }

python3 -I "$rep" --board x "$fx/present.log" > "$T/p.md" 2>/dev/null
python3 -I "$rep" --board x "$fx/absent.log" > "$T/a.md" 2>/dev/null

t "record present: output matches" cmp "$T/p.md" "$fx/present.expected.md"
t "record present: A4 shows ms and frames" grep -q '^| A4 | PASS | .*; pre_revoke_hold ms=3000 frames=180 |$' "$T/p.md"
t "record present: only A4 differs" test "$(diff "$T/a.md" "$T/p.md" | grep -c '^<')" -eq 1
t "record absent: output matches" cmp "$T/a.md" "$fx/absent.expected.md"
t "record absent: no pre_revoke_hold" test "$(grep -c pre_revoke_hold "$T/a.md")" -eq 0

[ $fail -eq 0 ] && echo "all ok"
exit $fail
