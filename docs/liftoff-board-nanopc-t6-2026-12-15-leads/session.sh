#!/bin/bash
# Host-side session of docs/liftoff-board-nanopc-t6-2026-12-15-leads.md, kept as the exact record
# of what ran. It is not a repository tool; its structure is that of
# docs/liftoff-board-nanopc-t6-2026-12-15/session.sh. The board login comes from BOARD_SSH (never
# written to any output). Every board-side command is read only, or is
# scripts/liftoff-board-run.sh / driver_real, which send TEST_ONLY commits only
# (DRM_MODE_ATOMIC_TEST_ONLY on every commit, | DRM_MODE_ATOMIC_ALLOW_MODESET with liftoff-modeset
# on), or getfb2/getfb2_probe, which makes no commit at all.
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck, getfb2_probe> \
#   BUILD_COMMIT=<12 hex> session.sh PHASE [ARGS]
#
# Phases (run in this order on 2026-12-15, all in one boot):
#   state FILE        read-only conditions (time, uptime, boot, load, governor, frequencies,
#                     display, CRTCs 81 and 82) -> FILE
#   guard-stop        mktemp -d /tmp/lg.XXXXXX, copy display-guard.sh, detect + stop -> display-stop.txt
#   modeset           the runner on nanopc-t6-rk3588-modeset.xcheck (--modeset copy) -> run-modeset/
#   modeset-comp      the runner on nanopc-t6-rk3588-modeset-comp.xcheck (--modeset --comp)
#                     -> run-modeset-comp/
#   modeset-crtc82    the runner on nanopc-t6-rk3588-modeset-crtc82.xcheck (the --modeset copy
#                     with every frame on CRTC 82) -> run-modeset-crtc82/
#   scaled-range      the runner on tools/liftoff-crosscheck/calibration/scaled-range.xcheck
#                     (unchanged, output=1) -> run-scaled-range/
#   scaled-range-81   the runner on scaled-range-crtc81.xcheck (the same with output=81)
#                     -> run-scaled-range-crtc81/
#   getfb2            getfb2_probe /dev/dri/card0 in its own mktemp -d /tmp/lp.XXXXXX -> getfb2/
#   verbose           driver_real --device /dev/dri/card0 --verbose on
#                     verbose-plain-f14-f16/nanopc-t6-rk3588-f14-f16.xcheck (frames 14-16 of the
#                     unchanged frame file), directly over ssh: the runner does not forward
#                     --verbose -> verbose-plain-f14-f16/
#   plain FIRST LAST [PREFIX]
#                     the runner on tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
#                     (unchanged), once per run number -> PREFIX-N/ (default run-plain)
#   guard-restore     display-guard.sh restore, post-run checks, remove the guard directory
#                     -> display-restore.txt
# Second guard block (same boot, added after the first block's timings, see the page §5):
#   guard-stop 2      -> display-stop-2.txt
#   verbose-scaled    driver_real --verbose on scaled-range-crtc81.xcheck -> verbose-scaled-range-crtc81/
#   plain 1 3 run-plain-cd0ec411   with BIN holding driver_real built from cd0ec411a73d (the build
#                     of docs/liftoff-board-nanopc-t6-2026-12-15.md) and BUILD_COMMIT naming it
#   plain 5 6         with the 77d73e521b29 build again
#   guard-restore 2   -> display-restore-2.txt
# Runner options in every runner phase: --device /dev/dri/card0 --iterations 100.
# Each runner phase and the getfb2 and verbose phases first write before.txt: board UTC time,
# uptime, btime, a 12-digit sha256 prefix of the boot id, load, CPU frequencies and BUILD_COMMIT
# (the repository commit both binaries were built from).
# DISPLAY_UNIT (optional): passed to the runner as --display-unit. Not set on 2026-12-15:
# no display unit was active (conditions-before.txt, display-stop.txt).
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
BUILD_COMMIT=${BUILD_COMMIT:-unknown}
DEV=/dev/dri/card0
FRAMES=$repo/tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
SCALED=$repo/tools/liftoff-crosscheck/calibration/scaled-range.xcheck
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
boot_cmd='echo "uptime $(uptime)"; echo "btime $(awk "/^btime/{print \$2}" /proc/stat) ($(date -u -d @$(awk "/^btime/{print \$2}" /proc/stat) "+%Y-%m-%d %H:%M:%SZ"))";
echo "boot-id-sha256-12 $(sha256sum /proc/sys/kernel/random/boot_id | cut -c1-12)";'
state_cmd='date -u; echo "kernel $(uname -r)"; '"$boot_cmd"' echo "loadavg $(cat /proc/loadavg)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) cpus=$(cat $p/related_cpus | tr " " ,) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq) cur=$(cat $p/scaling_cur_freq)"; done;
for u in display-manager gdm gdm3 lightdm sddm lxdm xdm greetd weston-graphical-session weston cage cog sway plasma-kiosk kiosk seatd-weston; do echo "unit $u $(systemctl is-active $u)"; done;
echo "getty@tty1 $(systemctl is-active getty@tty1)";
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
grep -A3 -E "^plane\[33\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A3 -E "^crtc\[81\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A3 -E "^crtc\[82\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A2 -E "^connector\[" /sys/kernel/debug/dri/0/state | tr "\t" " ";
echo "dmesg-lines $(dmesg | wc -l)"; echo "tmp-entries $(ls -A /tmp | wc -l)";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lg.* /tmp/la.* /tmp/lt.* /tmp/lv.* /tmp/lp.* 2>/dev/null)]";
echo "harness-processes $(pgrep -c -x driver_real) $(pgrep -c -x liftoff-crossch) $(pgrep -c -x getfb2_probe)"'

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

before() { # $1 = out dir
	{
		b 'date -u "+%Y-%m-%d %H:%M:%SZ"; '"$boot_cmd"' echo "loadavg $(cat /proc/loadavg)"; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) $(cat $p/scaling_cur_freq)"; done' 2>&1
		echo "build-commit $BUILD_COMMIT"
	} | scrub > "$1/before.txt"
}

run() { # $1 = out subdir, $2 = frame file
	local o=$raw/$1
	mkdir -p "$o"
	before "$o"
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
	sfx=${1:+-$1}
	G=$(mkwork lg)
	echo "$G" > "$GFILE"
	scp -q "$repo/scripts/display-guard.sh" "$BOARD_SSH:$G/display-guard.sh"
	b "date; echo; sh $G/display-guard.sh detect; echo detect exit \$?; sh $G/display-guard.sh stop $G/display.state; echo stop exit \$?; echo state file bytes: \$(wc -c < $G/display.state)" 2>&1 |
		sed "s|$G|\$G|g" | scrub > "$raw/display-stop$sfx.txt"
	cat "$raw/display-stop$sfx.txt"
	;;
modeset) run run-modeset "$raw/nanopc-t6-rk3588-modeset.xcheck" ;;
modeset-comp) run run-modeset-comp "$raw/nanopc-t6-rk3588-modeset-comp.xcheck" ;;
modeset-crtc82) run run-modeset-crtc82 "$raw/nanopc-t6-rk3588-modeset-crtc82.xcheck" ;;
scaled-range) run run-scaled-range "$SCALED" ;;
scaled-range-81) run run-scaled-range-crtc81 "$raw/scaled-range-crtc81.xcheck" ;;
plain)
	for i in $(seq "$1" "$2"); do run "${3:-run-plain}-$i" "$FRAMES"; done
	;;
getfb2)
	o=$raw/getfb2
	mkdir -p "$o"
	before "$o"
	W=$(mkwork lp)
	scp -q "$BIN/getfb2_probe" "$BOARD_SSH:$W/"
	echo "START $(utc) (host UTC)" > "$o/session.txt"
	b "cd $W && ./getfb2_probe $DEV > probe.out 2> probe.err; echo getfb2_probe exit \$?" 2>&1 | scrub >> "$o/session.txt"
	for f in probe.out probe.err; do b "cat $W/$f" | sed "s|$W|\$W|g" | scrub > "$o/$f"; done
	b "rm -rf $W; ls -d $W 2>/dev/null || echo work directory removed" | sed "s|$W|\$W|g" >> "$o/session.txt"
	echo "END $(utc) (host UTC)" >> "$o/session.txt"
	cat "$o/session.txt" "$o/probe.out"
	;;
verbose | verbose-scaled)
	if [ "$phase" = verbose ]; then
		o=$raw/verbose-plain-f14-f16 vf=$o/nanopc-t6-rk3588-f14-f16.xcheck
	else
		o=$raw/verbose-scaled-range-crtc81 vf=$raw/scaled-range-crtc81.xcheck
	fi
	mkdir -p "$o"
	before "$o"
	W=$(mkwork lv)
	scp -q "$BIN/driver_real" "$vf" "$BOARD_SSH:$W/"
	echo "START $(utc) (host UTC)" > "$o/session.txt"
	b "cd $W && ./driver_real --device $DEV --verbose $(basename "$vf") > liftoff.out 2> driver.err; echo driver_real exit \$?" 2>&1 | scrub >> "$o/session.txt"
	for f in liftoff.out driver.err; do b "cat $W/$f" | sed "s|$W|\$W|g" | scrub > "$o/$f"; done
	b "rm -rf $W; ls -d $W 2>/dev/null || echo work directory removed" | sed "s|$W|\$W|g" >> "$o/session.txt"
	echo "END $(utc) (host UTC)" >> "$o/session.txt"
	cat "$o/session.txt"
	;;
guard-restore)
	sfx=${1:+-$1}
	G=$(cat "$GFILE")
	b "date; echo; sh $G/display-guard.sh restore $G/display.state; echo restore exit \$?; for u in display-manager gdm lightdm sddm greetd weston; do echo \"after: \$u \$(systemctl is-active \$u)\"; done; echo \"getty tty1: \$(systemctl is-active getty@tty1)\"; echo \"exact-name harness processes: \$(pgrep -c -x driver_real) \$(pgrep -c -x liftoff-crossch) \$(pgrep -c -x getfb2_probe)\"" 2>&1 |
		sed "s|$G|\$G|g" | scrub > "$raw/display-restore$sfx.txt"
	b "rm -rf $G; ls -d $G 2>/dev/null || echo guard directory removed" | sed "s|$G|\$G|g" >> "$raw/display-restore$sfx.txt"
	cat "$raw/display-restore$sfx.txt"
	;;
*)
	sed -n '2,48p' "$0"
	exit 2
	;;
esac
