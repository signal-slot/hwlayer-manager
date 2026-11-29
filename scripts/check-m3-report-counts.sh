#!/bin/sh
# Consistency of the numbers in an M3 AM62P report (layout of
# docs/m3-am62p-report-template.md): SCENE lines 1-8 once each, one RESULT
# line, latched/releases against commits, totals against per-scene sums, and
# the refused scenes listed against the SCENE lines that report a refusal.
# Text only, no hardware claim. Usage: check-m3-report-counts.sh REPORT.md
# Prints "COUNTS <name> PASS|FAIL|SKIP: <reason>"; exit 0 when no FAIL.
# A "SCENE n ...: commits changed while held" line is a failure note, not a
# scene line; it is not counted as a duplicate.
set -u
if [ $# -ne 1 ] || [ ! -f "$1" ]; then
    echo "usage: $0 REPORT.md" >&2
    exit 2
fi
out=$(awk '
function num(s) { return (s ~ /^[0-9]+$/) }
function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
function say(n, v, r) { printf "COUNTS %s %s: %s\n", n, v, r }
function field(line, key,    r) {
    if (match(line, key "[= ]+[0-9]+")) {
        r = substr(line, RSTART, RLENGTH); sub(/^[a-z]+[= ]+/, "", r); return r
    }
    return ""
}
/^```/ { fence = !fence; next }
fence && /^SCENE [0-9]+/ {
    if ($0 ~ /commits changed while held/) { next }
    n = $2 + 0; sl++
    seen[n]++
    if (n < 1 || n > 8) bad_range = bad_range " " n
    c[n] = field($0, "commits"); l[n] = field($0, "latched"); r_[n] = field($0, "released")
    if ($0 ~ /refused/ || $0 ~ /status -[0-9]+/) refl[n] = 1
    else if (match($0, /status [0-9]+/) && substr($0, RSTART + 7, RLENGTH - 7) != "0") refl[n] = 1
    next
}
fence && /^RESULT / { nres++; rline = $0; next }
fence { next }
/^#+ / {
    insec = (tolower($0) ~ /refused/)
    if (insec) sawsec = 1
    intable = 0
    next
}
/^\|/ {
    k = split($0, cell, "|")
    for (i = 1; i <= k; i++) cell[i] = trim(cell[i])
    lo = tolower($0)
    if (lo ~ /commits/ && lo ~ /latched/) {
        tc = tl = tr = 0
        for (i = 1; i <= k; i++) {
            h = tolower(cell[i])
            if (h ~ /^commits/) tc = i
            else if (h ~ /^latched/) tl = i
            else if (h ~ /^releas/) tr = i
        }
        intable = 1; next
    }
    if (intable && tc) {
        key = cell[2]
        if (key ~ /^[0-9]+$/) {
            trows++; tn[trows] = key
            tcs[trows] = cell[tc]; tls[trows] = cell[tl]; trs[trows] = tr ? cell[tr] : ""
        } else if (tolower(key) ~ /^(total|sum)/) {
            Tc = cell[tc]; Tl = cell[tl]; Tr = tr ? cell[tr] : ""; haveT = 1
        }
    }
    next
}
{ intable = 0 }
insec && !/^Filled by/ { sectext = sectext "\n" $0 }
END {
    if (sl == 0) say("scenes", "FAIL", "no SCENE lines in a fenced block")
    else {
        m = ""
        for (i = 1; i <= 8; i++) {
            if (seen[i] == 0) m = m " missing " i ";"
            else if (seen[i] > 1) m = m " duplicate " i ";"
        }
        if (bad_range != "") m = m " out of range" bad_range ";"
        if (m == "") say("scenes", "PASS", "SCENE 1 to 8 once each")
        else say("scenes", "FAIL", trim(m))
    }
    if (nres == 1) say("result", "PASS", "one RESULT line")
    else say("result", "FAIL", nres + 0 " RESULT lines")
    rv = ""
    if (nres == 1 && match(rline, /vsyncs[= ]+[0-9]+/)) {
        rv = substr(rline, RSTART, RLENGTH); sub(/^vsyncs[= ]+/, "", rv)
    }
    rcm = field(rline, "commits"); rlt = field(rline, "latched")
    bm = ""; nb = 0
    for (i = 1; i <= 8; i++) {
        if (num(c[i]) && num(l[i])) { nb++; if (l[i] + 0 > c[i] + 0) bm = bm " scene " i " latched " l[i] " > commits " c[i] ";" }
        if (num(c[i]) && num(r_[i])) { nb++; if (r_[i] + 0 > c[i] + 0) bm = bm " scene " i " releases " r_[i] " > commits " c[i] ";" }
    }
    for (j = 1; j <= trows; j++) {
        if (num(tcs[j]) && num(tls[j])) { nb++; if (tls[j] + 0 > tcs[j] + 0) bm = bm " table scene " tn[j] " latched " tls[j] " > commits " tcs[j] ";" }
        if (num(tcs[j]) && num(trs[j])) { nb++; if (trs[j] + 0 > tcs[j] + 0) bm = bm " table scene " tn[j] " releases " trs[j] " > commits " tcs[j] ";" }
    }
    if (num(rcm) && num(rlt)) { nb++; if (rlt + 0 > rcm + 0) bm = bm " RESULT latched " rlt " > commits " rcm ";" }
    if (haveT && num(Tc) && num(Tl)) { nb++; if (Tl + 0 > Tc + 0) bm = bm " total latched " Tl " > commits " Tc ";" }
    if (haveT && num(Tc) && num(Tr)) { nb++; if (Tr + 0 > Tc + 0) bm = bm " total releases " Tr " > commits " Tc ";" }
    if (nb == 0) say("bounds", "SKIP", "no numeric commit, latched or release counts")
    else if (bm != "") say("bounds", "FAIL", trim(bm))
    else say("bounds", "PASS", nb " comparisons, latched and releases <= commits")
    if (!haveT || !trows) say("totals", "SKIP", "no table with a Total row")
    else {
        sc = sl2 = sr = 0; ok = 1; tm = ""
        for (j = 1; j <= trows; j++) {
            if (!num(tcs[j]) || !num(tls[j])) ok = 0
            sc += tcs[j]; sl2 += tls[j]; sr += trs[j]
        }
        if (!ok || !num(Tc) || !num(Tl)) say("totals", "SKIP", "table counts are not numeric")
        else {
            if (sc != Tc + 0) tm = tm " commits total " Tc " != sum " sc ";"
            if (sl2 != Tl + 0) tm = tm " latched total " Tl " != sum " sl2 ";"
            if (num(Tr) && sr != Tr + 0) tm = tm " releases total " Tr " != sum " sr ";"
            if (num(rcm) && rcm + 0 != Tc + 0) tm = tm " RESULT commits " rcm " != table total " Tc ";"
            if (num(rlt) && rlt + 0 != Tl + 0) tm = tm " RESULT latched " rlt " != table total " Tl ";"
            if (tm == "") say("totals", "PASS", "table total equals the per-scene sums")
            else say("totals", "FAIL", trim(tm))
        }
    }
    detect = 0
    for (i = 1; i <= 8; i++) if (refl[i]) detect = 1
    if (!sawsec) say("refused", "SKIP", "no Refused scenes section")
    else {
        lo = tolower(sectext)
        anynum = 0
        t = sectext
        while (match(t, /[Ss]cenes? +[0-9]+([ ,\/&-]+(and +)?[0-9]+)*/)) {
            piece = substr(t, RSTART, RLENGTH); t = substr(t, RSTART + RLENGTH)
            sub(/^[Ss]cenes? +/, "", piece)
            if (piece ~ /^[0-9]+ *- *[0-9]+$/) {
                split(piece, rg, / *- */)
                for (q = rg[1] + 0; q <= rg[2] + 0; q++) { lst[q] = 1; anynum = 1 }
            } else {
                while (match(piece, /[0-9]+/)) { lst[substr(piece, RSTART, RLENGTH) + 0] = 1; anynum = 1; piece = substr(piece, RSTART + RLENGTH) }
            }
        }
        nn = split(sectext, sl_, "\n")
        for (q = 1; q <= nn; q++) {
            if (match(sl_[q], /^[ \t]*([-*]|\|) *[0-9]+ *([|:.)]| |$)/)) {
                x = sl_[q]; sub(/^[ \t]*([-*]|\|) */, "", x); sub(/[^0-9].*$/, "", x)
                lst[x + 0] = 1; anynum = 1
            }
        }
        none = (lo ~ /(^|[^a-z])(none|no scene)/)
        if (!anynum && !none) say("refused", "SKIP", "section lists no scene numbers")
        else if (!detect && anynum) say("refused", "SKIP", "no SCENE line reports a refusal in this format")
        else {
            m = ""
            for (i = 1; i <= 8; i++) {
                if (lst[i] && !refl[i]) m = m " scene " i " listed as refused, its SCENE line shows none;"
                if (!lst[i] && refl[i]) m = m " scene " i " refused on the console, not listed;"
            }
            if (m == "") say("refused", "PASS", "listed refused scenes match the SCENE lines")
            else say("refused", "FAIL", trim(m))
        }
    }
    if (rv != "") printf "COUNTS vsyncs %s\n", rv
}
' "$1") || exit 2
printf '%s\n' "$out"
case $out in
*"COUNTS "*" FAIL:"*) exit 1 ;;
esac
exit 0
