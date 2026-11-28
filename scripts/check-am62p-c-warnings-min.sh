#!/bin/sh
# Compile the host-compilable C of the AM62P board test with
# -std=c99 -Wall -Wextra -Werror -fsyntax-only. Files that include a Zephyr
# header are listed as SKIP (no stubs). Usage: [--root DIR]
# Last line: PASS, FAIL: <reason> or SKIP: <reason>. Exit 0 for PASS/SKIP, 1 for FAIL.
root=
while [ $# -gt 0 ]; do
    case $1 in
        --root) root=$2; shift 2 ;;
        *) echo "FAIL: unknown argument $1"; exit 1 ;;
    esac
done
if [ -z "$root" ]; then
    root=$(cd "$(dirname "$0")/.." && pwd)
fi
cc=${CC:-cc}
if ! command -v "$cc" >/dev/null 2>&1; then
    echo "SKIP: no C compiler ($cc)"
    exit 0
fi
tmpbase=${TMPDIR:-/tmp}
tmp=$(mktemp -d "$tmpbase/c-warn.XXXXXX") || { echo "FAIL: mktemp"; exit 1; }
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
list=$tmp/list
: > "$list"
for d in tests/board/am62p_r5f/src backends/twoplane; do
    if [ -d "$root/$d" ]; then
        find "$root/$d" -name '*.c' -type f | sort >> "$list"
    fi
done
compiled=0
failed=0
while IFS= read -r f; do
    rel=${f#"$root"/}
    if grep -Eq '^[[:space:]]*#[[:space:]]*include[[:space:]]*<(zephyr/[^>]*|kernel\.h|device\.h|devicetree\.h)>' "$f"; then
        echo "SKIP $rel: needs Zephyr"
        continue
    fi
    set -- -I "$(dirname "$f")"
    if [ -d "$root/crates/composition-ffi/include" ]; then
        set -- "$@" -I "$root/crates/composition-ffi/include"
    fi
    if [ -d "$root/backends/twoplane" ]; then
        set -- "$@" -I "$root/backends/twoplane"
    fi
    if [ -d "$root/include" ]; then
        set -- "$@" -I "$root/include"
    fi
    if "$cc" -std=c99 -Wall -Wextra -Werror -fsyntax-only "$@" "$f" >"$tmp/out" 2>&1; then
        echo "OK $rel"
        compiled=$((compiled + 1))
    else
        echo "WARN $rel:"
        cat "$tmp/out"
        failed=$((failed + 1))
    fi
done < "$list"
if [ "$failed" -gt 0 ]; then
    echo "FAIL: $failed file(s) with warnings or errors"
    exit 1
fi
if [ "$compiled" -eq 0 ]; then
    echo "SKIP: no host-compilable C"
    exit 0
fi
echo PASS
