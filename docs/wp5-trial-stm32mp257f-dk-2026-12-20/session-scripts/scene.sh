#!/bin/sh
# scene.sh WORKDIR NAME start|stop -- start/stop the installed clients of one trial scene
W=$1; N=$2; MODE=$3
export XDG_RUNTIME_DIR=/home/weston WAYLAND_DISPLAY=wayland-1
G="gst-launch-1.0 -q videotestsrc pattern=smpte"
clients() {
  case $N in
    a-egl-fullscreen) echo "weston-simple-egl -f -o";;
    b-shm-window) echo "weston-presentation-shm";;
    c-shm-terminal) echo "weston-presentation-shm"; echo "weston-terminal";;
    d-translucent-panel) echo "gst-launch-1.0 -q videotestsrc pattern=solid-color foreground-color=0xccff8000 ! video/x-raw,format=BGRA,width=400,height=300,framerate=30/1 ! waylandsink";;
    e-two-windows) echo "$G ! video/x-raw,format=BGRx,width=960,height=540,framerate=30/1 ! waylandsink"; echo "gst-launch-1.0 -q videotestsrc pattern=ball ! video/x-raw,format=BGRx,width=960,height=540,framerate=30/1 ! waylandsink";;
    f-video-nv12) echo "$G ! video/x-raw,format=NV12,width=640,height=360,framerate=30/1 ! waylandsink";;
  esac
}
case $MODE in
  start)
    : > $W/pids-$N; i=0
    clients > $W/clients-$N.txt
    while read -r c; do i=$((i+1))
      WAYLAND_DEBUG=client $c > $W/wl-$N-$i.log 2>&1 &
      sleep 2
    done < $W/clients-$N.txt
    pgrep -x 'weston-simple-e|weston-presenta|weston-terminal|gst-launch-1.0' > $W/pids-$N
    cat $W/clients-$N.txt; cat $W/pids-$N | wc -l;;
  stop)
    pkill -x 'weston-simple-e|weston-presenta|weston-terminal|gst-launch-1.0'; sleep 1
    pkill -9 -x 'weston-simple-e|weston-presenta|weston-terminal|gst-launch-1.0'
    pgrep -l -x 'weston-simple-e|weston-presenta|weston-terminal|gst-launch-1.0' || echo "clients gone"
    for f in $W/wl-$N-*.log; do i=${f##*-}; i=${i%.log}
      grep -E 'create_buffer\(|buffer_params_v1@[0-9]+\.(create|add)\(' $f | sed 's/^\[[ 0-9.]*\] *//' | head -n 12 > $W/bufs-$N-$i.txt; rm -f $f; done;;
esac
