cd "$1"
SOC=rockchip,rk3572
WP=
for p in /proc/[0-9]*; do [ "$(cat $p/comm 2>/dev/null)" = weston ] && WP=${p#/proc/} && break; done
[ -n "$WP" ] || exit 3
wst() { s=$(sed 's/.*) //' /proc/$WP/stat); set -- $s; echo "$(date -u +%Y-%m-%dT%H:%M:%SZ) up=$(cut -d' ' -f1 /proc/uptime) utime=${12} stime=${13} cpu=${37}"; }
sh precompose-board-conditions.sh snapshot > snap-before-a53-run6.txt
sh precompose-board-conditions.sh pin 4 state-a53-run6.txt > pin-a53-run6.txt
sh precompose-board-conditions.sh sample 4 0.5 sample-a53-run6.txt >/dev/null 2>&1 &
SP=$!
sh proc-sample.sh -p $WP -i 0.5 -n 20000 -l weston-a53-run6 -o proc-weston-a53-run6.txt >/dev/null 2>&1 &
PS=$!
echo "start-6 $(wst)" > times-a53-run6.txt
taskset -c 4 ./drm-harness precompose-bench --device /dev/dri/card0 --soc $SOC > bench-a53-run6.log 2> err-a53-6.txt
echo "exit-6 $? $(wst)" >> times-a53-run6.txt
kill $SP $PS
sh precompose-board-conditions.sh restore state-a53-run6.txt > restore-a53-run6.txt
sh precompose-board-conditions.sh snapshot > snap-after-a53-run6.txt
echo done > finished
