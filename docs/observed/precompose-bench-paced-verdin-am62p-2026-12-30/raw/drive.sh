#!/bin/sh
# usage: drive.sh  (in the mktemp directory on the board, which holds drm-harness
# and the two repository scripts). Four sets (gap 0 / 16667 us x governor as
# found / performance) of 5 runs each, on cpu0. One run is one call of
# precompose-bench-board-run.sh --runs 1; the sets are interleaved, one run of
# each set per round, in a different order each round. For the performance runs
# the governor is pinned with sudo and restored after the run and on any exit;
# the runner itself runs as the session user. Start it on cpu1-3.
cd "$(dirname "$0")" || exit 1
C=./precompose-board-conditions.sh
P=/sys/devices/system/cpu/cpufreq/policy0
PATHS=shadow-frame,shadow-frame-heapsrc
SIZES=64x64,256x256,1920x120,960x540,1920x1080
mkdir -p out
DP=$(pgrep -x shader-effects | head -n 1)
pinned=0
sampler=
restore() {
    if [ "$pinned" = 1 ]; then
        sudo -n sh $C restore out/$l-gov-state.txt >out/$l-gov-restore.txt 2>&1
        echo "rc $?" >>out/$l-gov-restore.txt
        pinned=0
    fi
}
finish() {
    [ -z "$sampler" ] || kill "$sampler" 2>/dev/null
    restore
}
trap finish EXIT
trap 'exit 1' HUP INT TERM
# every 10 s: epoch, governor, display client utime+stime ticks and last cpu
( while :; do
    g=$(cat $P/scaling_governor)
    awk -v t="$(date +%s)" -v g="$g" '{sub(/^.*\) /,""); print t, g, $12+$13, $37}' "/proc/$DP/stat"
    sleep 10
  done ) >out/govdemo.txt 2>&1 &
sampler=$!
state() {
    echo "$1 date=$(date -u +%Y-%m-%dT%H:%M:%SZ) epoch=$(date +%s) loadavg=$(cut -d' ' -f1-3 /proc/loadavg) governor=$(cat $P/scaling_governor) cur_khz=$(cat $P/scaling_cur_freq) total_trans=$(cat $P/stats/total_trans)"
    echo "$1 demo_ticks=$(awk '{sub(/^.*\) /,""); print $12+$13}' /proc/$DP/stat)"
    sed "s/^/$1 time_in_state /" $P/stats/time_in_state
}
onerun() { # round setting
    r=$1; set=$2; gap=; perf=
    case $set in
        g0-def) ;;
        g16667-def) gap="--gap-us 16667" ;;
        g0-perf) perf=1 ;;
        g16667-perf) perf=1; gap="--gap-us 16667" ;;
    esac
    l=a53-$set-r$r
    if [ -n "$perf" ]; then
        pinned=1
        sudo -n sh $C pin 0 out/$l-gov-state.txt >out/$l-gov-pin.txt 2>&1
        grep -qx 'PIN performance' out/$l-gov-pin.txt || { echo "failed pin $l" >out/ALL.DONE; exit 1; }
    fi
    state start >out/$l-wrap.txt
    sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out --label $l \
        --runs 1 --cpu 0 -- --device /dev/dri/card0 --soc ti,am62p5 --output 1920x1080 \
        --sizes $SIZES --paths $PATHS $gap >out/$l.out 2>&1
    rc=$?
    state end >>out/$l-wrap.txt
    restore
    echo "after governor=$(cat $P/scaling_governor)" >>out/$l-wrap.txt
    echo "$l runner_exit=$rc date=$(date -u +%Y-%m-%dT%H:%M:%SZ)" >>out/progress.txt
    [ $rc -eq 0 ] || { echo "failed $l" >out/ALL.DONE; exit 1; }
}
r=1
for order in "g0-def g16667-def g16667-perf g0-perf" \
             "g16667-perf g0-perf g0-def g16667-def" \
             "g16667-def g0-perf g16667-perf g0-def" \
             "g0-perf g16667-perf g16667-def g0-def" \
             "g16667-def g0-def g0-perf g16667-perf"; do
    for s in $order; do onerun $r $s; done
    r=$((r + 1))
done
echo ok >out/ALL.DONE
