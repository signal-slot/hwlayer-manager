#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Check dated evidence tags in WP5 docs. See check-wp5-dates-README.md.
# Usage: check-wp5-dates.sh [file...]   (default: docs/wp5-*.md)
# Env:   WP5_DATES_TODAY=YYYY-MM-DD overrides `date +%F`.
# Exit:  0 ok, 1 findings, 2 missing file.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
today=${WP5_DATES_TODAY:-}
[ -n "$today" ] || today=$(date +%F)
min=2026-01-01

if [ "$#" -eq 0 ]; then
    for f in "$root"/docs/wp5-*.md; do
        [ -e "$f" ] && set -- "$@" "$f"
    done
fi

for f in "$@"; do
    if [ ! -f "$f" ]; then
        echo "check-wp5-dates: missing file: $f" >&2
        exit 2
    fi
done

status=0
for f in "$@"; do
    out=$(awk -v today="$today" -v min="$min" -v file="$f" '
    function valid(y, m, d,   dim) {
        if (m < 1 || m > 12 || d < 1) return 0
        dim = substr("312831303130313130313031", (m - 1) * 2 + 1, 2) + 0
        if (m == 2 && (y % 4 == 0 && (y % 100 != 0 || y % 400 == 0))) dim = 29
        return d <= dim
    }
    {
        line = $0
        while (match(line, /(observed |read from source \(|measured )[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/)) {
            tag = substr(line, RSTART, RLENGTH)
            line = substr(line, RSTART + RLENGTH)
            ds = substr(tag, length(tag) - 9)
            y = substr(ds, 1, 4) + 0; m = substr(ds, 6, 2) + 0; d = substr(ds, 9, 2) + 0
            if (!valid(y, m, d))
                printf "%s:%d: not a valid calendar date: %s\n", file, NR, ds
            else if (ds > today)
                printf "%s:%d: date %s is later than today (%s)\n", file, NR, ds, today
            else if (ds < min)
                printf "%s:%d: date %s is before %s\n", file, NR, ds, min
        }
    }' "$f")
    if [ -n "$out" ]; then
        printf '%s\n' "$out"
        status=1
    fi
done
exit "$status"
