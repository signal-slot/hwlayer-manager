#!/bin/sh
# Extra host tests for am62p-torizon-check.sh with a fake ssh. No board, no
# network. Cases the existing am62p-torizon-check.test.sh lacks. Known gaps
# of the script, if any, are reported as "gap" lines and do not fail the test.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/am62p-torizon-check.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/torizon-check-extra.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

# fake ssh: records all arguments, prints $FAKE_OUT, writes $FAKE_ERR to
# stderr, exits $FAKE_RC
cat > "$T/ssh" <<'EOS'
#!/bin/sh
printf '%s\n' "$@" > "$FAKE_ARGS"
[ -f "$FAKE_OUT" ] && cat "$FAKE_OUT"
[ -n "$FAKE_ERR" ] && echo "$FAKE_ERR" >&2
exit "${FAKE_RC:-0}"
EOS
chmod +x "$T/ssh"

DEST=extra-dest-leak-marker
export FAKE_ARGS=$T/args FAKE_OUT=$T/fake

mkfake() { # [systemd] [os_name]  -> full answer in $FAKE_OUT
	cat > "$FAKE_OUT" <<EOF2
DATE 2026-11-28T10:00:00Z
OS_ID torizon
OS_NAME ${2:-Torizon OS}
OS_VERSION_ID 7.2.0
KERNEL 6.6.0-test
BOOT_ID ${BOOTID:-bbbb-2222}
PROC_UPTIME 42.50
SYSTEMD ${1:-running}
END
EOF2
}

fails=0
check() { d=$1; shift; if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi; }
gap() { # known gap: desc cmd...  (reports, never fails)
	d=$1; shift
	if "$@"; then echo "ok   $d (gap closed; make it a check)"; else echo "gap  $d"; fi
}
run() {
	SSH=${SSH:-$T/ssh} AM62P_SSH_DEST= sh "$script" "$@" > "$T/out" 2>"$T/err"
	rc=$?
}
rc_is() { [ "$rc" -eq "$1" ]; }
has() { grep -q -e "$1" "$T/out"; }
absent() { ! grep -qi -e "$1" "$T/out" "$T/err"; }
one_verdict() { [ "$(grep -c '^TORIZON ' "$T/out")" -eq 1 ]; }
last_is() { [ "$(tail -n 1 "$T/out")" = "$1" ]; }
no_verdict() { ! grep -q '^TORIZON ' "$T/out"; }
arg_has() { grep -qx -e "$1" "$FAKE_ARGS"; }

# --- ssh failures
mkfake
FAKE_RC=1 run "$DEST"
check "ssh rc 1: answer not echoed" sh -c '! grep -q "^KERNEL" "$1"' x "$T/out"
check "ssh rc 1 with a complete answer: NOT-UP" has '^TORIZON NOT-UP ssh failed$'
check "ssh rc 1 with a complete answer: exit 1" rc_is 1
rm -f "$FAKE_OUT"
FAKE_RC=255 FAKE_ERR="ssh: connect to host $DEST port 22: Connection timed out" run "$DEST"
check "ssh timeout (rc 255, no output): NOT-UP" has '^TORIZON NOT-UP ssh failed$'
check "ssh timeout: stderr not passed through" absent 'timed out'
check "ssh timeout: destination not printed" absent "$DEST"
FAKE_RC=124 run "$DEST"
check "ssh killed by timeout (rc 124): exit 1" rc_is 1
check "ssh killed by timeout: one verdict" one_verdict

# --- the script's own timeout: ConnectTimeout and BatchMode, no hang prompt
mkfake
run "$DEST"
check "ssh gets BatchMode=yes" arg_has 'BatchMode=yes'
check "ssh gets ConnectTimeout=10" arg_has 'ConnectTimeout=10'
check "ssh gets the destination" arg_has "$DEST"
SSH="$T/ssh -p 2222" run "$DEST"
check "SSH with options splits on spaces" arg_has '2222'
check "SSH with options: still UP" has '^TORIZON UP$'

# --- incomplete or odd answers
printf 'KERNEL 6.6.0\nOS_ID torizon\nSYSTEMD running\n' > "$FAKE_OUT"
run "$DEST"
check "no END line: incomplete answer" has '^TORIZON NOT-UP incomplete answer$'
check "no END line: exit 1" rc_is 1
check "no END line: nothing echoed" sh -c '! grep -q "^KERNEL" "$1"' x "$T/out"
: > "$FAKE_OUT"
run "$DEST"
check "empty answer: NOT-UP" has '^TORIZON NOT-UP incomplete answer$'
printf 'OS_ID torizon\nEND\nOS_NAME Torizon\nSYSTEMD running\n' > "$FAKE_OUT"
run "$DEST"
check "END not last: incomplete answer" has '^TORIZON NOT-UP incomplete answer$'
printf 'OS_ID torizon\nSYSTEMD running\nXEND\n' > "$FAKE_OUT"
run "$DEST"
check "END as suffix of a word: incomplete" has '^TORIZON NOT-UP incomplete answer$'

# --- missing Torizon marker
printf 'OS_ID debian\nOS_NAME Debian\nOS_VARIANT torizon-like\nOS_VERSION_ID 12\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "marker only in VARIANT: not Torizon" has '^TORIZON NOT-UP os-release does not name Torizon$'
printf 'SYSTEMD running\nOSTREE * torizon abc.0\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "marker only in OSTREE line: not Torizon" has '^TORIZON NOT-UP os-release does not name Torizon$'
printf 'OS_ID \nOS_NAME \nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "empty os-release values: NOT-UP" has '^TORIZON NOT-UP os-release'
mkfake running "TORIZON OS"
run "$DEST"
check "upper-case TORIZON in OS_NAME accepted" has '^TORIZON UP$'
printf 'OS_PRETTY_NAME Torizon OS 7\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "marker only in PRETTY_NAME accepted" has '^TORIZON UP$'

# --- systemd states
for s in stopping maintenance offline initializing; do
	mkfake "$s"
	run "$DEST"
	check "systemd '$s': NOT-UP, exit 1" sh -c 'grep -q "^TORIZON NOT-UP system state" "$1"' x "$T/out"
done
printf 'OS_ID torizon\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "no SYSTEMD line: state unknown" has "^TORIZON NOT-UP system state 'unknown'$"
printf 'OS_ID torizon\nSYSTEMD running\nSYSTEMD degraded\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "two SYSTEMD lines: the first counts" has '^TORIZON UP$'

# --- boot id
printf 'OS_ID torizon\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run --boot-id-before aaaa "$DEST"
check "boot id asked but not printed: NOT-UP" has '^TORIZON NOT-UP boot id unreadable$'
check "boot id unreadable: exit 1" rc_is 1
mkfake
run "$DEST" --boot-id-before aaaa
check "option after destination accepted" has '^TORIZON UP$'
BOOTID=aaaa mkfake
run --boot-id-before aaaa-1 "$DEST"
check "boot id prefix is not equal: UP" has '^TORIZON UP$'

# --- usage
run --boot-id-before
check "--boot-id-before without value: exit 2" rc_is 2
run --boot-id-before ""
check "--boot-id-before empty value: exit 2" rc_is 2
run one two
check "two destinations: exit 2" rc_is 2
check "two destinations: one verdict" one_verdict
rm -f "$FAKE_ARGS"
run one two
check "two destinations: ssh not run" sh -c '[ ! -e "$1" ]' x "$FAKE_ARGS"
run
check "usage: destination not printed" absent "$DEST"

# --- scrubbing
n1=192.168; n2=172.16; n3=10.0.0
{
	echo "OS_ID torizon"
	echo "KERNEL 6.6.0 at $n1.1.20 and $n3.7"
	echo "OSTREE gw $n2.0.1/24 dns $n1.77.9"
	echo "OSTREE Serial Number: AB123"
	echo "OSTREE SERIALNO=XYZ"
	echo "BOOT_ID cccc"
	echo "SYSTEMD running"
	echo "END"
} > "$FAKE_OUT"
run "$DEST"
check "several ips on a line: all scrubbed" absent '192\.168\|10\.0\.0\.7\|172\.16\|8\.8\.8\.8'
check "ip replaced by <ip>" has '^KERNEL 6.6.0 at <ip> and <ip>$'
check "ip with prefix length keeps the prefix" has '^OSTREE gw <ip>/24 dns <ip>$'
check "mixed-case serial lines removed" absent 'serial'
check "scrub: still UP" has '^TORIZON UP$'
printf 'OS_ID torizon\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
SSH=$T/ssh AM62P_SSH_DEST=$DEST sh "$script" > "$T/out" 2>&1
check "destination from environment is not printed" absent "$DEST"

# --- verdict placement
mkfake
run "$DEST"
check "TORIZON UP is the last line" last_is 'TORIZON UP'
check "TORIZON UP only once, after the KEY lines" one_verdict
check "KEY lines come before the verdict" sh -c '[ "$(grep -n "^KERNEL" "$1" | cut -d: -f1)" -lt "$(grep -n "^TORIZON UP" "$1" | cut -d: -f1)" ]' x "$T/out"
printf 'OS_ID debian\nOS_NAME Debian\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "NOT-UP is the last line too" sh -c 'tail -n 1 "$1" | grep -q "^TORIZON NOT-UP"' x "$T/out"
printf 'OS_ID torizon\nOSTREE TORIZON UP\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "a remote line cannot fake the verdict (still last)" last_is 'TORIZON UP'
printf 'OS_ID debian\nOS_NAME Debian\nOSTREE x\nTORIZON UP\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "forged verdict line from remote: exit 1" rc_is 1
check "forged 'TORIZON UP' line from the board is not echoed (one verdict only)" one_verdict
check "forged line is kept visibly as remote output" has '^REMOTE-TORIZON UP'
check "the one verdict is NOT-UP" last_is 'TORIZON NOT-UP os-release does not name Torizon'

# --- scrubbing of echoed remote lines (formerly known gaps)
printf 'OS_ID torizon\nOSTREE * torizon abc.0 (host myhost-verdin-1234)\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "host name in a remote line is scrubbed" absent 'myhost-verdin-1234'
check "host name replaced by <redacted>" has '(host <redacted>)'
printf 'OS_ID torizon\nOSTREE addr fe80::1234:abcd:5678:9abc\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "IPv6 address is scrubbed" absent 'fe80::1234'
check "IPv6 address: still UP" rc_is 0
v4=10.1.2; v4=$v4.3
printf 'OS_ID torizon\nOSTREE full 2001:db8:0:0:0:0:0:1 and ::1 and ::ffff:%s\nSYSTEMD running\nEND\n' "$v4" > "$FAKE_OUT"
run "$DEST"
check "full-form IPv6 scrubbed" absent '2001:db8'
check "loopback IPv6 scrubbed" absent '::1'
check "IPv4-mapped IPv6 scrubbed" absent "$v4"
ua=user; ua=${ua}@build.example.com
printf 'OS_ID torizon\nOSTREE one line host box7 fe80::1 %s name-12345678 hostname=other\nSYSTEMD running\nEND\n' "$ua" > "$FAKE_OUT"
run "$DEST"
check "IPv6 and host names on one line: nothing leaks" absent 'box7\|fe80\|build\|example\|12345678\|other'
check "one line scrubbed: still one verdict" one_verdict
printf 'DATE 2026-12-12T10:11:12Z\nOS_ID torizon\nKERNEL 6.6.1-rt\nBOOT_ID 1a2b3c4d-1234-5678-9abc-def012345678\nREMOTEPROC remoteproc0 name am62-mcu-r5f0_0 state running firmware am62-mcu-r5f0_0-fw\nSYSTEMD running\nEND\n' > "$FAKE_OUT"
run "$DEST"
check "date, kernel, boot id, remoteproc lines are not over-redacted" absent '<redacted>\|<ip6>'
check "remoteproc firmware name kept" has 'firmware am62-mcu-r5f0_0-fw'
m=00:00:00:00:00; m=$m:00
printf 'OS_ID torizon\nOSTREE mac %s\nSYSTEMD running\nEND\n' "$m" > "$FAKE_OUT"
run "$DEST"
check "MAC address is scrubbed" absent "$m"

if [ "$fails" -eq 0 ]; then echo "all passed"; else echo "$fails failed"; exit 1; fi
