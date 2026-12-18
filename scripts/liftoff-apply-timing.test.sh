#!/bin/bash
# Host test for liftoff-apply-timing.py, with synthetic fixtures.
set -u
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/liftoff-apply-timing.py
fx=$here/liftoff-apply-timing-fixtures
work=$(mktemp -d "${TMPDIR:-/tmp}/apply-timing-test.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }
run() { python3 -I "$tool" "$@"; }
refuses() { local n=$1; shift; run "$@" >"$work/o" 2>&1; local rc=$?
    if [ "$rc" = 2 ] && [ -s "$work/o" ]; then ok "refuses: $n"; else bad "refuses: $n (rc=$rc)"; fi; }

run --board synth-board --date 2026-01-02 "$fx/run-1" "$fx/run-2" >"$work/t.md" 2>"$work/e" || { bad "run"; cat "$work/e"; }
[ ! -s "$work/e" ] && ok "no stderr" || bad "stderr"
# run-1 frame 0: med 1500000 ns -> 1.500; p10 1.000; p90 2.000; min 0.900; max 2.500; advise 22.5 us; engine 15.2 us
grep -q '^| 0 | alpha | 2 | accept | 1.500 | 1.000 | 2.000 | 0.900 | 2.500 | 5 | 22.5 | 15.2 | 2 |$' "$work/t.md" && ok "frame 0 row of run-1" || { bad "frame 0 row"; cat "$work/t.md"; }
grep -q '^| 1 | beta | 3 | reject | - | - | - | - | - | - | 14.6 | 15.2 | 0 |$' "$work/t.md" && ok "apply_n=0 frame has dashes" || bad "frame 1 row"
grep -q '^| 2 | gamma | - | accept | 3.000 | 2.500 | 3.500 | 2.000 | 4.000 | 3 | - | - | 1 |$' "$work/t.md" && ok "short apply_n and missing result line" || bad "frame 2 row"
# across runs: frame 0 medians 1.5 and 2.5 -> median 2.000, range 1.500 - 2.500
grep -q '^| 0 | alpha | 2.000 | 1.500 - 2.500 | 2 |$' "$work/t.md" && ok "across-runs frame 0" || bad "across-runs frame 0"
grep -q '^| 1 | beta | - | - | 0 |$' "$work/t.md" && ok "across-runs frame without statistics" || bad "across-runs frame 1"
grep -q '^| 2 | gamma | 3.000 | 3.000 - 3.000 | 1 |$' "$work/t.md" && ok "across-runs frame in one run" || bad "across-runs frame 2"
heads=$(grep -c '^###' "$work/t.md"); tagged=$(grep '^###' "$work/t.md" | grep -c 'observed (synth-board, 2026-01-02)')
[ "$heads" = 3 ] && [ "$tagged" = 3 ] && ok "every table header line carries the tag" || bad "tag lines ($tagged of $heads)"
grep -q '^### Run run-1' "$work/t.md" && ok "default label is the directory name" || bad "label default"
run --board b --date 2026-01-02 --label first "$fx/run-1" --label second "$fx/run-2" | grep -q '^### Run second' && ok "--label" || bad "--label"
if grep -Eiq 'ratio|faster|slower|speedup|x ?vs|advantage|than|%' "$work/t.md"; then bad "comparison wording in output"; else ok "no comparison wording"; fi
if grep '^| frame' "$work/t.md" | grep -Eiq 'ratio|vs|speed|board'; then bad "ratio or cross-board column"; else ok "no ratio or cross-board column"; fi
run --board b --date 2026-01-02 "$fx/run-1" >"$work/one.md" && grep -q '^| 0 | alpha | 1.500 .* | 1 |$' "$work/one.md" && grep -q '^| 0 | alpha | 1.500 | 1.500 - 1.500 | 1 |$' "$work/one.md" && ok "single run" || bad "single run"

refuses "no board" --date 2026-01-02 "$fx/run-1"
refuses "bad board" --board 'a b' --date 2026-01-02 "$fx/run-1"
refuses "no date" --board b "$fx/run-1"
refuses "bad date" --board b --date 2026-1-2 "$fx/run-1"
refuses "no run dir" --board b --date 2026-01-02
refuses "missing dir" --board b --date 2026-01-02 "$work/nope"
refuses "unknown option" --board b --date 2026-01-02 --x "$fx/run-1"
refuses "dangling label" --board b --date 2026-01-02 "$fx/run-1" --label z
refuses "duplicate labels" --board b --date 2026-01-02 "$fx/run-1" "$fx/run-1"
mkdir "$work/plain"; printf 'frame 0 a liftoff verdict=accept placed=1/1 planes=0:1 composed=- apply_ns=1 test_ns=1\n' >"$work/plain/liftoff.out"
refuses "no apply statistics" --board b --date 2026-01-02 "$work/plain"
mkdir "$work/bad"; printf 'frame 0 a liftoff verdict=accept apply_n=3 apply_med_ns=x\n' >"$work/bad/liftoff.out"
refuses "malformed apply field" --board b --date 2026-01-02 "$work/bad"
bash -n "$0" && ok "bash -n"
[ "$fail" = 0 ] && echo "all passed" || echo "FAILED"
exit "$fail"
