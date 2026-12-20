#!/bin/sh
# Tests for check-wp5-trial-record.sh against the synthetic fixtures.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-wp5-trial-record.sh
fx=$here/check-wp5-trial-record-fixtures
fails=0

expect() { # name file want_rc pattern
    out=$(sh "$script" "$fx/$2" 2>&1); rc=$?
    if [ "$rc" -ne "$3" ] || ! printf '%s\n' "$out" | grep -qE -- "$4"; then
        echo "FAIL $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "pass $1"
    fi
}

expect good wp5-trial-board-x-2026-01-02.md 0 '^ok '
expect good-not-run-reason wp5-trial-board-y-2026-01-02.md 0 '^ok '
expect good-diff wp5-trial-good-diff-2026-01-02.md 0 '^ok '
expect good-blocked wp5-trial-blocked-2026-01-02.md 0 '^ok '
expect good-blocked-observed wp5-trial-blocked-observed-2026-01-02.md 0 '^ok '
expect name-pattern notarecord.md 1 'FAIL .*: file name does not match'
expect name-date wp5-trial-board-x-2026-02-30.md 1 'FAIL .*: file name date is not a real date'
expect no-table wp5-trial-bad-notable-2026-01-02.md 1 'FAIL .*: no section 4 table'
expect cells wp5-trial-bad-cells-2026-01-02.md 1 'FAIL .*: line [0-9]+: table row has 4 cells'
expect no-separator wp5-trial-bad-nosep-2026-01-02.md 1 'FAIL .*: line [0-9]+: table row has 4 cells'
expect second-table wp5-trial-bad-second-table-2026-01-02.md 1 'FAIL .*: line [0-9]+: table row has 4 cells'
expect not-measured wp5-trial-bad-notrun-2026-01-02.md 1 'FAIL .*: row near line .*TEST_ONLY not run'
expect not-measured-other-section wp5-trial-bad-notrun-othersec-2026-01-02.md 1 'FAIL .*: row near line .*TEST_ONLY not run'
expect no-weston wp5-trial-bad-noweston-2026-01-02.md 1 'FAIL .*: no Weston version line'
expect no-dumps wp5-trial-bad-nodumps-2026-01-02.md 1 'FAIL .*: no statement that two state dumps'
expect no-units wp5-trial-bad-nounits-2026-01-02.md 1 'FAIL .*: no unit before/after section'
expect units-no-verdict wp5-trial-bad-unitverdict-2026-01-02.md 1 'FAIL .*: unit before/after section has neither'
expect blocked-no-look wp5-trial-bad-blocked-nolook-2026-01-02.md 1 'FAIL .*: blocked by image, but no section'
expect good-blocked-tables wp5-trial-blocked-tables-2026-01-02.md 0 '^ok '
expect blocked-tables-weston-plane wp5-trial-bad-blocked-weston-plane-2026-01-02.md 1 'FAIL .*: blocked by image, but the compositor cell'
expect blocked-tables-no-look wp5-trial-bad-blocked-tables-nolook-2026-01-02.md 1 'FAIL .*: blocked by image with view tables, but no section'
expect blocked-tables-empty-advice wp5-trial-bad-blocked-empty-advice-2026-01-02.md 1 'FAIL .*: blocked by image, but the advice or TEST_ONLY cell'
expect blocked-with-table wp5-trial-bad-blocked-table-2026-01-02.md 1 'FAIL .*: blocked by image, but the compositor cell'

# several files: one bad makes rc 1, the good one still reports ok
out=$(sh "$script" "$fx/wp5-trial-board-x-2026-01-02.md" "$fx/notarecord.md" 2>&1); rc=$?
if [ "$rc" -eq 1 ] && printf '%s\n' "$out" | grep -q '^ok ' && printf '%s\n' "$out" | grep -q '^FAIL '; then
    echo "pass mixed"
else echo "FAIL mixed (rc=$rc): $out"; fails=$((fails + 1)); fi

sh "$script" "$fx/does-not-exist.md" >/dev/null 2>&1; rc=$?
[ "$rc" -eq 2 ] && echo "pass missing-file" || { echo "FAIL missing-file (rc=$rc)"; fails=$((fails + 1)); }
sh "$script" >/dev/null 2>&1; rc=$?
[ "$rc" -eq 2 ] && echo "pass no-args" || { echo "FAIL no-args (rc=$rc)"; fails=$((fails + 1)); }

[ "$fails" -eq 0 ] && echo "all passed"
[ "$fails" -eq 0 ]
