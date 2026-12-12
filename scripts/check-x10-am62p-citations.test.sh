#!/bin/sh
# Test for check-x10-am62p-citations.sh using fixture trees.
here=$(cd "$(dirname "$0")" && pwd)
fx="$here/testdata/check-x10-am62p-citations"
chk="$here/check-x10-am62p-citations.sh"
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
# mk NAME OPEN-ISSUES STATUS [report-fixture:destination-name ...]
mk() {
    t="$tmp/$1"; mkdir -p "$t/docs/fences"
    cp "$fx/$2" "$t/docs/open-issues.md"
    cp "$fx/$3" "$t/docs/fences/status.md"
    cp "$fx/roadmap.md" "$t/docs/m3-remaining-roadmap.md"
    shift 3
    for p in "$@"; do cp "$fx/${p%%:*}" "$t/docs/${p#*:}"; done
}
# expect NAME WANT-RC TEXT [flag]
expect() {
    n=$1; want=$2; text=$3; flag=$4
    out=$(sh "$chk" $flag "$tmp/$n"); rc=$?
    if [ "$rc" -ne "$want" ] || ! printf '%s' "$out" | grep -q "$text"; then
        echo "FAIL $n (rc $rc, want $want, text '$text'): $out"; fail=1
    else echo "ok $n"; fi
}
G=good-report.md
mk empty open-issues-none.md status.md
expect empty 0 "ok: 0"
expect empty 1 "no readiness report cited" --require
mk good open-issues-ok.md status.md "$G:fences/am62p-r5f-readiness-2026-12-20.md"
expect good 0 "ok: 1 citation"
expect good 0 "1 readiness" --require
mk undated open-issues-undated.md status.md "$G:fences/am62p-r5f-readiness-2026-12-20.md"
expect undated 1 "without a date"
mk missing open-issues-missing.md status.md "$G:fences/am62p-r5f-readiness-2026-12-20.md"
expect missing 1 "does not exist"
mk badreport open-issues-badreport.md status.md "bad-report.md:fences/am62p-r5f-readiness-bad.md"
expect badreport 1 "no TORIZON UP"
mk exitpath open-issues-none.md status-exit.md "$G:am62p-r5f-exit-paths-run-report-2026-12-21.md"
expect exitpath 0 "ok: 1 citation"
expect exitpath 1 "no readiness report cited" --require
rm "$tmp/exitpath/docs/am62p-r5f-exit-paths-run-report-2026-12-21.md"
expect exitpath 1 "does not exist"
[ "$fail" -eq 0 ] && echo "all passed"
exit $fail
