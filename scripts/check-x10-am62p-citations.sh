#!/bin/sh
# Check X-10 (3) citations of AM62P board reports.
# Usage: scripts/check-x10-am62p-citations.sh [--require] [repo-root]
# See check-x10-am62p-citations-README.md. Exit 0 ok, 1 failed, 2 usage.
require=0
root=
for a in "$@"; do
    case "$a" in
        --require) require=1 ;;
        -h|--help) echo "usage: $0 [--require] [repo-root]"; exit 2 ;;
        -*) echo "usage: $0 [--require] [repo-root]" >&2; exit 2 ;;
        *) [ -z "$root" ] && root=$a || { echo "usage: $0 [--require] [repo-root]" >&2; exit 2; } ;;
    esac
done
here=$(cd "$(dirname "$0")" && pwd)
[ -n "$root" ] || root=$(cd "$here/.." && pwd)
final="$here/check-torizon-final.sh"
pat='[A-Za-z0-9_./-]*am62p-r5f-(readiness-|exit-paths-run-report-|link-probe-repeat-run-report-)[A-Za-z0-9_.-]*\.md'
rc=0
tab=$(printf "\t")
ncite=0
nread=0
seen=
for doc in docs/open-issues.md docs/fences/status.md docs/m3-remaining-roadmap.md; do
    f="$root/$doc"
    if [ ! -f "$f" ]; then echo "fail $doc: cannot read file"; rc=1; continue; fi
    # one record per citation: line<TAB>path<TAB>sentence-without-paths
    recs=$(PAT="$pat" awk -v doc="$doc" '
        BEGIN { pat = ENVIRON["PAT"] }
        { sub(/\r$/, "") }
        doc == "docs/open-issues.md" && $0 !~ /^\| X-10 \|/ { next }
        {
            line = $0
            while (match(line, pat)) {
                p = substr(line, RSTART, RLENGTH)
                s = RSTART; e = RSTART + RLENGTH
                l = s
                while (l > 1) {
                    c = substr(line, l - 1, 1)
                    if (c == "|" || c == ";" || (c == " " && substr(line, l - 2, 1) == ".")) break
                    l--
                }
                r = e
                n = length(line)
                while (r <= n) {
                    c = substr(line, r, 1)
                    if (c == "|" || c == ";" || (c == "." && (r == n || substr(line, r + 1, 1) == " "))) break
                    r++
                }
                sent = substr(line, l, s - l) " " substr(line, e, r - e)
                printf "%d\t%s\t%s\n", NR, p, sent
                line = substr(line, 1, s - 1) " " substr(line, e)
            }
        }' "$f")
    [ -n "$recs" ] || continue
    oldifs=$IFS
    IFS='
'
    for rec in $recs; do
        IFS=$oldifs
        ln=${rec%%"$tab"*}; rest=${rec#*"$tab"}
        p=${rest%%"$tab"*}; sent=${rest#*"$tab"}
        ncite=$((ncite + 1))
        case "$p" in *am62p-r5f-readiness-*) nread=$((nread + 1)) ;; esac
        t=
        case "$p" in
            docs/*) [ -f "$root/$p" ] && t="$root/$p" ;;
            /*) ;;
            *) d=$(dirname "$f"); [ -f "$d/$p" ] && t="$d/$p"
               [ -z "$t" ] && [ -f "$root/docs/$p" ] && t="$root/docs/$p" ;;
        esac
        if [ -z "$t" ]; then
            echo "fail $doc:$ln: linked file does not exist: $p"; rc=1
        else
            case " $seen " in
                *" $t "*) ;;
                *) seen="$seen $t"
                   out=$(sh "$final" "$t") || { echo "fail $doc:$ln: $p: ${out#fail $t: }"; rc=1; } ;;
            esac
        fi
        low=$(printf '%s' "$sent" | tr 'A-Z' 'a-z' | sed -e 's/not measured//g' -e 's/not observed//g' -e 's/no board[^,;]*//g')
        if printf '%s' "$low" | grep -Eq 'observed|pass|fail|result|measured|timing|latency|\bran\b|\brun\b'; then
            if ! printf '%s' "$sent" | grep -Eq '[0-9]{4}-[0-9]{2}-[0-9]{2}'; then
                echo "fail $doc:$ln: citing sentence claims a result without a date: $p"; rc=1
            fi
        fi
        IFS='
'
    done
    IFS=$oldifs
done
if [ "$require" -eq 1 ] && [ "$nread" -eq 0 ]; then
    echo "fail: no readiness report cited in open-issues.md X-10, fences/status.md or m3-remaining-roadmap.md"
    rc=1
fi
[ "$rc" -eq 0 ] && echo "ok: $ncite citation(s), $nread readiness"
exit $rc
