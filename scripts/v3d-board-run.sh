#!/bin/sh
# v3d-board-run.sh: one v3d-producer board session (Raspberry Pi 5 or Pi 4). Runs ON the board
# from a directory holding the drm-harness binary; every output goes to <out-dir>.
# Usage: v3d-board-run.sh <harness-binary> <out-dir>
# Environment: HOLD_MS        hold of the fence runs in ms (default 5000, at most 10000: the design's v3d hold limit)
#              DEVICE         DRM card node for fence-caps and the scenario runs
#                             (default: the harness's own default)
#              RENDER_NODE    v3d render node for v3d-probe (default: the harness's own)
#              DISPLAY_GUARD  path of display-guard.sh (default: next to this script)
#              DRY_RUN=1      print each step, run nothing
# See v3d-board-run-README.md. POSIX sh, busybox-compatible.

usage() { echo "usage: $0 <harness-binary> <out-dir>" >&2; exit 2; }

[ $# -eq 2 ] || usage
harness=$1
out=$2
hold=${HOLD_MS:-5000}
case $hold in
	'' | *[!0-9]*) echo "v3d-board-run: HOLD_MS must be a whole number" >&2; exit 2 ;;
esac
if [ "$hold" -lt 1 ] || [ "$hold" -gt 10000 ]; then
	echo "v3d-board-run: HOLD_MS $hold refused, allowed 1 to 10000" >&2
	exit 2
fi

here=$(dirname "$0")
# display-guard.sh refuses a relative state file (and one outside /tmp): make out absolute
case $out in
	/*) ;;
	*) out=$(pwd)/$out ;;
esac
guard=${DISPLAY_GUARD:-$here/display-guard.sh}
dry=${DRY_RUN:-0}
# scp can drop the exec bit of display-guard.sh: call it through sh then
if [ -x "$guard" ]; then guardcmd=$guard; else guardcmd="sh $guard"; fi
state=$out/display-guard-state
stopped=0
restored=0

step() { echo "v3d-board-run: $*"; }

# $DEVICE is a single path; word splitting is intended here.
dev() { [ -z "$DEVICE" ] || echo "--device $DEVICE"; }
rnode() { [ -z "$RENDER_NODE" ] || echo "--render-node $RENDER_NODE"; }

if [ "$dry" = 1 ]; then
	step "1 read-only facts (uname -r, drm drivers, connector status, v3d dmesg) > $out/environment.txt"
	step "2 $harness fence-caps > $out/fence-caps.txt"
	step "3 $harness v3d-probe --hold-ms $hold > $out/v3d-probe.txt (render node only, no display change)"
	step "4 $guard stop $state (restore on EXIT, INT, TERM)"
	step "5 $harness fences --fence-source v3d --hold-ms $hold --trace $out/fences-trace.txt > $out/fences.txt"
	step "6 $harness fences --fence-source v3d --hold-ms 12000 > $out/fences-hold12000.txt (hold-limit BLOCKED)"
	step "7 $harness implicit --fence-source v3d --hold-ms $hold > $out/implicit-sync.txt"
	step "8 $guard restore $state"
	step "9 check-fence-order.sh on $out/fences.txt (if present); v3d and GPU-reset dmesg lines new since step 1 > $out/dmesg-diff.txt"
	exit 0
fi

mkdir -p "$out" || exit 2

restore() {
	[ "$stopped" = 1 ] && [ "$restored" = 0 ] || return 0
	restored=1
	$guardcmd restore "$state"
	rrc=$?
	[ "$rrc" -eq 0 ] || echo "v3d-board-run: restore failed ($rrc)" >&2
	return "$rrc"
}

cleanup() {
	rc=$?
	trap '' INT TERM
	restore || [ "$rc" -ne 0 ] || rc=70
	rm -f "$state"
	exit "$rc"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

: > "$out/exit-status.txt"
# run <name> <file> <args...>: harness output to <file>, status to exit-status.txt
run() {
	name=$1
	file=$2
	shift 2
	# shellcheck disable=SC2086
	"$harness" "$@" > "$out/$file" 2>&1
	echo "$name $?" >> "$out/exit-status.txt"
}

# 1: read-only facts
{
	echo "kernel: $(uname -r)"
	for d in /sys/class/drm/card[0-9]* /sys/class/drm/renderD[0-9]*; do
		[ -e "$d/device/driver" ] || continue
		case $d in
			*-*) continue ;;
		esac
		echo "drm-node: $(basename "$d") driver=$(basename "$(readlink "$d/device/driver")")"
	done
	nconn=0
	nup=0
	for c in /sys/class/drm/card[0-9]*-*; do
		[ -e "$c/status" ] || continue
		st=$(cat "$c/status" 2>/dev/null)
		echo "connector: $(basename "$c") status=$st"
		nconn=$((nconn + 1))
		[ "$st" = connected ] && nup=$((nup + 1))
	done
	echo "connectors: $nconn total, $nup connected"
	[ "$nup" -gt 0 ] || echo "no connector is connected: the harness scenarios will print FAIL no connected output, and the run summary counts that as BLOCKED"
	echo "dmesg-v3d-before:"
	dmesg 2>/dev/null | grep -iE "v3d|Resetting GPU for hang"
} > "$out/environment.txt" 2>&1
dmesg_before=$(dmesg 2>/dev/null | wc -l)

# 2, 3: no display change
# shellcheck disable=SC2046
run fence-caps fence-caps.txt fence-caps $(dev)
# shellcheck disable=SC2046
run v3d-probe v3d-probe.txt v3d-probe $(rnode) --hold-ms "$hold"

# 4
stopped=1
if ! $guardcmd stop "$state"; then
	echo "v3d-board-run: display stop failed, not running the scenarios" >&2
	echo "display-stop 1" >> "$out/exit-status.txt"
	exit 1
fi

# 5, 6, 7
# shellcheck disable=SC2046
run fences fences.txt fences $(dev) --fence-source v3d --hold-ms "$hold" --trace "$out/fences-trace.txt"
# shellcheck disable=SC2046
run fences-hold12000 fences-hold12000.txt fences $(dev) --fence-source v3d --hold-ms 12000
# shellcheck disable=SC2046
run implicit-sync implicit-sync.txt implicit $(dev) --fence-source v3d --hold-ms "$hold"

# 8
restore
rrc=$?

# 9: dmesg and the order check never change the exit status
dmesg 2>/dev/null | tail -n +$((dmesg_before + 1)) | grep -iE "v3d|Resetting GPU for hang" > "$out/dmesg-diff.txt" 2>&1
if [ -f "$here/check-fence-order.sh" ] && command -v awk > /dev/null 2>&1; then
	sh "$here/check-fence-order.sh" "$out/fences.txt" "$out/fences-trace.txt" > "$out/fence-order.txt" 2>&1
	echo "check-fence-order $?" >> "$out/exit-status.txt"
else
	echo "check-fence-order skipped (run it on the host)" > "$out/fence-order.txt"
fi
exit "$rrc"
