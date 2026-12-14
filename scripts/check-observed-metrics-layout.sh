#!/bin/sh
# Check that every observed metrics page has its raw-log directory.
# Usage: check-observed-metrics-layout.sh [DIR]   (default docs/observed)
# Not evidence for M1, M2 or M3.
# Only run logs count towards the 3-log minimum; restore.log and other
# *.log files (kernel-messages.log, run-1.check-cetrace.log) do not.
# Run log names: run-<N>.log, run-<label>-<N>.log, run<N>.log, each
# optionally .gz.
# Legacy stems judged by the old count of all log files. One entry per line:
# rk3572-ok3572-c-metrics-2026-12-13: failed session kept as history, its
# directory holds only 1 run log (run-1.log); the 2026-12-14 rerun meets the
# rule and needs no exemption.
legacy=" rk3572-ok3572-c-metrics-2026-12-13 "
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
    logs=0
    alllogs=0
    restore=
    for f in $(find "$dir" -type f \( -name '*.log' -o -name '*.log.gz' \)); do
        f=${f##*/}
        alllogs=$((alllogs + 1))
        case $f in
        restore.log) restore=1 ;;
        run-*[0-9].log | run-*[0-9].log.gz | run[0-9]*.log | run[0-9]*.log.gz) logs=$((logs + 1)) ;;
        esac
    done
    note=
    if [ "$logs" -lt 3 ]; then
        case $legacy in
        *" $stem "*)
            if [ "$alllogs" -ge 3 ]; then
                logs=$alllogs
                note=" (legacy count of all log files)"
            fi
            ;;
        esac
    fi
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
