#!/bin/bash
# Host-side session of docs/liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse.md, kept as the exact
# record of what ran. It is not a repository tool (adapted from the session.sh of
# docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp/ and from the steps of
# docs/liftoff-board-nanopc-t6-drm-debug-runbook.md). The board login comes from BOARD_SSH (never
# written to any output). Every board-side command is read only, or is scripts/liftoff-board-run.sh /
# driver_real, which send TEST_ONLY commits only (DRM_MODE_ATOMIC_TEST_ONLY on every commit), or
# (phase drm-debug only) the write of /sys/module/drm/parameters/debug and its restore.
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> session.sh PHASE [ARGS]
#
# Frame copies (made on the host before the session, from the repository root):
#   F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
#   scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000001 $F $R/nanopc-t6-rk3588-comp-afbc01.xcheck
#   scripts/liftoff-frame-variant.sh --crtc 81 tools/liftoff-crosscheck/calibration/scaled-range.xcheck $R/scaled-range-crtc81.xcheck
#   verbose-afbc01/…-f14-f24-f34.xcheck: lines 1-306 of the afbc01 copy, one comment, lines 379-386,
#   440-444, 497-507; drm-debug/…-f14-f34.xcheck: lines 1-306, one comment, lines 379-386, 497-507.
#
# Phases (in this order, all in one boot):
#   state FILE        read-only conditions -> FILE
#   guard-stop        mktemp -d /tmp/lg.XXXXXX, copy display-guard.sh, detect + stop -> display-stop.txt
#   comp-afbc01       the runner on nanopc-t6-rk3588-comp-afbc01.xcheck, --iterations 100 -> run-comp-afbc01/
#   comp-afbc41       control: the runner on the 2026-12-15 afbc-comp page's afbc41 copy -> run-comp-afbc41/
#   verbose           driver_real --verbose on the trimmed afbc01 file (frames 14, 24, 34) -> verbose-afbc01/
#   scaled-range-81   the runner on scaled-range-crtc81.xcheck -> run-scaled-range-crtc81/
#   verbose-sr81      driver_real --verbose on scaled-range-crtc81.xcheck -> verbose-scaled-range-crtc81/
#   drm-debug         runbook §2-§6: save drm.debug, board-side 900 s restore timer, write 0x16, kmsg
#                     marker, runner on drm-debug/…-f14-f34.xcheck --iterations 1, dmesg capture,
#                     restore + read back (EXIT trap repeats it on any failure) -> drm-debug/
#   guard-restore     display-guard.sh restore, post-run checks, remove the guard directory
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
DEV=/dev/dri/card0
GFILE=$TMPDIR/nanopc-guard-dir # host-side note of the guard directory (outside the repository)

b() { ssh "$BOARD_SSH" -- "$1"; }
scrub() {
	local w=${BOARD_SSH#*@}
	sed -e "s|$BOARD_SSH|<board>|g" -e "s|$w|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}
utc() { date -u '+%Y-%m-%d %H:%M:%SZ'; }

state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
echo "btime $(awk "/^btime/{print \$2}" /proc/stat) ($(date -u -d @$(awk "/^btime/{print \$2}" /proc/stat) "+%Y-%m-%d %H:%M:%SZ"))";
echo "boot-id-sha256-12 $(sha256sum /proc/sys/kernel/random/boot_id | cut -c1-12)";
echo "drm.debug $(cat /sys/module/drm/parameters/debug)"; echo "printk $(cat /proc/sys/kernel/printk)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) cpus=$(cat $p/related_cpus | tr " " ,) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq)"; done;
for u in display-manager gdm gdm3 lightdm sddm lxdm xdm greetd weston-graphical-session weston cage cog sway plasma-kiosk kiosk seatd-weston; do echo "unit $u $(systemctl is-active $u)"; done;
echo "getty@tty1 $(systemctl is-active getty@tty1)";
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
grep -A3 -E "^plane\[33\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A3 -E "^crtc\[81\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
echo "dmesg-lines $(dmesg | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lg.* /tmp/lv.* 2>/dev/null)]";
echo "restore-timer-pidfile [$(ls /tmp/drm-debug-restore.pid 2>/dev/null)]";
echo "harness-processes $(pgrep -c -x driver_real) $(pgrep -c -x liftoff-crossch)"'

mkwork() {
	local d
	d=$(b "mktemp -d /tmp/$1.XXXXXX" | tr -d '\r')
	case $d in /tmp/"$1".[A-Za-z0-9]*) ;; *)
		echo "bad work dir" >&2
		exit 3
		;;
	esac
	echo "$d"
}

run() { # $1 = out subdir, $2 = frame file, $3 = iterations
	local o=$raw/$1
	mkdir -p "$o"
	b 'date -u "+%Y-%m-%d %H:%M:%SZ"; cat /proc/loadavg' 2>&1 | scrub > "$o/before.txt"
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" --frames "$2" \
		--device "$DEV" --out "$o" --iterations "${3:-100}" > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
	echo "runner exit $?" > "$o/script-exit.txt"
	echo "$1: $(tail -n 2 "$o/script-stdout.txt" | tr '\n' ' ')$(cat "$o/script-exit.txt")"
}

verbose() { # $1 = out subdir, $2 = frame file
	local o=$raw/$1 W n
	n=$(basename "$2")
	mkdir -p "$o"
	W=$(mkwork lv)
	scp -q "$BIN/driver_real" "$2" "$BOARD_SSH:$W/"
	echo "START $(utc) (host UTC)" > "$o/session.txt"
	b "cd $W && ./driver_real --device $DEV --verbose $n > liftoff.out 2> driver.err; echo driver_real exit \$?" 2>&1 | scrub >> "$o/session.txt"
	for f in liftoff.out driver.err; do b "cat $W/$f" | sed "s|$W|\$W|g" | scrub > "$o/$f"; done
	b "rm -rf $W; ls -d $W 2>/dev/null || echo work directory removed" | sed "s|$W|\$W|g" >> "$o/session.txt"
	echo "END $(utc) (host UTC)" >> "$o/session.txt"
	cat "$o/session.txt"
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
comp-afbc01) run run-comp-afbc01 "$raw/nanopc-t6-rk3588-comp-afbc01.xcheck" ;;
comp-afbc41) run run-comp-afbc41 "$repo/docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp/nanopc-t6-rk3588-comp-afbc41.xcheck" ;;
verbose) verbose verbose-afbc01 "$raw/verbose-afbc01/nanopc-t6-rk3588-comp-afbc01-f14-f24-f34.xcheck" ;;
scaled-range-81) run run-scaled-range-crtc81 "$raw/scaled-range-crtc81.xcheck" ;;
verbose-sr81) verbose verbose-scaled-range-crtc81 "$raw/scaled-range-crtc81.xcheck" ;;
drm-debug)
	OUT=$raw/drm-debug
	MASK=${MASK:-0x16}
	PARAM=/sys/module/drm/parameters/debug
	mkdir -p "$OUT"
	OLD=
	restore() { # idempotent
		[ -n "$OLD" ] || return 0
		b "echo $OLD > $PARAM"
		NOW=$(b "cat $PARAM" | tr -d '\r')
		echo "DRM-DEBUG-RESTORED want=$OLD read=$NOW at $(utc) (host UTC)" | tee -a "$OUT/debug-param.txt"
		[ "$NOW" = "$OLD" ] || echo "DRM-DEBUG-RESTORE-FAILED" | tee -a "$OUT/debug-param.txt"
	}
	trap 'restore' EXIT
	trap 'exit 130' INT
	trap 'exit 143' TERM HUP
	# §3 read before any write
	OLD=$(b "cat $PARAM" | tr -d '\r')
	echo "DRM-DEBUG-OLD $OLD at $(utc) (host UTC)" | tee "$OUT/debug-param.txt"
	echo "printk $(b "cat /proc/sys/kernel/printk" | tr -d '\r')" | tee -a "$OUT/debug-param.txt"
	echo "kernel $(b "uname -r" | tr -d '\r') dmesg-lines $(b "dmesg | wc -l" | tr -d '\r')" | tee -a "$OUT/debug-param.txt"
	[ -n "$OLD" ] || { echo "OLD empty: stop, nothing changed" | tee -a "$OUT/debug-param.txt"; exit 4; }
	lvl=$(b "cut -f1 /proc/sys/kernel/printk" | tr -d '\r[:space:]')
	[ "$lvl" -lt 8 ] 2>/dev/null || { echo "console level $lvl >= 8: stop, nothing changed" | tee -a "$OUT/debug-param.txt"; OLD=; exit 5; }
	# §2 board-side timer, then §4 set and mark
	b "nohup sh -c 'sleep 900; echo $OLD > $PARAM' </dev/null >/dev/null 2>&1 & echo \$! > /tmp/drm-debug-restore.pid"
	echo "board-side restore timer started (900 s)" | tee -a "$OUT/debug-param.txt"
	b "echo $MASK > $PARAM"
	echo "DRM-DEBUG-SET $MASK read=$(b "cat $PARAM" | tr -d '\r') at $(utc) (host UTC)" | tee -a "$OUT/debug-param.txt"
	MARK="L-d-drm-debug-$(date -u +%Y%m%dT%H%M%SZ)"
	b "echo $MARK > /dev/kmsg"
	echo "mark $MARK dmesg-lines-after-mark $(b "dmesg | wc -l" | tr -d '\r')" | tee -a "$OUT/debug-param.txt"
	# §5 the refused frames only, TEST_ONLY, under the runner's own display guard
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" \
		--frames "$OUT/nanopc-t6-rk3588-comp-afbc01-f14-f34.xcheck" --device "$DEV" --iterations 1 \
		--out "$OUT/run-f14-f34" > "$OUT/script-stdout.txt" 2> "$OUT/script-stderr.txt"
	echo "runner exit $?" > "$OUT/script-exit.txt"
	echo "drm-debug run-f14-f34: $(tail -n 2 "$OUT/script-stdout.txt" | tr '\n' ' ')$(cat "$OUT/script-exit.txt")"
	# §6 capture first, then restore and verify
	b "dmesg" 2>&1 | scrub > "$TMPDIR/dmesg-full.txt" # full log kept outside the repository
	echo "dmesg-full-lines $(wc -l < "$TMPDIR/dmesg-full.txt")" | tee -a "$OUT/debug-param.txt"
	awk -v m="$MARK" 'f{print} index($0,m){f=1}' "$TMPDIR/dmesg-full.txt" > "$OUT/dmesg-after-mark.txt"
	echo "dmesg-after-mark-lines $(wc -l < "$OUT/dmesg-after-mark.txt")" | tee -a "$OUT/debug-param.txt"
	restore
	b "kill \$(cat /tmp/drm-debug-restore.pid) 2>/dev/null; rm -f /tmp/drm-debug-restore.pid; ls /tmp/drm-debug-restore.pid 2>/dev/null || echo timer pid file removed" | tee -a "$OUT/debug-param.txt"
	echo "final read $(b "cat $PARAM" | tr -d '\r') at $(utc) (host UTC)" | tee -a "$OUT/debug-param.txt"
	echo "after: getty tty1 $(b "systemctl is-active getty@tty1" | tr -d '\r') dri-users [$(b "fuser /dev/dri/* 2>/dev/null" | tr -d '\r')]" | tee -a "$OUT/debug-param.txt"
	;;
guard-restore)
	G=$(cat "$GFILE")
	b "date; echo; sh $G/display-guard.sh restore $G/display.state; echo restore exit \$?; for u in display-manager gdm lightdm sddm greetd weston; do echo \"after: \$u \$(systemctl is-active \$u)\"; done; echo \"getty tty1: \$(systemctl is-active getty@tty1)\"; echo \"exact-name harness processes: \$(pgrep -c -x driver_real) \$(pgrep -c -x liftoff-crossch)\"" 2>&1 |
		sed "s|$G|\$G|g" | scrub > "$raw/display-restore.txt"
	b "rm -rf $G; ls -d $G 2>/dev/null || echo guard directory removed" | sed "s|$G|\$G|g" >> "$raw/display-restore.txt"
	cat "$raw/display-restore.txt"
	;;
*)
	sed -n '2,32p' "$0"
	exit 2
	;;
esac
