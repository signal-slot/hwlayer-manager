#!/bin/sh
# Host conversion for the bcm2711-rpi4 metrics session of 2026-12-21 (a record
# of the commands run; not a repository tool). Run from the repository root.
# Refresh: MODE 1080x1080@60.069Hz -> 85.5 MHz / (1280 x 1112) -> 16647 us.
set -eu
raw=docs/observed/bcm2711-rpi4-metrics-2026-12-21
P_US=16647
P_HZ=60.069
for n in 1 2 3; do
  python3 -I scripts/trace-to-metrics.py --refresh-us "$P_US" "$raw/run-$n.log" > "$raw/ttm-$n.txt"
  python3 -I scripts/trace-extra-metrics.py "$raw/run-$n.log" > "$raw/extra-$n.txt"
  python3 -I scripts/frame-interval-metrics.py --refresh-hz "$P_HZ" "$raw/run-$n.log" > "$raw/interval-$n.txt"
  {
    cat "$raw/ttm-$n.txt"
    echo "# trace-extra-metrics.py (its RUN line kept as a comment):"
    sed 's/^RUN /# RUN /' "$raw/extra-$n.txt"
    echo "# frame-interval-metrics.py (its RUN line kept as a comment):"
    sed 's/^RUN /# RUN /' "$raw/interval-$n.txt"
    echo "# proc-sample.sh run-$n.proc (summary METRIC lines):"
    grep -E '^METRIC name=(cpu_total_ms|rss_max_kib) ' "$raw/run-$n.proc" | sed 's/^METRIC name=cpu_total_ms unit=ms/METRIC id=M-4.cpu_ms name="cpu_total_ms" unit=ms/; s/^METRIC name=rss_max_kib unit=KiB/METRIC id=M-7.rss_max_kib name="rss_max_kib" unit=KiB/; s/ samples=[0-9]*//'
  } | sed 's/^METRIC id=M-5\.plane /# (left out for metrics-summary.py, value has spaces) METRIC id=M-5.plane /' > "$raw/metrics-$n.txt"
done
python3 -I scripts/metrics-summary.py "$raw/metrics-1.txt" "$raw/metrics-2.txt" "$raw/metrics-3.txt" > "$raw/summary.txt"
python3 -I scripts/metrics-table.py "$raw/metrics-1.txt" "$raw/metrics-2.txt" "$raw/metrics-3.txt" > "$raw/table.txt"
