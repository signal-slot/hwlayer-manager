#!/bin/sh
# run-sets.sh <dir>: two sets of precompose-bench runs, one after the other.
cd "$1" || exit 1
C=./precompose-board-conditions.sh
P=shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc
S=64x64,256x256,1920x120,960x540,1920x1080
clients() {
    date -u
    echo "display-manager: $(systemctl is-active display-manager 2>&1)"
    echo "holders of DRM nodes:"
    fuser -v /dev/dri/card0 /dev/dri/card1 /dev/dri/renderD128 2>&1
    echo "loadavg: $(cat /proc/loadavg)"
    echo "top processes:"
    ps -eo comm,pcpu,psr --sort=-pcpu | head -n 8
}
sampler=
cleanup() {
    [ -z "$sampler" ] || kill "$sampler" 2>/dev/null
    [ ! -f state ] || { sh $C restore state >>restore-on-exit.txt; rm -f state; }
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
sh $C snapshot >snapshot-session-before.txt
for set in a76:4 a55:0; do
    name=${set%:*}; cpu=${set#*:}
    sh $C snapshot >snapshot-$name-before.txt
    clients >clients-$name-before.txt
    sh $C pin $cpu state >pin-$name.txt
    cp state state-$name.txt
    sh $C snapshot >snapshot-$name-pinned.txt
    taskset -c 6 sh $C sample $cpu 0.5 samples-$name.txt &
    sampler=$!
    n=1
    while [ $n -le 6 ]; do
        { echo "start=$(date -u +%FT%TZ)"; } >run-$name-$n.meta
        taskset -c $cpu ./drm-harness precompose-bench --device /dev/dri/card0 \
            --soc friendlyarm,nanopc-t6 --sizes $S --paths $P \
            >run-$name-$n.log 2>run-$name-$n.stderr
        rc=$?
        { echo "end=$(date -u +%FT%TZ)"; echo "exit=$rc"; } >>run-$name-$n.meta
        [ $n -ne 3 ] || clients >clients-$name-during.txt
        n=$((n + 1))
    done
    kill $sampler; wait $sampler 2>/dev/null; sampler=
    sh $C snapshot >snapshot-$name-after-runs.txt
    sh $C restore state >restore-$name.txt
    rm -f state
    sh $C snapshot >snapshot-$name-after-restore.txt
    clients >clients-$name-after.txt
done
sh $C snapshot >snapshot-session-after.txt
touch DONE
