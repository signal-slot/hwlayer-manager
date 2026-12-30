#!/bin/sh
# Session adapter for board-metrics-run.sh -s, for a kernel built without
# CONFIG_PROC_CHILDREN (no /proc/PID/task/PID/children), where
# m2scene-sampler.sh cannot find the m2scene child and samples its timeout
# wrapper. Finds the child by parent PID and hands it to the unchanged
# m2scene-sampler.sh in the same directory. Arguments: -p PID -i I -n N -l LABEL.
d=$(dirname "$0")
while getopts p:i:n:l: o; do case $o in p) p=$OPTARG;; i) i=$OPTARG;; n) n=$OPTARG;; l) l=$OPTARG;; esac; done
k=0
while [ $k -lt 100 ]; do
  c=$(pgrep -P "$p" -x m2scene) && p=$c && break
  k=$((k + 1)); sleep 0.01
done
exec sh "$d/m2scene-sampler.sh" -p "$p" -i "$i" -n "$n" -l "$l"
