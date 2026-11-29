#!/bin/sh
# Opt-in per-row evidence tag check for one markdown section.
# Usage: scripts/check-doc-tags-rows.sh FILE 'SECTION HEADING'
# The section starts at the ATX heading whose text equals SECTION HEADING and
# runs to the next heading of the same or a higher level (nested subsections
# are included). Every table row in it, except each table's header row and
# separator row, must contain one accepted tag (case-insensitive substring,
# same vocabulary as check-doc-tags.sh): "observed", "read from source",
# "inferred". Prints "UNTAGGED <line>: <row>" per failing row and
# "rows checked: N, untagged: M". Exit 1 if M > 0, 2 on usage errors or a
# missing file or section, else 0.

if [ $# -ne 2 ]; then
    echo "usage: $0 FILE 'SECTION HEADING'" >&2
    exit 2
fi
f=$1
want=$2
[ -f "$f" ] || { echo "$0: not a file: $f" >&2; exit 2; }

out=$(awk -v WANT="$want" '
function trim(s) { sub(/^[ \t]+/, "", s); sub(/[ \t]+$/, "", s); return s }
BEGIN { insec = 0; found = 0; checked = 0; bad = 0; fence = 0; intable = 0 }
{
    line = $0
    if (line ~ /^[ ]*([`][`][`]|~~~)/) { fence = !fence; intable = 0; next }
    if (fence) next
    if (line ~ /^[ ]*#+([ \t]|$)/) {
        t = line
        sub(/^[ ]*/, "", t)
        n = match(t, /[^#]/) - 1
        if (n < 0) n = length(t)
        text = substr(t, n + 1)
        sub(/[ \t]+#+[ \t]*$/, "", text)
        text = trim(text)
        intable = 0
        if (insec && n <= level) insec = 0
        if (!insec && !found && text == WANT) { insec = 1; found = 1; level = n }
        next
    }
    if (line ~ /^[ \t]*\|/) {
        first = !intable
        intable = 1
        if (!insec) next
        if (first) next
        if (line ~ /^[ \t|:-]+$/) next
        checked++
        l = tolower(line)
        if (l !~ /observed|read from source|inferred/) {
            bad++
            printf "UNTAGGED %d: %s\n", NR, trim(line)
        }
        next
    }
    intable = 0
}
END {
    if (!found) { print "SECTION-MISSING"; exit 3 }
    printf "rows checked: %d, untagged: %d\n", checked, bad
    exit bad > 0 ? 1 : 0
}' "$f")
rc=$?
if [ "$rc" -eq 3 ]; then
    echo "$0: section not found in $f: $want" >&2
    exit 2
fi
printf '%s\n' "$out"
[ "$rc" -eq 0 ] || exit 1
exit 0
