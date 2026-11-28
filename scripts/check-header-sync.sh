#!/bin/sh
# Check that the C header declares every extern "C" function of composition-ffi
# and nothing else. See check-header-sync-README.md.
# Usage: scripts/check-header-sync.sh [REPO_ROOT]
# Exit 0: in sync (prints "ok"); 1: mismatches (one line each); 2: file missing.

root=${1:-$(cd "$(dirname "$0")/.." && pwd)}
src=$root/crates/composition-ffi/src/lib.rs
hdr=$root/crates/composition-ffi/include/composition_engine.h

for f in "$src" "$hdr"; do
    if [ ! -f "$f" ]; then
        echo "check-header-sync: missing file: $f" >&2
        exit 2
    fi
done

tmp=$(mktemp -d "${TMPDIR:-/tmp}/header-sync.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# Rust: lines "pub [unsafe] extern "C" fn NAME" (function-pointer types such
# as Option<unsafe extern "C" fn(..)> do not start with "pub" and are skipped).
sed -n 's/^pub \(unsafe \)\{0,1\}extern "C" fn \([A-Za-z_][A-Za-z0-9_]*\).*/\2/p' "$src" |
    sort -u >"$tmp/rust"

# Header: column-0 lines that are not preprocessor/comment lines and contain
# "NAME(" -- the identifier before the first "(" is the prototype's name.
awk '
    /^[A-Za-z_]/ {
        i = index($0, "(")
        if (i == 0) next
        head = substr($0, 1, i - 1)
        if (head ~ /^(typedef|struct|enum|union)[ \t]/) next
        n = split(head, parts, /[^A-Za-z0-9_]+/)
        if (n > 0 && parts[n] != "") print parts[n]
    }' "$hdr" | sort -u >"$tmp/header"

status=0
for name in $(comm -23 "$tmp/rust" "$tmp/header"); do
    echo "missing from header: $name"
    status=1
done
for name in $(comm -13 "$tmp/rust" "$tmp/header"); do
    echo "missing from composition-ffi: $name"
    status=1
done
[ "$status" -eq 0 ] && echo ok
exit "$status"
