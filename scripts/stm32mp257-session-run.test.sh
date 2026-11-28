#!/usr/bin/env bash
# Offline test for stm32mp257-session-run.sh: ssh is a PATH stub that logs.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
s=$here/stm32mp257-session-run.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/stm32-run-test.XXXXXX")
trap 'rm -rf "$t"' EXIT
mkdir -p "$t/stub" "$t/bin"
fail() { echo "FAIL: $*" >&2; exit 1; }
bash -n "$s"; bash -n "$0"

# ssh stub: logs each remote command; STUB_ACTIVE=bad makes is-active fail;
# a stdin script containing "failcmd" reports CMD-EXIT=3.
cat > "$t/stub/ssh" <<'STUB'
#!/bin/sh
while [ "$1" = -o ]; do shift 2; done
shift   # target
cmd=$*
echo "ssh: $cmd" >> "$STUB_LOG"
case $cmd in
*mktemp*) echo /tmp/stm32-session.TEST ;;
*is-active*) if [ "${STUB_ACTIVE:-ok}" = ok ]; then echo active; echo active; else echo active; echo failed; fi ;;
"sh -s")
	in=$(cat); echo "stdin: $in" >> "$STUB_LOG"
	case $in in *failcmd*) echo "CMD-EXIT=3" ;; *) echo "hello"; echo "CMD-EXIT=0" ;; esac ;;
tar*) cat > /dev/null ;;
esac
exit 0
STUB
chmod +x "$t/stub/ssh"
printf '#!/bin/sh\nexit 0\n' > "$t/bin/probe"; chmod +x "$t/bin/probe"
export STUB_LOG=$t/log RESTORE_WAIT=0 RESTORE_TRIES=2
marker=fake-board-marker-xyz
run() { PATH=$t/stub:$PATH BOARD_SSH="login-$marker" bash "$s" "$@"; }

# dry-run
out=$(BOARD_SSH="login-$marker" bash "$s" --dry-run --out "$t/d" --bin "$t/bin/probe" --cmd "./probe /dev/dri/card0")
for w in "systemctl stop" "systemctl start" "is-active" "RESTORE: OK" "rm -rf" "./probe /dev/dri/card0"; do
	case $out in *"$w"*) ;; *) fail "dry-run lacks '$w'" ;; esac
done
case $out in *"$marker"*) fail "BOARD_SSH leaked" ;; esac
[ ! -e "$t/d" ] || fail "dry-run wrote output"

# success
: > "$t/log"
run --out "$t/o1" --bin "$t/bin/probe" --cmd "./probe a" > "$t/o1.txt" || fail "success run failed"
grep -q "RESTORE: OK" "$t/o1.txt" || fail "no RESTORE: OK"
grep -q "^# START .*host UTC" "$t/o1/session.txt" || fail "no start time"
grep -q hello "$t/o1/01-cmd.txt" || fail "output not collected"
stop=$(grep -n 'systemctl stop' "$t/log" | head -1 | cut -d: -f1)
start=$(grep -n 'systemctl start' "$t/log" | tail -1 | cut -d: -f1)
rmn=$(grep -n 'rm -rf' "$t/log" | tail -1 | cut -d: -f1)
[ "$stop" -lt "$start" ] && [ "$start" -lt "$rmn" ] || fail "order stop/start/rm wrong"
grep -q 'weston-graphical-session' "$t/log" || fail "weston service missing"
grep -q seatd-weston "$t/log" || fail "seatd service missing"

# failing command: restore still runs, exit nonzero, later command still runs
: > "$t/log"
if run --out "$t/o2" --cmd "failcmd" --cmd "echo later" > "$t/o2.txt"; then fail "failing command gave exit 0"; fi
grep -q "RESTORE: OK" "$t/o2.txt" || fail "restore not run after command failure"
grep -q 'systemctl start' "$t/log" || fail "services not started after failure"
grep -q 'rm -rf' "$t/log" || fail "no cleanup after failure"
[ -f "$t/o2/02-cmd.txt" ] || fail "later command skipped"

# restore failure
: > "$t/log"
if STUB_ACTIVE=bad run --out "$t/o3" --cmd "echo x" > "$t/o3.txt"; then fail "restore failure gave exit 0"; fi
grep -q "RESTORE: FAIL" "$t/o3.txt" || fail "no RESTORE: FAIL"

# refusals and argument errors
for bad in "reboot" "modprobe foo" "udevadm trigger" "dd if=/dev/zero of=/dev/mmcblk0" "systemctl stop x" "cat /sys/kernel/debug/dri/0/crc/data"; do
	if run --out "$t/o4" --cmd "$bad" >/dev/null 2>&1; then fail "accepted '$bad'"; fi
done
if run --out "$t/o4" >/dev/null 2>&1; then fail "no commands accepted"; fi
if env -u BOARD_SSH PATH=$t/stub:$PATH bash "$s" --out "$t/o4" --cmd x >/dev/null 2>&1; then fail "ran without BOARD_SSH"; fi
[ ! -e "$t/o4" ] || fail "refused run created output"

if grep -rIl "$marker" "$t/o1" "$t/o2" "$t/o3" "$t/log" 2>/dev/null; then fail "secret written to a file"; fi
echo "stm32mp257-session-run.test.sh: PASS"
