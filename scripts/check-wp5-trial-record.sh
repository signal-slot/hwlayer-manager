#!/bin/sh
# Structural check of WP5 compositor-trial records (docs/wp5-trial-<board>-<date>.md).
# Usage: check-wp5-trial-record.sh FILE...
# Each failure prints "FAIL <file>: <reason>"; exit 1 if any, 0 otherwise
# (prints "ok <file>" per clean file), 2 on a usage error or a missing file.
# See check-wp5-trial-record-README.md.
set -u

if [ "$#" -eq 0 ]; then
    echo "usage: check-wp5-trial-record.sh FILE..." >&2
    exit 2
fi

status=0
for f in "$@"; do
    if [ ! -f "$f" ]; then
        echo "error: $f not found" >&2
        exit 2
    fi
    out=$(awk -v file="$f" '
    function fail(r) { print "FAIL " file ": " r; bad = 1 }
    function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
    function closesec() {
        # evaluate the section that just ended
        if (sec_open_notmeasured && !sec_not_run)
            fail("row near line " nm_line " says \"not measured\" in the last column and the section has no \"TEST_ONLY not run\" line")
        if (sec_is_unit) { units_seen = 1; if (sec_same || sec_diff) units_ok = 1 }
        if (sec_is_look) { look_seen = 1 }
        sec_open_notmeasured = 0; sec_not_run = 0; sec_is_unit = 0
        sec_same = 0; sec_diff = 0; sec_is_look = 0
    }
    BEGIN {
        hdr = "| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |"
    }
    {
        line = $0; sub(/\r$/, "", line)
        low = tolower(line)
        if (line ~ /^```/) infence = !infence
        if (!infence && line ~ /^#+[ \t]/) {
            closesec()
            sec_is_unit = (low ~ /units?([^a-z]|$)/ || low ~ /before.*after/)
            # The read-only look of a blocked record: a heading naming it, or
            # the "Observed <date>" section convention this repo uses.
            sec_is_look = (low ~ /read-only look/ || low ~ /observed/)
            intable = 0
            next
        }
        if (low ~ /blocked by image/) blocked = 1
        if (low ~ /weston[^0-9]*[0-9]+\.[0-9]+/) weston = 1
        if (low ~ /dumps agree|dumps differ/) dumps = 1
        if (low ~ /test_only not run/) sec_not_run = 1
        if (line ~ /(^|[^A-Za-z])SAME([^A-Za-z]|$)/) sec_same = 1
        if (line ~ /^(@@|\+\+\+ |--- )/) sec_diff = 1
        if (infence && line ~ /^diff /) sec_diff = 1

        if (!infence && trim(line) == hdr) {
            tables++; intable = 1; state = 1; next
        }
        if (intable) {
            t = trim(line)
            if (t !~ /^\|/) { intable = 0; next }
            # The separator row, and only it, is skipped: a row of dashes,
            # colons and pipes.  Without one the first line after the header
            # is a data row and is checked like the rest.
            if (state == 1 && t ~ /^[|:.-]+$/ && t ~ /-/) { state = 2; next }
            body = t; sub(/^\|/, "", body); sub(/\|$/, "", body)
            n = split(body, cells, /\|/)
            if (n != 5) { fail("line " NR ": table row has " n " cells, expected 5"); next }
            c = tolower(trim(cells[5]))
            if (c ~ /not measured/) { sec_open_notmeasured = 1; nm_line = NR }
            rows++
            # kept for the blocked-record rule, judged in END
            w = tolower(trim(cells[2])); sm = tolower(trim(cells[4]))
            if (!(w ~ /^blocked/ || w ~ /^(—|-|n\/a)$/)) { if (!wbad) wbad = NR }
            if (!(sm ~ /^blocked/ || sm ~ /^(—|-|n\/a)$/)) { if (!sbad) sbad = NR }
            if (trim(cells[3]) == "" || trim(cells[5]) == "") { if (!ebad) ebad = NR }
        }
    }
    END {
        closesec()
        if (blocked && !tables) {
            if (!look_seen) fail("blocked by image, but no section showing the read-only look (heading naming \"read-only look\" or \"observed\")")
        } else if (blocked && tables) {
            if (!look_seen) fail("blocked by image with view tables, but no section showing the read-only look (heading naming \"read-only look\" or \"observed\")")
            if (wbad) fail("blocked by image, but the compositor cell of the row at line " wbad " holds a placement; it must be a blocked marker (blocked, blocked by image, n/a, - or —)")
            if (sbad) fail("blocked by image, but the same? cell of the row at line " sbad " is not a blocked marker (blocked, n/a, - or —)")
            if (ebad) fail("blocked by image, but the advice or TEST_ONLY cell of the row at line " ebad " is empty")
        } else {
            if (!tables) fail("no section 4 table with the exact header, and no \"blocked by image\"")
            else if (!rows) fail("the table has no rows")
            if (!weston) fail("no Weston version line")
            if (!dumps) fail("no statement that two state dumps were compared (\"dumps agree\" or \"dumps differ\")")
            if (!units_seen) fail("no unit before/after section (heading naming the units)")
            else if (!units_ok) fail("unit before/after section has neither \"SAME\" nor an explicit diff")
        }
        if (!bad) print "ok " file
        exit bad
    }' "$f")
    rc=$?
    # file-name checks
    b=$(basename "$f")
    nm=$(printf '%s\n' "$b" | awk '
    {
        if (match($0, /^wp5-trial-[a-z0-9][a-z0-9-]*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]\.md$/) == 0) { print "pattern"; exit }
        s = substr($0, length($0) - 12, 10)
        split(s, d, "-"); y = d[1] + 0; m = d[2] + 0; dd = d[3] + 0
        dim = 31
        if (m == 4 || m == 6 || m == 9 || m == 11) dim = 30
        if (m == 2) dim = ((y % 4 == 0 && y % 100 != 0) || y % 400 == 0) ? 29 : 28
        if (m < 1 || m > 12 || dd < 1 || dd > dim) print "date"
    }')
    case $nm in
    pattern) echo "FAIL $f: file name does not match wp5-trial-<board>-<YYYY-MM-DD>.md"; status=1 ;;
    date) echo "FAIL $f: file name date is not a real date"; status=1 ;;
    esac
    if [ "$rc" -ne 0 ]; then
        printf '%s\n' "$out" | grep '^FAIL '
        status=1
    elif [ -z "$nm" ]; then
        printf '%s\n' "$out"
    fi
done
exit "$status"
