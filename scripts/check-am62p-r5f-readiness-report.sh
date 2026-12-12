#!/bin/sh
# Check the dated AM62P R5F readiness fences report
# docs/fences/am62p-r5f-readiness-YYYY-MM-DD.md.
# Usage: sh scripts/check-am62p-r5f-readiness-report.sh PAGE
# Output: 'ok', or one 'fail: <reason>' per problem. Exit 0 ok, 1 fail, 2 usage.
# See check-am62p-r5f-readiness-report-README.md. The M3-claim rule is the one of
# scripts/check-fence-board-page.sh (rule (a) of check-fence-claims.sh).

case ${1:-} in -*) echo "usage: check-am62p-r5f-readiness-report.sh PAGE" >&2; exit 2 ;; esac
if [ $# -ne 1 ] || [ ! -f "$1" ] || [ ! -r "$1" ]; then
    echo "usage: check-am62p-r5f-readiness-report.sh PAGE" >&2
    exit 2
fi
f=$1
base=${f##*/}
date=
case $base in
am62p-r5f-readiness-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
    stem=${base%.md}
    date=${stem#"${stem%??????????}"}
    ;;
esac

valid_date() { # YYYY-MM-DD
    y=${1%%-*}; r=${1#*-}; m=${r%%-*}; d=${r#*-}
    case $m in 01|03|05|07|08|10|12) max=31 ;; 04|06|09|11) max=30 ;;
    02) if [ $((y % 4)) -eq 0 ] && { [ $((y % 100)) -ne 0 ] || [ $((y % 400)) -eq 0 ]; }
        then max=29; else max=28; fi ;;
    *) return 1 ;; esac
    case $d in 0[1-9]|[12][0-9]|3[01]) ;; *) return 1 ;; esac
    d=${d#0}
    [ "$d" -le "$max" ]
}

rc=0
if [ -z "$date" ]; then
    echo "fail: file name is not am62p-r5f-readiness-YYYY-MM-DD.md"
    rc=1
elif ! valid_date "$date"; then
    echo "fail: file name date $date is not a valid calendar date"
    rc=1
fi

out=$(awk -v D="$date" '
BEGIN { } function flush(   l) {
    if (para != "") {
        l = tolower(para)
        if (l ~ /not measured/) {
            if (l ~ /dma[- ]done/ && l ~ /interrupt/) nm_dma = 1
            if (l ~ /display/) nm_disp = 1
            if (l ~ /(^|[^a-z0-9_])m3([^a-z0-9_]|$)/) nm_m3 = 1
        }
    }
    para = ""
}
BEGIN { } function figure(l) {
    return (l ~ /[0-9]([ \t]*)(cycles?|ns)([^a-z0-9_]|$)/ || l ~ /(^|[^a-z0-9_])(cycles?|ns)[ \t]*[=:][ \t]*[0-9]/)
}
{ sub(/\r$/, "") }
/^[ \t]*(```|~~~)/ {
    flush()
    if (!inblk) { inblk = 1; blktag = (prevnb != "" && D != "" && index(prevnb, "observed " D)) || (D != "" && index($0, "observed " D)) }
    else inblk = 0
    next
}
{
    line = $0
    l = tolower(line)
    if (line ~ /[^ \t]/) prevnb = line
    if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
        l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
        printf "fail: line %d: milestone claimed as reached\n", NR
    if (D != "" && figure(l)) {
        ok = (D != "" && index(line, "observed " D)) || (inblk && blktag)
        if (!ok) printf "fail: line %d: figure in cycles or ns without \"observed %s\"\n", NR, D
    }
    if (inblk) {
        if (line ~ /^[ \t]*RESULT([^A-Za-z0-9_]|$)/) results++
        if (line ~ /^[ \t]*SCENE([^A-Za-z0-9_]|$)/) {
            if (l ~ /(^|[^a-z0-9_])ready([^a-z0-9_]|$)/) c_ready = 1
            if (l ~ /(^|[^a-z0-9_])failed([^a-z0-9_]|$)/) c_failed = 1
            if (l ~ /(^|[^a-z0-9_])timeout([^a-z0-9_]|$)/) c_timeout = 1
        }
        if (line ~ /[^ \t]/) lastline = (line ~ /^[ \t]*TORIZON UP[ \t]*$/) ? "up" : "other"
        next
    }
    if (line !~ /[^ \t]/) { flush(); next }
    lastline = (line ~ /^[ \t]*TORIZON UP[ \t]*$/) ? "up" : "other"
    if (line ~ /^[ \t]*([-*+]|[0-9]+[.)])[ \t]/) flush()
    para = para " " line
}
END {
    flush()
    if (results < 3) printf "fail: %d RESULT lines in code blocks, need at least 3 runs\n", results
    if (!c_ready) print "fail: no SCENE line for case ready"
    if (!c_failed) print "fail: no SCENE line for case failed"
    if (!c_timeout) print "fail: no SCENE line for case timeout"
    if (!nm_dma) print "fail: no \"not measured\" statement naming DMA-done interrupts"
    if (!nm_disp) print "fail: no \"not measured\" statement naming display"
    if (!nm_m3) print "fail: no \"not measured\" statement naming M3"
    if (lastline != "up") print "fail: last line is not TORIZON UP"
}' "$f")
if [ -n "$out" ]; then
    printf '%s\n' "$out"
    rc=1
fi
[ $rc -eq 0 ] && echo ok
exit $rc
