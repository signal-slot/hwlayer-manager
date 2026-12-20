#!/bin/sh
# check-prefix-deps.sh PREFIX BOARD-LIST
# Does a cross-built prefix run on the board's libraries? See check-prefix-deps-README.md.
# Tool: readelf (override with READELF=...; the script only calls "$READELF -d F" and "$READELF -V F").
set -u
READELF=${READELF:-readelf}
if [ $# -ne 2 ] || [ ! -d "$1" ] || [ ! -f "$2" ]; then
    echo "usage: $0 PREFIX-DIR BOARD-LIBRARY-LIST" >&2
    exit 2
fi
prefix=$1
list=$2
tmp=$(mktemp -d "${TMPDIR:-.}/cpd.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# board list: sonames (first field), optional GLIBC_ max version (second field)
grep -v '^[[:space:]]*#' "$list" | awk 'NF { print $1 }' | sort -u > "$tmp/board"
board_glibc=$(grep -v '^[[:space:]]*#' "$list" | awk '{ for (i = 2; i <= NF; i++) if ($i ~ /^GLIBC_[0-9.]+$/) { sub(/^GLIBC_/, "", $i); print $i } }' | head -n 1)
# glibc-family sonames come with libc.so.6 (inferred: one glibc package)
if grep -qx 'libc.so.6' "$tmp/board"; then
    printf '%s\n' libm.so.6 libdl.so.2 libpthread.so.0 librt.so.1 libutil.so.1 ld-linux-aarch64.so.1 >> "$tmp/board"
fi

: > "$tmp/elfs"; : > "$tmp/provided"
find "$prefix" \( -type f -o -type l \) | sort > "$tmp/all"
while IFS= read -r f; do
    basename "$f" >> "$tmp/provided"
    [ -f "$f" ] || continue
    magic=$(od -An -tx1 -N4 "$f" 2>/dev/null | tr -d ' \n')
    [ "$magic" = 7f454c46 ] || continue
    printf '%s\n' "$f" >> "$tmp/elfs"
    "$READELF" -d "$f" 2>/dev/null | sed -n 's/.*Library soname: \[\(.*\)\].*/\1/p' >> "$tmp/provided"
done < "$tmp/all"
sort -u "$tmp/provided" -o "$tmp/provided"

: > "$tmp/out"; : > "$tmp/glibc"
while IFS= read -r f; do
    rel=${f#"$prefix"/}
    "$READELF" -d "$f" 2>/dev/null | sed -n 's/.*(NEEDED).*Shared library: \[\(.*\)\].*/\1/p' |
    while IFS= read -r so; do
        grep -qxF "$so" "$tmp/provided" && continue
        grep -qxF "$so" "$tmp/board" && continue
        printf 'MISSING-SONAME %s (needed by %s)\n' "$so" "$rel"
    done >> "$tmp/out"
    "$READELF" -V "$f" 2>/dev/null | grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/^GLIBC_//' |
        awk -v f="$rel" '{ print $0, f }' >> "$tmp/glibc"
done < "$tmp/elfs"

# one line per soname (first file that needs it)
awk '!seen[$2]++' "$tmp/out" > "$tmp/out1"

if [ -n "$board_glibc" ]; then
    # highest version required by the prefix, per file; report each too-new version once
    sort -u "$tmp/glibc" | awk -v max="$board_glibc" '
        function gt(a, b,  x, y, n, i) {
            n = split(a, x, "."); split(b, y, ".")
            for (i = 1; i <= n || (i in y); i++) {
                if ((x[i] + 0) > (y[i] + 0)) return 1
                if ((x[i] + 0) < (y[i] + 0)) return 0
            }
            return 0
        }
        gt($1, max) && !seen[$1]++ { printf "TOO-NEW-GLIBC GLIBC_%s (needed by %s; board provides up to GLIBC_%s)\n", $1, $2, max }' >> "$tmp/out1"
fi

cat "$tmp/out1"
n=$(wc -l < "$tmp/out1" | tr -d ' ')
if [ "$n" -eq 0 ]; then
    echo PREFIX-DEPS-OK
else
    echo "PREFIX-DEPS-MISSING $n"
    exit 1
fi
