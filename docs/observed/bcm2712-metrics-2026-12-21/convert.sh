#!/bin/sh
# Host conversion of the 2026-12-21 BCM2712 session (run from the repository root).
D=docs/observed/bcm2712-metrics-2026-12-21
for k in 1 2 3; do
  sh scripts/check-cetrace-log.sh $D/run-$k.log 300 > $D/run-$k.check.txt 2>&1
  python3 -I scripts/trace-to-metrics.py --refresh-us 16667 $D/run-$k.log > $D/run-$k.metrics.txt
  python3 -I scripts/trace-extra-metrics.py $D/run-$k.log > $D/run-$k.extra.txt
  python3 -I scripts/frame-interval-metrics.py --refresh-hz 60 $D/run-$k.log > $D/run-$k.interval.txt
  # summary input: metrics + extra + proc figures; the M-5.plane line (value with spaces) is dropped
  { grep -v 'M-5.plane' $D/run-$k.metrics.txt
    grep -v '^RUN' $D/run-$k.extra.txt
    awk '/^METRIC name=cpu_utime_ticks/{split($4,a,"=");u=a[2]} /^METRIC name=cpu_stime_ticks/{split($4,a,"=");s=a[2]}
         END{printf "METRIC id=M-4.cpu_ms name=\"cpu time user+system, last sample\" unit=ms value=%d\n",(u+s)*10}' $D/run-$k.proc
    awk '/^METRIC name=cpu_total_ms/{split($4,a,"=");printf "METRIC id=M-4.cpu_total_ms name=\"cpu time, last minus first sample\" unit=ms value=%s\n",a[2]}' $D/run-$k.proc | tail -1
    tail -1 $D/run-$k.hwm | sed 's/.*vmhwm_kib=\([0-9]*\)/METRIC id=M-7.rss_hwm_kb name="VmHWM" unit=kB value=\1/'
  } > $D/run-$k.all.txt
done
python3 -I scripts/metrics-summary.py $D/run-1.all.txt $D/run-2.all.txt $D/run-3.all.txt > $D/summary-runs-1-3.txt
python3 -I scripts/metrics-table.py $D/run-1.metrics.txt $D/run-2.metrics.txt $D/run-3.metrics.txt > $D/metrics-table.txt
