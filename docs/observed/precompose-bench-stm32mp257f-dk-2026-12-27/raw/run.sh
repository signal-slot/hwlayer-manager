cd "$1"
sh weston-units-snapshot.sh snapshot units-before.txt
ps -eo pid,psr,pcpu,comm --sort=-pcpu | head -15 | sed 's/^ *[0-9]* //' > top-before.txt
WP=$(pgrep -x weston | head -1); echo "$WP" > wpid.txt
sh proc-sample.sh -p $WP -i 0.5 -n 120 -l weston-idle -o proc-weston-idle.txt >/dev/null 2>&1
sh precompose-board-conditions.sh snapshot > snap-before.txt
sh precompose-board-conditions.sh pin 0 state.txt > pin.txt
sh precompose-board-conditions.sh sample 0 0.5 sample-all.txt >/dev/null 2>&1 &
SP=$!
sh proc-sample.sh -p $WP -i 0.5 -n 20000 -l weston -o proc-weston.txt >/dev/null 2>&1 &
PS=$!
wst() { s=$(sed 's/.*) //' /proc/$WP/stat); set -- $s; echo "$(date -u +%Y-%m-%dT%H:%M:%SZ) up=$(cut -d' ' -f1 /proc/uptime) utime=${12} stime=${13} cpu=${37}"; }
for i in 1 2 3 4 5; do
  echo "start-$i $(wst)" >> times.txt
  taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc st,stm32mp257f-dk > run-$i.log 2> err-$i.txt
  echo "exit-$i $? $(wst)" >> times.txt
done
kill $SP $PS
sh precompose-board-conditions.sh restore state.txt > restore.txt
sh precompose-board-conditions.sh snapshot > snap-after.txt
sh weston-units-snapshot.sh snapshot units-after.txt
sh weston-units-snapshot.sh compare units-before.txt units-after.txt > units-compare.txt 2>&1
echo done > finished
