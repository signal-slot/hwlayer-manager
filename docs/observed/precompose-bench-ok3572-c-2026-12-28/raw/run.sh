cd "$1"
SOC=rockchip,rk3572
WP=
for p in /proc/[0-9]*; do [ "$(cat $p/comm 2>/dev/null)" = weston ] && WP=${p#/proc/} && break; done
echo "$WP" > wpid.txt
[ -n "$WP" ] || { echo "no weston" > noweston.txt; exit 3; }
wst() { s=$(sed 's/.*) //' /proc/$WP/stat); set -- $s; echo "$(date -u +%Y-%m-%dT%H:%M:%SZ) up=$(cut -d' ' -f1 /proc/uptime) utime=${12} stime=${13} cpu=${37}"; }
sh precompose-board-conditions.sh snapshot > snap-before-all.txt
sh proc-sample.sh -p $WP -i 0.5 -n 120 -l weston-idle -o proc-weston-idle.txt >/dev/null 2>&1
for core in a53:4 a73:7; do
  name=${core%:*}; cpu=${core#*:}
  sh precompose-board-conditions.sh snapshot > snap-before-$name.txt
  sh precompose-board-conditions.sh pin $cpu state-$name.txt > pin-$name.txt
  sh precompose-board-conditions.sh sample $cpu 0.5 sample-$name.txt >/dev/null 2>&1 &
  SP=$!
  sh proc-sample.sh -p $WP -i 0.5 -n 20000 -l weston-$name -o proc-weston-$name.txt >/dev/null 2>&1 &
  PS=$!
  for i in 1 2 3 4 5; do
    echo "start-$i $(wst)" >> times-$name.txt
    taskset -c $cpu ./drm-harness precompose-bench --device /dev/dri/card0 --soc $SOC > bench-$name-run$i.log 2> err-$name-$i.txt
    echo "exit-$i $? $(wst)" >> times-$name.txt
  done
  kill $SP $PS
  sh precompose-board-conditions.sh restore state-$name.txt > restore-$name.txt
  sh precompose-board-conditions.sh snapshot > snap-after-$name.txt
done
sh precompose-board-conditions.sh snapshot > snap-after-all.txt
echo done > finished
