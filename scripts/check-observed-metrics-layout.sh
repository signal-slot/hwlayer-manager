#!/bin/sh
# Check that every observed metrics page has its raw-log directory.
# Usage: check-observed-metrics-layout.sh [DIR]   (default docs/observed)
# Not evidence for M1, M2 or M3.
# Only run logs count towards the 3-log minimum; restore.log and other
# *.log files (kernel-messages.log, run-1.check-cetrace.log) do not.
# Run log names: run-<N>.log, run-<label>-<N>.log, run<N>.log, each
# optionally .gz.
# The raw-log directories of the pages dated 2026-12-21 and earlier were
# removed from the repository on that day (commit 3ec4792b holds them); such a
# page needs no directory.
raw_removed_until=20261221
# A page with a line "Session: not run (<reason>)" records a session that never
# started: it needs a linked directory with a non-empty evidence file and no run
# log, and is reported as NOT-RUN. It is not a measurement.
d=${1:-docs/observed}
fail=0
n=0
for p in "$d"/*-metrics-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
    [ -f "$p" ] || continue
    n=$((n + 1))
    b=${p##*/}
    stem=${b%.md}
    dir=$d/$stem
    pdate=$(printf '%s\n' "$stem" | grep -oE '[0-9]{4}-[0-9]{2}-[0-9]{2}$' | tr -d -)
    # "=<reason>" when the page has the not-run marker, else empty.
    marker=$(LC_ALL=C sed -n 's/^Session: not run (\(.*\))[^)]*$/=\1/p' "$p" | head -n 1)
    if [ -z "$marker" ] && [ ! -d "$dir" ] && [ "$pdate" -le "$raw_removed_until" ]; then
        echo "OK $b: $stem/ removed from the repository on 2026-12-21 (commit 3ec4792b holds it)"
        continue
    fi
    if [ ! -d "$dir" ]; then
        echo "FAIL $b: no directory $stem/"
        fail=1
        continue
    fi
    logs=0
    restore=
    for f in $(find "$dir" -type f \( -name '*.log' -o -name '*.log.gz' \)); do
        f=${f##*/}
        case $f in
        restore.log) restore=1 ;;
        run-*[0-9].log | run-*[0-9].log.gz | run[0-9]*.log | run[0-9]*.log.gz) logs=$((logs + 1)) ;;
        esac
    done
    if [ -n "$marker" ]; then
        reason=${marker#=}
        why=
        case $reason in
        *[![:space:]]*) ;;
        *) why="the 'Session: not run ()' marker has an empty reason" ;;
        esac
        if [ -n "$why" ]; then
            :
        elif [ "$logs" -gt 0 ]; then
            why="page says the session was not run, but $stem/ holds $logs run log files"
        elif [ -z "$(find "$dir" -type f -size +0)" ]; then
            why="page says the session was not run, but $stem/ holds no non-empty file as evidence"
        elif ! grep -qF "$stem/" "$p"; then
            why="page does not link to $stem/"
        fi
        if [ -n "$why" ]; then
            echo "FAIL $b: $why"
            fail=1
        else
            echo "NOT-RUN $b: $reason"
        fi
        continue
    fi
    note=
    if [ "$logs" -lt 3 ]; then
        echo "FAIL $b: $stem/ holds $logs run log files (run-<N>.log or run-<N>.log.gz), need at least 3; restore.log does not count"
        fail=1
        continue
    fi
    if ! grep -qF "$stem/" "$p"; then
        echo "FAIL $b: page does not link to $stem/"
        fail=1
        continue
    fi
    [ -n "$restore" ] && note="$note, restore.log present"
    echo "OK $b: $stem/ has $logs logs and is linked$note"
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
