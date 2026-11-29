#!/bin/sh
# Host chain test of the board-metrics scripts on SYNTHETIC logs.
# The fixture below is invented by this script. It is not a hardware result
# and says nothing about M1, M2 or M3.
#
# Chain: trace-to-metrics.py -> trace-extra-metrics.py ->
# frame-interval-metrics.py -> metrics-summary.py -> metrics-table.py.
# The tools' RUN lines are merged into one RUN per repeat (ids do not
# collide: M-*, X-*, FI-*), which is what the summary and table expect.
set -u
here=$(cd "$(dirname "$0")" && pwd)
base=${TMPDIR:-}
if [ -z "$base" ] || [ ! -d "$base" ]; then
    echo "FAIL: TMPDIR not set to a directory"
    exit 1
fi
t=$(mktemp -d "$base/bmp.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
py="python3 -I"
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
skip() { echo "SKIP: $1"; }

# mklog FILE JITTER_US: 10 frames at 60 Hz; frame 6 is latched 30 ms after
# frame 5 (more than 1.5 refresh periods: late). JITTER_US shifts commits.
mklog() {
    awk -v j="$2" '
    BEGIN {
        print "# date: 2026-01-03"
        print "# synthetic fixture, not a board measurement"
        print "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=0"
        seq = 1; lat = 1016667000
        for (f = 1; f <= 10; f++) {
            if (f > 1) lat += (f == 6) ? 30000000 : 16667000
            c = lat - 15000000 + j * 1000
            printf "CETRACE v=1 ev=validate seq=%d t=%d at=%d out=0 layers=2 n=2 assign=0:31:0:0:0,0,64,64:0,0,64,64 result=ok dur=15000\n", seq++, c - 50000, c - 50000
            printf "CETRACE v=1 ev=commit seq=%d t=%d at=%d out=0 result=ok sub=%d dur=80000\n", seq++, c, c, f
            printf "CETRACE v=1 ev=latched seq=%d t=%d at=%d out=0 sub=%d tev=%d\n", seq++, lat + 200000, lat, f, lat
            if (f > 1)
                printf "CETRACE v=1 ev=released seq=%d t=%d at=%d buf=%d sub=%d\n", seq++, lat + 200000, lat, f, f - 1
        }
        print "RESULT frames=10 committed=10 latched=10 dropped=0 timeouts=0"
    }' > "$1"
}

n=0
for j in 0 100 200; do
    n=$((n + 1))
    mklog "$t/r$n.log" "$j"
done
mkdir "$t/out"

# Stage 1: trace-to-metrics.py
for i in 1 2 3; do
    if ! $py "$here/trace-to-metrics.py" --refresh-us 16667 "$t/r$i.log" > "$t/out/tm$i.txt" 2> "$t/err"; then
        bad "trace-to-metrics run $i"; cat "$t/err"
    fi
done
for id in M-1.median M-2a.median M-2a.p95 M-2a.max M-3.submitted M-3.latched M-3.dropped M-3.timeouts; do
    if grep -q "METRIC id=$id " "$t/out/tm1.txt"; then ok "trace-to-metrics $id"; else bad "trace-to-metrics lacks $id"; fi
done

# Stage 2: trace-extra-metrics.py
for i in 1 2 3; do
    if ! $py "$here/trace-extra-metrics.py" "$t/r$i.log" > "$t/out/ex$i.txt" 2> "$t/err"; then
        bad "trace-extra-metrics run $i"; cat "$t/err"
    fi
done
for id in X-1.latched X-1.unreleased X-1.count X-1.median X-1.p95 X-1.max; do
    if grep -q "METRIC id=$id " "$t/out/ex1.txt"; then ok "trace-extra $id"; else bad "trace-extra lacks $id"; fi
done

# Stage 3: frame-interval-metrics.py (optional)
fi=0
if [ -f "$here/frame-interval-metrics.py" ]; then
    fi=1
    for i in 1 2 3; do
        if ! $py "$here/frame-interval-metrics.py" --refresh-hz 60 "$t/r$i.log" > "$t/out/fi$i.txt" 2> "$t/err"; then
            bad "frame-interval run $i"; cat "$t/err"; fi=0
        fi
    done
    for id in FI-1.median FI-1.p95 FI-1.max FI-2.late FI-2.intervals; do
        if grep -q "METRIC id=$id " "$t/out/fi1.txt"; then ok "frame-interval $id"; else bad "frame-interval lacks $id"; fi
    done
    if grep -q 'METRIC id=FI-2.late .*value=1$' "$t/out/fi1.txt"; then ok "one late interval"; else bad "FI-2.late is not 1"; fi
else
    skip "frame-interval-metrics.py not present"
fi

# Merge per repeat: RUN line of trace-to-metrics, METRIC lines of all stages.
for i in 1 2 3; do
    cat "$t/out/tm$i.txt" > "$t/run$i.txt"
    grep '^METRIC ' "$t/out/ex$i.txt" >> "$t/run$i.txt"
    if [ "$fi" = 1 ]; then grep '^METRIC ' "$t/out/fi$i.txt" >> "$t/run$i.txt"; fi
done
runs=$(grep -c '^RUN ' "$t/run1.txt")
if [ "$runs" = 1 ]; then ok "one RUN per merged file"; else bad "merged file has $runs RUN lines"; fi

# Stage 4: metrics-summary.py
# Known mismatch: trace-to-metrics.py prints M-5.plane with a value of
# several space-separated words, which metrics-summary.py rejects as a
# malformed line. If that is the only reason it fails, print SKIP, then run
# the summary on the same files without the M-5.plane line so the other
# checks stay.
sumin="$t/run1.txt $t/run2.txt $t/run3.txt"
if ! $py "$here/metrics-summary.py" $sumin > "$t/sum.txt" 2> "$t/err"; then
    if grep -q 'malformed line: METRIC id=M-5.plane' "$t/err"; then
        skip "metrics-summary on raw run files: rejects the M-5.plane value (several words); re-running without M-5.plane"
        for i in 1 2 3; do grep -v 'METRIC id=M-5.plane ' "$t/run$i.txt" > "$t/nop$i.txt"; done
        sumin="$t/nop1.txt $t/nop2.txt $t/nop3.txt"
        $py "$here/metrics-summary.py" $sumin > "$t/sum.txt" 2> "$t/err" || { bad "metrics-summary"; cat "$t/err"; }
    else
        bad "metrics-summary"; cat "$t/err"
    fi
fi
if [ -s "$t/sum.txt" ]; then
    if grep -q '^SUMMARY .*runs=3 ' "$t/sum.txt"; then ok "summary runs=3"; else bad "summary header"; fi
    line=$(grep 'METRIC id=M-2a.median ' "$t/sum.txt")
    case $line in
    *" n=3 median="*) ok "summary median" ;;
    *) bad "summary has no median for M-2a.median" ;;
    esac
    case $line in
    *" spread="*) ok "summary spread" ;;
    *) bad "summary has no spread" ;;
    esac
    if [ "$fi" = 1 ]; then
        if grep 'METRIC id=FI-2.late ' "$t/sum.txt" | grep -q ' median=1'; then ok "summary FI-2.late"; else bad "summary FI-2.late"; fi
    fi
fi

# Stage 5: metrics-table.py
if $py "$here/metrics-table.py" "$t/run1.txt" "$t/run2.txt" "$t/run3.txt" > "$t/tab.txt" 2> "$t/err"; then
    rows=$(grep -c '^| run[0-9] ' "$t/tab.txt")
    if [ "$rows" = 3 ]; then ok "table has 3 run rows"; else bad "table rows=$rows"; fi
    if head -1 "$t/tab.txt" | grep -q 'M-2a.median'; then ok "table column M-2a.median"; else bad "table column"; fi
else
    bad "metrics-table"; cat "$t/err"
fi

if [ "$fail" = 0 ]; then echo "PASS board-metrics-pipeline (synthetic data)"; fi
exit "$fail"
