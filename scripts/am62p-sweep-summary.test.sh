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

# default output is byte-for-byte the same as before --boundary existed (goldens taken from the pre-change tool)
python3 -I "$tool" "$data/report-2026-12-12.log" 2>&1 | cmp -s - "$data/default-report.golden" && ok "default output unchanged (single)" || bad "default output changed (single)"
python3 -I "$tool" "$data/pass-one-midwrite.log" "$data/pass-none.log" "$data/truncated.log" 2>/dev/null | cmp -s - "$data/default-multi.golden" && ok "default output unchanged (multi)" || bad "default output changed (multi)"

# --boundary
chk() { # fixture expected-verdict
  python3 -I "$tool" --boundary "$data/$1" > "$root/b.md" 2>&1; rc=$?
  [ $rc -eq 0 ] && ok "$1 boundary exit 0" || bad "$1 boundary exit $rc"
  has "$root/b.md" "$1: $2" "$1 -> $2"
}
chk report-2026-12-12.log "CONSISTENT"
has "$root/b.md" "| 15950 | 15960 | -10 |" "board report boundary 15960 distance -10"
chk pass-none.log "CONSISTENT"
chk synthetic-two-adjacent.log "CONSISTENT"
has "$root/b.md" "| -20, -10 |" "two adjacent distances"
chk synthetic-coarse-mid.log "CONTRADICTS item 1"
chk synthetic-three-mid.log "CONTRADICTS item 1, 2"
chk synthetic-no-boundary.log "CONTRADICTS item 3"
chk synthetic-order.log "CONTRADICTS item 3"
chk synthetic-fail.log "CONTRADICTS item 4"
python3 -I "$tool" --boundary "$data/pass-one-midwrite.log" "$data/truncated.log" >/dev/null 2>&1; [ $? -eq 1 ] && ok "boundary truncated exit 1" || bad "boundary truncated exit"
python3 -I "$tool" --boundary >/dev/null 2>&1; [ $? -eq 2 ] && ok "boundary no logs exit 2" || bad "boundary no logs exit"

# --cross-run (item 6): same hit offset in every run contradicts; default and --boundary output stay unchanged
x() { python3 -I "$tool" --cross-run "$@" > "$root/x.md" 2>&1; echo $?; }
[ "$(x "$data/report-2026-12-12.log" "$data/synthetic-crossrun-shifted.log")" = 0 ] && ok "crossrun differing exit 0" || bad "crossrun differing exit"
has "$root/x.md" "CROSSRUN CONSISTENT (hit offsets us: report-2026-12-12.log: 15950; synthetic-crossrun-shifted.log: 15940; distinct 2 of 2 runs)" "differing offsets -> CONSISTENT"
[ "$(x "$data/report-2026-12-12.log" "$data/pass-one-midwrite.log")" = 0 ] && ok "crossrun same exit 0" || bad "crossrun same exit"
has "$root/x.md" "CROSSRUN CONTRADICTS item 6 (hit offsets us: report-2026-12-12.log: 15950; pass-one-midwrite.log: 15950; distinct 1 of 2 runs)" "same offset -> CONTRADICTS item 6"
[ "$(x "$data/report-2026-12-12.log" "$data/pass-none.log")" = 0 ] && ok "crossrun one mid exit 0" || bad "crossrun one mid exit"
has "$root/x.md" "CROSSRUN INSUFFICIENT 1" "one mid-write -> INSUFFICIENT 1"
[ "$(x "$data/pass-none.log")" = 0 ] && ok "crossrun none exit 0" || bad "crossrun none exit"
has "$root/x.md" "CROSSRUN INSUFFICIENT 0" "no mid-write -> INSUFFICIENT 0"
[ "$(x "$data/report-2026-12-12.log" "$data/truncated.log")" = 1 ] && ok "crossrun truncated exit 1" || bad "crossrun truncated exit"
python3 -I "$tool" --boundary --cross-run "$data/report-2026-12-12.log" "$data/pass-one-midwrite.log" > "$root/bx.md" 2>&1
has "$root/bx.md" "CROSSRUN CONTRADICTS item 6" "boundary + cross-run"
has "$root/bx.md" "report-2026-12-12.log: CONSISTENT" "boundary lines kept with cross-run"
python3 -I "$tool" --boundary "$data/report-2026-12-12.log" "$data/pass-one-midwrite.log" 2>&1 | grep -q CROSSRUN && bad "boundary prints CROSSRUN" || ok "no CROSSRUN without flag"
python3 -I "$tool" "$data/report-2026-12-12.log" "$data/pass-one-midwrite.log" 2>&1 | grep -q CROSSRUN && bad "default prints CROSSRUN" || ok "no CROSSRUN in default"
python3 -I "$tool" --cross-run >/dev/null 2>&1; [ $? -eq 2 ] && ok "cross-run no logs exit 2" || bad "cross-run no logs exit"

python3 -I "$tool" "$root/nonexistent" >/dev/null 2>&1; [ $? -eq 2 ] && ok "unreadable exit 2" || bad "unreadable exit"
python3 -I "$tool" >/dev/null 2>&1; [ $? -eq 2 ] && ok "no args exit 2" || bad "no args exit"
# the run script's trailing "result: RESULT line seen ..." line must not replace the probe's RESULT PASS line
python3 -I "$tool" "$data/synthetic-runscript-result.log" > "$root/rs.md" 2>&1; rc=$?
[ $rc -eq 0 ] && ok "runscript result exit 0" || bad "runscript result exit $rc"
has "$root/rs.md" "| synthetic-runscript-result.log | PASS (scenes 9-12, flush errors 0, vsyncs 3349) |" "probe RESULT kept over run-script line"

[ $fail -eq 0 ] && echo "all passed"
exit $fail
