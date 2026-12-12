#!/bin/sh
# Repeat-run driver: run one R5F image N times on the Verdin AM62P, with a
# reboot and a Torizon check around every run, and collect the logs.
#
# usage: am62p-r5f-repeat-runs.sh [--board DEST] [--stopfile FILE]
#            IMAGE N REMOTEPROC [-- RUN-SCRIPT-OPTIONS...]
#   DEST      ssh destination; default: the environment variable
#             AM62P_SSH_DEST. It is never printed or written to a file.
#   IMAGE     local image file; copied to /tmp on the board
#   N         number of runs (positive integer)
#   REMOTEPROC  index or name, passed to am62p-r5f-run.sh
#   --stopfile  local STOPFILE; copied to /tmp and passed to the run script
#   after "--"  options for am62p-r5f-run.sh (e.g. --run-secs 30)
# Environment: SSH, SCP (default ssh, scp; may carry options, split on
#   spaces), REPEAT_SLEEP (seconds between boot polls, default 5),
#   REPEAT_POLLS (boot polls per wait, default 60), TMPDIR (required).
#
# Per run i: reboot (ssh DEST -- sudo -n systemctl reboot; skipped before run
# 1 if the core is offline), poll scripts/am62p-torizon-check.sh
# --boot-id-before until TORIZON UP, scp scripts/am62p-r5f-run.sh and the
# image to /tmp and compare sha256, run "sudo -n sh /tmp/am62p-r5f-run.sh",
# save output and exit code as run-<i>.log and run-<i>.exit in a new
# directory below $TMPDIR (printed as "RESULTS DIR"). A run whose setup
# fails gets exit 125 in run-<i>.exit. At the end: reboot and a final check
# (final-check.log). Exit 0 only if every run was set up and the final check
# prints TORIZON UP; 1 otherwise; 2 usage.

here=$(cd "$(dirname "$0")" && pwd)
dest=
stopfile=
while [ $# -gt 0 ]; do
	case $1 in
	--board) [ $# -ge 2 ] || break; dest=$2; shift 2 ;;
	--stopfile) [ $# -ge 2 ] || break; stopfile=$2; shift 2 ;;
	*) break ;;
	esac
done
dest=${dest:-${AM62P_SSH_DEST:-}}
if [ -z "$dest" ] || [ $# -lt 3 ]; then
	echo "usage: am62p-r5f-repeat-runs.sh [--board DEST] [--stopfile FILE] IMAGE N REMOTEPROC [-- RUN-OPTIONS]  (or set AM62P_SSH_DEST)" >&2
	exit 2
fi
image=$1 n=$2 rp=$3
shift 3
if [ $# -gt 0 ]; then
	[ "$1" = "--" ] || { echo "unexpected argument before '--'" >&2; exit 2; }
	shift
fi
case $n in ''|*[!0-9]*|0) echo "N must be a positive integer" >&2; exit 2 ;; esac
[ -f "$image" ] || { echo "image not found: $image" >&2; exit 2; }
[ -z "$stopfile" ] || [ -f "$stopfile" ] || { echo "stopfile not found" >&2; exit 2; }
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "TMPDIR must name a directory" >&2; exit 2; }
SSH=${SSH:-ssh}
SCP=${SCP:-scp}
SLEEP=${REPEAT_SLEEP:-5}
POLLS=${REPEAT_POLLS:-60}
runargs=$*
export SSH

res=$(mktemp -d "$base/am62p-repeat.XXXXXX") || exit 2
echo "RESULTS $res"

bsh=$(basename "$image")
rsh=$here/am62p-r5f-run.sh
sum() { sha256sum "$1" | cut -d' ' -f1; }
# shellcheck disable=SC2086
rssh() { $SSH -o BatchMode=yes "$dest" -- "$@"; }
# shellcheck disable=SC2086
rscp() { $SCP -q -o BatchMode=yes "$1" "$dest:$2"; }
bootid() { printf '%s\n' "$1" | sed -n 's/^BOOT_ID //p' | head -n 1; }

# core_offline OUT: is the core named by $rp reported offline in check output
core_offline() {
	printf '%s\n' "$1" | awk -v rp="$rp" '
	$1 == "REMOTEPROC" && ($2 == rp || $2 == "remoteproc" rp || $4 == rp) { if ($6 == "offline") ok = 1 }
	END { exit ok ? 0 : 1 }'
}

# wait_up BEFORE_ID OUTFILE: poll until TORIZON UP; 0 on success
wait_up() {
	_i=0
	while [ "$_i" -lt "$POLLS" ]; do
		sh "$here/am62p-torizon-check.sh" --boot-id-before "$1" "$dest" >"$2" 2>/dev/null
		tail -n 1 "$2" | grep -q '^TORIZON UP$' && return 0
		_i=$((_i + 1))
		sleep "$SLEEP"
	done
	return 1
}

# reboot_and_wait OUTFILE: check, reboot, wait for the new boot
reboot_and_wait() {
	sh "$here/am62p-torizon-check.sh" "$dest" >"$1.pre" 2>/dev/null
	_id=$(bootid "$(cat "$1.pre")")
	echo "REBOOT"
	rssh sudo -n systemctl reboot >/dev/null 2>&1
	wait_up "${_id:-none}" "$1"
}

# initial state: is a reboot needed before run 1?
sh "$here/am62p-torizon-check.sh" "$dest" >"$res/initial-check.log" 2>/dev/null
skip_first=0
if tail -n 1 "$res/initial-check.log" | grep -q '^TORIZON UP$' &&
	core_offline "$(cat "$res/initial-check.log")"; then
	skip_first=1
	echo "CORE offline, no reboot before run 1"
fi

fail=0
i=1
while [ "$i" -le "$n" ]; do
	echo "RUN $i/$n"
	if [ "$i" -gt 1 ] || [ "$skip_first" = 0 ]; then
		if ! reboot_and_wait "$res/boot-$i.log"; then
			echo "RUN $i: Torizon did not come back after reboot"
			echo 125 >"$res/run-$i.exit"; : >"$res/run-$i.log"
			fail=1; i=$((i + 1)); continue
		fi
	fi
	ok=1
	rscp "$rsh" /tmp/am62p-r5f-run.sh && rscp "$image" "/tmp/$bsh" || ok=0
	want="$(sum "$rsh") /tmp/am62p-r5f-run.sh
$(sum "$image") /tmp/$bsh"
	sf=
	if [ "$ok" = 1 ] && [ -n "$stopfile" ]; then
		sf=/tmp/am62p-r5f-stopfile
		rscp "$stopfile" "$sf" || ok=0
		want="$want
$(sum "$stopfile") $sf"
	fi
	if [ "$ok" = 1 ]; then
		# shellcheck disable=SC2086
		got=$(rssh sha256sum /tmp/am62p-r5f-run.sh "/tmp/$bsh" $sf 2>/dev/null |
			sed 's/  */ /')
		[ "$got" = "$want" ] || ok=0
	fi
	if [ "$ok" = 0 ]; then
		echo "RUN $i: copy or sha256 check failed"
		echo 125 >"$res/run-$i.exit"; : >"$res/run-$i.log"
		fail=1; i=$((i + 1)); continue
	fi
	# shellcheck disable=SC2086
	rssh sudo -n sh /tmp/am62p-r5f-run.sh $runargs "/tmp/$bsh" "$rp" $sf >"$res/run-$i.log" 2>&1
	rc=$?
	echo "$rc" >"$res/run-$i.exit"
	echo "RUN $i exit $rc"
	i=$((i + 1))
done

final=0
if reboot_and_wait "$res/final-check.log"; then final=1; fi
tail -n 1 "$res/final-check.log"
if [ "$final" = 1 ] && [ "$fail" = 0 ]; then
	echo "DONE $n runs, results in $res"
	exit 0
fi
[ "$final" = 1 ] || echo "FINAL CHECK: Torizon is NOT confirmed up; recover per docs/am62p-torizon-recovery.md"
exit 1
