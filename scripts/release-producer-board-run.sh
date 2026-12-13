#!/bin/sh
# release-producer-board-run.sh: on-board run of the drm-harness external
# producer release-fence scenario, with the raw directory collected.
# Usage: release-producer-board-run.sh <harness-binary> <out-dir> -- <harness args...>
# Environment: DISPLAY_GUARD  path of display-guard.sh (default: next to this
#                             script); DRY_RUN=1 prints each step, runs nothing.
# See release-producer-board-run-README.md. POSIX sh, busybox-compatible.

usage() { echo "usage: $0 <harness-binary> <out-dir> -- <harness args...>" >&2; exit 2; }

[ $# -ge 3 ] || usage
harness=$1
out=$2
shift 2
[ "$1" = -- ] || usage
shift

here=$(dirname "$0")
guard=${DISPLAY_GUARD:-$here/display-guard.sh}
dry=${DRY_RUN:-0}
state=/tmp/release-producer-guard.$$
fifo=
stopped=0
restored=0
hpid=
tpid=
status=1

step() { echo "release-producer-board-run: $*"; }

if [ "$dry" = 1 ]; then
	step "1 write uname -r and the DRM driver name to $out/environment.txt"
	step "2 $harness fence-caps > $out/fence-caps.txt"
	step "3 ls /tmp > $out/board-tmp-before.txt"
	step "4 $guard stop $state (restore on EXIT, INT, TERM)"
	step "5 $harness $* | tee $out/run-output.txt; status to $out/exit-status.txt"
	step "6 dmesg lines of the run > $out/dmesg.txt"
	step "6b count release fences from $out/run-output.txt > $out/pending-counts.txt (also to stdout)"
	step "7 $guard restore $state; ls /tmp > $out/board-tmp-after.txt"
	exit 0
fi

mkdir -p "$out" || exit 2

restore() {
	[ "$stopped" = 1 ] && [ "$restored" = 0 ] || return 0
	restored=1
	"$guard" restore "$state"
	rrc=$?
	[ "$rrc" -eq 0 ] || echo "release-producer-board-run: restore failed ($rrc)" >&2
	return "$rrc"
}

cleanup() {
	rc=$?
	trap '' INT TERM
	[ -n "$hpid" ] && kill "$hpid" 2>/dev/null
	[ -n "$tpid" ] && kill "$tpid" 2>/dev/null
	restore || [ "$rc" -ne 0 ] || rc=70
	[ "$stopped" = 1 ] && ls /tmp > "$out/board-tmp-after.txt" 2>&1
	[ -z "$fifo" ] || rm -f "$fifo"
	rm -f "$state"
	exit "$rc"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# 1
{
	echo "kernel: $(uname -r)"
	drv=
	for d in /sys/class/drm/card[0-9]*/device/driver; do
		[ -e "$d" ] || continue
		drv="$drv $(basename "$(readlink "$d")")"
	done
	echo "drm-driver:${drv:- unknown}"
} > "$out/environment.txt"
# 2
"$harness" fence-caps > "$out/fence-caps.txt" 2>&1
echo "fence-caps exit: $?" >> "$out/environment.txt"
# 3
ls /tmp > "$out/board-tmp-before.txt" 2>&1

# 4
dmesg_before=$(dmesg 2>/dev/null | wc -l)
stopped=1
if ! "$guard" stop "$state"; then
	echo "release-producer-board-run: display stop failed, not running the harness" >&2
	echo 1 > "$out/exit-status.txt"
	exit 1
fi

# 5: harness in the background so a TERM runs the trap at once.
fifo=/tmp/release-producer-fifo.$$
rm -f "$fifo"
mkfifo "$fifo" || exit 2
tee "$out/run-output.txt" < "$fifo" &
tpid=$!
"$harness" "$@" > "$fifo" 2>&1 &
hpid=$!
wait "$hpid"
status=$?
hpid=
wait "$tpid"
tpid=
echo "$status" > "$out/exit-status.txt"

# 6
dmesg 2>/dev/null | tail -n +$((dmesg_before + 1)) > "$out/dmesg.txt"

# 6b: counts from run-output.txt; a failure here never changes the exit status.
awk '
$1 == "release_fence" { rcv++; if ($0 ~ / signalled_on_receipt=no( |$)/) no++ }
$1 == "release_fence_wait" {
	w++
	if ($0 ~ / was_pending=yes( |$)/) {
		py++
		for (i = 2; i <= NF; i++)
			if (substr($i, 1, 8) == "wait_us=") {
				v = substr($i, 9) + 0
				if (!have || v > mx) mx = v
				have = 1
			}
	}
}
END {
	print "release_fences_received=" rcv + 0
	print "signalled_on_receipt_no=" no + 0
	print "waits=" w + 0
	print "waits_was_pending_yes=" py + 0
	print "pending_wait_us_max=" (have ? mx : "none")
}' "$out/run-output.txt" > "$out/pending-counts.txt" 2>/dev/null
cat "$out/pending-counts.txt"

# 7 (the EXIT trap restores and lists /tmp)
exit "$status"
