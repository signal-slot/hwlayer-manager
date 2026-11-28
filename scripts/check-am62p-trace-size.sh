#!/bin/sh
# Host check: the AM62P R5F board test's console output (SCENE and RESULT lines)
# fits the remoteproc trace buffer. Host stand-in only; not a board result.
#
# Options / environment:
#   -c FILE | TRACE_CONSOLE=FILE   console text; default: run
#                                  cargo test -p composition-twoplane board_scenes -- --nocapture
#   -s DIR  | TRACE_SRC_DIR=DIR    sources to search; default tests/board/am62p_r5f
# Output: TRACE-SIZE PASS used=<n> size=<m> | FAIL ... | SKIP: size not found
# Exit: 0 on PASS or SKIP, 1 on FAIL (or console unavailable).
root=$(cd "$(dirname "$0")/.." && pwd)
console=$TRACE_CONSOLE
srcdir=${TRACE_SRC_DIR:-$root/tests/board/am62p_r5f}
while getopts c:s: o; do
    case $o in
        c) console=$OPTARG ;;
        s) srcdir=$OPTARG ;;
        *) echo "usage: $0 [-c console-file] [-s source-dir]" >&2; exit 2 ;;
    esac
done

# Trace buffer length: a line naming "trace" with a size/len and a number
# (Kconfig CONFIG_*TRACE*SIZE=n, or a resource-table / #define entry).
size=
if [ -d "$srcdir" ]; then
    tok=$(grep -rhiE 'trace.*(size|len)|(size|len).*trace' "$srcdir" 2>/dev/null |
        grep -viE 'sizeof|^[[:space:]]*(#|//)[[:space:]]+[a-z]' |
        sed -n -E 's/^[^0-9]*(0[xX][0-9a-fA-F]+|[0-9]+)([^0-9a-zA-Z_].*)?$/\1/p' |
        head -n 1)
    [ -n "$tok" ] && size=$((tok))
fi
if [ -z "$size" ] || [ "$size" -le 0 ]; then
    echo "TRACE-SIZE SKIP: size not found"
    exit 0
fi

tmp=${TMPDIR:-.}/trace-size.$$
trap 'rm -f "$tmp"' EXIT HUP INT TERM
if [ -n "$console" ]; then
    [ -r "$console" ] || { echo "TRACE-SIZE FAIL: cannot read console $console"; exit 1; }
    cp "$console" "$tmp"
else
    (cd "$root" && cargo test -p composition-twoplane board_scenes -- --nocapture 2>&1) >"$tmp" ||
        { echo "TRACE-SIZE FAIL: cargo test failed"; exit 1; }
fi

# bytes of the lines, newline included (the trace buffer carries it)
used=$(grep -E '^(SCENE|RESULT)' "$tmp" | wc -c | tr -d ' ')
if [ "$used" -eq 0 ]; then
    echo "TRACE-SIZE FAIL: no SCENE or RESULT lines in console"
    exit 1
fi
if [ "$used" -le "$size" ]; then
    echo "TRACE-SIZE PASS used=$used size=$size"
    exit 0
fi
echo "TRACE-SIZE FAIL used=$used size=$size"
exit 1
