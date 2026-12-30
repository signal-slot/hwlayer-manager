#!/bin/sh
# Driver on the board: the four sets, one after the other, through the repository runner.
# Run from its own mktemp directory, which holds drm-harness and the two scripts.
cd "$(dirname "$0")" || exit 1
SIZES=384x216,512x288,640x360,800x450,960x540
weston() {
    for p in /proc/[0-9]*; do
        [ "$(cat $p/comm 2>/dev/null)" = weston ] || continue
        awk '{printf "weston_running=1 utime_ticks=%s stime_ticks=%s\n", $14, $15}' $p/stat
        return
    done
    echo weston_running=0
}
state() { echo "$1 date=$(date -u) loadavg=$(cut -d' ' -f1-3 /proc/loadavg)"; weston; }
onerun() { # label cpu sizes paths [--pin-governor]
    l=$1; cpu=$2; s=$3; ps=$4; pin=$5
    state start >display-$l.txt
    taskset -c 1 sh ./precompose-bench-board-run.sh --harness ./drm-harness --out out \
        --label $l --cpu $cpu $pin -- --device /dev/dri/card0 --soc rockchip,rk3572 \
        --sizes $s --paths $ps >$l.out 2>&1
    echo "runner_exit=$?" >>display-$l.txt
    state end >>display-$l.txt
}
onerun a53pin 0 $SIZES blend+sync,shadow-frame,shadow-frame-heapsrc --pin-governor
onerun a53def 0 $SIZES shadow-frame,shadow-frame-heapsrc
onerun a73pin 6 $SIZES,1280x720 blend+sync,shadow-frame,shadow-frame-heapsrc --pin-governor
onerun a73def 6 $SIZES,1280x720 shadow-frame,shadow-frame-heapsrc
echo done >DONE
