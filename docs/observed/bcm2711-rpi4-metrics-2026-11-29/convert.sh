#!/bin/sh
# Host conversion for the bcm2711-rpi4 metrics session of 2026-11-29 (a record
# of the commands run; not a repository tool). Run from the repository root:
#   sh docs/observed/bcm2711-rpi4-metrics-2026-11-29/convert.sh
# Refresh: MODE 1080x1080@60.069Hz -> 85.5 MHz / (1280 x 1112) -> 16647 us.
set -eu
raw=docs/observed/bcm2711-rpi4-metrics-2026-11-29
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
    echo "# proc-sample-oneoff.sh cpu-$n.txt (RUN and SAMPLE lines left out; see cpu-$n.txt):"
    grep -E '^METRIC ' "$raw/cpu-$n.txt"
  } | sed 's/^METRIC id=M-5\.plane /# (left out for metrics-summary.py, value has spaces) METRIC id=M-5.plane /' > "$raw/metrics-$n.txt"
done
# metrics-summary.py on the tip has no --markdown option (it exits 2 on it), so
# its plain output is kept and the page's tables are written from it by hand.
python3 -I scripts/metrics-summary.py "$raw/metrics-1.txt" "$raw/metrics-2.txt" "$raw/metrics-3.txt" > "$raw/summary.txt"
