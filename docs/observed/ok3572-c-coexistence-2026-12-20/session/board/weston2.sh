# start a DSI-1-only weston by hand: $1 = workdir, $2 = log name
W=$1; CFG=${3:-weston-dsi.ini}
. /etc/profile
unset WESTON_DRM_MIRROR WESTON_DRM_KEEP_RATIO
export XDG_RUNTIME_DIR=$W/xdg
mkdir -p $XDG_RUNTIME_DIR; chmod 0700 $XDG_RUNTIME_DIR
exec /usr/bin/weston --config=$W/$CFG --drm-device=card0 > $W/$2 2>&1
