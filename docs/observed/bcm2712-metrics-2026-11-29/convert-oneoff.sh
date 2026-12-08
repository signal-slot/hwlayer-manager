#!/bin/sh
# Host conversion for the bcm2712 metrics session (one-off; not committed).
set -eu
repo=$(cd "$(dirname "$0")/../.." && pwd)
raw=$repo/docs/observed/bcm2712-metrics-2026-11-29
tools=$repo/target/mtools
cd "$raw"
for n in 1 2 3 4; do
  python3 -I "$repo/scripts/trace-to-metrics.py" --refresh-us 16667 run-$n.log > ttm-$n.txt
  python3 -I "$tools/trace-extra-metrics.py" run-$n.log > extra-$n.txt
  {
    cat ttm-$n.txt
    echo "# trace-extra-metrics.py (its RUN line kept as a comment):"
    sed 's/^RUN /# RUN /' extra-$n.txt
    echo "# proc-sample-oneoff.sh cpu-$n.txt (RUN and SAMPLE lines left out; see cpu-$n.txt):"
    grep -E '^METRIC ' cpu-$n.txt
  } | sed 's/^METRIC id=M-5\.plane /# (left out for metrics-summary.py, value has spaces) METRIC id=M-5.plane /' > run-$n.txt
done
python3 -I "$tools/metrics-summary.py" run-1.txt run-2.txt run-3.txt > summary-runs-1-3.txt
python3 -I "$tools/metrics-summary.py" run-1.txt run-2.txt run-3.txt run-4.txt > summary-runs-1-4.txt
