#!/bin/sh
# usage: run.sh DIR NAME [m2scene args...]
# Runs m2scene in the background and samples /proc/<pid>/stat and
# /proc/<pid>/status (VmRSS, VmHWM) every 100 ms, with /proc/uptime as timestamp.
d=$1; n=$2; shift 2
cd "$d" || exit 9
echo "# CLK_TCK $(getconf CLK_TCK)" > "$n.proc"
echo "# start_utc $(date -u +%Y-%m-%dT%H:%M:%S.%NZ) uptime $(cut -d' ' -f1 /proc/uptime)" >> "$n.proc"
./m2scene "$@" > "$n.log" 2> "$n.err" &
pid=$!
echo "# args $*" >> "$n.proc"
while [ -r /proc/$pid/stat ]; do
  up=$(cut -d' ' -f1 /proc/uptime)
  st=$(cat /proc/$pid/stat 2>/dev/null) || break
  rss=$(grep -E '^(VmRSS|VmHWM):' /proc/$pid/status 2>/dev/null | tr -s ' \t' ' ' | tr '\n' ' ')
  case "$st" in *") Z "*) break;; esac
  echo "S up=$up stat=[$st] status=[$rss]" >> "$n.proc"
  sleep 0.1
done
wait $pid
rc=$?
echo "# end_utc $(date -u +%Y-%m-%dT%H:%M:%S.%NZ) uptime $(cut -d' ' -f1 /proc/uptime) exit $rc" >> "$n.proc"
echo "$n exit $rc"
