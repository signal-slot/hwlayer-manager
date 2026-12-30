#!/bin/sh
# run.sh scene LABEL [m2scene args] | bars LABEL ALPHA
# One picture run, held by the ssh session. "bars" gives plane 40 eight
# colour bars and plane 32 four NV12 quadrants at plane alpha ALPHA.
# (scene-4096 ran first, with --frames 5400 and props after 15 s)
k=$1; l=$2; shift 2
echo "$l-start $(date -u +%FT%TZ)" >> session-times.txt
( sleep 8; echo "$l-props $(date -u +%FT%TZ)" >> session-times.txt; ./props /dev/dri/card0 > "$l.props-during.txt" ) &
if [ "$k" = scene ]; then
  ./m2scene --device /dev/dri/card0 --profile generic --frames 1500 --top-format NV12 "$@" > "$l.log" 2>&1
else
  ./plane_commit --device /dev/dri/card0 --layer plane=40,format=XR24,src=1920x1080,dst=0,0,1920x1080 \
    --layer "plane=32,format=NV12,src=640x360,dst=750,405,640x360,alpha=$1,pattern=quadrants" --hold-ms 25000 > "$l.log" 2>&1
fi
echo "exit=$?" > "$l.exit"
echo "$l-end $(date -u +%FT%TZ)" >> session-times.txt
wait
./props /dev/dri/card0 > "$l.props-after.txt"
