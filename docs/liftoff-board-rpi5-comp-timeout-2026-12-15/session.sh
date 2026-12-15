#!/bin/bash
# Host-side session of docs/liftoff-board-rpi5-comp-timeout-2026-12-15.md, kept as the record of what ran.
# Not a repository tool. The board login comes from BOARD_SSH (never written to any output).
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> session.sh PHASE [FILE]
# Phases: state FILE | guard FILE | comp. RUNNER = copy of scripts/liftoff-board-run.sh whose driver_real line adds
# --timeout-ns (see page) (the repository runner has neither option).
# `guard` runs display-guard.sh detect/stop/restore on the board (nothing was active, so stop
# and restore have nothing to do) and records the output. All other board commands are read
# only, or scripts/liftoff-board-run.sh (TEST_ONLY commits only).
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
DEV=/dev/dri/card1
export BOARD_SUDO="sudo -n"
b() { ssh "$BOARD_SSH" -- "$1"; }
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
sudo -n grep -A3 -E "^crtc\[" /sys/kernel/debug/dri/1/state | tr "\t" " ";
echo "dmesg-lines $(dmesg 2>/dev/null | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* 2>/dev/null)]";
echo "harness-processes $(pgrep -c -x driver_real) $(pgrep -c -x liftoff-crossch)"'
guard_cmd='d=$(mktemp -d /tmp/dg.XXXXXX); echo "--- detect"; echo "[$(sh $d/display-guard.sh detect 2>&1)]"; echo done; rm -rf $d'
run() {
	local o=$raw/$1
	mkdir -p "$o"
	b 'cat /proc/loadavg; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) $(cat $p/scaling_cur_freq)"; done' 2>&1 | scrub > "$o/before.txt"
	BOARD_SSH=$BOARD_SSH bash "${RUNNER:-$repo/scripts/liftoff-board-run.sh}" --bin-dir "$BIN" --frames "$2" \
		--device "$DEV" --out "$o" --iterations 100 > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
	echo "runner exit $?" > "$o/script-exit.txt"
	cat "$o/script-stdout.txt" "$o/script-exit.txt"
}
case ${1:-} in
state) b "$state_cmd" 2>&1 | scrub > "$2" ;;
guard)
	d=$(b 'mktemp -d /tmp/dg.XXXXXX'); scp -q "$repo/scripts/display-guard.sh" "$BOARD_SSH:$d/" 2>/dev/null
	{ for c in "detect" "stop $d/state" "restore $d/state"; do echo "--- display-guard.sh $c"; b "sh $d/display-guard.sh $c 2>&1; echo exit=\$?"; done; b "rm -rf $d; ls -d $d 2>&1"; } 2>&1 | scrub > "$2" ;;
comp) run run-comp-1800s "$raw/rpi5-bcm2712-comp.xcheck" ;;
*) echo "usage: $0 state FILE | guard FILE | comp" >&2; exit 2 ;;
esac
