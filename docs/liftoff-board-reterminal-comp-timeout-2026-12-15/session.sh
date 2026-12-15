#!/bin/bash
# Host-side session of docs/liftoff-board-reterminal-comp-timeout-2026-12-15.md (record, not a repository tool).
# BOARD_SSH="-o User=<user> <host>" BOARD_SUDO="sudo -n" BIN=<dir: driver_real (wrapper + payload), liftoff-crosscheck>
# Phases: state FILE | guard-stop | comp | guard-restore   (same commands as the 2026-12-15 session.sh)
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
DEV=/dev/dri/card0
export BOARD_SUDO=${BOARD_SUDO:-sudo -n}
BOARD_HOST=${BOARD_SSH##* }
BOARD_USER=${BOARD_SSH#*User=}; BOARD_USER=${BOARD_USER%% *}
b() { ssh $BOARD_SSH -- "$1"; }
scrub() { sed -e "s|$BOARD_HOST|<board>|g" | sh "$repo/scripts/redact-board-log.sh"; }
state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) governor=$(cat $p/scaling_governor) cur=$(cat $p/scaling_cur_freq)"; done;
for u in display-manager gdm3 lightdm sddm weston cage sway slint-launcher; do echo "unit $u $(systemctl is-active $u)"; done;
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
echo "dmesg-lines $(dmesg | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lg.* 2>/dev/null)]"'
G=/tmp/lg.reterminal
case ${1:-} in
state) b "$state_cmd" 2>&1 | scrub > "$2" ;;
guard-stop)
	{ b "rm -rf $G; mkdir $G"; scp -q -o User="$BOARD_USER" "$repo/scripts/display-guard.sh" "$BOARD_HOST:$G/"
	  b "$BOARD_SUDO sh $G/display-guard.sh detect; echo detect exit \$?; $BOARD_SUDO sh $G/display-guard.sh stop $G/display.state; echo stop exit \$?; echo state file bytes: \$(wc -c < $G/display.state)"; } 2>&1 | scrub > "$raw/display-stop.txt" ;;
comp)
	o=$raw/run-comp; mkdir -p "$o"
	b 'cat /proc/loadavg' 2>&1 | scrub > "$o/before.txt"
	s=$(date +%s)
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" --frames "$raw/reterminal-cm4-comp.xcheck" \
		--device "$DEV" --out "$o" --iterations 100 > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
	echo "runner exit $?" > "$o/script-exit.txt"; echo "wall seconds $(( $(date +%s) - s ))" >> "$o/script-exit.txt"
	cat "$o/script-stdout.txt" "$o/script-exit.txt" ;;
guard-restore)
	{ b "$BOARD_SUDO sh $G/display-guard.sh restore $G/display.state; echo restore exit \$?; rm -rf $G; ls -d $G 2>&1 | head -1"; } 2>&1 | scrub > "$raw/display-restore.txt" ;;
*) sed -n '2,5p' "$0"; exit 2 ;;
esac
