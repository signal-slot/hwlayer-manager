#!/bin/sh
# Check the format of the SoW risk audit (docs/sow-risks.md and its parts).
# Usage: check-sow-risks.sh [--full] [--root DIR] FILE...
# See scripts/check-sow-risks-README.md. Prints one line per failure
# ("<file>:<line>: <reason>") and exits 1; prints "ok" and exits 0 otherwise.
# A missing file or root is a usage error (message on stderr, exit 2).
set -u

here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
full=0
tab=$(printf '\t')

usage() { echo "usage: $0 [--full] [--root DIR] FILE..." >&2; exit 2; }

while [ $# -gt 0 ]; do
    case $1 in
    --full) full=1 ;;
    --root)
        [ $# -ge 2 ] || usage
        root=$2
        shift
        ;;
    --) shift; break ;;
    -*) echo "error: unknown option $1" >&2; usage ;;
    *) break ;;
    esac
    shift
done

if [ ! -d "$root" ]; then
    echo "error: root $root not found" >&2
    exit 2
fi
if [ ! -f "$root/SoW.md" ]; then
    echo "error: $root/SoW.md not found" >&2
    exit 2
fi
if [ $# -eq 0 ]; then
    set -- "$root/docs/sow-risks.md"
fi
for f in "$@"; do
    if [ ! -f "$f" ]; then
        echo "error: $f not found" >&2
        exit 2
    fi
done

# The awk program reads one file and prints records:
#   F<TAB>line<TAB>reason     a failure
#   Q<TAB>line<TAB>text       quote text that must occur in SoW.md
#   P<TAB>line<TAB>token      path that must exist under the root
awk_prog='
function emit(n, msg) { printf "F\t%d\t%s\n", n, msg }
function trim(s) { sub(/^[ \t]+/, "", s); sub(/[ \t\r]+$/, "", s); return s }
function endbullet(   n, i, tok, t, haspath, parts) {
    if (!inb) return
    inb = 0
    haspath = 0
    n = split(btext, parts, "`")
    for (i = 2; i < n; i += 2) {
        tok = parts[i]
        if (tok ~ /[ *<$]/) continue
        sub(/#.*$/, "", tok)
        sub(/:[0-9]+(-[0-9]+)?$/, "", tok)
        if (tok == "") continue
        if (tok ~ /\// || tok ~ /\.(md|rs|sh|py|toml|yml|h|c|txt)$/) {
            haspath = 1
            printf "P\t%d\t%s\n", bl, tok
        }
    }
    if (!haspath) emit(bl, "bullet has no backticked repository path")
    t = tolower(btext)
    if (t !~ /observed[^0-9]*[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/ && \
        t !~ /read from source|inferred|not measured|host only/)
        emit(bl, "bullet has no evidence tag (observed YYYY-MM-DD / read from source / inferred / not measured / host only)")
}
function endsection(   i) {
    if (!sec) return
    endbullet()
    if (pend) emit(hline[pend], "no Status line under ### " hname[pend])
    pend = 0
    if (type == "R") {
        if (nrisk != 1) emit(secline, sec ": expected exactly one \"> Risk:\" line, found " nrisk)
        if (nmit != 1) emit(secline, sec ": expected exactly one \"> Mitigation:\" line, found " nmit)
    } else if (nquote != 1) emit(secline, sec ": expected exactly one \"> text\" line, found " nquote)
    for (i = 1; i <= 3; i++)
        if (!hseen[i]) emit(secline, sec ": missing heading ### " hname[i])
    if (hseen[3] && gap == 0) emit(hline[3], sec ": no bullet under ### Closing the gap")
    sec = ""
}
BEGIN {
    hname[1] = "Materialised"; hname[2] = "Mitigation in the repository"; hname[3] = "Closing the gap"
    nid = 0; sec = ""; datefound = 0
}
{
    line = $0
    sub(/\r$/, "", line)
    if (line ~ /[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+/) emit(NR, "IPv4 address")
    if (NR <= 10 && line ~ /[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/) datefound = 1

    if (line ~ /^## /) {
        endsection()
        if (line ~ /^## [RD]-[0-9][0-9]( |$)/) {
            type = substr(line, 4, 1)
            sec = substr(line, 4, 4)
            num = substr(line, 6, 2) + 0
            secline = NR
            if ((type == "R" && (num < 1 || num > 11)) || (type == "D" && (num < 1 || num > 8)))
                emit(NR, sec ": id out of range (R-01..R-11, D-01..D-08)")
            seq[++nid] = sec; seqline[nid] = NR
            blk = 0; qdone = 0; last = 0; pend = 0; inb = 0; gap = 0
            nrisk = 0; nmit = 0; nquote = 0
            for (i = 1; i <= 3; i++) { hseen[i] = 0; hline[i] = 0 }
        } else if (line ~ /^## Follow-ups[ \t]*$/) {
            # The final follow-ups section is free text: not checked, and not
            # counted among the R/D sections.
            sec = ""
        } else if (line ~ /^## [RD]-/) {
            emit(NR, "malformed section heading (want \"## R-NN title\" or \"## D-NN title\")")
        }
        next
    }
    if (!sec) next

    if (line ~ /^### /) {
        endbullet()
        if (pend) emit(hline[pend], "no Status line under ### " hname[pend])
        pend = 0
        h = trim(substr(line, 5))
        idx = 0
        for (i = 1; i <= 3; i++) if (h == hname[i]) idx = i
        qdone = 1
        if (idx == 0) { blk = -1; next }
        if (hseen[idx]) emit(NR, sec ": duplicate heading ### " h)
        else if (idx != last + 1) emit(NR, sec ": heading ### " h " out of order")
        hseen[idx] = 1; hline[idx] = NR
        if (idx > last) last = idx
        blk = idx
        if (idx < 3) pend = idx
        next
    }

    if (blk == 0 && !qdone) {
        if (line ~ /^>/) {
            q = trim(substr(line, 2))
            if (q == "") next
            if (type == "R") {
                if (q ~ /^Risk:/) { nrisk++; printf "Q\t%d\t%s\n", NR, trim(substr(q, 6)) }
                else if (q ~ /^Mitigation:/) { nmit++; printf "Q\t%d\t%s\n", NR, trim(substr(q, 12)) }
                else emit(NR, sec ": blockquote line is neither \"> Risk:\" nor \"> Mitigation:\"")
            } else {
                nquote++
                printf "Q\t%d\t%s\n", NR, q
            }
            next
        }
        if (trim(line) == "") next
        qdone = 1
    }

    if (trim(line) == "") { endbullet(); next }

    if (pend && (blk == 1 || blk == 2)) {
        p = pend; pend = 0
        s = trim(line)
        if (s ~ /^Status:/) {
            ok = 0
            if (p == 1 && (s == "Status: materialised" || s == "Status: partly materialised" || \
                s == "Status: not materialised" || s == "Status: not known")) ok = 1
            if (p == 2 && (s == "Status: exists" || s == "Status: partial" || s == "Status: missing")) ok = 1
            if (!ok) emit(NR, sec ": bad Status value under ### " hname[p] ": " s)
            next
        }
        emit(NR, sec ": first line under ### " hname[p] " must be \"Status: ...\"")
    }

    if (blk == 3 && line ~ /^- /) gap++
    if (blk == 1 || blk == 2) {
        if (line ~ /^- /) {
            endbullet()
            inb = 1; bl = NR; btext = substr(line, 3)
        } else if (inb) {
            btext = btext " " line
        }
    }
}
END {
    endsection()
    if (nid == 0) emit(1, "no \"## R-NN\" or \"## D-NN\" section found")
    if (full) {
        if (!datefound) emit(1, "no YYYY-MM-DD date in the first 10 lines")
        nexp = 0
        for (i = 1; i <= 11; i++) want[++nexp] = sprintf("R-%02d", i)
        for (i = 1; i <= 8; i++) want[++nexp] = sprintf("D-%02d", i)
        allonce = 1
        for (i = 1; i <= nexp; i++) {
            c = 0
            for (j = 1; j <= nid; j++) if (seq[j] == want[i]) { c++; firstl = seqline[j] }
            if (c == 0) { emit(1, want[i] " missing (--full needs R-01..R-11 then D-01..D-08)"); allonce = 0 }
            else if (c > 1) { emit(firstl, want[i] " appears " c " times"); allonce = 0 }
        }
        if (allonce && nid == nexp)
            for (i = 1; i <= nid; i++)
                if (seq[i] != want[i]) { emit(seqline[i], seq[i] " out of order (want " want[i] " here)"); break }
    }
}
'

status=0
for f in "$@"; do
    fl=
    res=$(awk -v full="$full" "$awk_prog" "$f")
    if [ -n "$res" ]; then
        while IFS=$tab read -r kind n rest; do
            case $kind in
            F) fl="$fl$n$tab$rest
" ;;
            Q)
                if [ -z "$rest" ] || ! grep -qF -- "$rest" "$root/SoW.md"; then
                    fl="$fl$n${tab}quoted text not found verbatim in SoW.md: $rest
"
                fi
                ;;
            P)
                [ -e "$root/$rest" ] || fl="$fl$n${tab}path not found under root: $rest
"
                ;;
            esac
        done <<EOF
$res
EOF
    fi
    if [ -n "$fl" ]; then
        status=1
        printf '%s' "$fl" | sort -s -n -t "$tab" -k1,1 | while IFS=$tab read -r n m; do
            echo "$f:$n: $m"
        done
    fi
done

[ "$status" -eq 0 ] && echo ok
exit "$status"
