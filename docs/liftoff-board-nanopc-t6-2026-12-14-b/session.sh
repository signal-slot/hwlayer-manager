#!/bin/bash
# Host-side session of docs/liftoff-board-nanopc-t6-2026-12-14-b.md, kept as the exact record of
# what ran. It is not a repository tool. The board login comes from BOARD_SSH (never written to
# any output). Every board-side command is read only, or is scripts/liftoff-board-run.sh, which
# runs driver_real / liftoff-crosscheck with TEST_ONLY commits only.
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> session.sh PHASE
#
# Phases (run in this order on 2026-12-14):
#   state FILE   read-only conditions (time, load, governor, frequencies, display) -> FILE
#   plain        the runner on tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
#                (unchanged), --device /dev/dri/card0, --iterations 100 -> run-plain/
#   comp         the runner on nanopc-t6-rk3588-comp.xcheck (the same file plus
#                `liftoff-composition-layer on`), same options -> run-comp/
# No display unit was active (conditions-before.txt), so --display-unit is not given and
# display-guard.sh is not run: nothing on the board is stopped or started.
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
DEV=/dev/dri/card0

b() { ssh "$BOARD_SSH" -- "$1"; }
# scrub: the ssh target words -> <board> (as the runner does), then the generic redaction.
scrub() {
	local w=${BOARD_SSH#*@}
	sed -e "s|$BOARD_SSH|<board>|g" -e "s|$w|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}

state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) cpus=$(cat $p/related_cpus | tr " " ,) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq) cur=$(cat $p/scaling_cur_freq)"; done;
for u in display-manager gdm gdm3 lightdm sddm lxdm xdm greetd weston-graphical-session weston cage cog sway plasma-kiosk kiosk seatd-weston; do echo "unit $u $(systemctl is-active $u)"; done;
echo "getty@tty1 $(systemctl is-active getty@tty1)";
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
grep -A3 -E "^plane\[33\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A3 -E "^crtc\[81\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
echo "dmesg-lines $(dmesg | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lg.* /tmp/la.* /tmp/lt.* 2>/dev/null)]";
echo "harness-processes $(pgrep -c -x driver_real) $(pgrep -c -x liftoff-crossch)"'

run() { # $1 = out subdir, $2 = frame file
	local o=$raw/$1
	mkdir -p "$o"
	b 'cat /proc/loadavg; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) $(cat $p/scaling_cur_freq)"; done' 2>&1 | scrub > "$o/before.txt"
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" --frames "$2" \
		--device "$DEV" --out "$o" --iterations 100 > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
	echo "runner exit $?" > "$o/script-exit.txt"
	cat "$o/script-stdout.txt" "$o/script-exit.txt"
}

phase=${1:-}
case $phase in
state) b "$state_cmd" 2>&1 | scrub > "$2" ;;
plain) run run-plain "$repo/tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck" ;;
comp) run run-comp "$raw/nanopc-t6-rk3588-comp.xcheck" ;;
*)
	sed -n '2,15p' "$0"
	exit 2
	;;
esac
