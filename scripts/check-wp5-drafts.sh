#!/bin/sh
# Check that WP5 unsent drafts say they are unsent and promise no acceptance.
# Usage: sh scripts/check-wp5-drafts.sh [file ...]
# Exit: 0 clean, 1 findings, 2 missing file. See check-wp5-drafts-README.md.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
if [ $# -eq 0 ]; then
    # Default: every docs/wp5-*-draft.md, named relative to the repo root.
    cd "$root"
    for f in docs/wp5-*-draft.md; do
        [ -f "$f" ] && set -- "$@" "$f"
    done
    if [ $# -eq 0 ]; then
        echo "ok (no drafts)"
        exit 0
    fi
fi
for f in "$@"; do
    [ -f "$f" ] || { echo "check-wp5-drafts: no such file: $f" >&2; exit 2; }
done
status=0
for f in "$@"; do
    awk -v file="$f" '
    {
        low = tolower($0)
        if (NR <= 15) {
            if (low ~ /unsent/) unsent = 1
            if ($0 ~ /2026-[0-9][0-9]-[0-9][0-9]/) dated = 1
        }
        # A promise phrase is excused when the line also has the word
        # not / no (or cannot); "now" or "know" do not count.
        if (low ~ /will be accepted|will be merged|guaranteed|upstream has agreed/ &&
            low !~ /(^|[^a-z])(not|no|cannot)([^a-z]|$)/) {
            printf "%s:%d: acceptance promise: %s\n", file, NR, $0
            bad = 1
        }
    }
    END {
        if (!unsent) {
            printf "%s:1: no \"unsent\" banner in the first 15 lines\n", file
            bad = 1
        }
        if (!dated) {
            printf "%s:1: no date (2026-MM-DD) in the first 15 lines\n", file
            bad = 1
        }
        exit bad
    }
    ' "$f" || status=1
done
if [ "$status" -eq 0 ]; then echo ok; fi
exit "$status"
