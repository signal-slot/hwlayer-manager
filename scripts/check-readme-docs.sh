#!/bin/sh
# Check that docs/README.md, the index of docs/, links every other top-level
# entry of docs/.
# Usage: check-readme-docs.sh [repo-root]
# Prints "missing docs/<name>" for each entry the index does not link and
# exits 1; prints "ok" and exits 0 when all are linked. A missing
# docs/README.md is an error (exit 2).
set -u

root=${1:-$(cd "$(dirname "$0")/.." && pwd)}
index=$root/docs/README.md
status=0

if [ ! -f "$index" ]; then
    echo "error: $index not found" >&2
    exit 2
fi

for entry in "$root"/docs/* "$root"/docs/.[!.]*; do
    [ -e "$entry" ] || continue
    name=${entry##*/}
    [ "$name" = README.md ] && continue
    # a Markdown link target: (name), (name/...) or (name#anchor)
    if ! grep -qF -e "]($name)" -e "]($name/" -e "]($name#" -- "$index"; then
        echo "missing docs/$name"
        status=1
    fi
done

[ "$status" -eq 0 ] && echo ok
exit "$status"
