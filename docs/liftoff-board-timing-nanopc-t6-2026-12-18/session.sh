#!/bin/bash
# Host-side session of docs/liftoff-board-timing-nanopc-t6-2026-12-18.md, kept as the exact record
# of what ran. Not a repository tool; its structure follows
# docs/liftoff-board-nanopc-t6-2026-12-15-leads/session.sh. The board login comes from BOARD_SSH
# (never written to any output). Board-side commands are read only, or
# scripts/liftoff-board-run.sh / driver_real (TEST_ONLY commits only), or
# scripts/cpu-governor-pin.sh (scaling_governor/min/max of the cpufreq policies, restored by its
# own trap), or a frequency sampler that only reads scaling_cur_freq and /proc/uptime.
#
#   BOARD_SSH=<login> BIN=<dir with driver_real, liftoff-crosscheck> BUILD_COMMIT=<12 hex> \
#   session.sh PHASE [ARGS]
#
# Background jobs are started as a simple command after 'cd DIR || exit 3;' so that no
# subshell keeps the ssh channel open.
# Phases:
#   setup              mktemp -d /tmp/lt.XXXXXX on the board, copy cpu-governor-pin.sh,
#                      cpu-clock-context.sh, driver_real and the f14-16 frame file there
#   context NAME       cpu-clock-context.sh + cpu-governor-pin.sh record -> NAME.txt
#   state NAME         read-only display/boot state -> NAME.txt
#   runs BLOCK FIRST LAST
#                      per run: before.txt, start the sampler (about 10 ms, scaling_cur_freq of
#                      every policy and /proc/uptime), the runner on the apply-repeat 50 frame file
#                      with --iterations 100, stop the sampler, fetch freq.log; then a --verbose
#                      plain run of frames 14-16 (no repeat) with its own sampler
#                      -> BLOCK-run-NN/ and BLOCK-run-NN/verbose-f14-f16/
#   pin-start          cpu-governor-pin.sh run --governor performance --state $W/gov.state --
#                      (wait for $W/release, at most 3600 s) in the background -> pin.out
#   pin-stop           touch $W/release, wait for the run to end -> pin.txt (PIN and RESTORE lines)
#   teardown           remove $W, check it is gone
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
raw=$here
: "${BOARD_SSH:?BOARD_SSH is not set}"
BIN=${BIN:-}
BUILD_COMMIT=${BUILD_COMMIT:-unknown}
DEV=/dev/dri/card0
FRAMES=$raw/nanopc-t6-rk3588-apply-repeat-50.xcheck
F1416=$raw/nanopc-t6-rk3588-f14-f16.xcheck
WFILE=$TMPDIR/t6-timing-work-dir # host-side note of the board work directory (outside the repository)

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

# The sampler: one line per sample, "<uptime s> <policy0 kHz> <policy4 kHz> <policy6 kHz>",
# sh builtins for the reads, one sleep 0.01 per sample; ends on $1/stop or after 1200 s.
sampler_start() { # $1 = board dir
	b "cd $1 || exit 3; rm -f stop freq.log; nohup sh -c 'n=0; P=/sys/devices/system/cpu/cpufreq; while [ ! -e stop ] && [ \$n -lt 120000 ]; do read u x < /proc/uptime; read a < \$P/policy0/scaling_cur_freq; read c < \$P/policy4/scaling_cur_freq; read d < \$P/policy6/scaling_cur_freq; echo \"\$u \$a \$c \$d\"; sleep 0.01; n=\$((n+1)); done' > freq.log 2>/dev/null < /dev/null & echo \$! > sampler.pid; read u x < /proc/uptime; echo \"sampler-start-uptime \$u\""
}
sampler_stop() { # $1 = board dir, $2 = host out dir
	b "cd $1 && read u x < /proc/uptime && echo \"sampler-stop-uptime \$u\" && touch stop && i=0; while kill -0 \$(cat sampler.pid) 2>/dev/null && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done; kill -0 \$(cat sampler.pid) 2>/dev/null && echo sampler-still-running || echo sampler-stopped"
	b "cat $1/freq.log" > "$2/freq.log"
	b "cd $1 && rm -f freq.log stop sampler.pid"
}

runner_run() { # $1 = out dir
	local o=$1 w
	w=$(W)
	mkdir -p "$o"
	before "$o"
	{
		echo "frame file: $(basename "$FRAMES")"
		sampler_start "$w"
		b 'read u x < /proc/uptime; echo "runner-start-uptime $u"'
	} > "$o/sampler.txt" 2>&1
	BOARD_SSH=$BOARD_SSH bash "$repo/scripts/liftoff-board-run.sh" --bin-dir "$BIN" --frames "$FRAMES" \
		--device "$DEV" --out "$o" --iterations 100 > "$o/script-stdout.txt" 2> "$o/script-stderr.txt"
	echo "runner exit $?" > "$o/script-exit.txt"
	{
		b 'read u x < /proc/uptime; echo "runner-end-uptime $u"'
		sampler_stop "$w" "$o"
	} >> "$o/sampler.txt" 2>&1
	scrub < "$o/script-stdout.txt" > "$o/script-stdout.txt.r" && mv "$o/script-stdout.txt.r" "$o/script-stdout.txt"
	scrub < "$o/script-stderr.txt" > "$o/script-stderr.txt.r" && mv "$o/script-stderr.txt.r" "$o/script-stderr.txt"
	echo "$(basename "$o"): $(tail -n 2 "$o/script-stdout.txt" | tr '\n' ' ')$(cat "$o/script-exit.txt")"
}

verbose_run() { # $1 = out dir
	local o=$1 w
	w=$(W)
	mkdir -p "$o"
	before "$o"
	{
		sampler_start "$w"
		b "cd $w && read u x < /proc/uptime && echo \"driver-start-uptime \$u\" && ./driver_real --device $DEV --verbose $(basename "$F1416") > liftoff.out 2> driver.err; echo driver_real exit \$?; read u x < /proc/uptime; echo \"driver-end-uptime \$u\""
		sampler_stop "$w" "$o"
	} 2>&1 | sed "s|$w|\$W|g" | scrub > "$o/session.txt"
	for f in liftoff.out driver.err; do b "cat $w/$f" | sed "s|$w|\$W|g" | scrub > "$o/$f"; done
	b "rm -f $w/liftoff.out $w/driver.err"
	echo "  verbose: $(grep -c . "$o/liftoff.out") lines, tests: $(grep -o 'tests: *[0-9]*' "$o/driver.err" | tr '\n' ' ')"
}

phase=${1:-}
shift || true
case $phase in
setup)
	w=$(b "mktemp -d /tmp/lt.XXXXXX" | tr -d '\r')
	case $w in /tmp/lt.[A-Za-z0-9]*) ;; *) echo "bad work dir" >&2; exit 3 ;; esac
	echo "$w" > "$WFILE"
	scp -q "$repo/scripts/cpu-governor-pin.sh" "$repo/scripts/cpu-clock-context.sh" "$BIN/driver_real" "$F1416" "$BOARD_SSH:$w/"
	b "chmod 0755 $w/driver_real; ls $w"
	;;
context)
	w=$(W)
	{
		b "sh $w/cpu-clock-context.sh; echo; sh $w/cpu-governor-pin.sh record"
	} 2>&1 | scrub > "$raw/$1.txt"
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
echo "harness-dirs [$(ls -d /tmp/liftoff-board.* /tmp/lt.* 2>/dev/null)]"' 2>&1 | scrub > "$raw/$1.txt"
	cat "$raw/$1.txt"
	;;
runs)
	for i in $(seq "$2" "$3"); do
		n=$(printf '%02d' "$i")
		runner_run "$raw/$1-run-$n"
		verbose_run "$raw/$1-run-$n/verbose-f14-f16"
	done
	;;
pin-start)
	w=$(W)
	b "cd $w || exit 3; nohup sh cpu-governor-pin.sh run --governor performance --state $w/gov.state -- sh -c 'i=0; while [ ! -e $w/release ] && [ \$i -lt 3600 ]; do sleep 1; i=\$((i+1)); done' > pin.out 2>&1 < /dev/null & echo \$! > pin.pid; sleep 2; cat $w/pin.out; for p in /sys/devices/system/cpu/cpufreq/policy*; do echo \"\$(basename \$p) governor=\$(cat \$p/scaling_governor)\"; done" 2>&1 | sed "s|$w|\$W|g" | scrub
	;;
pin-stop)
	w=$(W)
	b "touch $w/release; i=0; while kill -0 \$(cat $w/pin.pid) 2>/dev/null && [ \$i -lt 30 ]; do sleep 1; i=\$((i+1)); done; kill -0 \$(cat $w/pin.pid) 2>/dev/null && echo pin-run-still-running || echo pin-run-ended; echo '--- pin.out'; cat $w/pin.out; echo '--- gov.state'; cat $w/gov.state" 2>&1 | sed "s|$w|\$W|g" | scrub > "$raw/pin.txt"
	cat "$raw/pin.txt"
	;;
teardown)
	w=$(W)
	b "rm -rf $w; ls -d $w 2>/dev/null || echo work directory removed" | sed "s|$w|\$W|g"
	;;
*)
	sed -n '2,30p' "$0"
	exit 2
	;;
esac
