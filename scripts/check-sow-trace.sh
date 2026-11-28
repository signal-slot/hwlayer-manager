#!/bin/sh
# Check that the rows of docs/sow-traceability.md name files that exist.
# Usage: check-sow-trace.sh [--wp5-status] [repo-root]
# For every Markdown table row it checks each relative path named in the row,
# as a Markdown link target or as a backticked repository path. Prints one line
# per missing path ("docs/sow-traceability.md:LINE: missing PATH") and exits 1;
# prints "ok" and exits 0 otherwise.
# --wp5-status also prints "report: LINE: WP5 <deliverable>: <why>" for WP5 rows
# whose status cell says "not started" or whose evidence cell starts with
# "None". Those lines are a report only and never change the exit code.
# A usage error or a missing docs/sow-traceability.md is exit 2.
set -u

wp5=0
root=
for a in "$@"; do
    case $a in
    --wp5-status) wp5=1 ;;
    -*) echo "usage: $0 [--wp5-status] [repo-root]" >&2; exit 2 ;;
    *)
        if [ -n "$root" ]; then
            echo "usage: $0 [--wp5-status] [repo-root]" >&2
            exit 2
        fi
        root=$a ;;
    esac
done
[ -n "$root" ] || root=$(cd "$(dirname "$0")/.." && pwd)

doc=$root/docs/sow-traceability.md
if [ ! -f "$doc" ]; then
    echo "error: $doc not found" >&2
    exit 2
fi

cell() { # line index-from-start
    printf '%s\n' "$1" | awk -F'|' -v i="$2" '{ s = $i; gsub(/^ +| +$/, "", s); print s }'
}

status=0
n=0
while IFS= read -r line; do
    n=$((n + 1))
    case $line in
    '|'*) ;;
    *) continue ;;
    esac
    # Separator rows such as |---|---|.
    case $(printf '%s' "$line" | tr -d '| :-') in '') continue ;; esac

    # Candidate paths: link targets and backticked tokens.
    cands=$(
        {
            printf '%s\n' "$line" | grep -o '](\([^)]*\))' | sed 's/^](//; s/)$//; s/^/L:/'
            printf '%s\n' "$line" | grep -o '`[^`]*`' | tr -d '`'
        } | while IFS= read -r tok; do
            link=0
            case $tok in L:*) link=1; tok=${tok#L:} ;; esac
            case $tok in
            http:*|https:*|mailto:*|'#'*|*' '*|*'*'*|*'<'*|*'>'*|*'{'*|*'...'*) continue ;;
            esac
            tok=${tok%%#*}
            case $tok in
            ''|/*) continue ;;
            esac
            if [ "$link" -eq 1 ]; then
                printf 'L:%s\n' "$tok"
                continue
            fi
            case $tok in
            docs/*|scripts/*|crates/*|tools/*|tests/*|include/*|backends/*|examples/*|.github/*|./*|../*) ;;
            */*) continue ;;
            *.md|*.sh|*.toml|*.lock) ;;
            LICENSE|NOTICE) ;;
            *) continue ;;
            esac
            printf '%s\n' "$tok"
        done | sort -u
    )
    for p in $cands; do
        case $p in
        L:*) p=${p#L:}; target=$(dirname "$doc")/$p ;;
        ./*|../*) target=$(dirname "$doc")/$p ;;
        *) target=$root/$p ;;
        esac
        [ -e "$target" ] || { echo "docs/sow-traceability.md:$n: missing $p"; status=1; }
    done

    if [ "$wp5" -eq 1 ]; then
        if [ "$(cell "$line" 2)" = WP5 ]; then
            name=$(cell "$line" 3)
            evid=$(cell "$line" 4)
            stat=$(printf '%s\n' "$line" | awk -F'|' '{ s = $(NF-1); gsub(/^ +| +$/, "", s); print s }')
            case $evid in None|None.*|"None "*) echo "report: $n: WP5 $name: evidence cell is None" ;; esac
            if printf '%s\n' "$stat" | grep -qiE 'not started|^none'; then
                echo "report: $n: WP5 $name: status says not started"
            fi
        fi
    fi
done < "$doc"

[ "$status" -eq 0 ] && echo ok
exit "$status"
