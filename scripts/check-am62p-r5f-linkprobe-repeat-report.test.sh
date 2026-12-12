#!/bin/sh
# Test for check-am62p-r5f-linkprobe-repeat-report.sh: the good fixture passes,
# each failure fixture gives its fail line.
# Usage: sh scripts/check-am62p-r5f-linkprobe-repeat-report.test.sh
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-am62p-r5f-linkprobe-repeat-report.sh"
fx="$here/testdata/check-am62p-r5f-linkprobe-repeat-report"
fails=0
# want NAME DIR EXPECTED-RC PATTERN (grep -F on the output; empty = "ok FILE" only)
want() {
    page=$(ls "$fx/$2"/*.md | head -n 1)
    out=$(sh "$chk" "$page" 2>&1); rc=$?
    good=1
    [ "$rc" = "$3" ] || good=0
    if [ -z "$4" ]; then
        case $out in "ok "*) ;; *) good=0 ;; esac
    else printf '%s\n' "$out" | grep -Fq -- ": $4" || good=0; fi
    if [ $good = 1 ]; then echo "ok $1"; else echo "FAIL $1 (rc $rc)"; printf '%s\n' "$out"; fails=1; fi
}
want good good 0 ''
want bad-name bad-name 1 'file name is not am62p-r5f-link-probe-repeat-run-report-YYYY-MM-DD.md'
want bad-date bad-date 1 'file name date 2026-13-45 is not a valid calendar date'
want few-runs few-runs 1 '4 run blocks (RESULT and SCENE 10 lines), need at least 5'
want no-result no-result 1 'line 7: run block has no RESULT line'
want no-midwrite no-midwrite 1 'line 7: SCENE 10 line has no "mid-write <n>" count'
want untagged untagged 1 'line 7: run block not tagged "observed 2026-12-20"'
want no-link no-link 1 'no link to am62p-r5f-link-probe-run-report-2026-12-12.md'
want no-torizon no-torizon 1 'no TORIZON UP line'
want has-ip has-ip 1 'contains an IPv4 address'
want has-tty has-tty 1 'contains a /dev/tty* path'
want boot-id boot-id 1 'BOOT_ID with a value other than <omitted>'
# no argument: passes at the current tip (no real report, or a good one)
sh "$chk" >/dev/null 2>&1 && echo "ok no-argument" || { echo "FAIL no-argument"; fails=1; }
sh "$chk" -h >/dev/null 2>&1; [ $? = 2 ] && echo "ok usage-flag" || { echo "FAIL usage-flag"; fails=1; }
sh "$chk" /nonexistent.md >/dev/null 2>&1; [ $? = 1 ] && echo "ok unreadable" || { echo "FAIL unreadable"; fails=1; }
exit $fails
