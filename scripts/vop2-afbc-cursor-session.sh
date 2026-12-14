#!/bin/sh
# vop2-afbc-cursor-session.sh: board-side AFBC / cursor session driver for
# the RK3588 (NanoPC-T6) and the RK3572 (OK3572-C). POSIX sh, runs on the
# board (busybox ash too). Not for the host.
#
# Usage: vop2-afbc-cursor-session.sh --bin-dir DIR --out DIR --soc rk3588|rk3572
#          [--device PATH] [--connector ID] [--hold-ms N] [--drm-debug VAL]
#          [--cluster1-layer SPEC] [--cursor-plane ID] [--cursor-bg-layer SPEC]
#          [--mode-size WxH] [--marker-file FILE] [--dry-run]
#
# Order (fixed): props, probe, dmesg before, afbc_probe one-cluster, [rk3572:
# Cluster1 AFBC alone], afbc_probe two-clusters, afbc_probe five-planes,
# [rk3572: plane_commit --allow-cursor at edge/negative positions, 2x up and
# down], dmesg after, props after. See vop2-afbc-cursor-session-README.md.
# It never stops a display manager (run scripts/display-guard.sh around it),
# never writes DRM, udev, seat or boot configuration, and changes drm.debug
# only with --drm-debug (old value restored by a trap on exit).
set -u

die() { echo "vop2-afbc-cursor-session: $*" >&2; exit 2; }

bindir=
outdir=
soc=
device=/dev/dri/card0
connector=
hold=4000
dbg_new=
cl1_layer=
cursor_plane=77
cursor_bg=
mode_size=1920x1080
mfile=
dry=0
dbg_file=${VOP2_SESSION_DRM_DEBUG_FILE:-/sys/module/drm/parameters/debug}
dmesg_cmd=${VOP2_SESSION_DMESG:-dmesg}

need() { [ $# -ge 2 ] || die "$1 needs a value"; }
while [ $# -gt 0 ]; do
    case $1 in
    --bin-dir) need "$@"; bindir=$2; shift 2 ;;
    --out) need "$@"; outdir=$2; shift 2 ;;
    --soc) need "$@"; soc=$2; shift 2 ;;
    --device) need "$@"; device=$2; shift 2 ;;
    --connector) need "$@"; connector=$2; shift 2 ;;
    --hold-ms) need "$@"; hold=$2; shift 2 ;;
    --drm-debug) need "$@"; dbg_new=$2; shift 2 ;;
    --cluster1-layer) need "$@"; cl1_layer=$2; shift 2 ;;
    --cursor-plane) need "$@"; cursor_plane=$2; shift 2 ;;
    --cursor-bg-layer) need "$@"; cursor_bg=$2; shift 2 ;;
    --mode-size) need "$@"; mode_size=$2; shift 2 ;;
    --marker-file) need "$@"; mfile=$2; shift 2 ;;
    --dry-run) dry=1; shift ;;
    -h | --help) sed -n '2,17p' "$0"; exit 0 ;;
    *) die "unknown argument '$1'" ;;
    esac
done

[ -n "$bindir" ] || die "--bin-dir is required"
[ -n "$outdir" ] || die "--out is required"
case $soc in rk3588 | rk3572) ;; *) die "--soc must be rk3588 or rk3572" ;; esac
case $hold in '' | *[!0-9]*) die "--hold-ms must be a non-negative integer" ;; esac
case $cursor_plane in '' | *[!0-9]*) die "--cursor-plane must be a number" ;; esac
case $mode_size in
*x*) mw=${mode_size%%x*}; mh=${mode_size#*x} ;;
*) die "--mode-size must be WxH" ;;
esac
case $mw$mh in '' | *[!0-9]*) die "--mode-size must be WxH" ;; esac
[ -n "$mfile" ] || mfile=$outdir/markers.log

if [ "$dry" = 0 ]; then
    for b in afbc_probe plane_commit probe props; do
        [ -x "$bindir/$b" ] || die "missing or not executable: $bindir/$b"
    done
    mkdir -p "$outdir" || die "cannot create $outdir"
fi

# ---- drm.debug: change only with --drm-debug, restore on exit -------------
dbg_old=
dbg_changed=0
restore_debug() {
    if [ "$dbg_changed" = 1 ]; then
        dbg_changed=0
        if printf '%s\n' "$dbg_old" > "$dbg_file" 2>/dev/null; then
            echo "drm.debug restored to $dbg_old"
        else
            echo "drm.debug: FAILED to restore $dbg_old" >&2
        fi
    fi
}
on_signal() { restore_debug; exit 130; }
trap restore_debug EXIT
trap on_signal HUP INT TERM

set_debug() {
    [ -n "$dbg_new" ] || return 0
    if [ "$dry" = 1 ]; then
        echo "DRY-RUN drm.debug: save old value, write $dbg_new, restore on exit"
        return 0
    fi
    dbg_old=$(cat "$dbg_file" 2>/dev/null) || die "cannot read $dbg_file"
    printf '%s\n' "$dbg_new" > "$dbg_file" || die "cannot write $dbg_file"
    dbg_changed=1
    echo "drm.debug: $dbg_old -> $dbg_new (restored on exit)"
}

# ---- tool command lines: one function each, adjust here -------------------
conn_args() { [ -z "$connector" ] || printf ' --connector %s' "$connector"; }

cmd_props() { echo "$bindir/props $device"; }
cmd_probe() { echo "$bindir/probe $device"; }
cmd_afbc() { # PRESET
    echo "$bindir/afbc_probe --device $device$(conn_args) --hold-ms $hold --preset $1"
}
cmd_afbc_layer() { # SPEC
    echo "$bindir/afbc_probe --device $device$(conn_args) --hold-ms $hold --layer $1"
}
cmd_cursor() { # SPEC (cursor layer; optional background layer added)
    bg=
    [ -z "$cursor_bg" ] || bg=" --layer $cursor_bg"
    echo "$bindir/plane_commit --device $device$(conn_args) --hold-ms $hold --allow-cursor$bg --layer $1"
}

# ---- step machinery -------------------------------------------------------
n=0
summary=
utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }

# marker LABEL: same line format as board-hook-marker.sh (UTC ROW PHASE LABEL)
marker() {
    line="$(utc) S$(printf '%02d' "$n") show $1"
    echo "MARKER $line"
    [ "$dry" = 1 ] || echo "$line" >> "$mfile"
}

# step NAME PICTURE(0|1) COMMAND  -> OUT/NN-NAME.txt
step() {
    n=$((n + 1))
    f=$(printf '%s/%02d-%s.txt' "$outdir" "$n" "$1")
    if [ "$dry" = 1 ]; then
        printf 'DRY-RUN step %02d %s -> %s\n' "$n" "$1" "$f"
        [ "$2" = 0 ] || marker "$1"
        echo "DRY-RUN   cmd: $3"
        return 0
    fi
    [ "$2" = 0 ] || marker "$1"
    {
        echo "# DATE $(utc) (board UTC)"
        echo "# STEP $n: $3"
    } > "$f"
    $3 >> "$f" 2>&1
    rc=$?
    echo "# EXIT=$rc" >> "$f"
    echo "# END $(utc) (board UTC)" >> "$f"
    printf 'step %02d %s: exit=%s -> %s\n' "$n" "$1" "$rc" "$f"
    summary="$summary $1=$rc"
}

# dmesg NAME: whole kernel log to its own file
dmesg_step() {
    n=$((n + 1))
    f=$(printf '%s/%02d-%s.txt' "$outdir" "$n" "$1")
    if [ "$dry" = 1 ]; then
        printf 'DRY-RUN step %02d %s -> %s\n' "$n" "$1" "$f"
        echo "DRY-RUN   cmd: $dmesg_cmd"
        return 0
    fi
    {
        echo "# DATE $(utc) (board UTC)"
        echo "# STEP $n: $dmesg_cmd"
    } > "$f"
    $dmesg_cmd >> "$f" 2>&1
    echo "# EXIT=$?" >> "$f"
    printf 'step %02d %s -> %s\n' "$n" "$1" "$f"
}

skip_step() { # NAME REASON
    n=$((n + 1))
    f=$(printf '%s/%02d-%s.txt' "$outdir" "$n" "$1")
    if [ "$dry" = 1 ]; then
        printf 'DRY-RUN step %02d %s SKIPPED: %s\n' "$n" "$1" "$2"
        return 0
    fi
    echo "# SKIPPED: $2" > "$f"
    printf 'step %02d %s: SKIPPED (%s)\n' "$n" "$1" "$2"
    summary="$summary $1=skipped"
}

cursor_run() { # NAME LAYER
    step "$1" 1 "$(cmd_cursor "$2")"
}

echo "vop2-afbc-cursor-session: soc=$soc device=$device hold-ms=$hold"
[ "$dry" = 0 ] || echo "DRY-RUN: nothing is executed"
set_debug

step props-before 0 "$(cmd_props)"
step probe-before 0 "$(cmd_probe)"
dmesg_step dmesg-before

step afbc-one-cluster 1 "$(cmd_afbc one-cluster)"

if [ "$soc" = rk3572 ]; then
    if [ -n "$cl1_layer" ]; then
        step afbc-cluster1-alone 1 "$(cmd_afbc_layer "$cl1_layer")"
    else
        skip_step afbc-cluster1-alone "no --cluster1-layer SPEC given"
    fi
fi

step afbc-two-clusters 1 "$(cmd_afbc two-clusters)"
step afbc-five-planes 1 "$(cmd_afbc five-planes)"

if [ "$soc" = rk3572 ]; then
    cw=64
    cx=$((mw - 32))
    cy=$((mh - 32))
    cursor_run cursor-edge-topleft "plane=$cursor_plane,format=AR24,src=${cw}x${cw},dst=-32,-32,${cw}x${cw}"
    cursor_run cursor-edge-bottomright "plane=$cursor_plane,format=AR24,src=${cw}x${cw},dst=$cx,$cy,${cw}x${cw}"
    cursor_run cursor-negative-x "plane=$cursor_plane,format=AR24,src=${cw}x${cw},dst=-16,100,${cw}x${cw}"
    cursor_run cursor-scale-up-2x "plane=$cursor_plane,format=AR24,src=${cw}x${cw},dst=100,100,128x128"
    cursor_run cursor-scale-down-2x "plane=$cursor_plane,format=AR24,src=128x128,dst=100,100,${cw}x${cw}"
fi

dmesg_step dmesg-after
step props-after 0 "$(cmd_props)"

if [ "$dry" = 0 ]; then
    # Quirk / warning lines that are new since the "before" read.
    b=$(ls "$outdir"/*-dmesg-before.txt)
    a=$(ls "$outdir"/*-dmesg-after.txt)
    nb=$(grep -c -i 'WARN' "$b")
    na=$(grep -c -i 'WARN' "$a")
    echo "dmesg WARN lines: before=$nb after=$na"
    echo "summary:$summary"
fi
echo "done"
exit 0
