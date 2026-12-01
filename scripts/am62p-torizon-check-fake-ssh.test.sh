#!/bin/sh
# Host test: am62p-torizon-check.sh against a stand-in ssh. No device is
# contacted. A fake `ssh` is first on PATH, in a mktemp directory below
# $TMPDIR. It prints the canned answer named by FAKE_CASE and exits with
# FAKE_RC (default 0). The host name used is the placeholder 'board'.
#
# Behaviour pinned (current, not necessarily ideal):
#  - The check does not look at the remoteproc lines. A board that is on
#    Torizon but has the R5F running still answers TORIZON UP. Only the
#    os-release names and the systemd state decide.
#  - A missing OS_* line or a missing SYSTEMD line gives NOT-UP.
# usage: sh scripts/am62p-torizon-check-fake-ssh.test.sh
here=$(cd "$(dirname "$0")" && pwd)
check=$here/am62p-torizon-check.sh
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "TMPDIR must name a directory" >&2; exit 2; }
tmp=$(mktemp -d "$base/torizon-fake-ssh.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir "$tmp/bin"

cat >"$tmp/bin/ssh" <<'SH'
#!/bin/sh
[ -n "${FAKE_LOG:-}" ] && echo "ARGS $*" >>"$FAKE_LOG"
cat "$FAKE_DIR/$FAKE_CASE" 2>/dev/null
exit "${FAKE_RC:-0}"
SH
chmod +x "$tmp/bin/ssh"
PATH=$tmp/bin:$PATH
export PATH
FAKE_DIR=$tmp/cases
export FAKE_DIR
mkdir "$FAKE_DIR"

# case builder: $1 name, $2 OS id/name, $3 systemd state, $4 remoteproc state
mk() {
	{
		echo "DATE 2026-01-01T00:00:00Z"
		if [ -n "$2" ]; then
			echo "OS_ID $2"
			echo "OS_NAME $2"
			echo "OS_VERSION_ID 7"
			echo "OS_PRETTY_NAME $2 7"
			echo "OS_VARIANT "
		fi
		echo "KERNEL 6.6.0-test"
		echo "UPTIME 10:00:00 up 1 min, 0 users"
		echo "BOOT_ID ${BOOTID:-bbbb-2222}"
		echo "PROC_UPTIME 42.50"
		echo "OSTREE * torizon abc.0 (pending)"
		echo "OSTREE serial 12345"
		[ -n "$3" ] && echo "SYSTEMD $3"
		echo "REMOTEPROC remoteproc0 name r5f state $4 firmware am62-mcu-r5f0_0-fw"
		echo "END"
	} >"$FAKE_DIR/$1"
}
mk healthy "Torizon OS" running offline
mk degraded "Torizon OS" degraded offline
mk r5f_running "Torizon OS" running running
mk other_chain "Debian GNU/Linux" running running
mk starting "Torizon OS" starting offline
mk no_os "" running offline
mk no_systemd "Torizon OS" "" offline
grep -v '^BOOT_ID' "$FAKE_DIR/healthy" >"$FAKE_DIR/no_bootid"
printf 'DATE x\nOS_ID torizon\nSYSTEMD running\n' >"$FAKE_DIR/truncated"
printf 'garbage %s.%s.%s.%s\n' 192 0 2 7 >"$FAKE_DIR/garbage"

fail=0
# run NAME CASE RC WANT_EXIT WANT_VERDICT
run() {
	out=$(FAKE_CASE=$2 FAKE_RC=$3 sh "$check" board 2>/dev/null)
	rc=$?
	last=$(printf '%s\n' "$out" | tail -n 1)
	if [ "$rc" = "$4" ] && [ "$last" = "$5" ]; then
		echo "ok   $1"
	else
		echo "FAIL $1: exit $rc (want $4), verdict '$last' (want '$5')"
		fail=1
	fi
}
# has NAME CASE PATTERN WANT(yes|no)
has() {
	out=$(FAKE_CASE=$2 sh "$check" board 2>/dev/null)
	if printf '%s\n' "$out" | grep -q "$3"; then got=yes; else got=no; fi
	if [ "$got" = "$4" ]; then echo "ok   $1"; else echo "FAIL $1"; fail=1; fi
}

run healthy healthy 0 0 "TORIZON UP"
run degraded-ok degraded 0 0 "TORIZON UP"
# pinned: remoteproc state is ignored, so a running R5F on Torizon is still UP
run r5f-running-still-up r5f_running 0 0 "TORIZON UP"
run non-torizon other_chain 0 1 "TORIZON NOT-UP os-release does not name Torizon"
run systemd-starting starting 0 1 "TORIZON NOT-UP system state 'starting'"
run missing-os no_os 0 1 "TORIZON NOT-UP os-release does not name Torizon"
run missing-systemd no_systemd 0 1 "TORIZON NOT-UP system state 'unknown'"
run unreachable healthy 255 1 "TORIZON NOT-UP ssh failed"
run ssh-exit-1 healthy 1 1 "TORIZON NOT-UP ssh failed"
run truncated truncated 0 1 "TORIZON NOT-UP incomplete answer"
run garbage garbage 0 1 "TORIZON NOT-UP incomplete answer"
run empty nonexistent 0 1 "TORIZON NOT-UP incomplete answer"

# reboot proof: --boot-id-before
rb() { # NAME BEFORE WANT_EXIT WANT_VERDICT
	out=$(FAKE_CASE=healthy sh "$check" --boot-id-before "$2" board 2>/dev/null)
	rc=$?
	last=$(printf '%s\n' "$out" | tail -n 1)
	if [ "$rc" = "$3" ] && [ "$last" = "$4" ]; then echo "ok   $1"; else
		echo "FAIL $1: exit $rc, verdict '$last'"; fail=1; fi
}
rb same-boot-id bbbb-2222 1 "TORIZON NOT-UP same boot id, no reboot happened"
rb different-boot-id aaaa-1111 0 "TORIZON UP"
run no-boot-id-arg healthy 0 0 "TORIZON UP"
has boot-id-printed healthy '^BOOT_ID bbbb-2222$' yes
has proc-uptime-printed healthy '^PROC_UPTIME 42.50$' yes
out=$(FAKE_CASE=no_bootid sh "$check" --boot-id-before aaaa board 2>/dev/null); rc=$?
[ "$rc" = 1 ] && [ "$(printf '%s\n' "$out" | tail -n 1)" = "TORIZON NOT-UP boot id unreadable" ] &&
	echo "ok   boot-id-unreadable" || { echo "FAIL boot-id-unreadable"; fail=1; }
out=$(FAKE_CASE=healthy sh "$check" board --boot-id-before 2>/dev/null); rc=$?
[ "$rc" = 2 ] && echo "ok   missing-option-value" || { echo "FAIL missing-option-value"; fail=1; }
log=$tmp/log2; : >"$log"
FAKE_LOG=$log FAKE_CASE=healthy sh "$check" --boot-id-before bbbb-2222 board >/dev/null 2>&1
if grep -q bbbb-2222 "$log"; then echo "FAIL boot-id-not-sent-to-board"; fail=1; else echo "ok   boot-id-not-sent-to-board"; fi

has serial-removed healthy serial no
has ip-scrubbed garbage '192\.0\.2' no
has remoteproc-printed healthy '^REMOTEPROC remoteproc0 name r5f state offline' yes
has no-board-name healthy board no

# no destination: exit 2 and a NOT-UP line, ssh never called
out=$(env -u AM62P_SSH_DEST FAKE_CASE=healthy sh "$check" 2>/dev/null)
rc=$?
if [ "$rc" = 2 ] && [ "$out" = "TORIZON NOT-UP no destination given" ]; then
	echo "ok   no-destination"
else
	echo "FAIL no-destination ($rc)"
	fail=1
fi

# read-only options are passed to ssh
log=$tmp/log
FAKE_LOG=$log FAKE_CASE=healthy sh "$check" board >/dev/null 2>&1
if grep -q 'BatchMode=yes' "$log" && grep -q 'ConnectTimeout=' "$log"; then
	echo "ok   ssh-options"
else
	echo "FAIL ssh-options"
	fail=1
fi

[ "$fail" = 0 ] && echo "all passed"
exit "$fail"
