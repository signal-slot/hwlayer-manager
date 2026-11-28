#!/bin/sh
# Fail if a tracked file is byte-identical to a file of the private showcase
# checkout (acceptance c6: no showcase files in this repository).
#
# Usage: scripts/check-no-showcase-files.sh [--showcase DIR]
#        DIR defaults to $MCUI_SHOWCASE_DIR.
# Output: the repository path of each match, then a last line:
#         PASS, FAIL: <reason> or SKIP: <reason>.
# Exit:   0 for PASS or SKIP, 1 for FAIL.
#
# The showcase is read-only here (find and sha256sum only; its .git is
# skipped).  Its paths and contents are never printed.

# Files smaller than this many bytes are ignored (too common to mean a copy).
MIN_BYTES=64

# Allowlist of contents that are common to many projects.  Format:
# "sha256|reason".  Files with these contents are never reported.
ALLOW_HASHES='
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855|empty file
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b|a single newline
'
# Repository file names (any directory) that hold standard license text.
ALLOW_NAMES='LICENSE LICENSE.txt LICENSE.md LICENSE-MIT LICENSE-APACHE COPYING COPYING.txt'

showcase=$MCUI_SHOWCASE_DIR
while [ $# -gt 0 ]; do
    case $1 in
        --showcase)
            [ $# -ge 2 ] || { echo "FAIL: --showcase needs a directory"; exit 1; }
            showcase=$2; shift 2 ;;
        *) echo "FAIL: unknown argument: $1"; exit 1 ;;
    esac
done

if [ -z "$showcase" ] || [ ! -d "$showcase" ]; then
    echo "SKIP: MCUI_SHOWCASE_DIR not set"
    exit 0
fi

top=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "FAIL: not in a git repository"; exit 1; }
cd "$top" || exit 1

work=$(mktemp -d "$TMPDIR/showcase-check.XXXXXX" 2>/dev/null || mktemp -d) || { echo "FAIL: cannot create temp dir"; exit 1; }
trap 'rm -rf "$work"' EXIT HUP INT TERM

allow="$work/allow"
printf '%s' "$ALLOW_HASHES" | sed -n 's/|.*//p' > "$allow"

# Hashes of showcase files (hash only: no showcase path is kept).
minsize=$((MIN_BYTES - 1))
find "$showcase" -name .git -prune -o -type f -size +${minsize}c \
    -exec sha256sum {} + 2>/dev/null | sed 's/ .*//' | sort -u | grep -vxFf "$allow" > "$work/sc" || true

# Hashes of tracked files, as "hash path".
git ls-files | while IFS= read -r f; do
    [ -f "$f" ] && [ ! -L "$f" ] || continue
    base=${f##*/}
    skip=0
    for n in $ALLOW_NAMES; do [ "$base" = "$n" ] && skip=1; done
    [ $skip = 1 ] && continue
    size=$(wc -c < "$f")
    [ "$size" -ge "$MIN_BYTES" ] || continue
    printf '%s %s\n' "$(sha256sum "$f" | sed 's/ .*//')" "$f"
done > "$work/repo"

: > "$work/hits"
if [ -s "$work/sc" ]; then
    awk 'NR==FNR { s[$1]=1; next } ($1 in s) { sub(/^[^ ]+ /, ""); print }' "$work/sc" "$work/repo" > "$work/hits"
fi

if [ -s "$work/hits" ]; then
    cat "$work/hits"
    echo "FAIL: tracked files identical to showcase files"
    exit 1
fi
echo "PASS"
exit 0
