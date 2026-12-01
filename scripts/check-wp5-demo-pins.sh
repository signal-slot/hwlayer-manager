#!/bin/sh
# Check that the 40-hex commit SHAs named in a Markdown file exist in this repository.
# Usage: sh scripts/check-wp5-demo-pins.sh [FILE]     (default docs/wp5-demo.md)
# Env:   DEMO_ROOT  repository root (default: parent of scripts/)
# Output, one line per SHA: "ok <sha>", "warn not in this repository: <sha> (<file>:<line>)",
#   "missing this-repository commit: <sha> (<file>:<line>)".
# Exit 1 on a missing this-repository commit, 2 on usage error, else 0.
# Paths are NOT checked here: scripts/check-demo-paths.sh already covers them.
# See scripts/check-wp5-demo-pins-README.md.

here=$(cd "$(dirname "$0")" && pwd)
root=${DEMO_ROOT:-$(dirname "$here")}
file=${1:-docs/wp5-demo.md}
[ -f "$file" ] || [ ! -f "$root/$file" ] || file=$root/$file
[ -f "$file" ] || { echo "check-wp5-demo-pins: no such file: $file" >&2; exit 2; }
git -C "$root" rev-parse --git-dir >/dev/null 2>&1 ||
    { echo "check-wp5-demo-pins: not a git repository: $root" >&2; exit 2; }

rc=0
n=0
while IFS= read -r line; do
    n=$((n + 1))
    shas=$(printf '%s\n' "$line" | grep -oEw '[0-9a-f]{40}' | sort -u) || continue
    for sha in $shas; do
        if git -C "$root" cat-file -e "$sha^{commit}" 2>/dev/null; then
            echo "ok $sha"
            continue
        fi
        case $line in
        *"this repository"*|*"This page"*)
            echo "missing this-repository commit: $sha ($file:$n)"
            rc=1 ;;
        *) echo "warn not in this repository: $sha ($file:$n)" ;;
        esac
    done
done < "$file"
exit $rc
