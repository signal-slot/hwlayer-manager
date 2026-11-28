#!/bin/sh
# Self-test for check-board-results.sh.
# Run: sh scripts/check-board-results.test.sh
#
# Part 1 uses the checked-in docs under testdata/board-results.
# Part 2 writes small fixture docs under a mktemp directory.
# The checker reads dated results docs (tables), not raw board logs: it has
# no VERDICT line and no trace-count check. So "truncated log" means a doc
# cut off before its rows, and there is no mismatched-count case.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-board-results.sh
data=$here/testdata/board-results
fail=0

if sh "$script" "$data/good.md" >/dev/null; then echo "ok   good.md"
else echo "FAIL good.md should pass"; fail=1; fi

if sh "$script" "$data/good-primary.md" >/dev/null; then echo "ok   good-primary.md"
else echo "FAIL good-primary.md should pass"; fail=1; fi

# expect FILE PATTERN: exactly one problem line, matching PATTERN, exit 1.
expect() {
    out=$(sh "$script" "$data/$1"); rc=$?
    n=$(printf '%s\n' "$out" | grep -c .)
    if [ "$rc" -eq 1 ] && [ "$n" -eq 1 ] && printf '%s\n' "$out" | grep -q "$2"; then
        echo "ok   $1"
    else
        echo "FAIL $1 (rc=$rc): $out"; fail=1
    fi
}
expect missing-row.md 'board "nanopc-t6": no row A3'
expect missing-time.md 'row A2: host time'
expect missing-tag.md 'row A1: tag'
expect missing-disclaimer.md 'missing disclaimer'
expect half-disclaimer.md 'missing disclaimer'
expect unknown-verdict.md 'row A1: verdict "MAYBE"'

sh "$script" >/dev/null 2>&1
if [ $? -eq 2 ]; then echo "ok   usage"; else echo "FAIL usage"; fail=1; fi
sh "$script" "$data/nope.md" >/dev/null 2>&1
if [ $? -eq 2 ]; then echo "ok   not a file"; else echo "FAIL not a file"; fail=1; fi

# ---- part 2: fixtures under mktemp ----------------------------------------
root=$(mktemp -d "${TMPDIR:-.}/cbr-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM

# head FILE: title, disclaimer, board section, table header.
head_of() {
    {
        echo '# Synthetic results'
        echo
        echo 'Portability evidence: these runs never count toward M1, M2 or M3.'
        echo
        echo '## Board: testboard'
        echo
        echo '| Row | Verdict | Host time | Tag | Detail |'
        echo '|---|---|---|---|---|'
    } > "$1"
}
# row FILE ID VERDICT DETAIL
row() {
    echo "| $2 | $3 | 2026-11-28T10:00:00Z | observed | $4 |" >> "$1"
}
# rows FILE: A1..A6 PASS
rows_pass() {
    for i in 1 2 3 4 5 6; do row "$1" "A$i" PASS ok; done
}

# check NAME WANT_RC PATTERN: run on $root/NAME.md; PATTERN empty = no output.
check() {
    out=$(sh "$script" "$root/$1.md" 2>&1); rc=$?
    if [ "$rc" -ne "$2" ]; then echo "FAIL $1: rc=$rc want $2: $out"; fail=1; return; fi
    if [ -z "$3" ]; then
        if [ -z "$out" ]; then echo "ok   $1"
        else echo "FAIL $1: unexpected output: $out"; fail=1; fi
    elif printf '%s\n' "$out" | grep -q "$3"; then echo "ok   $1"
    else echo "FAIL $1: no match for '$3': $out"; fail=1; fi
}

# full A1-A6 PASS
head_of "$root/pass.md"; rows_pass "$root/pass.md"
check pass 0 ''

# a FAIL row is a valid recorded result: structure is fine, exit 0
head_of "$root/fail.md"
row "$root/fail.md" A1 PASS ok
row "$root/fail.md" A2 FAIL 'frames dropped'
for i in 3 4 5 6; do row "$root/fail.md" "A$i" PASS ok; done
check fail 0 ''

# BLOCKED row with its reason: valid, exit 0
head_of "$root/blocked.md"
for i in 1 2 3 4; do row "$root/blocked.md" "A$i" PASS ok; done
row "$root/blocked.md" A5 BLOCKED 'sink offers one mode'
row "$root/blocked.md" A6 PASS ok
check blocked 0 ''

# verdict outside the allowed set is reported
head_of "$root/badverdict.md"
row "$root/badverdict.md" A1 BLOCKD 'typo'
for i in 2 3 4 5 6; do row "$root/badverdict.md" "A$i" PASS ok; done
check badverdict 1 'row A1: verdict "BLOCKD"'

# missing row: A4 absent
head_of "$root/missing.md"
for i in 1 2 3 5 6; do row "$root/missing.md" "A$i" PASS ok; done
check missing 1 'board "testboard": no row A4'

# duplicate row
head_of "$root/dup.md"; rows_pass "$root/dup.md"
row "$root/dup.md" A2 PASS again
check dup 1 'duplicate row A2'

# unknown row id
head_of "$root/a7.md"; rows_pass "$root/a7.md"
row "$root/a7.md" A7 PASS extra
check a7 1 'unknown row id A7'

# truncated doc: cut off after the table header, so all six rows are missing
head_of "$root/trunc.md"
out=$(sh "$script" "$root/trunc.md" 2>&1); rc=$?
n=$(printf '%s\n' "$out" | grep -c 'no row A')
if [ "$rc" -eq 1 ] && [ "$n" -eq 6 ]; then echo "ok   truncated"
else echo "FAIL truncated: rc=$rc rows-missing=$n: $out"; fail=1; fi

# truncated doc: cut before any board section
{
    echo '# Synthetic results'
    echo
    echo 'Portability evidence: these runs never count toward M1, M2 or M3.'
} > "$root/noboard.md"
check noboard 1 'no board section'

# empty file: both findings, still exit 1
: > "$root/empty.md"
check empty 1 'no board section'

# a bad row in the second of two files still gives exit 1 overall
out=$(sh "$script" "$root/pass.md" "$root/missing.md" 2>&1); rc=$?
if [ "$rc" -eq 1 ] && printf '%s\n' "$out" | grep -q 'missing.md:.*no row A4' &&
    ! printf '%s\n' "$out" | grep -q 'pass.md'; then echo "ok   two files"
else echo "FAIL two files: rc=$rc: $out"; fail=1; fi

exit "$fail"
