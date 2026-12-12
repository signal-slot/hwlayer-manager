#!/bin/sh
# Test for check-am62p-r5f-readiness-report.sh: the good fixture passes, each
# failure fixture gives its fail line. Usage: sh scripts/check-am62p-r5f-readiness-report.test.sh
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-am62p-r5f-readiness-report.sh"
fx="$here/testdata/check-am62p-r5f-readiness-report"
fails=0
# want NAME FIXTURE-DIR EXPECTED-RC PATTERN (grep -F; empty = exactly "ok")
want() {
    page=$(ls "$fx/$2"/*.md | head -n 1)
    out=$(sh "$chk" "$page" 2>&1); rc=$?
    good=1
    [ "$rc" = "$3" ] || good=0
    if [ -z "$4" ]; then [ "$out" = ok ] || good=0
    else printf '%s\n' "$out" | grep -Fq -- "fail: $4" || good=0; fi
    if [ $good = 1 ]; then echo "ok $1"; else echo "FAIL $1 (rc $rc)"; printf '%s\n' "$out"; fails=1; fi
}
want good good 0 ''
want bad-date bad-date 1 'file name date 2026-13-45 is not a valid calendar date'
want bad-name bad-name 1 'file name is not am62p-r5f-readiness-YYYY-MM-DD.md'
want few-runs few-runs 1 '2 RESULT lines in code blocks, need at least 3 runs'
want no-ready no-ready 1 'no SCENE line for case ready'
want no-failed no-failed 1 'no SCENE line for case failed'
want no-timeout no-timeout 1 'no SCENE line for case timeout'
want untagged-figure untagged-figure 1 'line 27: figure in cycles or ns without "observed 2026-12-14"'
want wrong-date-tag wrong-date-tag 1 'line 27: figure in cycles or ns without "observed 2026-12-14"'
want no-nm-dma no-nm-dma 1 'no "not measured" statement naming DMA-done interrupts'
want no-nm-display no-nm-display 1 'no "not measured" statement naming display'
want no-nm-m3 no-nm-m3 1 'no "not measured" statement naming M3'
want claims-m3 claims-m3 1 'line 5: milestone claimed as reached'
want no-torizon no-torizon 1 'last line is not TORIZON UP'
want torizon-not-last torizon-not-last 1 'last line is not TORIZON UP'
# usage errors exit 2
sh "$chk" >/dev/null 2>&1; [ $? = 2 ] && echo "ok usage-none" || { echo "FAIL usage-none"; fails=1; }
sh "$chk" /nonexistent.md >/dev/null 2>&1; [ $? = 2 ] && echo "ok usage-missing" || { echo "FAIL usage-missing"; fails=1; }
sh "$chk" -h >/dev/null 2>&1; [ $? = 2 ] && echo "ok usage-flag" || { echo "FAIL usage-flag"; fails=1; }
exit $fails
