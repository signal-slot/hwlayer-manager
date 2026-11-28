#!/bin/sh
# Self-test for check-linux-board-results.sh.
# Run: sh scripts/check-linux-board-results.test.sh
# Fixtures are synthetic and live in scripts/testdata/linux-board-results/.
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-linux-board-results.sh
d=$here/testdata/linux-board-results
fail=0
t() { # name expected-rc expected-stdout-regex args...
    name=$1; erc=$2; re=$3; shift 3
    out=$(sh "$s" "$@" 2>/dev/null); rc=$?
    if [ "$rc" != "$erc" ] || ! printf '%s\n' "$out" | grep -Eq "$re"; then
        echo "FAIL $name: rc=$rc out=$out"; fail=1
    fi
}
tq() { # name expected-rc args... : exit code only
    name=$1; erc=$2; shift 2
    sh "$s" "$@" >/dev/null 2>&1; rc=$?
    [ "$rc" = "$erc" ] || { echo "FAIL $name: rc=$rc"; fail=1; }
}
t pass 0 '^$' "$d/good.md"
t pass-one-board 0 '^$' --board RPi5 "$d/good.md"
# (a) board section
t a-board 1 'bad-a-board.md:1: \[board RPi5\] no section' "$d/bad-a-board.md"
t a-named 1 '\[board Nope\] no section' --board Nope "$d/good.md"
t a-named-only 0 '^$' --board reTerminal "$d/bad-a-board.md"
# (b) rows
t b-row 1 '\[board RPi5\] no row A3' "$d/bad-b-row.md"
t b-blocked 1 '\[board NanoPC-T6\] row A5: BLOCKED without a reason' "$d/bad-b-blocked-reason.md"
t b-skipped 1 '\[board reTerminal\] row A6: verdict SKIPPED' "$d/bad-b-skipped.md"
# (c) host time
t c-time 1 '\[board RPi5\] row A4: host time' "$d/bad-c-time.md"
# (d) tag
t d-tag 1 '\[board RPi5\] row A2: tag "seen"' "$d/bad-d-tag.md"
# (e) disclaimer
t e-disclaimer 1 'bad-e-disclaimer.md:1: missing disclaimer' "$d/bad-e-disclaimer.md"
# usage errors
tq usage-none 2
tq usage-missing 2 "$d/missing.md"
tq usage-option 2 --bogus "$d/good.md"
tq usage-board-arg 2 --board
tq usage-two-files 2 "$d/good.md" "$d/good.md"
[ $fail = 0 ] && echo "check-linux-board-results.test.sh: all passed"
exit $fail
