#!/bin/bash
# Host-side session of docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18.md, kept as the exact
# record of what ran. Not a repository tool; its structure follows
# docs/liftoff-board-timing-nanopc-t6-2026-12-18/session.sh (commit 45e3093d). The board login comes
# from BOARD_SSH (never written to any output). Board-side commands are read only, or
# scripts/liftoff-board-run.sh / driver_real (TEST_ONLY commits only), or
# scripts/cpu-governor-pin.sh (scaling_governor/min/max of the cpufreq policies, restored by its
# own trap).
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> BUILD_COMMIT=<12 hex> \
#   session.sh PHASE [ARGS]
#
# Phases:
#   setup              mktemp -d /tmp/lt.XXXXXX on the board, copy cpu-governor-pin.sh,
#                      cpu-clock-context.sh, driver_real and both frame files there
#   context NAME       cpu-clock-context.sh + cpu-governor-pin.sh record -> NAME.txt
#   state NAME         read-only display/boot state -> NAME.txt
#   runs KIND FIRST LAST
#                      KIND afbc  = nanopc-t6-rk3588-cluster-scaling.xcheck (liftoff-afbc-layers on)
#                      KIND linear = nanopc-t6-rk3588-cluster-scaling-linear.xcheck (control)
#                      per run: the runner (--iterations 100), then driver_real --verbose on the
#                      same file -> KIND-run-NN/ and KIND-run-NN/verbose/
#   pin-start          cpu-governor-pin.sh run --governor performance --state $W/gov.state --
#                      (wait for $W/release, at most 3600 s) in the background
#   pin-stop           touch $W/release, wait for the run to end -> pin.txt (PIN and RESTORE lines)
#   teardown           remove $W, check it is gone
#
# The linear control file was made with:
#   sed -e '/^liftoff-afbc-layers /d' \
#       -e 's/^\(buffer [0-9]* [0-9]* [0-9]* [A-Z0-9]*\) 0x0800000000000041$/\1 0x0/' \
#       tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588-cluster-scaling.xcheck
# (plus two comment lines at the top).
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
BUILD_COMMIT=${BUILD_COMMIT:-unknown}
DEV=/dev/dri/card0
FAFBC=$raw/nanopc-t6-rk3588-cluster-scaling.xcheck
FLIN=$raw/nanopc-t6-rk3588-cluster-scaling-linear.xcheck
WFILE=$TMPDIR/t6-cluster-afbc-work-dir # host-side note of the board work directory

b() { ssh "$BOARD_SSH" -- "$1"; }
scrub() {
	local w=${BOARD_SSH#*@}
	sed -e "s|$BOARD_SSH|<board>|g" -e "s|$w|<board>|g" | sh "$repo/scripts/redact-board-log.sh"
}
W() { cat "$WFILE"; }

boot_cmd='echo "uptime $(uptime)"; echo "btime $(awk "/^btime/{print \$2}" /proc/stat)";
echo "boot-id-sha256-12 $(sha256sum /proc/sys/kernel/random/boot_id | cut -c1-12)";'

before() {
	{
		b 'date -u "+%Y-%m-%d %H:%M:%SZ"; '"$boot_cmd"' echo "loadavg $(cat /proc/loadavg)"; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo "$(basename $p) governor=$(cat $p/scaling_governor) cur=$(cat $p/scaling_cur_freq)"; done' 2>&1
		echo "build-commit $BUILD_COMMIT"
	} | scrub > "$1/before.txt"
}

runner_run() { # $1 = out dir, $2 = frame file
	local o=$1
	mkdir -p "$o"
	before "$o"
	echo "frame file: $(basename "$2")" > "$o/frames.txt"
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" --frames "$2" \
		--device "$DEV" --out "$o" --iterations 100 > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
	echo "runner exit $?" > "$o/script-exit.txt"
	scrub < "$o/script-stdout.txt" > "$o/script-stdout.txt.r" && mv "$o/script-stdout.txt.r" "$o/script-stdout.txt"
	scrub < "$o/script-stderr.txt" > "$o/script-stderr.txt.r" && mv "$o/script-stderr.txt.r" "$o/script-stderr.txt"
	echo "$(basename "$o"): $(tail -n 2 "$o/script-stdout.txt" | tr '\n' ' ')$(cat "$o/script-exit.txt")"
}

verbose_run() { # $1 = out dir, $2 = frame file
	local o=$1 w
	w=$(W)
	mkdir -p "$o"
	before "$o"
	b "cd $w && ./driver_real --device $DEV --verbose $(basename "$2") > liftoff.out 2> driver.err; echo driver_real exit \$?" 2>&1 | scrub > "$o/session.txt"
	for f in liftoff.out driver.err; do b "cat $w/$f" | sed "s|$w|\$W|g" | scrub > "$o/$f"; done
	b "rm -f $w/liftoff.out $w/driver.err"
	echo "  verbose: $(cat "$o/session.txt") $(grep -c . "$o/liftoff.out") stdout lines"
}

phase=${1:-}
shift || true
case $phase in
setup)
	w=$(b "mktemp -d /tmp/lt.XXXXXX" | tr -d '\r')
	case $w in /tmp/lt.[A-Za-z0-9]*) ;; *) echo "bad work dir" >&2; exit 3 ;; esac
	echo "$w" > "$WFILE"
	scp -q "$repo/scripts/cpu-governor-pin.sh" "$repo/scripts/cpu-clock-context.sh" "$BIN/driver_real" "$FAFBC" "$FLIN" "$BOARD_SSH:$w/"
	b "chmod 0755 $w/driver_real; ls $w"
	;;
context)
	w=$(W)
	b "date -u '+%Y-%m-%d %H:%M:%SZ'; sh $w/cpu-clock-context.sh; echo; sh $w/cpu-governor-pin.sh record" 2>&1 | scrub > "$raw/$1.txt"
	cat "$raw/$1.txt"
	;;
state)
	b 'date -u; echo "kernel $(uname -r)"; '"$boot_cmd"' echo "loadavg $(cat /proc/loadavg)";
for u in weston display-manager gdm lightdm sddm greetd; do echo "unit $u $(systemctl is-active $u)"; done;
echo "display-processes $(ps -eo comm | grep -c -E "^(weston|Xorg|sway|cage|labwc|wayfire|kmscube|glmark2)$")";
echo "dri-users [$(fuser /dev/dri/* 2>/dev/null)]";
echo "card0 driver $(basename $(readlink /sys/class/drm/card0/device/driver))";
for f in /sys/class/drm/card*-*; do [ -r $f/status ] && echo "connector $(basename $f) $(cat $f/status) $(head -n 1 $f/modes)"; done;
grep -A3 -E "^crtc\[8[12]\]" /sys/kernel/debug/dri/0/state | tr "\t" " ";
grep -A12 -E "^plane\[(33|39|45|51|57|63|69|75)\]" /sys/kernel/debug/dri/0/state | grep -E "^plane|crtc=|fb=|format=|modifier=" | tr "\t" " ";
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lt.* 2>/dev/null)]"' 2>&1 | scrub > "$raw/$1.txt"
	cat "$raw/$1.txt"
	;;
runs)
	case $1 in afbc) F=$FAFBC ;; linear) F=$FLIN ;; *) echo "kind afbc|linear" >&2; exit 2 ;; esac
	for i in $(seq "$2" "$3"); do
		n=$(printf '%02d' "$i")
		runner_run "$raw/$1-run-$n" "$F"
		verbose_run "$raw/$1-run-$n/verbose" "$F"
	done
	;;
pin-start)
	w=$(W)
	b "cd $w || exit 3; nohup sh cpu-governor-pin.sh run --governor performance --state $w/gov.state -- sh -c 'i=0; while [ ! -e $w/release ] && [ \$i -lt 3600 ]; do sleep 1; i=\$((i+1)); done' > pin.out 2>&1 < /dev/null & echo \$! > pin.pid; sleep 2; cat $w/pin.out; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo \"\$(basename \$p) governor=\$(cat \$p/scaling_governor)\"; done" 2>&1 | sed "s|$w|\$W|g" | scrub > "$raw/pin-start.txt"
	cat "$raw/pin-start.txt"
	;;
pin-stop)
	w=$(W)
	b "touch $w/release; i=0; while kill -0 \$(cat $w/pin.pid) 2>/dev/null && [ \$i -lt 30 ]; do sleep 1; i=\$((i+1)); done; kill -0 \$(cat $w/pin.pid) 2>/dev/null && echo pin-run-still-running || echo pin-run-ended; echo '--- pin.out'; cat $w/pin.out; echo '--- gov.state'; cat $w/gov.state" 2>&1 | sed "s|$w|\$W|g" | scrub > "$raw/pin.txt"
	cat "$raw/pin.txt"
	;;
teardown)
	w=$(W)
	b "rm -rf $w; ls -d $w 2>/dev/null || echo work directory removed" | sed "s|$w|\$W|g" > "$raw/teardown.txt"
	cat "$raw/teardown.txt"
	;;
*)
	sed -n '2,30p' "$0"
	exit 2
	;;
esac
