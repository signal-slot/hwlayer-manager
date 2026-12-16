#!/bin/bash
# liftoff-board-run.sh: one-pass board session runner for the real-device
# libliftoff cross-check (driver_real + liftoff-crosscheck real). See
# scripts/liftoff-board-run-README.md.
#
# Usage: BOARD_SSH='<ssh target and options>' \
#        liftoff-board-run.sh [--dry-run] --bin-dir DIR --frames FILE.xcheck \
#            --device /dev/dri/cardN --out DIR [--iterations N] \
#            [--display-unit NAME] [--timeout-ns N]
#
# The board login comes from BOARD_SSH (optional BOARD_SUDO, e.g. "sudo -n",
# prefixes the DRM commands and the unit stop/start). It is never written to
# the outputs.

set -u

here=$(cd "$(dirname "$0")" && pwd)
guard_src=$here/display-guard.sh
redact_src=$here/redact-board-log.sh
SSH_BIN=${SSH_BIN:-ssh}
wait_s=${LIFTOFF_BOARD_WAIT:-15}

dry=0
bin_dir=
frames=
device=
iterations=10
unit=
out_dir=
timeout_ns=
timeout_set=0

die() { echo "liftoff-board-run: $*" >&2; exit 2; }

while [ $# -gt 0 ]; do
	case $1 in
	--dry-run) dry=1; shift ;;
	--bin-dir) [ $# -ge 2 ] || die "--bin-dir needs a path"; bin_dir=$2; shift 2 ;;
	--frames) [ $# -ge 2 ] || die "--frames needs a file"; frames=$2; shift 2 ;;
	--device) [ $# -ge 2 ] || die "--device needs /dev/dri/cardN"; device=$2; shift 2 ;;
	--iterations) [ $# -ge 2 ] || die "--iterations needs a number"; iterations=$2; shift 2 ;;
	--display-unit) [ $# -ge 2 ] || die "--display-unit needs a unit name"; unit=$2; shift 2 ;;
	--timeout-ns) [ $# -ge 2 ] || die "--timeout-ns needs a number"; timeout_ns=$2; timeout_set=1; shift 2 ;;
	--out) [ $# -ge 2 ] || die "--out needs a path"; out_dir=$2; shift 2 ;;
	-h | --help) sed -n '2,13p' "$0"; exit 0 ;;
	*) die "unknown argument: $1" ;;
	esac
done

[ -n "$bin_dir" ] && [ -d "$bin_dir" ] || die "--bin-dir must be a directory"
[ -f "$bin_dir/driver_real" ] || die "driver_real not found in $bin_dir"
[ -f "$bin_dir/liftoff-crosscheck" ] || die "liftoff-crosscheck not found in $bin_dir"
[ -n "$frames" ] && [ -f "$frames" ] || die "--frames must be an existing file"
case $frames in *.xcheck) ;; *) die "--frames must be a .xcheck file" ;; esac
[[ $device =~ ^/dev/dri/card[0-9]+$ ]] || die "--device must be /dev/dri/cardN"
[[ $iterations =~ ^[0-9]+$ ]] && [ "$iterations" -ge 1 ] || die "--iterations must be a positive number"
if [ $timeout_set -eq 1 ]; then
	[[ $timeout_ns =~ ^[0-9]+$ ]] && [ "${timeout_ns#"${timeout_ns%%[!0]*}"}" != "" ] || die "--timeout-ns must be a positive decimal number"
fi
if [ -n "$unit" ]; then
	[[ $unit =~ ^[A-Za-z0-9_@.-]+$ ]] || die "--display-unit has characters outside [A-Za-z0-9_@.-]"
	case $unit in *.*) ;; *) unit=$unit.service ;; esac
fi
[ -n "$out_dir" ] || die "--out is required"
[ -f "$guard_src" ] || die "scripts/display-guard.sh not found"
if [ $dry -eq 0 ]; then
	[ -n "${BOARD_SSH:-}" ] || die "BOARD_SSH is not set"
fi

sudo_p=${BOARD_SUDO:-}
drv_timeout=
[ -z "$timeout_ns" ] || drv_timeout="--timeout-ns $timeout_ns "

# run_ssh CMD: run CMD on the board (or print it in dry-run mode).
run_ssh() {
	if [ $dry -eq 1 ]; then
		echo "ssh <board> $1"
		return 0
	fi
	# shellcheck disable=SC2086
	$SSH_BIN $BOARD_SSH "$1"
}

# scrub: replace the ssh target words in stdin by <board>. The whole word and
# the host part of user@host are replaced everywhere; the user part of
# user@host only where it stands alone (bounded by line ends or by characters
# outside [A-Za-z0-9_.-]), so it never rewrites part of a longer token.
scrub() {
	local args=() w e esc host user
	for w in ${BOARD_SSH:-}; do
		case $w in -*) continue ;; esac
		host=${w#*@}
		user=
		case $w in *@*) user=${w%%@*} ;; esac
		for e in "$w" "$host"; do
			[ -n "$e" ] || continue
			esc=$(printf '%s' "$e" | sed 's/[][\.*^$|/\&+?(){}#]/\\&/g')
			args+=(-e "s|$esc|<board>|g")
		done
		if [ -n "$user" ]; then
			esc=$(printf '%s' "$user" | sed 's/[][\.*^$|/\&+?(){}#]/\\&/g')
			# two passes so that adjacent matches sharing a boundary are caught
			args+=(-e "s#(^|[^A-Za-z0-9_.-])$esc([^A-Za-z0-9_.-]|$)#\\1<board>\\2#g")
			args+=(-e "s#(^|[^A-Za-z0-9_.-])$esc([^A-Za-z0-9_.-]|$)#\\1<board>\\2#g")
		fi
	done
	if [ ${#args[@]} -eq 0 ]; then cat; else sed -E "${args[@]}"; fi
}

# clean: scrub the login, then the generic board-log redaction.
clean() {
	if [ -f "$redact_src" ]; then scrub | sh "$redact_src"; else scrub; fi
}

utc() { date -u '+%Y-%m-%d %H:%MZ'; }

# Current mode of each connected connector, from sysfs (read only).
mode_cmd='for f in /sys/class/drm/card*-*; do [ -r "$f/status" ] && [ "$(cat "$f/status")" = connected ] && echo "mode $(basename "$f") $(head -n 1 "$f/modes")"; done; true'

if [ $dry -eq 1 ]; then
	dir=/tmp/liftoff-board.XXXXXX
	echo "DRY-RUN: no ssh is run; outputs would go to $out_dir"
	echo "ssh <board> mktemp -d $dir"
	echo "tar driver_real liftoff-crosscheck frames.xcheck display-guard.sh | ssh <board> tar -C $dir -xf -"
	echo "ssh <board> uname -r"
	echo "ssh <board> sh $dir/display-guard.sh detect"
	[ -z "$unit" ] || echo "ssh <board> systemctl is-active $unit"
	echo "ssh <board> $mode_cmd"
	[ -z "$unit" ] || echo "ssh <board> $sudo_p systemctl stop $unit   # only if active"
	echo "ssh <board> cd $dir && $sudo_p ./driver_real --device $device ${drv_timeout}frames.xcheck > liftoff.out 2> driver.err"
	echo "ssh <board> cd $dir && $sudo_p ./liftoff-crosscheck real frames.xcheck --device $device --liftoff liftoff.out --iterations $iterations --out result.txt 2> crosscheck.err"
	echo "ssh <board> cat $dir/<result.txt|liftoff.out|driver.err|crosscheck.err>   # -> $out_dir, redacted"
	[ -z "$unit" ] || echo "ssh <board> $sudo_p systemctl start $unit   # only if it was stopped"
	[ -z "$unit" ] || echo "ssh <board> systemctl is-active $unit   # must be active"
	echo "ssh <board> rm -rf $dir"
	echo "ssh <board> ls -d $dir   # must be gone"
	echo "restore: ok|FAILED"
	echo "run: ok|FAILED"
	exit 0
fi

mkdir -p "$out_dir" || die "cannot create $out_dir"
summary=$out_dir/summary.txt
: > "$summary"
say() { echo "$*" | clean | tee -a "$summary"; }

dir=$(run_ssh 'mktemp -d /tmp/liftoff-board.XXXXXX' 2>/dev/null | tr -d '\r')
case $dir in
/tmp/liftoff-board.[A-Za-z0-9]*) ;;
*) say "FAIL: could not create the board work directory"; echo "restore: ok"; echo "run: FAILED"; exit 3 ;;
esac
case $dir in *[!A-Za-z0-9_./-]*) say "FAIL: odd work directory name"; echo "run: FAILED"; exit 3 ;; esac

unit_stopped=0
finished=0
run_ok=0
restore_ok=1

finish() {
	[ $finished -eq 0 ] || return 0
	finished=1
	local st i
	if [ $unit_stopped -eq 1 ]; then
		run_ssh "$sudo_p systemctl start $unit" > /dev/null 2>&1
		st=
		i=0
		while :; do
			st=$(run_ssh "systemctl is-active $unit" 2>/dev/null | tr -d '\r')
			[ "$st" = active ] && break
			[ "$i" -ge "$wait_s" ] && break
			sleep 1
			i=$((i + 1))
		done
		if [ "$st" = active ]; then
			say "UNIT $unit: active again"
		else
			say "UNIT $unit: NOT active after start (${st:-unknown})"
			restore_ok=0
		fi
	fi
	run_ssh "rm -rf $dir" > /dev/null 2>&1
	if run_ssh "ls -d $dir" > /dev/null 2>&1; then
		say "CLEANUP: FAILED, board work directory may remain"
		restore_ok=0
	else
		say "CLEANUP: board work directory removed"
	fi
	if [ $restore_ok -eq 1 ]; then echo "restore: ok"; else echo "restore: FAILED"; fi
	if [ $run_ok -eq 1 ]; then echo "run: ok"; else echo "run: FAILED"; fi
}
on_exit() {
	local rc=$?
	finish
	if [ $restore_ok -eq 0 ]; then exit 3; fi
	if [ $run_ok -eq 0 ] && [ "$rc" -eq 0 ]; then exit 1; fi
	exit "$rc"
}
trap 'exit 130' INT TERM HUP
trap on_exit EXIT

# Copy binaries, frames (fixed name) and the guard.
stage=$(mktemp -d "${TMPDIR:-/tmp}/liftoff-board-stage.XXXXXX") || die "no staging directory"
if ! cp "$bin_dir/driver_real" "$bin_dir/liftoff-crosscheck" "$guard_src" "$stage/" ||
	! cp "$frames" "$stage/frames.xcheck"; then
	rm -rf "$stage"
	say "FAIL: staging failed"
	exit 3
fi
tar -C "$stage" -cf - driver_real liftoff-crosscheck frames.xcheck display-guard.sh |
	run_ssh "tar -C $dir -xf -" 2>&1 | clean >> "$summary"
pst=("${PIPESTATUS[@]}")
rc_copy=${pst[0]}
rc_tar=${pst[1]}
rm -rf "$stage"
if [ "$rc_copy" -ne 0 ] || [ "$rc_tar" -ne 0 ]; then
	say "FAIL: copy to the board failed"
	exit 3
fi
run_ssh "chmod +x $dir/driver_real $dir/liftoff-crosscheck" > /dev/null 2>&1

kernel=$(run_ssh 'uname -r' 2>/dev/null | tr -d '\r')
say "SESSION start=$(utc) (host UTC) kernel=$kernel device=$device iterations=$iterations"

# Record the display state before touching anything.
guard_units=$(run_ssh "sh $dir/display-guard.sh detect" 2>&1 | tr -d '\r')
say "DISPLAY-ACTIVE-UNITS: $(printf '%s' "$guard_units" | tr '\n' ' ')"
unit_active=0
if [ -n "$unit" ]; then
	st=$(run_ssh "systemctl is-active $unit" 2>/dev/null | tr -d '\r')
	if [ "$st" = active ]; then unit_active=1; fi
	say "UNIT $unit: ${st:-unknown} before the run"
fi
say "$(run_ssh "$mode_cmd" 2>&1 | tr -d '\r' | tr '\n' ';')"

if [ -n "$unit" ] && [ $unit_active -eq 1 ]; then
	unit_stopped=1   # restore also covers a half-failed stop
	run_ssh "$sudo_p systemctl stop $unit" > /dev/null 2>&1 || say "WARN: systemctl stop $unit failed"
fi

{
	echo "DATE $(utc) (host UTC)"
	echo "KERNEL $kernel"
	echo "DEVICE $device"
	echo "ITERATIONS $iterations"
	echo "timeout_ns=${timeout_ns:-default}"
} > "$out_dir/header.txt"

run_ssh "cd $dir && $sudo_p ./driver_real --device $device ${drv_timeout}frames.xcheck > liftoff.out 2> driver.err"
rc_drv=$?
say "STEP driver_real exit=$rc_drv"
rc_x=1
if [ "$rc_drv" -eq 0 ]; then
	run_ssh "cd $dir && $sudo_p ./liftoff-crosscheck real frames.xcheck --device $device --liftoff liftoff.out --iterations $iterations --out result.txt 2> crosscheck.err"
	rc_x=$?
	say "STEP liftoff-crosscheck exit=$rc_x"
fi

fetch_ok=1
for f in result.txt liftoff.out driver.err crosscheck.err; do
	run_ssh "cat $dir/$f" 2>/dev/null | clean > "$out_dir/$f"
	if [ "${PIPESTATUS[0]}" -ne 0 ]; then
		rm -f "$out_dir/$f"
		case $f in result.txt | liftoff.out) fetch_ok=0 ;; esac
	fi
done
if [ $fetch_ok -eq 0 ] || [ ! -s "$out_dir/result.txt" ]; then
	say "WARN: result.txt or liftoff.out was not fetched"
elif [ "$rc_drv" -eq 0 ] && [ "$rc_x" -eq 0 ]; then
	run_ok=1
fi
# finish (restore, cleanup, verdict lines) runs in the EXIT trap.
exit 0
