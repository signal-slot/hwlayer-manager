#!/bin/sh
# Host test: am62p-r5f-exit-session.sh against fake ssh and scp. No device is
# contacted. The fakes log every command; the fake ssh answers the Torizon
# check, counts reboots (a new boot id per reboot, the first check after a
# reboot fails once) and returns an exit code per run case.
# usage: sh scripts/am62p-r5f-exit-session.test.sh
here=$(cd "$(dirname "$0")" && pwd)
drv=$here/am62p-r5f-exit-session.sh
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "TMPDIR must name a directory" >&2; exit 2; }
tmp=$(mktemp -d "$base/exit-session-test.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir "$tmp/bin" "$tmp/state"

cat >"$tmp/bin/ssh" <<'SH'
#!/bin/sh
for a; do cmd=$a; done
echo "SSH $*" >>"$FAKE_STATE/log"
n=$(cat "$FAKE_STATE/boots" 2>/dev/null || echo 0)
case $cmd in
*osv\(\)*)
	if [ -f "$FAKE_STATE/down" ]; then
		[ -f "$FAKE_STATE/failonce" ] && { rm -f "$FAKE_STATE/failonce"; exit 255; }
	fi
	if [ -f "$FAKE_STATE/failonce" ]; then rm -f "$FAKE_STATE/failonce"; exit 255; fi
	os="Torizon OS"
	[ -f "$FAKE_STATE/notorizon" ] && os="Debian GNU/Linux"
	printf 'DATE x\nOS_ID %s\nOS_NAME %s\nOS_PRETTY_NAME %s\nKERNEL 6\nBOOT_ID boot-%s\nSYSTEMD running\nEND\n' "$os" "$os" "$os" "$n"
	;;
*reboot*) echo $((n + 1)) >"$FAKE_STATE/boots"; rm -f "$FAKE_STATE/sigrc"; touch "$FAKE_STATE/failonce"; exit 255 ;;
*"exec sh"*)
	echo "run: line from board"
	case $cmd in
	*"--timeout 1 "*) exit 1 ;;
	*fail.txt*) exit 4 ;;
	*)
		i=0
		while [ ! -f "$FAKE_STATE/sigrc" ] && [ "$i" -lt 50 ]; do sleep 0.2; i=$((i + 1)); done
		exit "$(cat "$FAKE_STATE/sigrc" 2>/dev/null || echo 0)" ;;
	esac
	;;
*"kill -HUP"*) echo 129 >"$FAKE_STATE/sigrc" ;;
*"kill -INT"*) echo 130 >"$FAKE_STATE/sigrc" ;;
*"kill -TERM"*) echo 143 >"$FAKE_STATE/sigrc" ;;
esac
exit 0
SH
cat >"$tmp/bin/scp" <<'SH'
#!/bin/sh
echo "SCP $*" >>"$FAKE_STATE/log"
exit 0
SH
chmod +x "$tmp/bin/ssh" "$tmp/bin/scp"
FAKE_STATE=$tmp/state
export FAKE_STATE
SSH=$tmp/bin/ssh
SCP=$tmp/bin/scp
export SSH SCP
EXIT_SESSION_SLEEP=0
EXIT_SESSION_TRIES=5
export EXIT_SESSION_SLEEP EXIT_SESSION_TRIES

echo elf >"$tmp/img.elf"
echo "unbind nosuch-driver nodev" >"$tmp/fail.txt"
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
reset() { rm -f "$FAKE_STATE"/*; : >"$FAKE_STATE/log"; }

# 1. full run
reset
res=$tmp/res1
mkdir "$res"
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --fail-stopfile "$tmp/fail.txt" \
	--signal-after 1 --out "$res" fakeboard >"$tmp/out1" 2>&1
rc=$?
[ "$rc" = 0 ] && ok "exit 0 on TORIZON UP" || bad "exit $rc, want 0"
[ "$(tail -n 1 "$tmp/out1")" = "TORIZON UP" ] && ok "last line TORIZON UP" || bad "last line"
for s in HUP INT TERM; do
	grep -q "kill -$s " "$FAKE_STATE/log" && ok "signal $s sent" || bad "signal $s sent"
done
[ "$(cat "$res/hup.rc")" = 129 ] && [ "$(cat "$res/int.rc")" = 130 ] &&
	[ "$(cat "$res/term.rc")" = 143 ] && ok "signal exit codes recorded" || bad "signal exit codes"
[ "$(cat "$res/unbind-fail.rc")" = 4 ] && [ "$(cat "$res/timeout.rc")" = 1 ] && ok "unbind and timeout rc" || bad "unbind/timeout rc"
grep -q "run: line" "$res/hup.out" && ok "output lines saved" || bad "output lines"
grep -q -- "--timeout 1 " "$FAKE_STATE/log" && ok "short timeout issued" || bad "short timeout"
grep -q "sudo -n sh -c" "$FAKE_STATE/log" && ok "sudo -n sh -c used" || bad "sudo -n sh -c"
[ "$(grep -c '^SCP' "$FAKE_STATE/log")" = 5 ] && ok "scp per case" || bad "scp count"
[ "$(cat "$FAKE_STATE/boots")" = 5 ] && ok "reboot between cases and at end (5)" || bad "reboots $(cat "$FAKE_STATE/boots")"
grep -q "DIFF" "$tmp/out1" && bad "unexpected DIFF" || ok "all cases MATCH"
if grep -rq fakeboard "$res" "$tmp/out1"; then bad "destination leaked"; else ok "destination not printed or stored"; fi

# 2. final check not Torizon
reset
touch "$FAKE_STATE/notorizon"
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --cases timeout --out "$tmp/res2" fakeboard >"$tmp/out2" 2>&1
rc=$?
[ "$rc" != 0 ] && ok "nonzero without TORIZON UP" || bad "exit 0 on non-Torizon"
tail -n 1 "$tmp/out2" | grep -q '^TORIZON NOT-UP' && ok "last line NOT-UP" || bad "last line not NOT-UP"
[ "$(cat "$FAKE_STATE/boots")" = 1 ] && ok "final reboot issued" || bad "final reboot"

# 3. interrupted: a signal to the driver still ends with reboot and check
reset
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --signal-after 3 --cases hup --out "$tmp/res3" fakeboard >"$tmp/out3" 2>&1 &
p=$!
sleep 1
kill -TERM $p 2>/dev/null
wait $p
rc=$?
[ "$rc" != 0 ] && ok "interrupted driver exits nonzero" || bad "interrupted exit 0"
[ "$(cat "$FAKE_STATE/boots" 2>/dev/null)" -ge 1 ] 2>/dev/null && ok "interrupted driver rebooted" || bad "interrupted: no reboot"
tail -n 1 "$tmp/out3" | grep -q '^TORIZON ' && ok "interrupted driver ends with a verdict" || bad "interrupted: no verdict"

# 4. usage
reset
sh "$drv" --remoteproc 1 fakeboard >/dev/null 2>&1; rc=$?
[ "$rc" = 2 ] && ok "missing --image is usage (2)" || bad "usage rc $rc"
env -u AM62P_SSH_DEST sh "$drv" --image "$tmp/img.elf" --remoteproc 1 >/dev/null 2>&1; rc=$?
[ "$rc" = 2 ] && ok "missing destination is usage (2)" || bad "no dest rc $rc"
AM62P_SSH_DEST=fakeboard sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --cases timeout --out "$tmp/res4" >/dev/null 2>&1; rc=$?
[ "$rc" = 0 ] && ok "destination from environment" || bad "env dest rc $rc"

[ "$fail" = 0 ] && echo "all passed" || echo "FAILED"
exit "$fail"
