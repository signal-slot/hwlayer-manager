#!/usr/bin/env bash
# Lint evidence tags in Markdown docs.
#   scripts/check-evidence-tags.sh [FILE.md ...]
# With no arguments: docs/imx95-*.md, docs/m2-*.md, docs/imx95-zephyr/*.md.
# Findings are printed as file:line: reason. Exit 0 clean, 1 findings, 2 usage.
set -u

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
me=$(basename "$0")

usage() { echo "usage: $me [FILE.md ...]" >&2; }

case "${1:-}" in
    -*) usage; exit 2 ;;
esac

files=()
if [ $# -gt 0 ]; then
    for f in "$@"; do
        [ -f "$f" ] || { echo "$me: not a file: $f" >&2; exit 2; }
        files+=("$f")
    done
else
    shopt -s nullglob
    files=("$root"/docs/imx95-*.md "$root"/docs/m2-*.md "$root"/docs/imx95-zephyr/*.md)
    shopt -u nullglob
    if [ ${#files[@]} -eq 0 ]; then
        echo "$me: no default files found" >&2
        exit 2
    fi
fi

status=0
for f in "${files[@]}"; do
    awk -v file="$f" '
    BEGIN { IGNORECASE = 1; any = 0; hd = 0; bad = 0; fence = 0 }
    NR == FNR { L[FNR] = $0; next }
    /^[ \t]*(```|~~~)/ { fence = !fence }
    {
        line = $0
        if (line ~ /observed|read from source|inferred/) any = 1
        if (fence) next
        if (line ~ /^#+[ \t]/) { hd = (line ~ /[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/); next }
        # observed used as a tag, not as a word in prose
        tag = (line ~ /(\[|\(|\*\*|\*|_|`)observed(\]|\)|\*\*|\*|_|`|[ ,;:])/ \
            || line ~ /\|[ \t]*observed[ \t]*(\||,|;)/ \
            || line ~ /^[ \t>*-]*observed[ \t]*:/)
        # a legend defines the vocabulary: all three tags on one line, or a
        # line saying "Tags" whose next two lines complete the three tags
        win = line " " L[FNR + 1] " " L[FNR + 2]
        all3 = (win ~ /observed/ && win ~ /read from source/ && win ~ /inferred/)
        legend = (line !~ /^[ \t]*\|/ && all3 && (tolower(line) ~ /tags/ || (line ~ /read from source/ && line ~ /inferred/)))
        # narrow exemptions: negations, tag-definition bullets, "with its date"
        tail = tolower(prev); sub(/^.*[.;:!?|]/, "", tail)
        win2 = tail " " tolower(line)
        neg = (win2 ~ /(^|[^a-z])(nothing|no|never)( [^ .;:!?|()\[\]]+)?( [^ .;:!?|()\[\]]+)?( [^ .;:!?|()\[\]]+)?( [^ .;:!?|()\[\]]+)? (\*\*|\*|_|`)observed/)
        notused = (tolower(line) ~ /^[ \t>*-]*(\*\*|\*)observed(\*\*|\*)?[ \t]*:[ \t]*not used/)
        defn = (tolower(line) ~ /^[ \t]*[-*][ \t]+(\*\*|\*)observed[ \t]*\(date\)/ \
            || tolower(line) ~ /^[ \t]*[-*][ \t]+(\*\*|\*)observed(\*\*|\*)[ \t]*:[ \t]*(only |means |a measurement|a dated|measured)/)
        withdate = (tolower(line) ~ /with (its|their) date/)
        prev = line
        if (tag && !legend && !neg && !notused && !defn && !withdate && line !~ /[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/ && !hd) {
            printf "%s:%d: observed tag without a YYYY-MM-DD date (line, table row or nearest heading)\n", file, FNR
            bad = 1
        }
    }
    END {
        if (!any) {
            printf "%s:1: no evidence tag (observed, read from source or inferred)\n", file
            bad = 1
        }
        exit bad
    }' "$f" "$f" || status=1
done
exit $status
