#!/bin/sh
# Host-side driver for the board cases that trigger the exits of
# am62p-r5f-run.sh not yet seen on the board, in the order of
# docs/am62p-r5f-exit-paths-source.md: (a) a failed unbind, (b) a bad image
# ("start: write failed"), (c) HUP (129), INT (130), TERM (143), one per boot,
# (d) exit 4 by an injected read-only mount, last. See
# am62p-r5f-exit-session-README.md.
#
# usage: am62p-r5f-exit-session.sh --image ELF --remoteproc N
#            [--fail-stopfile FILE] [--stopfile FILE] [--signal-after SECS]
#            [--run-secs SECS] [--out DIR] [--cases LIST] [DEST]
#   DEST  ssh destination; default: the environment variable AM62P_SSH_DEST.
#         It is never printed and never written to a file.
#   --cases LIST   comma list of unbind-fail,bad-image,hup,int,term,exit4,
#                  timeout, run in the order given. Default:
#                  unbind-fail,bad-image,hup,int,term,exit4. unbind-fail is
#                  skipped unless --fail-stopfile is given. timeout is opt-in;
#                  it expects exit 0 (see README: not reachable with an
#                  image that starts at once, covered by the host test).
# Environment: SSH (default ssh) and SCP (default scp) may carry options,
#   split on spaces. EXIT_SESSION_TRIES (default 40) and EXIT_SESSION_SLEEP
#   (default 10) bound the wait for the board after a reboot.
#   EXIT_SESSION_CHECK overrides the path of am62p-torizon-check.sh.
#   TMPDIR must name a directory; results go below it unless --out is given.
#
# Flow: Torizon check (records the boot id); per case scp of the run script,
# image and stop file to the board's /tmp, the run started over ssh with
# sudo -n, exit code and output lines saved in the results directory. Cases
# that leave the core offline (unbind-fail, bad-image) are followed by the run
# script's restore, no reboot. After each signal case, exit4 and timeout the
# driver reboots and runs am62p-torizon-check.sh. It always ends with that
# check (after a reboot if the core may still run); its last output line is
# the verdict. Exit: 0 only if the last line is "TORIZON UP"; 1 otherwise; 2
# usage.

here=$(cd "$(dirname "$0")" && pwd)
SSH=${SSH:-ssh}
SCP=${SCP:-scp}
CHECK=${EXIT_SESSION_CHECK:-$here/am62p-torizon-check.sh}
TRIES=${EXIT_SESSION_TRIES:-40}
NAP=${EXIT_SESSION_SLEEP:-10}
RD=/tmp/am62p-exit-session

image=
rproc=
failstop=
stopfile=
sigafter=15
runsecs=120
out=
cases=unbind-fail,bad-image,hup,int,term,exit4
dest=

die() { echo "am62p-r5f-exit-session: $1" >&2; echo "TORIZON NOT-UP driver did not start"; exit 2; }
while [ $# -gt 0 ]; do
	case $1 in
	--image | --remoteproc | --fail-stopfile | --stopfile | --signal-after | --run-secs | --out | --cases)
		[ $# -ge 2 ] || die "$1 needs a value"
		case $1 in
		--image) image=$2 ;;
		--remoteproc) rproc=$2 ;;
		--fail-stopfile) failstop=$2 ;;
		--stopfile) stopfile=$2 ;;
		--signal-after) sigafter=$2 ;;
		--run-secs) runsecs=$2 ;;
		--out) out=$2 ;;
		--cases) cases=$2 ;;
		esac
		shift 2
		;;
	-*) die "unknown option $1" ;;
	*) [ -z "$dest" ] || die "two destinations"; dest=$1; shift ;;
	esac
done
dest=${dest:-${AM62P_SSH_DEST:-}}
[ -n "$dest" ] || die "no destination (argument or AM62P_SSH_DEST)"
[ -f "$image" ] || die "--image FILE required"
case $rproc in "" | *[!0-9]*) die "--remoteproc N required (digits)" ;; esac
case $sigafter$runsecs in "" | *[!0-9]*) die "numeric option expected" ;; esac
[ -z "$failstop" ] || [ -f "$failstop" ] || die "--fail-stopfile not found"
[ -z "$stopfile" ] || [ -f "$stopfile" ] || die "--stopfile not found"
[ -f "$here/am62p-r5f-run.sh" ] || die "am62p-r5f-run.sh not next to this script"
case $cases in *[!a-z0-9,-]*) die "bad --cases" ;; esac
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || die "TMPDIR must name a directory"
if [ -z "$out" ]; then
	out=$(mktemp -d "$base/am62p-exit-session.XXXXXX") || die "cannot make results dir"
else
	mkdir -p "$out" || die "cannot make --out"
fi
empty=$out/stop-empty.txt
echo "# no entries" >"$empty"
[ -n "$stopfile" ] || stopfile=$empty

# shellcheck disable=SC2086
rssh() { $SSH -o BatchMode=yes -o ConnectTimeout=10 "$dest" -- "$@"; }
# shellcheck disable=SC2086
rscp() { $SCP -o BatchMode=yes -o ConnectTimeout=10 "$@"; }

bootid=
final_done=0
bgpid=
baddir=
dirty=0

# check [boot-id-before]: runs the Torizon check, output to $1 file
check_to() {
	if [ -n "$2" ]; then
		sh "$CHECK" --boot-id-before "$2" "$dest" >"$1" 2>&1
	else
		sh "$CHECK" "$dest" >"$1" 2>&1
	fi
}
read_boot() { sed -n 's/^BOOT_ID //p' "$1" | head -n 1; }

# reboot_wait LABEL: reboots, waits for a new boot that is Torizon.
# Leaves the check output in $out/check-LABEL.txt. Returns 0 if TORIZON UP.
reboot_wait() {
	_f=$out/check-$1.txt
	rssh "sudo -n reboot" >/dev/null 2>&1
	_i=0
	while [ "$_i" -lt "$TRIES" ]; do
		sleep "$NAP"
		check_to "$_f" "$bootid"
		[ "$(tail -n 1 "$_f")" = "TORIZON UP" ] && { bootid=$(read_boot "$_f"); return 0; }
		_i=$((_i + 1))
	done
	return 1
}

finish() {
	[ "$final_done" = 0 ] || return 0
	final_done=1
	[ -z "$bgpid" ] || kill "$bgpid" 2>/dev/null
	[ -z "$baddir" ] || rm -rf "$baddir"
	if [ "$dirty" = 1 ]; then
		echo "final: reboot and Torizon check"
		reboot_wait final
	else
		echo "final: Torizon check"
		check_to "$out/check-final.txt" ""
	fi
	cat "$out/check-final.txt"
	[ "$(tail -n 1 "$out/check-final.txt")" = "TORIZON UP" ]
}
onsig() { finish; exit 1; }
trap onsig HUP INT TERM

echo "results: $out"
check_to "$out/check-start.txt" ""
bootid=$(read_boot "$out/check-start.txt")
echo "start: $(tail -n 1 "$out/check-start.txt")"

n=0
summary=
oldifs=$IFS
IFS=,
for c in $cases; do
	IFS=$oldifs
	sig= want=1 reb=0 label=
	stop=$stopfile
	opts="--timeout 10 --run-secs $runsecs"
	img=$image
	case $c in
	hup) sig=HUP want=129 reb=1 ;;
	int) sig=INT want=130 reb=1 ;;
	term) sig=TERM want=143 reb=1 ;;
	exit4) want=4 reb=1 ;;
	unbind-fail)
		want="nonzero (1 or 4)"
		if [ -z "$failstop" ]; then
			echo "skip $c: no --fail-stopfile"
			summary="$summary
CASE $c SKIPPED no --fail-stopfile"
			continue
		fi
		stop=$failstop
		opts="--timeout 10 --run-secs 5"
		;;
	bad-image)
		want="1 (start: write failed)"
		if [ -z "$baddir" ]; then
			baddir=$(mktemp -d "$base/am62p-exit-badimg.XXXXXX") || die "cannot make bad image dir"
			printf 'not an ELF image\nmade by the exit session driver\n' >"$baddir/bad-image.elf"
		fi
		img=$baddir/bad-image.elf
		opts="--timeout 10 --run-secs 5"
		;;
	timeout) want=0 reb=1 label=" (timeout not reachable with an image that starts at once)" opts="--timeout 1 --run-secs 5" ;;
	*) echo "skip $c: unknown case"; continue ;;
	esac
	n=$((n + 1))
	echo "case $c: copy and run ($opts)$label"
	rssh "mkdir -p $RD" >"$out/$c.setup.txt" 2>&1
	rscp "$here/am62p-r5f-run.sh" "$img" "$stop" "$dest:$RD/" >>"$out/$c.setup.txt" 2>&1
	[ "$c" != exit4 ] || rssh "printf 'x\\n' >$RD/fwpath-ro" >>"$out/$c.setup.txt" 2>&1
	ib=${img##*/}
	sb=${stop##*/}
	dirty=1
	rssh "sudo -n sh -c 'echo \$\$ >$RD/pid; exec sh $RD/am62p-r5f-run.sh $opts $RD/$ib $rproc $RD/$sb'" \
		>"$out/$c.out" 2>&1 &
	bgpid=$!
	notcaused=
	if [ -n "$sig" ]; then
		sleep "$sigafter"
		rssh "sudo -n sh -c 'kill -$sig \$(cat $RD/pid)'" >"$out/$c.signal.txt" 2>&1
		echo "case $c: sent $sig, rc $?"
	elif [ "$c" = exit4 ]; then
		# injection from the note: read-only bind mount over the firmware_class
		# path attribute, after the run's first write (during the trace loop)
		sleep "$sigafter"
		P=/sys/module/firmware_class/parameters/path
		if rssh "sudo -n mount --bind $RD/fwpath-ro $P && sudo -n mount -o remount,bind,ro $P" >"$out/$c.inject.txt" 2>&1; then
			echo "case $c: read-only mount injected"
		else
			notcaused="bind mount over the path attribute refused (see $c.inject.txt)"
			rssh "sudo -n umount $P" >>"$out/$c.inject.txt" 2>&1
		fi
	fi
	wait "$bgpid"
	rc=$?
	bgpid=
	echo "$rc" >"$out/$c.rc"
	if [ -n "$notcaused" ]; then
		v="NOT-CAUSED not caused: $notcaused"
	elif [ "$c" = unbind-fail ]; then
		if [ "$rc" != 0 ]; then v=MATCH; else v="DIFF want $want"; fi
	elif [ "$c" = bad-image ]; then
		if [ "$rc" = 1 ] && grep -q 'start: write failed' "$out/$c.out"; then v=MATCH; else v="DIFF want $want"; fi
	elif [ "$rc" = "$want" ]; then v=MATCH
	else v="DIFF want $want"; fi
	summary="$summary
CASE $c EXIT $rc $v$label"
	echo "case $c: exit $rc ($v)$label; $(wc -l <"$out/$c.out" | tr -d ' ') output lines"
	if [ "$reb" = 1 ]; then
		echo "case $c: reboot and Torizon check"
		if reboot_wait "after-$c"; then
			dirty=0
			echo "case $c: $(tail -n 1 "$out/check-after-$c.txt")"
		else
			echo "case $c: board did not come back"
			break
		fi
	else
		# core stays offline; clear the state file the run left behind
		rssh "sudo -n sh $RD/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state" >"$out/$c.restore.txt" 2>&1
		echo "case $c: restore rc $?"
		dirty=0
	fi
done
IFS=$oldifs

echo "summary:$summary"
finish
rc=$?
exit "$rc"
