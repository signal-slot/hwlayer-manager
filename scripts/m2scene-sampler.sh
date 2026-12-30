#!/bin/sh
# Session adapter for board-metrics-run.sh -s. See m2scene-sampler-README.md.
# Copy it into the session directory, beside proc-sample.sh and the runs/
# output directory; M2SCENE_SAMPLER_OUT names another directory for the .hwm
# files (the runner's -o). Called as
#   m2scene-sampler.sh -p PID -i I -n N -l LABEL   (stdout -> runs/LABEL.proc)
# 1. If PID is the timeout wrapper, wait up to 2 s for its m2scene child and sample that.
#    Without a children file (no CONFIG_PROC_CHILDREN) the child is found by
#    its PPid. M2SCENE_PROC_ROOT overrides /proc for this lookup only (tests).
# 2. Run proc-sample.sh on it every 0.1 s (CPU ticks, VmRSS).
# 3. In parallel write VmHWM every 0.1 s to OUT/LABEL.hwm (proc-sample reads no VmHWM).
d=$(dirname "$0")
out=${M2SCENE_SAMPLER_OUT:-$d/runs}
while getopts p:i:n:l: o; do case $o in p) p=$OPTARG;; i) :;; n) n=$OPTARG;; l) l=$OPTARG;; esac; done
r=${M2SCENE_PROC_ROOT:-/proc}
k=0
while [ "$(cat /proc/$p/comm 2>/dev/null)" != m2scene ] && [ $k -lt 200 ]; do
  cs=$(cat "$r/$p/task/$p/children" 2>/dev/null)
  # Missing or empty: look for PPid, every 5th try (it reads every process).
  if [ -z "$cs" ] && [ $((k % 5)) -eq 0 ]; then
    for f in $(grep -l "^PPid:[[:space:]]*$p\$" "$r"/[0-9]*/status 2>/dev/null); do
      f=${f%/status}; cs="$cs ${f##*/}"
    done
  fi
  for c in $cs; do
    [ "$(cat "$r/$c/comm" 2>/dev/null)" = m2scene ] && p=$c && break 2
  done
  k=$((k + 1)); sleep 0.01
done
echo "# adapter: sampled pid=$p comm=$(cat /proc/$p/comm 2>/dev/null)"
( while [ -r /proc/$p/status ]; do
    h=$(sed -n 's/^VmHWM:[[:space:]]*\([0-9]*\).*/\1/p' /proc/$p/status 2>/dev/null)
    [ -n "$h" ] && echo "HWM t=$(cut -d' ' -f1 /proc/uptime) vmhwm_kib=$h"
    sleep 0.1
  done ) > "$out/$l.hwm" &
sh "$d/proc-sample.sh" -p "$p" -i 0.1 -n $((n * 10)) -l "$l"
wait
