#!/bin/bash
# Host-side session of docs/liftoff-board-sweep-nanopc-t6-2026-12-16.md, kept as the exact record
# of what ran. It is not a repository tool. The board login comes from BOARD_SSH (never written to
# any output). Every board-side command is read only, or is scripts/liftoff-board-run.sh (through
# scripts/liftoff-board-sweep.sh), which sends TEST_ONLY commits only.
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> \
#   PLAIN=<sweep dir> COMP=<comp copy dir> session.sh PHASE
#
# Frames (made on the host before the session, outside the repository):
#   cd tools/liftoff-crosscheck
#   cargo run --release -- sweep topologies/rk3588-nanopc-t6.xcheck --driver <fake driver> \
#       --out $TMPDIR/gen/rk3588-nanopc-t6 --frame-budget-ms 1000
#   PLAIN=$TMPDIR/gen/rk3588-nanopc-t6/rk3588-nanopc-t6 (14 chunk files, sha256 in sha256-plain.txt)
#   for f in $PLAIN/*.xcheck; do scripts/liftoff-frame-variant.sh --comp \
#       --comp-modifier 0x0800000000000001 $f $COMP/$(basename $f .xcheck).comp-afbc01.xcheck; done
#
# Phases:
#   state FILE   read-only conditions (time, boot, load, governor, display) -> FILE
#   run-a        scripts/liftoff-board-sweep.sh over $PLAIN -> run-a/<chunk>/, sweep-a-stdout.txt
#   run-b        scripts/liftoff-board-sweep.sh over $COMP  -> run-b/<chunk>/, sweep-b-stdout.txt
# Runner options in both runs: --device /dev/dri/card0 --iterations 1 --timeout-ns 1000000000.
# No --display-unit: no display unit was active (state-before.txt).
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
: "${BIN:?BIN is not set}"
DEV=/dev/dri/card0

b() { ssh "$BOARD_SSH" -- "$1"; }
scrub() {
	local w=${BOARD_SSH#*@}
	sed -e "s|$BOARD_SSH|<board>|g" -e "s|$w|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}

state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
echo "btime $(awk "/^btime/{print \$2}" /proc/stat)";
echo "boot-id-sha256-12 $(sha256sum /proc/sys/kernel/random/boot_id | cut -c1-12)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq)"; done;
for u in display-manager gdm gdm3 lightdm sddm lxdm xdm greetd weston-graphical-session weston cage cog sway plasma-kiosk kiosk seatd-weston; do echo "unit $u $(systemctl is-active $u)"; done;
echo "getty@tty1 $(systemctl is-active getty@tty1)";
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
grep -A3 -E "^plane\[33\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A3 -E "^crtc\[81\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
echo "dmesg-lines $(dmesg | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* 2>/dev/null)]";
echo "harness-processes $(pgrep -c -x driver_real) $(pgrep -c -x liftoff-crossch)"'

sweep() { # $1 = run name, $2 = frame dir
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-sweep.sh" --sweep-dir "$2" --out "$raw/$1" \
		--bin-dir "$BIN" --device "$DEV" --iterations 1 --timeout-ns 1000000000 \
		> "$raw/sweep-${1#run-}-stdout.txt" 2> "$raw/sweep-${1#run-}-stderr.txt"
	echo "sweep exit $?" >> "$raw/sweep-${1#run-}-stdout.txt"
	tail -n 3 "$raw/sweep-${1#run-}-stdout.txt"
}

case ${1:-} in
state) b "$state_cmd" 2>&1 | scrub > "$2" ;;
run-a) sweep run-a "${PLAIN:?}" ;;
run-b) sweep run-b "${COMP:?}" ;;
*) sed -n '2,24p' "$0"; exit 2 ;;
esac
