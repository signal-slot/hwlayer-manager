#!/bin/sh
# Check that every board-metrics page says its figures are outside the
# milestones and say nothing about M1, M2 or M3.  See check-non-milestone-README.md.
# Usage: sh scripts/check-non-milestone.sh [files...]
# POSIX sh and awk only.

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

# A statement may wrap over several lines of one paragraph: each paragraph
# (lines between blank lines) is joined into one string, whitespace squeezed.
has_statement() {
    awk '
    BEGIN { RS = ""; w = "(^|[^A-Za-z0-9_])"; e = "([^A-Za-z0-9_]|$)" }
    {
        p = $0
        gsub(/[ \t\r\n]+/, " ", p)
        l = tolower(p)
        if (l ~ /non-milestone|outside the milestones|says? nothing about/ &&
            p ~ (w "M1" e) && p ~ (w "M2" e) && p ~ (w "M3" e)) { found = 1 }
    }
    END { exit found ? 0 : 1 }
    ' "$1"
}

rc=0
for f in "$@"; do
    if [ -f "$f" ] && has_statement "$f"; then
        echo "ok $f"
    else
        echo "missing $f: no non-milestone statement"
        rc=1
    fi
done
exit $rc
