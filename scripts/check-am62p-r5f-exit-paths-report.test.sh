#!/bin/sh
# Test for check-am62p-r5f-exit-paths-report.sh: the good fixture passes, each
# failure fixture gives its fail text. Fixtures are synthetic.
# Usage: sh scripts/check-am62p-r5f-exit-paths-report.test.sh
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-am62p-r5f-exit-paths-report.sh"
fx="$here/testdata/check-am62p-r5f-exit-paths-report"
fails=0
# want NAME DIR EXPECTED-RC PATTERN (grep -F in output; empty = "ok <file>")
want() {
    page=$(ls "$fx/$2"/*.md | head -n 1)
    out=$(sh "$chk" "$page" 2>&1); rc=$?
    good=1
    [ "$rc" = "$3" ] || good=0
    if [ -z "$4" ]; then case $out in "ok "*) ;; *) good=0 ;; esac
    else printf '%s\n' "$out" | grep -Fq -- "$4" || good=0; fi
    if [ $good = 1 ]; then echo "ok $1"; else echo "FAIL $1 (rc $rc)"; printf '%s\n' "$out"; fails=1; fi
}
want good good 0 ''
want bad-name bad-name 1 'file name is not'
want title-date title-date 1 'title does not carry the file name date'
want no-exit4 no-exit4 1 'no entry for exit 4'
want no-timeout no-timeout 1 'no entry for --timeout expiry'
want dup-exit130 dup-exit130 1 '2 entries for exit 130'
want no-status no-status 1 'does not quote the exit status'
want wrong-status wrong-status 1 'quotes status 130, expected 143'
want no-reason no-reason 1 'without a reason'
want bad-obs-date bad-obs-date 1 'invalid date 2026-13-45'
want ip ip 1 'IPv4 address'
want tty tty 1 '/dev/tty path'
want boot-id boot-id 1 'BOOT_ID with a value'
want no-torizon no-torizon 1 'last line is not TORIZON UP'
want torizon-not-last torizon-not-last 1 'last line is not TORIZON UP'
# several files at once: one good, one bad -> rc 1
out=$(sh "$chk" "$fx"/good/*.md "$fx"/ip/*.md 2>&1); rc=$?
if [ "$rc" = 1 ] && printf '%s\n' "$out" | grep -q '^ok ' && printf '%s\n' "$out" | grep -q '^fail '; then
    echo "ok two-files"; else echo "FAIL two-files (rc $rc)"; fails=1; fi
# unreadable file: rc 1; option: rc 2
out=$(sh "$chk" "$fx/none.md" 2>&1); [ $? = 1 ] && echo "ok unreadable" || { echo "FAIL unreadable"; fails=1; }
out=$(sh "$chk" -x 2>&1); [ $? = 2 ] && echo "ok usage" || { echo "FAIL usage"; fails=1; }
# no arguments: passes at the current tree (no report yet, or reports pass)
out=$(sh "$chk" 2>&1); [ $? = 0 ] && echo "ok no-args" || { echo "FAIL no-args"; printf '%s\n' "$out"; fails=1; }
[ $fails = 0 ] && echo "all passed"
exit $fails
