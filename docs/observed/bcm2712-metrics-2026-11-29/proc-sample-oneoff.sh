#!/bin/sh
# One-off /proc sampler for the bcm2712 metrics session of 2026-11-29.
# NOT scripts/proc-sample.sh: that script was not on the integration tip when
# the session ran. This follows the interface docs/board-metrics.md (e) gives
# for it: proc-sample-oneoff.sh [-i MS] [-o FILE] -- CMD ARGS
# CMD's stdout and stderr pass through; the sampler writes to FILE.
# CPU = utime+stime (fields 14,15 of /proc/PID/stat) in clock ticks;
# RSS = VmRSS, max also from VmHWM of /proc/PID/status.
set -u
interval_ms=50
out=/dev/stderr
while [ $# -gt 0 ]; do
  case "$1" in
    -i) interval_ms=$2; shift 2 ;;
    -o) out=$2; shift 2 ;;
    --) shift; break ;;
    *) echo "usage: $0 [-i MS] [-o FILE] -- CMD ARGS" >&2; exit 2 ;;
  esac
done
[ $# -gt 0 ] || { echo "usage: $0 [-i MS] [-o FILE] -- CMD ARGS" >&2; exit 2; }
clk_tck=$(getconf CLK_TCK)
now_ms() { awk '{ printf "%d\n", $1 * 1000 }' /proc/uptime; }
"$@" &
pid=$!
start=$(now_ms)
sleep_s=$(awk -v m="$interval_ms" 'BEGIN { printf "%.3f", m / 1000 }')
{
  echo "# date: $(date -u +%F)"
  echo "RUN date=$(date -u +%F) tool=proc-sample-oneoff pid=$pid interval_ms=$interval_ms clk_tck=$clk_tck"
} > "$out"
cpu_ms=0; rss_max=0; rss_last=0; hwm=0; t=0
while [ -r "/proc/$pid/stat" ]; do
  st=$(cat "/proc/$pid/stat" 2>/dev/null) || break
  state=$(echo "$st" | sed 's/^.*) //' | awk '{ print $1 }')
  [ "$state" = Z ] && break
  ticks=$(echo "$st" | sed 's/^.*) //' | awk '{ print $12 + $13 }')
  rss=$(awk '/^VmRSS:/ { print $2 }' "/proc/$pid/status" 2>/dev/null)
  h=$(awk '/^VmHWM:/ { print $2 }' "/proc/$pid/status" 2>/dev/null)
  [ -n "$ticks" ] || break
  cpu_ms=$(( ticks * 1000 / clk_tck ))
  rss=${rss:-0}; h=${h:-0}
  rss_last=$rss
  [ "$rss" -gt "$rss_max" ] && rss_max=$rss
  [ "$h" -gt "$hwm" ] && hwm=$h
  t=$(( $(now_ms) - start ))
  echo "SAMPLE t_ms=$t cpu_ms=$cpu_ms rss_kb=$rss" >> "$out"
  sleep "$sleep_s"
done
wait "$pid"
rc=$?
wall=$(( $(now_ms) - start ))
[ "$hwm" -gt "$rss_max" ] && rss_max=$hwm
pct=$(awk -v c="$cpu_ms" -v w="$wall" 'BEGIN { if (w > 0) printf "%.3f", 100 * c / w; else print 0 }')
{
  echo "METRIC id=M-4.cpu_ms name=\"cpu time user+system (last sample)\" unit=ms value=$cpu_ms"
  echo "METRIC id=M-4.wall_ms name=\"wall time\" unit=ms value=$wall"
  echo "METRIC id=M-4.cpu_pct name=\"cpu time over wall time\" unit=pct value=$pct"
  echo "METRIC id=M-7.rss_max_kb name=\"max resident set (VmHWM)\" unit=kB value=$rss_max"
  echo "METRIC id=M-7.rss_last_kb name=\"last sampled resident set\" unit=kB value=$rss_last"
  echo "# exit=$rc"
} >> "$out"
exit "$rc"
