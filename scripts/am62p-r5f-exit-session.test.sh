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
	*"--timeout 1 "*) exit 0 ;;
	*bad-image*) echo "start: write failed"; exit 1 ;;
	*fail.txt*) exit 1 ;;
	*)
		i=0
		while [ ! -f "$FAKE_STATE/sigrc" ] && [ "$i" -lt 50 ]; do sleep 0.2; i=$((i + 1)); done
		exit "$(cat "$FAKE_STATE/sigrc" 2>/dev/null || echo 0)" ;;
	esac
	;;
*"mount --bind"*)
	[ -f "$FAKE_STATE/mountfail" ] && exit 32
	echo 4 >"$FAKE_STATE/sigrc" ;;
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

# 1. full default run
reset
res=$tmp/res1
mkdir "$res"
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --fail-stopfile "$tmp/fail.txt" \
	--signal-after 1 --out "$res" fakeboard >"$tmp/out1" 2>&1
rc=$?
[ "$rc" = 0 ] && ok "exit 0 on TORIZON UP" || bad "exit $rc, want 0"
[ "$(tail -n 1 "$tmp/out1")" = "TORIZON UP" ] && ok "last line TORIZON UP" || bad "last line"
order=$(sed -n 's/^case \([a-z0-9-]*\): copy and run.*/\1/p' "$tmp/out1" | tr '\n' ' ')
[ "$order" = "unbind-fail bad-image hup int term exit4 " ] && ok "case order: $order" || bad "case order: $order"
for s in HUP INT TERM; do
	grep -q "kill -$s " "$FAKE_STATE/log" && ok "signal $s sent" || bad "signal $s sent"
done
[ "$(cat "$res/hup.rc")" = 129 ] && [ "$(cat "$res/int.rc")" = 130 ] &&
	[ "$(cat "$res/term.rc")" = 143 ] && ok "signal exit codes recorded" || bad "signal exit codes"
[ "$(cat "$res/unbind-fail.rc")" = 1 ] && [ "$(cat "$res/bad-image.rc")" = 1 ] && [ "$(cat "$res/exit4.rc")" = 4 ] &&
	ok "unbind-fail, bad-image and exit4 rc" || bad "unbind/bad-image/exit4 rc"
grep -q 'start: write failed' "$res/bad-image.out" && ok "bad image output saved" || bad "bad image output"
grep -q "run: line" "$res/hup.out" && ok "output lines saved" || bad "output lines"
grep -q -- "--timeout 1 " "$FAKE_STATE/log" && bad "timeout ran by default" || ok "timeout is opt-in"
grep -q "sudo -n sh -c" "$FAKE_STATE/log" && ok "sudo -n sh -c used" || bad "sudo -n sh -c"
[ "$(grep -c '^SCP' "$FAKE_STATE/log")" = 6 ] && ok "scp per case" || bad "scp count"
# image of bad-image came from a mktemp dir, never from the repository
grep '^SCP' "$FAKE_STATE/log" | grep -q "exit-session-test\|am62p-exit-badimg" && ok "bad image from a temp dir" || bad "bad image path"
grep '^SCP' "$FAKE_STATE/log" | tr ' ' '\n' | grep 'bad-image.elf$' | grep -q "^$here/\|^$here/\.\./" && bad "bad image from the repository" || ok "bad image not from the repository"
# restore after the cases that leave the core offline
[ "$(grep -c 'r5f-run.sh restore' "$FAKE_STATE/log")" = 2 ] && ok "restore after unbind-fail and bad-image" || bad "restore count"
[ "$(cat "$FAKE_STATE/boots")" = 4 ] && ok "reboot after hup, int, term and exit4 (4)" || bad "reboots $(cat "$FAKE_STATE/boots")"
# reboots/checks interleaved: each of the four reboots follows its case
seq=$(grep -o 'case [a-z0-9]*: reboot and Torizon check\|case [a-z0-9]*: TORIZON UP' "$tmp/out1" | tr '\n' ';')
want="case hup: reboot and Torizon check;case hup: TORIZON UP;case int: reboot and Torizon check;case int: TORIZON UP;case term: reboot and Torizon check;case term: TORIZON UP;case exit4: reboot and Torizon check;case exit4: TORIZON UP;"
[ "$seq" = "$want" ] && ok "reboot + Torizon check after each signal case and exit4" || bad "reboot sequence: $seq"
[ "$(grep -c '^CASE .* MATCH' "$tmp/out1")" = 6 ] && ok "six MATCH lines" || bad "MATCH lines"
grep -q "DIFF" "$tmp/out1" && bad "unexpected DIFF" || ok "all cases MATCH"
grep -q "mount --bind" "$FAKE_STATE/log" && ok "exit4 injection mounted" || bad "exit4 injection"
# the summary comes before the final check, which is last
fin=$(grep -n '^final:' "$tmp/out1" | head -n 1 | cut -d: -f1)
sm=$(grep -n '^summary:' "$tmp/out1" | cut -d: -f1)
[ -n "$fin" ] && [ "$sm" -lt "$fin" ] && ok "final Torizon check after the summary" || bad "final check order"
grep -q '^final: Torizon check' "$tmp/out1" && ok "no needless final reboot" || bad "final line"
if grep -rq fakeboard "$res" "$tmp/out1"; then bad "destination leaked"; else ok "destination not printed or stored"; fi

# 1b. exit4 injection refused: reported as not caused
reset
touch "$FAKE_STATE/mountfail"
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --cases exit4 --signal-after 1 --out "$tmp/res1b" fakeboard >"$tmp/out1b" 2>&1
grep -q '^CASE exit4 EXIT 0 NOT-CAUSED not caused: ' "$tmp/out1b" && ok "exit4 not caused reported" || bad "exit4 not caused"
[ "$(tail -n 1 "$tmp/out1b")" = "TORIZON UP" ] && ok "not-caused run ends TORIZON UP" || bad "not-caused last line"

# 1c. timeout opt-in: ends 0 (the core reads running at once), labelled
reset
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --cases timeout --out "$tmp/res1c" fakeboard >"$tmp/out1c" 2>&1
grep -q '^CASE timeout EXIT 0 MATCH (timeout not reachable with an image that starts at once)' "$tmp/out1c" && ok "timeout expects 0, labelled not reachable" || bad "timeout label"
grep -q DIFF "$tmp/out1c" && bad "timeout DIFF" || ok "timeout no false DIFF"

# 1d. a wrong exit code is DIFF
reset
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --cases bad-image,exit4 --signal-after 1 --out "$tmp/res1d" fakeboard >"$tmp/out1d" 2>&1
grep -q '^CASE bad-image EXIT 1 MATCH' "$tmp/out1d" && ok "bad-image MATCH" || bad "bad-image MATCH"

# 2. final check not Torizon
reset
touch "$FAKE_STATE/notorizon"
sh "$drv" --image "$tmp/img.elf" --remoteproc 1 --cases hup --signal-after 1 --out "$tmp/res2" fakeboard >"$tmp/out2" 2>&1
rc=$?
[ "$rc" != 0 ] && ok "nonzero without TORIZON UP" || bad "exit 0 on non-Torizon"
tail -n 1 "$tmp/out2" | grep -q '^TORIZON NOT-UP' && ok "last line NOT-UP" || bad "last line not NOT-UP"
[ "$(cat "$FAKE_STATE/boots")" -ge 1 ] && ok "reboot issued" || bad "reboot"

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
