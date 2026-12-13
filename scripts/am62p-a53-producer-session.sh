#!/bin/sh
# Host-side session helper for the A53 producer board run (M3-03, design
# section 10 step 3): the R5F image runs through am62p-r5f-run.sh while a
# static aarch64 producer runs on the A53 and talks to it through the
# carve-out. Nothing here touches DRM, udev, seat, the device tree or U-Boot,
# and nothing is left on the board outside /tmp.
#
# usage: am62p-a53-producer-session.sh run [--delay S] [--out DIR]
#            [--remoteproc N] [--run-secs S] [--stopfile FILE]
#            IMAGE PRODUCER -- PRODUCER-ARGS...
#    or: am62p-a53-producer-session.sh restore
# The ssh destination comes from the environment variable AM62P_SSH. It is
# never read from a file, printed or written to a file.
# Environment: SSH, SCP (default ssh, scp; may carry options, split on
#   spaces), AM62P_SESSION_DIR (board directory, default
#   /tmp/am62p-a53-producer-session, must be under /tmp), SESSION_SLEEP
#   (seconds between polls, default 2), SESSION_POLLS (polls per wait,
#   default 120; restore waits SESSION_POLLS polls for Torizon), TMPDIR
#   (needed unless --out is given).
# See am62p-a53-producer-session-README.md.

here=$(cd "$(dirname "$0")" && pwd)
SSH=${SSH:-ssh}
SCP=${SCP:-scp}
SLEEP=${SESSION_SLEEP:-2}
POLLS=${SESSION_POLLS:-120}
sdir=${AM62P_SESSION_DIR:-/tmp/am62p-a53-producer-session}
rstate=/tmp/am62p-r5f-run/state

usage() {
	sed -n '2,/^# See/s/^# \{0,1\}//p' "$0" >&2
	exit 2
}
die() { echo "$*" >&2; exit 2; }

dest=${AM62P_SSH:-}
[ -n "$dest" ] || die "AM62P_SSH is not set (ssh destination from the lease)"
case $sdir in
/tmp/?* ) ;;
*) die "AM62P_SESSION_DIR must be a directory under /tmp" ;;
esac
case $sdir in
*/../* | */.. | */./* | */. | *[!A-Za-z0-9_./-]*) die "AM62P_SESSION_DIR has a bad character or component" ;;
esac
case $POLLS$SLEEP in *[!0-9]* | "") die "SESSION_SLEEP and SESSION_POLLS must be numbers" ;; esac

# q ARG: single-quote ARG for the remote shell
q() { printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"; }
# shellcheck disable=SC2086
rssh() { $SSH -o BatchMode=yes "$dest" -- "$@"; }
# shellcheck disable=SC2086
rput() { $SCP -q -o BatchMode=yes "$1" "$dest:$2"; }
# shellcheck disable=SC2086
rget() { $SCP -q -o BatchMode=yes "$dest:$1" "$2"; }
bootid() { printf '%s\n' "$1" | sed -n 's/^BOOT_ID //p' | head -n 1; }

cmd=${1:-}
[ $# -gt 0 ] && shift
case $cmd in
run | restore) ;;
*) usage ;;
esac

# --- restore ---------------------------------------------------------------
if [ "$cmd" = restore ]; then
	[ $# -eq 0 ] || usage
	# undo the run script's changes, then drop the session directory; the
	# run script only exists in it, so both happen in one shell
	rssh "if [ -f $(q "$sdir/am62p-r5f-run.sh") ] && [ -f $(q "$rstate") ]; then sudo -n sh $(q "$sdir/am62p-r5f-run.sh") restore $(q "$rstate"); fi; sudo -n rm -rf $(q "$sdir") $(q /tmp/am62p-r5f-run)" ||
		echo "restore: board commands failed; rebooting anyway" >&2
	pre=$(sh "$here/am62p-torizon-check.sh" "$dest" 2>/dev/null)
	id=$(bootid "$pre")
	echo "REBOOT"
	rssh sudo -n systemctl reboot >/dev/null 2>&1
	i=0
	while [ "$i" -lt "$POLLS" ]; do
		out=$(sh "$here/am62p-torizon-check.sh" --boot-id-before "${id:-none}" "$dest" 2>/dev/null)
		if printf '%s\n' "$out" | tail -n 1 | grep -q '^TORIZON UP$'; then
			echo "TORIZON UP"
			exit 0
		fi
		i=$((i + 1))
		sleep "$SLEEP"
	done
	echo "TORIZON NOT-UP after ${POLLS} polls; recover per docs/am62p-torizon-recovery.md" >&2
	exit 1
fi

# --- run -------------------------------------------------------------------
delay=5
out=
rp=0
runsecs=60
stopfile=
while [ $# -gt 0 ]; do
	case $1 in
	--delay) [ $# -ge 2 ] || usage; delay=$2; shift 2 ;;
	--out) [ $# -ge 2 ] || usage; out=$2; shift 2 ;;
	--remoteproc) [ $# -ge 2 ] || usage; rp=$2; shift 2 ;;
	--run-secs) [ $# -ge 2 ] || usage; runsecs=$2; shift 2 ;;
	--stopfile) [ $# -ge 2 ] || usage; stopfile=$2; shift 2 ;;
	*) break ;;
	esac
done
[ $# -ge 2 ] || usage
image=$1 producer=$2
shift 2
if [ $# -gt 0 ]; then
	[ "$1" = "--" ] || die "producer arguments go after --"
	shift
fi
case $delay$runsecs$rp in *[!0-9]* | "") die "--delay, --run-secs and --remoteproc must be numbers" ;; esac
[ -f "$image" ] || die "image not found: $image"
[ -f "$producer" ] || die "producer not found: $producer"
[ -z "$stopfile" ] || [ -f "$stopfile" ] || die "stop file not found: $stopfile"
ibase=${image##*/}
case $ibase in *[!A-Za-z0-9_.-]* | "" | -*) die "image name has a bad character" ;; esac
if [ -z "$out" ]; then
	[ -n "${TMPDIR:-}" ] && [ -d "$TMPDIR" ] || die "TMPDIR must name a directory (or give --out)"
	out=$(mktemp -d "$TMPDIR/am62p-a53-session.XXXXXX") || exit 2
else
	mkdir -p "$out" || exit 2
fi
echo "OUT $out"

rrun=$sdir/am62p-r5f-run.sh
sf=
[ -z "$stopfile" ] || sf=$sdir/stopfile

echo "SETUP"
rssh "rm -rf $(q "$sdir") && mkdir -m 700 $(q "$sdir")" || { echo "setup failed" >&2; exit 1; }
rput "$here/am62p-r5f-run.sh" "$rrun" &&
	rput "$image" "$sdir/$ibase" &&
	rput "$producer" "$sdir/producer" || { echo "copy failed" >&2; exit 1; }
if [ -n "$sf" ]; then rput "$stopfile" "$sf" || { echo "copy failed" >&2; exit 1; }; fi
rssh "chmod 755 $(q "$sdir/producer")" || exit 1

echo "RUN-START"
runcmd="sudo -n sh $(q "$rrun") --run-secs $runsecs --log $(q "$sdir/run.log") $(q "$sdir/$ibase") $(q "$rp")"
[ -z "$sf" ] || runcmd="$runcmd $(q "$sf")"
# The ssh session stays open on the host side for the whole run: Torizon's
# logind kills a session's processes when it closes (observed 2026-12-13), so
# a remote '&' does not survive the ssh exit.
rssh "( $runcmd > $(q "$sdir/run.out") 2>&1; echo \$? > $(q "$sdir/run.exit") ) < /dev/null > /dev/null 2>&1" </dev/null >/dev/null 2>&1 &
runpid=$!
i=0
until rssh "[ -e $(q "$sdir/run.out") ]" >/dev/null 2>&1; do
	i=$((i + 1))
	[ "$i" -lt "$POLLS" ] || { echo "run start failed" >&2; kill "$runpid" 2>/dev/null; exit 1; }
	sleep "$SLEEP"
done

sleep "$delay"
echo "PRODUCER-START"
pargs=
for a in "$@"; do pargs="$pargs $(q "$a")"; done
rssh "sudo -n $(q "$sdir/producer")$pargs > $(q "$sdir/producer.out") 2>&1; rc=\$?; echo \$rc > $(q "$sdir/producer.exit"); exit \$rc"
prc=$?

echo "WAIT"
i=0
done_run=0
while [ "$i" -lt "$POLLS" ]; do
	if rssh "[ -f $(q "$sdir/run.exit") ]" >/dev/null 2>&1; then done_run=1; break; fi
	i=$((i + 1))
	sleep "$SLEEP"
done
if [ "$done_run" = 1 ]; then wait "$runpid" 2>/dev/null; else kill "$runpid" 2>/dev/null; fi

echo "COLLECT"
for f in run.log run.out run.exit producer.out producer.exit; do
	rget "$sdir/$f" "$out/$f" >/dev/null 2>&1 || :
done
echo "$prc" >"$out/producer.status"
if [ "$done_run" = 1 ] && [ -f "$out/run.exit" ]; then
	rrc=$(cat "$out/run.exit")
else
	rrc=timeout
fi
echo "RUN-EXIT $rrc"
echo "PRODUCER-EXIT $prc"
echo "The board is still in the session state: run 'restore' before the task ends."
[ "$rrc" = 0 ] && [ "$prc" = 0 ] && exit 0
exit 1
