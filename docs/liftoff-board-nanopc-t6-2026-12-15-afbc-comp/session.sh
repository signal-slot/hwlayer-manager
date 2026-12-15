#!/bin/bash
# Host-side session of docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md, kept as the exact
# record of what ran. It is not a repository tool (adapted from the session.sh of
# docs/liftoff-board-nanopc-t6-2026-12-15/). The board login comes from BOARD_SSH (never written
# to any output). Every board-side command is read only, or is scripts/liftoff-board-run.sh /
# driver_real, which send TEST_ONLY commits only (DRM_MODE_ATOMIC_TEST_ONLY on every commit).
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> session.sh PHASE [ARGS]
#
# Frame copies (made on the host before the session, from the repository root):
#   F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
#   scripts/liftoff-frame-variant.sh --comp $F $R/nanopc-t6-rk3588-comp.xcheck
#   awk '{print} /^liftoff-composition-layer on$/{print "liftoff-composition-modifier 0x0800000000000041"}' \
#       $R/nanopc-t6-rk3588-comp.xcheck > $R/nanopc-t6-rk3588-comp-afbc41.xcheck
#   (the frame-variant script of this commit has no --comp-modifier option)
#   verbose-afbc/nanopc-t6-rk3588-comp-afbc41-f14-f24-f34.xcheck: lines 1-306 of the AFBC copy,
#   one comment, then lines 379-386, 440-444 and 497-507 (frames 14, 24, 34 with their comments)
#
# Phases (run in this order on 2026-12-15, all in one boot):
#   state FILE        read-only conditions (time, boot, load, governor, frequencies, display) -> FILE
#   guard-stop        mktemp -d /tmp/lg.XXXXXX, copy display-guard.sh, detect + stop -> display-stop.txt
#   plain             scripts/liftoff-board-run.sh on tools/liftoff-crosscheck/frames/board/
#                     nanopc-t6-rk3588.xcheck (unchanged), --device /dev/dri/card0,
#                     --iterations 100 -> run-plain/
#   comp-linear       the runner on nanopc-t6-rk3588-comp.xcheck, same options -> run-comp-linear/
#   comp-afbc         the runner on nanopc-t6-rk3588-comp-afbc41.xcheck, same options -> run-comp-afbc41/
#   verbose           driver_real --device /dev/dri/card0 --verbose on
#                     verbose-afbc/nanopc-t6-rk3588-comp-afbc41-f14-f24-f34.xcheck, directly over
#                     ssh: the runner does not forward --verbose -> verbose-afbc/
#   guard-restore     display-guard.sh restore, post-run checks, remove the guard directory
#                     -> display-restore.txt
# DISPLAY_UNIT (optional): passed to the runner as --display-unit. It was not set on
# 2026-12-15: no display unit was active (conditions-before.txt, display-stop.txt).
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
DEV=/dev/dri/card0
FRAMES=$repo/tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
GFILE=$TMPDIR/nanopc-guard-dir # host-side note of the guard directory (outside the repository)
DU=()
[ -n "${DISPLAY_UNIT:-}" ] && DU=(--display-unit "$DISPLAY_UNIT")

b() { ssh "$BOARD_SSH" -- "$1"; }
# scrub: the ssh target words -> <board> (as the runner does), then the generic redaction.
scrub() {
	local w=${BOARD_SSH#*@}
	sed -e "s|$BOARD_SSH|<board>|g" -e "s|$w|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}
utc() { date -u '+%Y-%m-%d %H:%M:%SZ'; }

# The boot is identified by btime (/proc/stat) and a 12-digit sha256 prefix of
# /proc/sys/kernel/random/boot_id; the boot id itself is not written anywhere.
state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
echo "btime $(awk "/^btime/{print \$2}" /proc/stat) ($(date -u -d @$(awk "/^btime/{print \$2}" /proc/stat) "+%Y-%m-%d %H:%M:%SZ"))";
echo "boot-id-sha256-12 $(sha256sum /proc/sys/kernel/random/boot_id | cut -c1-12)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) cpus=$(cat $p/related_cpus | tr " " ,) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq) cur=$(cat $p/scaling_cur_freq)"; done;
for u in display-manager gdm gdm3 lightdm sddm lxdm xdm greetd weston-graphical-session weston cage cog sway plasma-kiosk kiosk seatd-weston; do echo "unit $u $(systemctl is-active $u)"; done;
echo "getty@tty1 $(systemctl is-active getty@tty1)";
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
grep -A3 -E "^plane\[33\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A3 -E "^crtc\[81\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
echo "dmesg-lines $(dmesg | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lg.* /tmp/la.* /tmp/lt.* /tmp/lv.* 2>/dev/null)]";
echo "harness-processes $(pgrep -c -x driver_real) $(pgrep -c -x liftoff-crossch)"'

mkwork() { # mktemp on the board, checked like the runner checks its directory
	local d
	d=$(b "mktemp -d /tmp/$1.XXXXXX" | tr -d '\r')
	case $d in /tmp/"$1".[A-Za-z0-9]*) ;; *)
		echo "bad work dir" >&2
		exit 3
		;;
	esac
	echo "$d"
}

run() { # $1 = out subdir, $2 = frame file
	local o=$raw/$1
	mkdir -p "$o"
	b 'date -u "+%Y-%m-%d %H:%M:%SZ"; cat /proc/loadavg; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) $(cat $p/scaling_cur_freq)"; done' 2>&1 | scrub > "$o/before.txt"
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" --frames "$2" \
		--device "$DEV" --out "$o" --iterations 100 "${DU[@]}" > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
	echo "runner exit $?" > "$o/script-exit.txt"
	echo "$1: $(tail -n 2 "$o/script-stdout.txt" | tr '\n' ' ')$(cat "$o/script-exit.txt")"
}

phase=${1:-}
shift || true
case $phase in
state)
	b "$state_cmd" 2>&1 | scrub > "$1"
	;;
guard-stop)
	G=$(mkwork lg)
	echo "$G" > "$GFILE"
	scp -q "$repo/scripts/display-guard.sh" "$BOARD_SSH:$G/display-guard.sh"
	b "date; echo; sh $G/display-guard.sh detect; echo detect exit \$?; sh $G/display-guard.sh stop $G/display.state; echo stop exit \$?; echo state file bytes: \$(wc -c < $G/display.state)" 2>&1 |
		sed "s|$G|\$G|g" | scrub > "$raw/display-stop.txt"
	cat "$raw/display-stop.txt"
	;;
plain)
	run run-plain "$FRAMES"
	;;
comp-linear)
	run run-comp-linear "$raw/nanopc-t6-rk3588-comp.xcheck"
	;;
comp-afbc)
	run run-comp-afbc41 "$raw/nanopc-t6-rk3588-comp-afbc41.xcheck"
	;;
verbose)
	o=$raw/verbose-afbc
	W=$(mkwork lv)
	scp -q "$BIN/driver_real" "$o/nanopc-t6-rk3588-comp-afbc41-f14-f24-f34.xcheck" "$BOARD_SSH:$W/"
	echo "START $(utc) (host UTC)" > "$o/session.txt"
	b "cd $W && ./driver_real --device $DEV --verbose nanopc-t6-rk3588-comp-afbc41-f14-f24-f34.xcheck > liftoff.out 2> driver.err; echo driver_real exit \$?" 2>&1 | scrub >> "$o/session.txt"
	for f in liftoff.out driver.err; do b "cat $W/$f" | sed "s|$W|\$W|g" | scrub > "$o/$f"; done
	b "rm -rf $W; ls -d $W 2>/dev/null || echo work directory removed" | sed "s|$W|\$W|g" >> "$o/session.txt"
	echo "END $(utc) (host UTC)" >> "$o/session.txt"
	cat "$o/session.txt"
	;;
guard-restore)
	G=$(cat "$GFILE")
	b "date; echo; sh $G/display-guard.sh restore $G/display.state; echo restore exit \$?; for u in display-manager gdm lightdm sddm greetd weston; do echo \"after: \$u \$(systemctl is-active \$u)\"; done; echo \"getty tty1: \$(systemctl is-active getty@tty1)\"; echo \"exact-name harness processes: \$(pgrep -c -x driver_real) \$(pgrep -c -x liftoff-crossch)\"" 2>&1 |
		sed "s|$G|\$G|g" | scrub > "$raw/display-restore.txt"
	b "rm -rf $G; ls -d $G 2>/dev/null || echo guard directory removed" | sed "s|$G|\$G|g" >> "$raw/display-restore.txt"
	cat "$raw/display-restore.txt"
	;;
*)
	sed -n '2,35p' "$0"
	exit 2
	;;
esac
