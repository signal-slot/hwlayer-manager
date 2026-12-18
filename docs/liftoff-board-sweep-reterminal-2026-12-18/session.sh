#!/bin/bash
# Host-side session of docs/liftoff-board-sweep-reterminal-2026-12-18.md (board-reterminal-bound1s-b,
# bounded run), kept as the record of what ran. Not a repository tool. The board login comes from
# BOARD_SSH (never written to any output).
#   BOARD_SSH=<login> BIN=<dir> CHUNKS=<dir> RAW=<raw dir> session.sh PHASE [FILE]
# CHUNKS/plain/<chunk>/<chunk>.xcheck: the 22 chunk files of
#   `liftoff-crosscheck sweep topologies/bcm2711-reterminal.xcheck` (outside the repository), one
#   per directory; CHUNKS/comp/<chunk>/<chunk>.xcheck: their `scripts/liftoff-frame-variant.sh
#   --comp` copies.
# Phases: state FILE | guard FILE | leftovers FILE | runs
# Bounds: --timeout-ns 1000000000 per frame (driver_real); `timeout 900` per chunk on the host;
# a board-side watchdog (sleep 910, then pkill of driver_real and liftoff-crosscheck) per chunk;
# no new chunk is started once 6000 s (100 min) have passed since the first chunk. The plain pass
# runs all its chunks first (priority), the comp pass gets the time that is left.
set -u
repo=$(cd "$(dirname "$0")/../.." 2>/dev/null && pwd)
repo=${REPO:-$repo}
: "${BOARD_SSH:?BOARD_SSH is not set}"
RAW=${RAW:?}
DEV=/dev/dri/card0
TIMEOUT_NS=1000000000
CHUNK_LIMIT=900
TOTAL_CAP=6000
export BOARD_SUDO="sudo -n"
b() { ssh "$BOARD_SSH" -- "$1"; }
scrub() {
	local w=${BOARD_SSH#*@}
	sed -e "s|$BOARD_SSH|<board>|g" -e "s|$w|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}
state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) cpus=$(cat $p/related_cpus | tr " " ,) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq) cur=$(cat $p/scaling_cur_freq)"; done;
for u in display-manager gdm gdm3 lightdm sddm lxdm xdm greetd weston-graphical-session weston cage cog sway plasma-kiosk kiosk seatd-weston slint-launcher; do echo "unit $u $(systemctl is-active $u)"; done;
echo "slint-launcher-enabled $(systemctl is-enabled slint-launcher)";
echo "getty@tty1 $(systemctl is-active getty@tty1)";
echo "default-target $(systemctl get-default)";
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "slint-processes $(ps -eo comm | grep -c -i slint)";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
echo "debugfs-crtcs $(sudo -n grep -A2 -E "^crtc\[" /sys/kernel/debug/dri/0/state 2>/dev/null | tr "\t\n" "  " || echo "not-readable")"; echo;
echo "tmp-usage $(df -h /tmp | tail -n 1)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* 2>/dev/null)]";
echo "harness-processes driver_real=$(pgrep -c -x driver_real) liftoff-crosscheck=$(pgrep -c -x liftoff-crossch) real=$(pgrep -c -x real)"'
kill_cmd='for p in driver_real liftoff-crossch real; do n=$(pgrep -c -x $p); echo "leftover $p $n"; [ "$n" = 0 ] || sudo -n pkill -KILL -x $p; done;
for d in /tmp/liftoff-board.*; do [ -e "$d" ] && { echo "leftover-dir removed"; sudo -n rm -rf "$d"; }; done; echo "leftovers-checked"'
runs() {
	local start now el pass dir n o pid rc
	start=$(date +%s)
	for pass in plain comp; do
		o=$RAW/run-$pass
		mkdir -p "$o"
		b 'cat /proc/loadavg; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) $(cat $p/scaling_cur_freq)"; done' 2>&1 | scrub > "$o/before.txt"
		: > "$o/chunks.txt"
		for dir in "$CHUNKS/$pass"/*/; do
			n=$(basename "$dir")
			now=$(date +%s); el=$((now - start))
			if [ "$el" -ge "$TOTAL_CAP" ]; then
				echo "chunk $n: not-run (total cap ${TOTAL_CAP} s reached at ${el} s)" >> "$o/chunks.txt"
				continue
			fi
			pid=$(b "sudo -n sh -c '(sleep $((CHUNK_LIMIT + 10)); pkill -KILL -x driver_real; pkill -KILL -x liftoff-crossch) >/dev/null 2>&1 & echo \$!'")
			echo "== chunk $n (start +${el} s, $(date -u +%H:%M:%SZ))" >> "$o/sweep-stdout.txt"
			timeout "$CHUNK_LIMIT" env BOARD_SSH="$BOARD_SSH" bash "$repo/scripts/liftoff-board-sweep.sh" \
				--sweep-dir "$dir" --out "$o" --bin-dir "$BIN" --device "$DEV" \
				--iterations 1 --timeout-ns "$TIMEOUT_NS" >> "$o/sweep-stdout.txt" 2>> "$o/sweep-stderr.txt"
			rc=$?
			b "sudo -n kill $pid 2>/dev/null; sudo -n pkill -x -f 'sleep $((CHUNK_LIMIT + 10))'; true"
			if [ "$rc" = 124 ]; then
				echo "chunk $n: TIMEOUT after ${CHUNK_LIMIT} s (host timeout exit 124)" >> "$o/chunks.txt"
				b "$kill_cmd" 2>&1 | scrub >> "$o/timeout-cleanup.txt"
			else
				echo "chunk $n: exit $rc ($(( $(date +%s) - now )) s)" >> "$o/chunks.txt"
			fi
		done
	done
	echo "total $(( $(date +%s) - start )) s" >> "$RAW/run-plain/chunks.txt"
}
case ${1:-} in
state) b "$state_cmd" 2>&1 | scrub > "$2" ;;
leftovers) b "$kill_cmd" 2>&1 | scrub > "$2" ;;
guard)
	d=$(b 'mktemp -d /tmp/dg.XXXXXX'); scp -q "$repo/scripts/display-guard.sh" "$BOARD_SSH:$d/" 2>/dev/null
	{ for c in "detect" "stop $d/state" "restore $d/state"; do echo "--- display-guard.sh $c"; b "sh $d/display-guard.sh $c 2>&1; echo exit=\$?"; done; b "rm -rf $d; ls -d $d 2>&1"; } 2>&1 | scrub > "$2" ;;
runs) runs ;;
*) echo "usage: $0 state FILE | guard FILE | leftovers FILE | runs" >&2; exit 2 ;;
esac
