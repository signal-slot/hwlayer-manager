#!/bin/sh
# probe1.sh WORKDIR TAG CMD... : run one client 6 s with WAYLAND_DEBUG=client, print buffer lines
W=$1; T=$2; shift 2
export XDG_RUNTIME_DIR=/home/weston WAYLAND_DISPLAY=wayland-1
WAYLAND_DEBUG=client timeout 6 "$@" > $W/p-$T.out 2>&1
grep -E 'create_buffer|zwp_linux_buffer_params_v1@[0-9]+\.(add|create)|zwp_linux_dmabuf|wl_viv@|wl_shm@[0-9]+\.format|configure\(' $W/p-$T.out | grep -vE 'dmabuf_v1@[0-9]+\.(format|modifier)\(|wl_shm@[0-9]+\.format|enable_tile' | sed 's/^\[[ 0-9.]*\] *//' | sort | uniq -c | sort -rn | head -24
rm -f $W/p-$T.out
