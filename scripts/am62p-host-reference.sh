#!/bin/sh
# Produce the host SCENE/RESULT reference for am62p-console-compare.py.
# Usage: sh scripts/am62p-host-reference.sh [--from LOG] [OUT]
# See am62p-host-reference-README.md. Host only.
set -eu
from=
out=
while [ $# -gt 0 ]; do
    case $1 in
        --from)
            [ $# -ge 2 ] || { echo "--from needs a file" >&2; exit 2; }
            from=$2
            shift 2 ;;
        -h|--help) echo "usage: $0 [--from LOG] [OUT]"; exit 0 ;;
        -*) echo "unknown option $1" >&2; exit 2 ;;
        *) out=$1; shift ;;
    esac
done
cd "$(dirname "$0")/.."
tmp=$(mktemp "${TMPDIR:-.}/am62p-host-ref.XXXXXX")
trap 'rm -f "$tmp" "$tmp.log"' EXIT
if [ -n "$from" ]; then
    cp "$from" "$tmp.log"
else
    if ! cargo test -p composition-twoplane board_scenes -- --nocapture \
        >"$tmp.log" 2>&1; then
        tail -n 30 "$tmp.log" >&2
        echo "am62p-host-reference: cargo test failed" >&2
        exit 1
    fi
fi
grep -E '^(SCENE|RESULT) ' "$tmp.log" >"$tmp" || true
scenes=$(grep -c '^SCENE ' "$tmp" || true)
results=$(grep -c '^RESULT ' "$tmp" || true)
if [ "$scenes" -lt 8 ]; then
    echo "am62p-host-reference: only $scenes SCENE lines (need 8)" >&2
    exit 1
fi
if [ "$results" -lt 1 ]; then
    echo "am62p-host-reference: no RESULT line" >&2
    exit 1
fi
if [ -n "$out" ]; then cat "$tmp" >"$out"; else cat "$tmp"; fi
