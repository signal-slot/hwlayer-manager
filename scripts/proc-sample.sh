#!/bin/sh
# Sample CPU time and RSS of one PID from /proc. See proc-sample-README.md.
# Usage: proc-sample.sh -p PID [-i INTERVAL_S] [-n MAX_SAMPLES] [-r PROC_ROOT] [-l LABEL] [-o FILE]
# Exit: 0 done, 2 usage error or PID missing at start.
set -u

pid=
interval=1
max=600
root=/proc
label=proc
outfile=

# dec VAR: strip leading zeros of $VAR in place, so $(( )) never reads 08 or 09
# as invalid octal (dash, busybox). Empty or all zeros becomes 0.
dec() {
    eval "_v=\$$1"
    _v=${_v#"${_v%%[!0]*}"}
    eval "$1=\${_v:-0}"
}

usage() {
    echo "usage: proc-sample.sh -p PID [-i INTERVAL_S] [-n MAX_SAMPLES] [-r PROC_ROOT] [-l LABEL] [-o FILE]" >&2
    exit 2
}

while getopts p:i:n:r:l:o: opt; do
    case $opt in
    o) outfile=$OPTARG ;;
    p) pid=$OPTARG ;;
    i) interval=$OPTARG ;;
    n) max=$OPTARG ;;
    r) root=$OPTARG ;;
    l) label=$OPTARG ;;
    *) usage ;;
    esac
done
[ -n "$pid" ] || usage
case $pid in
*[!0-9]* | '')
    echo "proc-sample: bad PID '$pid'" >&2
    exit 2
    ;;
esac
case $max in
*[!0-9]* | '' | 0)
    echo "proc-sample: bad MAX_SAMPLES '$max'" >&2
    exit 2
    ;;
esac
case $interval in
*[!0-9.]* | '')
    echo "proc-sample: bad INTERVAL '$interval'" >&2
    exit 2
    ;;
esac
case $label in
*[[:space:]]*)
    echo "proc-sample: LABEL must not contain spaces" >&2
    exit 2
    ;;
esac

stat_file=$root/$pid/stat
if [ ! -r "$stat_file" ]; then
    echo "proc-sample: PID $pid not found under $root" >&2
    exit 2
fi

tick_note=
hz=$(getconf CLK_TCK 2>/dev/null)
case $hz in *[!0-9]*) ;; *) dec hz ;; esac
case $hz in
*[!0-9]* | '' | 0)
    hz=100
    tick_note=" clk_tck_source=fallback"
    ;;
esac

# -o: only this script's own lines go to FILE; a sampled process keeps its own
# stdout and stderr.
if [ -n "$outfile" ]; then
    exec >"$outfile" || exit 2
fi

echo "# date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "RUN label=$label pid=$pid interval_s=$interval clk_tck=$hz$tick_note"
if [ -n "$tick_note" ]; then
    echo "# note: getconf CLK_TCK unavailable, assuming 100 ticks per second"
fi

n=0
samples=0
first_ticks=
last_ticks=0
rss_max=0
while [ "$n" -lt "$max" ]; do
    n=$((n + 1))
    [ -r "$stat_file" ] || break
    stat=$(cat "$stat_file" 2>/dev/null) || break
    # comm may hold spaces and ')': cut after the last ')'.
    rest=${stat##*)}
    # shellcheck disable=SC2086
    set -- $rest
    # rest starts at field 3 (state), so utime (14) is $12 and stime (15) is $13.
    [ $# -ge 13 ] || break
    ut=${12}
    st=${13}
    rss=$(sed -n 's/^VmRSS:[[:space:]]*\([0-9][0-9]*\).*/\1/p' "$root/$pid/status" 2>/dev/null)
    # Kernel threads and zombies have no VmRSS line.
    [ -n "$rss" ] || rss=0
    dec ut
    dec st
    dec rss
    read -r up _ <"$root/uptime" 2>/dev/null || up=0
    echo "METRIC name=cpu_utime_ticks unit=ticks value=$ut t=$up"
    echo "METRIC name=cpu_stime_ticks unit=ticks value=$st t=$up"
    echo "METRIC name=rss_kib unit=KiB value=$rss t=$up"
    total=$((ut + st))
    [ -n "$first_ticks" ] || first_ticks=$total
    last_ticks=$total
    [ "$rss" -gt "$rss_max" ] && rss_max=$rss
    samples=$((samples + 1))
    if [ "$n" -lt "$max" ]; then
        sleep "$interval"
    fi
done

if [ "$samples" -gt 0 ]; then
    ms=$(((last_ticks - first_ticks) * 1000 / hz))
    echo "METRIC name=cpu_total_ms unit=ms value=$ms samples=$samples"
    echo "METRIC name=rss_max_kib unit=KiB value=$rss_max samples=$samples"
fi
exit 0
