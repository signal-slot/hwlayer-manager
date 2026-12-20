#!/bin/sh
# Tests for check-coexistence-page.sh against the synthetic fixtures.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-coexistence-page.sh
fx=$here/check-coexistence-page-fixtures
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

# passing pages: generic board, the not-run escape, and the two boards that
# carry a per-board difference (ok3572-c: S49weston + ssh; bcm2711-cm4: the
# two-tag vocabulary and the no-ssh-in-section relaxation)
expect good-generic board-x-coexistence-2026-01-02.md 0 '^ok '
expect good-notrun board-x-notrun-coexistence-2026-01-02.md 0 '^ok '
expect good-ok3572-c ok3572-c-coexistence-2026-01-02.md 0 '^ok '
expect good-cm4 bcm2711-cm4-coexistence-2026-01-02.md 0 '^ok '
# lessee-compositor pages: the lease-client run citing the earlier two-harness
# result with both start orders marked not run, and the blocked-by-image variant
expect good-leaseclient ok3572-c-coexistence-2026-01-02-leaseclient.md 0 '^ok '
expect good-blocked ok3572-c-coexistence-2026-01-02-blocked.md 0 '^ok '

# failing pages: one line per missing element
expect no-verdict board-x-bad-noverdict-coexistence-2026-01-02.md 1 'FAIL .*: no verdict'
expect no-orders board-x-bad-orders-coexistence-2026-01-02.md 1 'FAIL .*: start orders: no record of order 1 and order 2'
expect no-twoharness board-x-bad-twoharness-coexistence-2026-01-02.md 1 'FAIL .*: two-harness drm-lease-manager result: no line with two harnesses'
expect no-leaseclient board-x-bad-leaseclient-coexistence-2026-01-02.md 1 'FAIL .*: no record of the compositor-as-lease-client case'
expect no-stateafter board-x-bad-stateafter-coexistence-2026-01-02.md 1 'FAIL .*: no .State after. heading'
expect no-ssh-confirm board-x-bad-noconfirm-coexistence-2026-01-02.md 1 'FAIL .*does not record the confirmation over ssh'
expect ok3572-no-restore ok3572-c-coexistence-2026-01-02-bad-restore.md 1 'FAIL .*does not name the restoration path .S49weston.'
expect leaseclient-no-restore ok3572-c-coexistence-2026-01-02-leaseclient-bad-restore.md 1 'FAIL .*does not name the restoration path .S49weston.'
expect leaseclient-no-ssh ok3572-c-coexistence-2026-01-02-leaseclient-bad-restore.md 1 'FAIL .*does not record the confirmation over ssh'
expect tags-generic board-x-bad-tags-coexistence-2026-01-02.md 1 'FAIL .*: missing evidence tags: read from source, not measured'
expect tags-cm4 bcm2711-cm4-coexistence-2026-01-02-bad-tags.md 1 'FAIL .*: missing evidence tags: inferred'

# several files: one bad makes rc 1, the good one still reports ok
out=$(sh "$script" "$fx/board-x-coexistence-2026-01-02.md" "$fx/board-x-bad-noverdict-coexistence-2026-01-02.md" 2>&1); rc=$?
if [ "$rc" -eq 1 ] && printf '%s\n' "$out" | grep -q '^ok ' && printf '%s\n' "$out" | grep -q '^FAIL '; then
    echo "pass mixed"
else echo "FAIL mixed (rc=$rc): $out"; fails=$((fails + 1)); fi

sh "$script" "$fx/does-not-exist.md" >/dev/null 2>&1; rc=$?
[ "$rc" -eq 2 ] && echo "pass missing-file" || { echo "FAIL missing-file (rc=$rc)"; fails=$((fails + 1)); }
sh "$script" >/dev/null 2>&1; rc=$?
[ "$rc" -eq 2 ] && echo "pass no-args" || { echo "FAIL no-args (rc=$rc)"; fails=$((fails + 1)); }

# the real CM4 page must pass through its documented per-board difference;
# it is a dated observation page, but skip quietly if it is ever moved
real=$here/../docs/observed/bcm2711-cm4-coexistence-2026-12-08.md
if [ -f "$real" ]; then
    out=$(sh "$script" "$real" 2>&1); rc=$?
    if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q '^ok '; then
        echo "pass real-cm4-page"
    else
        echo "FAIL real-cm4-page (rc=$rc): $out"; fails=$((fails + 1))
    fi
else
    echo "skip real-cm4-page (page not present)"
fi

[ "$fails" -eq 0 ] && echo "all passed"
[ "$fails" -eq 0 ]