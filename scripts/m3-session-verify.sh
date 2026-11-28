#!/bin/sh
# m3-session-verify.sh DIR [HOST_REF] - verify an M3 AM62P session directory
# before the board is restored.
#   step 1: check-m3-session-dir.sh DIR (completeness)
#   step 2: SCENE/RESULT lines of DIR/trace.txt (also trace0.txt, trace.log,
#           console.txt) against HOST_REF with am62p-console-compare.py;
#           SKIP when HOST_REF is not given.
# Prints one "PASS|FAIL|SKIP <step>" line per step (details above them).
# Exit 0 only if no step failed; 2 on usage error. Read-only on DIR.
set -u
if [ $# -lt 1 ] || [ $# -gt 2 ] || [ ! -d "$1" ]; then
    echo "usage: m3-session-verify.sh DIR [HOST_REF]" >&2
    exit 2
fi
here=$(cd "$(dirname "$0")" && pwd)
d=$1
ref=${2-}
fail=0

if sh "$here/check-m3-session-dir.sh" "$d"; then
    echo "PASS session directory complete"
else
    echo "FAIL session directory incomplete"
    fail=1
fi

if [ -z "$ref" ]; then
    echo "SKIP console compare: no HOST_REF given"
elif [ ! -s "$ref" ]; then
    echo "FAIL console compare: HOST_REF not readable or empty: $ref"
    fail=1
else
    tr=
    for f in "$d/trace.txt" "$d/trace0.txt" "$d/trace.log" "$d/console.txt"; do
        if [ -s "$f" ]; then tr=$f; break; fi
    done
    tmp=$(mktemp -d "${TMPDIR:-/tmp}/m3verify.XXXXXX") || exit 2
    trap 'rm -rf "$tmp"' EXIT
    if [ -z "$tr" ]; then
        echo "FAIL console compare: no trace file in $d"
        fail=1
    else
        grep -E '(^|[^A-Za-z0-9_])(SCENE [0-9]+ |RESULT (PASS|FAIL))' "$tr" > "$tmp/board.txt"
        if [ ! -s "$tmp/board.txt" ]; then
            echo "FAIL console compare: no SCENE/RESULT lines in $tr"
            fail=1
        elif python3 -I "$here/am62p-console-compare.py" "$tmp/board.txt" "$ref"; then
            echo "PASS console compare against host reference"
        else
            echo "FAIL console compare against host reference"
            fail=1
        fi
    fi
fi

if [ $fail -eq 0 ]; then
    echo "VERIFY PASS"
    exit 0
fi
echo "VERIFY FAIL"
exit 1
