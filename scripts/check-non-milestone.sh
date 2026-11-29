#!/bin/sh
# Check that every board-metrics page says its figures are outside the
# milestones and say nothing about M1, M2 or M3.  See check-non-milestone-README.md.
# Usage: sh scripts/check-non-milestone.sh [files...]
# POSIX sh, awk and grep only.

# One line per paragraph: lines between blank lines joined, whitespace squeezed.
paragraphs() {
    awk '
        /^[ \t\r]*$/ { if (p != "") print p; p = ""; next }
        { gsub(/[ \t\r]+/, " "); sub(/^ /, ""); sub(/ $/, ""); p = (p == "") ? $0 : p " " $0 }
        END { if (p != "") print p }
    ' "$1"
}

if [ "$#" -eq 0 ]; then
    root=$(cd "$(dirname "$0")/.." && pwd)
    set --
    for f in "$root"/docs/board-metrics.md "$root"/docs/observed/*-metrics-*.md; do
        if [ -f "$f" ]; then
            set -- "$@" "$f"
        fi
    done
    if [ "$#" -eq 0 ]; then
        echo "ok: no metrics pages"
        exit 0
    fi
fi

rc=0
for f in "$@"; do
    if [ -f "$f" ] &&
        paragraphs "$f" |
        grep -Ei 'non-milestone|outside the milestones|says? nothing about' |
        grep -w 'M1' | grep -w 'M2' | grep -qw 'M3'; then
        echo "ok $f"
    else
        echo "missing $f: no non-milestone statement"
        rc=1
    fi
done
exit $rc
