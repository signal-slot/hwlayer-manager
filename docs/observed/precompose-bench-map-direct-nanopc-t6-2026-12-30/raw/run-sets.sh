#!/bin/sh
# run-sets.sh <dir>: two sets of precompose-bench runs, one after the other,
# with precompose-bench-board-run.sh; display clients recorded around each set.
# The runner and its sampler run on cpu6; each bench run is pinned by --cpu.
cd "$1" || exit 1
P=blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc
S=64x64,256x256,1920x120,960x540,1920x1080
clients() {
    date -u
    echo "display-manager: $(systemctl is-active display-manager 2>&1)"
    echo "holders of DRM nodes (fuser):"
    fuser -v /dev/dri/card0 /dev/dri/card1 /dev/dri/renderD128 2>&1
    echo "fuser exit: $?"
    echo "loadavg: $(cat /proc/loadavg)"
    echo "top processes:"
    ps -eo comm,pcpu,psr --sort=-pcpu | head -n 8
}
clients >clients-session-before.txt
for set in a76:4 a55:0; do
    name=${set%:*}; cpu=${set#*:}
    clients >clients-$name-before.txt
    (sleep 90; clients >clients-$name-during.txt) &
    during=$!
    taskset -c 6 sh ./precompose-bench-board-run.sh --harness ./drm-harness \
        --out out --label bench-$name-perf --runs 6 --cpu $cpu --pin-governor -- \
        --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes $S --paths $P
    echo "set $name runner exit=$? $(date -u)"
    wait $during
    clients >clients-$name-after.txt
done
touch DONE
