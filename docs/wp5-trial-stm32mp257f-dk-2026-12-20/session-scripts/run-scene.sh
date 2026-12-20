#!/bin/sh
# run-scene.sh W N : start clients, two state dumps 4 s apart, summary
W=$1; N=$2
sh $W/scene.sh $W $N start
sleep 5; echo "dump1 $(date -u +%H:%M:%S)"; cat /sys/kernel/debug/dri/0/state > $W/state-$N-1.txt
sleep 4; echo "dump2 $(date -u +%H:%M:%S)"; cat /sys/kernel/debug/dri/0/state > $W/state-$N-2.txt
for k in 1 2; do echo "-- dump $k"; awk '/^plane\[/{p=$1} /^crtc\[/{p=""} p&&/crtc=|fb=|format=|^\t\tsize=|crtc-pos|src-pos|zpos|alpha/{gsub(/\t/,"");print p" "$0}' $W/state-$N-$k.txt; done
cat /sys/kernel/debug/dri/0/framebuffer > $W/framebuffer-$N.txt
echo "-- fb ids per plane over 30 samples"
for i in $(seq 1 30); do awk '/^plane\[/{p=$1} /^crtc\[/{p=""} p&&/\tfb=/{gsub(/\t/,"");print p" "$0}' /sys/kernel/debug/dri/0/state; sleep 0.05; done | sort | uniq -c > $W/fbsample-$N.txt; cat $W/fbsample-$N.txt
echo "-- framebuffers"; awk '/^framebuffer\[/{f=$1} /allocated by|format=|^\t\tsize=/{gsub(/\t/,"");printf "%s %s\n", f, $0}' $W/framebuffer-$N.txt
