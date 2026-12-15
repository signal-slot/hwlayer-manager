#!/bin/bash
# Host-side session of docs/liftoff-board-reterminal-2026-12-15.md, kept as the exact record of
# what ran. It is not a repository tool. The board login comes from BOARD_SSH (never written to
# any output) and BOARD_SUDO="sudo -n". Board commands are read only, display-guard.sh, or
# scripts/liftoff-board-run.sh (TEST_ONLY commits only).
#
#   BOARD_SSH="-o User=<user> <host>" BOARD_SUDO="sudo -n" BIN=<dir with driver_real, liftoff-crosscheck> session.sh PHASE
#
# Phases (run in this order on 2026-12-15):
#   state FILE   read-only conditions -> FILE
#   guard-stop   display-guard.sh detect + stop -> display-stop.txt
#   plain        runner on tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck (unchanged),
#                --device /dev/dri/card0 --iterations 100 -> run-plain/
#   comp         runner on reterminal-cm4-comp.xcheck, same options -> run-comp/
#   guard-restore display-guard.sh restore -> display-restore.txt
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
DEV=/dev/dri/card0
export BOARD_SUDO=${BOARD_SUDO:-sudo -n}

# BOARD_SSH is "-o User=<user> <host>" (not "<user>@<host>"): the runner scrubs every word of it, and
# a two-letter user word would corrupt the data (the first attempt turned "alpha-pixel" into "alpha-<board>xel").
BOARD_HOST=${BOARD_SSH##* }
BOARD_USER=${BOARD_SSH#*User=}; BOARD_USER=${BOARD_USER%% *}
b() { ssh $BOARD_SSH -- "$1"; }
scrub() {
	sed -e "s|$BOARD_HOST|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}

state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) cpus=$(cat $p/related_cpus | tr " " ,) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq) cur=$(cat $p/scaling_cur_freq)"; done;
for u in display-manager gdm gdm3 lightdm sddm lxdm xdm greetd weston-graphical-session weston cage cog sway plasma-kiosk kiosk seatd-weston slint-launcher; do echo "unit $u $(systemctl is-active $u)"; done;
echo "getty@tty1 $(systemctl is-active getty@tty1)";
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
echo "dmesg-lines $(dmesg | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lg.* 2>/dev/null)]";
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

G=/tmp/lg.reterminal
phase=${1:-}
case $phase in
state) b "$state_cmd" 2>&1 | scrub > "$2" ;;
guard-stop)
	{ b "rm -rf $G; mkdir $G"; scp -q -o User="$BOARD_USER" "$repo/scripts/display-guard.sh" "$BOARD_HOST:$G/"
	  b "$BOARD_SUDO sh $G/display-guard.sh detect; echo detect exit \$?; $BOARD_SUDO sh $G/display-guard.sh stop $G/display.state; echo stop exit \$?; echo state file bytes: \$(wc -c < $G/display.state)"; } 2>&1 | scrub > "$raw/display-stop.txt" ;;
plain) run run-plain "$repo/tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck" ;;
comp) run run-comp "$raw/reterminal-cm4-comp.xcheck" ;;
guard-restore)
	{ b "$BOARD_SUDO sh $G/display-guard.sh restore $G/display.state; echo restore exit \$?; rm -rf $G; ls -d $G 2>&1 | head -1"; } 2>&1 | scrub > "$raw/display-restore.txt" ;;
*) sed -n '2,14p' "$0"; exit 2 ;;
esac
