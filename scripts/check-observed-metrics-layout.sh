#!/bin/sh
# Check that every observed metrics page has its raw-log directory.
# Usage: check-observed-metrics-layout.sh [DIR]   (default docs/observed)
# Not evidence for M1, M2 or M3.
d=${1:-docs/observed}
fail=0
n=0
for p in "$d"/*-metrics-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
    [ -f "$p" ] || continue
    n=$((n + 1))
    b=${p##*/}
    stem=${b%.md}
    dir=$d/$stem
    if [ ! -d "$dir" ]; then
        echo "FAIL $b: no directory $stem/"
        fail=1
        continue
    fi
    logs=$(find "$dir" -type f \( -name '*.log' -o -name '*.log.gz' \) | wc -l)
    if [ "$logs" -lt 3 ]; then
        echo "FAIL $b: $stem/ holds $logs run log files (*.log or *.log.gz), need at least 3"
        fail=1
        continue
    fi
    if ! grep -qF "$stem/" "$p"; then
        echo "FAIL $b: page does not link to $stem/"
        fail=1
        continue
    fi
    echo "OK $b: $stem/ has $logs logs and is linked"
done
for dir in "$d"/*-metrics-*; do
    [ -d "$dir" ] || continue
    s=${dir##*/}
    if [ ! -f "$d/$s.md" ]; then
        echo "FAIL $s/: directory has no page $s.md"
        fail=1
    fi
done
if [ "$n" -eq 0 ] && [ "$fail" -eq 0 ]; then
    echo NONE
fi
exit $fail
