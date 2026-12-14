#!/bin/bash
# Host-side session of docs/liftoff-board-nanopc-t6-2026-12-14.md, kept as the exact record of
# what ran. It is not a repository tool. The board login comes from BOARD_SSH (never written to
# any output). Every board-side command is read only, or runs driver_real / liftoff-crosscheck
# with TEST_ONLY commits only (both programs never commit without DRM_MODE_ATOMIC_TEST_ONLY).
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> session.sh PHASE [ARGS]
#
# Phases (run in this order on 2026-12-14):
#   state FILE          read-only conditions (time, load, governor, frequencies, display) -> FILE
#   guard-stop          mktemp -d /tmp/lg.XXXXXX, copy display-guard.sh, detect + stop
#   la                  lead L-a: driver_real --verbose on la-verbose/combo-1-layer-full.xcheck
#   runs FIRST LAST     scripts/liftoff-board-run.sh, full 35-frame file, --iterations 100, once
#                       per run number; output in runs/run-NN/
#   driver-only N       one mktemp dir, driver_real N times on the full file -> driver-only/
#   pinned CPU N        one mktemp dir, N times: taskset -c CPU driver_real, then taskset -c CPU
#                       liftoff-crosscheck real --iterations 100 -> pinned/cpuCPU-NN/
#   sampled N           as pinned, unpinned, with a core sampler (/proc/PID/stat field 39 every
#                       20 ms) while liftoff-crosscheck runs -> sampled/run-NN/
#   (FRAMES=<file> OUTSUB=<dir> pinned CPU N: the same on another frame file, used once for the
#   order probe order-probe/order-probe.xcheck -> order-probe/)
#   guard-restore       display-guard.sh restore, post-run checks, remove the guard directory
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
DEV=/dev/dri/card0
FRAMES=${FRAMES:-$repo/tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck}  # override only for the order probe
GFILE=$TMPDIR/nanopc-guard-dir   # host-side note of the guard directory (outside the repository)

b() { ssh "$BOARD_SSH" -- "$1"; }
# scrub: the ssh target words -> <board> (as the runner does), then the generic redaction.
scrub() {
	local w=${BOARD_SSH#*@}
	sed -e "s|$BOARD_SSH|<board>|g" -e "s|$w|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}
utc() { date -u '+%Y-%m-%d %H:%M:%SZ'; }

state_cmd='date -u; echo "kernel $(uname -r)"; echo "uptime $(uptime)"; echo "loadavg $(cat /proc/loadavg)";
for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) cpus=$(cat $p/related_cpus | tr " " ,) governor=$(cat $p/scaling_governor) min=$(cat $p/scaling_min_freq) max=$(cat $p/scaling_max_freq) cur=$(cat $p/scaling_cur_freq)"; done;
grep -E "^(processor|CPU part)" /proc/cpuinfo | paste - - | awk "{print \"cpu\" \$3, \"part\", \$7}";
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

mkwork() { # mktemp on the board, checked like the runner checks its directory
	local d
	d=$(b "mktemp -d /tmp/$1.XXXXXX" | tr -d '\r')
	case $d in /tmp/"$1".[A-Za-z0-9]*) ;; *) echo "bad work dir" >&2; exit 3 ;; esac
	echo "$d"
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
la)
	W=$(mkwork la)
	scp -q "$BIN/driver_real" "$raw/la-verbose/combo-1-layer-full.xcheck" "$BOARD_SSH:$W/"
	echo "START $(utc) (host UTC)" > "$raw/la-verbose/session.txt"
	b "cd $W && ./driver_real --device $DEV --verbose combo-1-layer-full.xcheck > liftoff.out 2> driver.err; echo driver_real exit \$?" 2>&1 | scrub >> "$raw/la-verbose/session.txt"
	for f in liftoff.out driver.err; do b "cat $W/$f" | sed "s|$W|\$W|g" | scrub > "$raw/la-verbose/$f"; done
	b "rm -rf $W; ls -d $W 2>/dev/null || echo work directory removed" | sed "s|$W|\$W|g" >> "$raw/la-verbose/session.txt"
	cat "$raw/la-verbose/session.txt"
	;;
runs)
	for i in $(seq "$1" "$2"); do
		n=$(printf '%02d' "$i")
		o=$raw/runs/run-$n
		mkdir -p "$o"
		b 'cat /proc/loadavg; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) $(cat $p/scaling_cur_freq)"; done' 2>&1 | scrub > "$o/before.txt"
		BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" --frames "$FRAMES" \
			--device "$DEV" --out "$o" --iterations 100 > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
		echo "runner exit $?" >> "$o/script-exit.txt"
		echo "run $n: $(tail -n 2 "$o/script-stdout.txt" | tr '\n' ' ')"
	done
	;;
driver-only)
	W=$(mkwork lt)
	mkdir -p "$raw/driver-only"
	scp -q "$BIN/driver_real" "$BOARD_SSH:$W/"
	scp -q "$FRAMES" "$BOARD_SSH:$W/frames.xcheck"
	echo "START $(utc) (host UTC) runs=$1" > "$raw/driver-only/session.txt"
	b "cd $W && for i in \$(seq 1 $1); do echo \"run \$i\"; ./driver_real --device $DEV frames.xcheck 2>>driver.err || echo \"driver_real exit \$?\"; done > liftoff-all.out; echo loop exit \$?" 2>&1 | scrub >> "$raw/driver-only/session.txt"
	for f in liftoff-all.out driver.err; do b "cat $W/$f" | scrub > "$raw/driver-only/$f"; done
	b "rm -rf $W; ls -d $W 2>/dev/null || echo work directory removed" | sed "s|$W|\$W|g" >> "$raw/driver-only/session.txt"
	echo "END $(utc) (host UTC)" >> "$raw/driver-only/session.txt"
	cat "$raw/driver-only/session.txt"
	;;
pinned | sampled)
	if [ "$phase" = pinned ]; then cpu=$1; n_runs=$2; ts="taskset -c $cpu"; tag=cpu$cpu; else cpu=-; n_runs=$1; ts=; tag=run; fi
	W=$(mkwork lt)
	scp -q "$BIN/driver_real" "$BIN/liftoff-crosscheck" "$BOARD_SSH:$W/"
	scp -q "$FRAMES" "$BOARD_SSH:$W/frames.xcheck"
	for i in $(seq 1 "$n_runs"); do
		o=$raw/${OUTSUB:-$phase}/$tag-$(printf '%02d' "$i")
		mkdir -p "$o"
		echo "START $(utc) (host UTC) cpu=$cpu" > "$o/session.txt"
		if [ "$phase" = pinned ]; then
			b "cd $W && cat /proc/loadavg && $ts ./driver_real --device $DEV frames.xcheck > liftoff.out 2> driver.err; echo driver_real exit \$?; $ts ./liftoff-crosscheck real frames.xcheck --device $DEV --liftoff liftoff.out --iterations 100 --out result.txt 2> crosscheck.err; echo liftoff-crosscheck exit \$?" 2>&1 | scrub >> "$o/session.txt"
		else
			b "cd $W && cat /proc/loadavg && ./driver_real --device $DEV frames.xcheck > liftoff.out 2> driver.err; echo driver_real exit \$?; ./liftoff-crosscheck real frames.xcheck --device $DEV --liftoff liftoff.out --iterations 100 --out result.txt 2> crosscheck.err & p=\$!; while kill -0 \$p 2>/dev/null; do awk '{print \$39}' /proc/\$p/stat 2>/dev/null; sleep 0.02; done > psr.txt; wait \$p; echo liftoff-crosscheck exit \$?" 2>&1 | scrub >> "$o/session.txt"
		fi
		files="result.txt liftoff.out driver.err crosscheck.err"
		[ "$phase" = sampled ] && files="$files psr.txt"
		for f in $files; do b "cat $W/$f" 2>/dev/null | scrub > "$o/$f"; done
		cat "$o/session.txt"
	done
	b "rm -rf $W; ls -d $W 2>/dev/null || echo work directory removed" | sed "s|$W|\$W|g" | tee -a "$raw/${OUTSUB:-$phase}/cleanup.txt"
	;;
guard-restore)
	G=$(cat "$GFILE")
	b "date; echo; sh $G/display-guard.sh restore $G/display.state; echo restore exit \$?; for u in display-manager gdm lightdm sddm greetd weston; do echo \"after: \$u \$(systemctl is-active \$u)\"; done; echo \"getty tty1: \$(systemctl is-active getty@tty1)\"; echo \"exact-name harness processes: \$(pgrep -c -x driver_real) \$(pgrep -c -x liftoff-crossch)\"" 2>&1 |
		sed "s|$G|\$G|g" | scrub > "$raw/display-restore.txt"
	b "rm -rf $G; ls -d $G 2>/dev/null || echo guard directory removed" | sed "s|$G|\$G|g" >> "$raw/display-restore.txt"
	cat "$raw/display-restore.txt"
	;;
*)
	sed -n '2,24p' "$0"
	exit 2
	;;
esac
