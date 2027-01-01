#!/bin/sh
cd "$1" || exit 1
sh pbc.sh snapshot > snap-before.txt 2>&1
sh pbc.sh pin 0 "$1/gov.state" > pin-out.txt 2>&1
sh dg.sh stop "$1/dg.state" > guard-stop.txt 2>&1; echo "stop-exit=$?" >> guard-stop.txt
sh pbc.sh snapshot > snap-pinned.txt 2>&1
sh pbc.sh sample 0 0.5 "$1/sample.txt" & SP=$!
for n in 1 2 3 4 5; do
  s=$(date -u +%H:%M:%S)
  ./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mn --output 1920x1080 > run$n.log 2> run$n.err &
  BP=$!
  if [ $n = 1 ]; then sleep 20; { date -u; cat /proc/$BP/smaps | grep -A24 '/dev/dri/card'; } > smaps.txt 2>&1; fi
  wait $BP; rc=$?
  echo "run$n start=$s end=$(date -u +%H:%M:%S) rc=$rc stderr_bytes=$(wc -c < run$n.err)" >> runs.txt
done
kill $SP
sh pbc.sh restore "$1/gov.state" > restore-out.txt 2>&1; echo "restore-exit=$?" >> restore-out.txt
sh dg.sh restore "$1/dg.state" > guard-restore.txt 2>&1; echo "restore-exit=$?" >> guard-restore.txt
sleep 5
echo "is-active: $(systemctl is-active weston.service)" >> guard-restore.txt
sh pbc.sh snapshot > snap-after.txt 2>&1
date -u > done.txt
