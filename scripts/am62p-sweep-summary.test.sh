#!/bin/sh
# Self-test for am62p-sweep-summary.py. Run: sh scripts/am62p-sweep-summary.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-sweep-summary.py
data=$here/testdata/am62p-sweep-summary
root=$(mktemp -d "${TMPDIR:-.}/sweepsum-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() { grep -qF -- "$2" "$1" && ok "$3" || bad "$3"; }

python3 -I "$tool" "$data/report-2026-12-12.log" > "$root/r.md" 2> "$root/r.err"; rc=$?
[ $rc -eq 0 ] && ok "report fixture exit 0" || bad "report fixture exit $rc"
has "$root/r.md" "| report-2026-12-12.log | PASS (scenes 9-12, flush errors 0, vsyncs 3349) | 24 | 1 | 23 | 15950 |" "report totals before 24 mid-write 1 dropped 23"
has "$root/r.md" "mid-write frames 1" "total frames 1"

python3 -I "$tool" "$data/pass-one-midwrite.log" "$data/pass-none.log" > "$root/p.md" 2>&1; rc=$?
[ $rc -eq 0 ] && ok "two passes exit 0" || bad "two passes exit $rc"
has "$root/p.md" "| pass-none.log | PASS (scenes 9-12, flush errors 0, vsyncs 3349) | 24 | 0 | 24 | - |" "none row"
has "$root/p.md" "| **total** | runs 2 | | mid-write frames 1 | | runs with mid-write 1 |" "total row"
has "$root/p.md" "| 15950 | 1 |" "histogram"

python3 -I "$tool" "$data/pass-one-midwrite.log" "$data/truncated.log" > "$root/t.md" 2> "$root/t.err"; rc=$?
[ $rc -eq 1 ] && ok "truncated exit 1" || bad "truncated exit $rc"
has "$root/t.err" "missing RESULT line in truncated.log" "missing RESULT"
has "$root/t.err" "missing SCENE 10 line in truncated.log" "missing SCENE 10"

python3 -I "$tool" "$root/nonexistent" >/dev/null 2>&1; [ $? -eq 2 ] && ok "unreadable exit 2" || bad "unreadable exit"
python3 -I "$tool" >/dev/null 2>&1; [ $? -eq 2 ] && ok "no args exit 2" || bad "no args exit"
[ $fail -eq 0 ] && echo "all passed"
exit $fail
