#!/bin/bash
# Tests for check-readme-docs.sh using fake repositories in a temporary directory.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-readme-docs.sh
tmp=$(mktemp -d "${TMPDIR:-$here}/readmedocs.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

expect() { # name want_rc pattern root
    local out rc
    out=$(sh "$script" "$4" 2>&1); rc=$?
    if [ "$rc" -ne "$2" ] || ! printf '%s\n' "$out" | grep -qE -- "$3"; then
        echo "FAIL $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "pass $1"
    fi
}

# all linked
mkdir -p "$tmp/all/docs"
: > "$tmp/all/docs/a.md"
: > "$tmp/all/docs/b.txt"
printf -- '- [a](a.md)\n- [b](b.txt#top)\n' > "$tmp/all/docs/README.md"
expect all-linked 0 '^ok$' "$tmp/all"

# one missing; a mention in prose is not a link
mkdir -p "$tmp/one/docs"
: > "$tmp/one/docs/a.md"
: > "$tmp/one/docs/b.md"
printf -- '- [a](a.md)\nSee b.md.\n' > "$tmp/one/docs/README.md"
expect one-missing 1 '^missing docs/b.md$' "$tmp/one"
out=$(sh "$script" "$tmp/one")
case $out in
*"docs/a.md"*) echo "FAIL a.md reported"; fails=$((fails + 1)) ;;
esac

# directory entry
mkdir -p "$tmp/dir/docs/sub"
: > "$tmp/dir/docs/sub/x.md"
printf 'nothing\n' > "$tmp/dir/docs/README.md"
expect dir-missing 1 '^missing docs/sub$' "$tmp/dir"
printf -- '- [sub](sub/)\n' > "$tmp/dir/docs/README.md"
expect dir-linked 0 '^ok$' "$tmp/dir"
printf -- '- [x](sub/x.md)\n' > "$tmp/dir/docs/README.md"
expect dir-file-linked 0 '^ok$' "$tmp/dir"

# the index does not need to link itself
mkdir -p "$tmp/self/docs"
printf 'index\n' > "$tmp/self/docs/README.md"
expect self-not-required 0 '^ok$' "$tmp/self"

# missing docs/README.md
mkdir -p "$tmp/nor/docs"
: > "$tmp/nor/docs/a.md"
expect no-index 2 'docs/README.md not found' "$tmp/nor"

if [ "$fails" -ne 0 ]; then
    echo "$fails failure(s)"
    exit 1
fi
echo "all passed"
