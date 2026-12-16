#!/bin/sh
# Refuse committed generated sweep frame files (liftoff-crosscheck sweep).
# Usage: check-no-sweep-frames.sh [PATH...]   (no PATH: git ls-files)
# Exit 0 clean, 1 generated frame file found (paths printed), 2 usage.
case "${1:-}" in -h|--help) sed -n '2,4p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;; esac
case "${1:-}" in -*) echo "usage: $0 [PATH...]" >&2; exit 2 ;; esac

fam='(fill|zperm|fmt|scale|tie|alpha0|rand)'
# <topology>.<origin>.<family>.<chunk>.xcheck  and
# <topology>.<origin>.<family>.<index>.s<16 hex>.<model>.xcheck
chunk_re="^[^.].*\\.[a-z0-9-]+\\.$fam\\.[0-9]+\\.xcheck\$"
find_re="^[^.].*\\.[a-z0-9-]+\\.$fam\\.[0-9]+\\.s[0-9a-f]{16}\\.[A-Za-z0-9_-]+\\.xcheck\$"
# The only exception: hand-picked findings committed directly in this directory.
exc_dir=tools/liftoff-crosscheck/findings

if [ $# -gt 0 ]; then
    list=$(printf '%s\n' "$@")
else
    list=$(git ls-files) || { echo "git ls-files failed" >&2; exit 2; }
fi

bad=$(printf '%s\n' "$list" | while IFS= read -r p; do
    [ -n "$p" ] || continue
    b=${p##*/}
    if printf '%s\n' "$b" | grep -Eq "$chunk_re|$find_re"; then
        [ "${p%/*}" = "$exc_dir" ] && [ "$p" != "$b" ] && continue
        printf '%s\n' "$p"
    fi
done)

if [ -n "$bad" ]; then
    echo "NO-SWEEP-FRAMES FAIL: generated sweep frame files are committed:"
    printf '%s\n' "$bad"
    echo "keep them in \$TMPDIR; record the sha256 and the generator command instead"
    exit 1
fi
echo "NO-SWEEP-FRAMES OK"
