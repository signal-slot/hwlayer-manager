#!/bin/sh
# run.sh LABEL [m2scene args]: one picture run, held by the ssh session
l=$1; shift
echo "$l-start $(date -u +%FT%TZ)" >> session-times.txt
( sleep 15; echo "$l-props $(date -u +%FT%TZ)" >> session-times.txt; ./props /dev/dri/card0 > "$l.props-during.txt" ) &
./m2scene --device /dev/dri/card0 --profile generic --frames 7200 --top-format NV12 "$@" > "$l.log" 2>&1
echo "exit=$?" > "$l.exit"
echo "$l-end $(date -u +%FT%TZ)" >> session-times.txt
wait
./props /dev/dri/card0 > "$l.props-after.txt"
