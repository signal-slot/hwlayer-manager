#!/bin/sh
# Host test: am62p-r5f-repeat-runs.sh against fake ssh and scp (PATH, below
# $TMPDIR). No device is contacted; the host name is the placeholder 'board'.
# usage: sh scripts/am62p-r5f-repeat-runs.test.sh
here=$(cd "$(dirname "$0")" && pwd)
drv=$here/am62p-r5f-repeat-runs.sh
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "TMPDIR must name a directory" >&2; exit 2; }
tmp=$(mktemp -d "$base/repeat-test.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir "$tmp/bin"
cat >"$tmp/bin/ssh" <<'SH'
#!/bin/sh
S=$FAKE_STATE
a="$*"
echo "$a" >>"$S/ssh.log"
boots=$(cat "$S/boots"); core=$(cat "$S/core")
case $a in
*"systemctl reboot"*)
	echo $((boots + 1)) >"$S/boots"; echo offline >"$S/core"; : >"$S/lag"
	rm -f "$S"/remote/*; exit 255 ;;
*"sudo -n sh /tmp/am62p-r5f-run.sh"*)
	echo running >"$S/core"
	echo "RESULT PASS"; exit "${FAKE_RUN_RC:-0}" ;;
*sha256sum*)
	for f in $a; do case $f in /tmp/*) echo "$(sha256sum "$S/remote/${f#/tmp/}" | cut -d' ' -f1)  $f" ;; esac; done
	exit 0 ;;
esac
# right after a reboot the old system still answers once (same boot id)
if [ -f "$S/lag" ]; then rm -f "$S/lag"; boots=$((boots - 1)); fi
os="Torizon OS"
[ "$boots" -ge "${FAKE_BAD_AFTER:-9999}" ] && os="Debian GNU/Linux"
printf 'OS_ID %s\nOS_NAME %s\nBOOT_ID boot-%s\nSYSTEMD running\n' "$os" "$os" "$boots"
echo "REMOTEPROC remoteproc1 name r5f state $core firmware fw"
echo END
SH
cat >"$tmp/bin/scp" <<'SH'
#!/bin/sh
# last two arguments: SRC DEST:PATH
for l; do :; done
src=
for x; do case $x in -*|BatchMode=yes) ;; *) [ -z "$src" ] && src=$x ;; esac; done
dst=${l#*:}
if [ -n "${FAKE_SCP_CORRUPT:-}" ]; then echo corrupt >"$FAKE_STATE/remote/${dst#/tmp/}"; exit 0; fi
cp "$src" "$FAKE_STATE/remote/${dst#/tmp/}"
SH
chmod +x "$tmp/bin/ssh" "$tmp/bin/scp"
PATH=$tmp/bin:$PATH; export PATH
TMPDIR=$tmp/tmpdir; export TMPDIR
mkdir "$TMPDIR"
REPEAT_SLEEP=0 REPEAT_POLLS=3; export REPEAT_SLEEP REPEAT_POLLS
echo imagebytes >"$tmp/img.elf"

fail=0
ck() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: got '$2' want '$3'"; fail=1; fi; }
# setup CORE-STATE: fresh fake board and empty results area
setup() {
	FAKE_STATE=$tmp/state; export FAKE_STATE
	rm -rf "$tmp/state" "$tmp/tmpdir"
	mkdir -p "$tmp/state/remote" "$tmp/tmpdir"
	echo 1 >"$tmp/state/boots"; echo "$1" >"$tmp/state/core"; : >"$tmp/state/ssh.log"
}
nreboot() { grep -c 'systemctl reboot' "$tmp/state/ssh.log"; }
resdir() { echo "$tmp"/tmpdir/am62p-repeat.*; }

# 1: core offline, 3 runs: no reboot before run 1; 2 between + 1 final
setup offline
out=$(AM62P_SSH_DEST=board sh "$drv" "$tmp/img.elf" 3 1 -- --run-secs 5 2>&1); rc=$?
ck "offline: exit" "$rc" 0
ck "offline: reboots" "$(nreboot)" 3
r=$(resdir)
ck "offline: exits" "$(cat "$r"/run-1.exit "$r"/run-3.exit | tr '\n' ' ')" "0 0 "
ck "offline: log content" "$(cat "$r/run-2.log")" "RESULT PASS"
ck "offline: run args" "$(grep -c 'run.sh --run-secs 5 /tmp/img.elf 1' "$tmp/state/ssh.log")" 3
ck "offline: verdict shown" "$(printf '%s\n' "$out" | grep -c '^TORIZON UP$')" 1
ck "no dest in output" "$(printf '%s\n' "$out" | grep -c board)" 0
ck "no dest in files" "$(grep -rl board "$r" | wc -l | tr -d ' ')" 0

# 1b: --board argument works too
setup offline
sh "$drv" --board board "$tmp/img.elf" 1 1 >/dev/null 2>&1; ck "--board: exit" "$?" 0

# 2: core running at start: reboot before run 1 too
setup running
AM62P_SSH_DEST=board sh "$drv" "$tmp/img.elf" 2 1 >/dev/null 2>&1; rc=$?
ck "running: exit" "$rc" 0
ck "running: reboots" "$(nreboot)" 3

# 3: run exit code is recorded, driver continues
setup offline
FAKE_RUN_RC=3 AM62P_SSH_DEST=board sh "$drv" "$tmp/img.elf" 2 1 >/dev/null 2>&1; rc=$?
ck "run rc 3: driver exit" "$rc" 0
ck "run rc 3: recorded" "$(cat "$(resdir)/run-2.exit")" 3

# 4: failing Torizon check at the end -> non-zero
setup offline
out=$(FAKE_BAD_AFTER=2 AM62P_SSH_DEST=board sh "$drv" "$tmp/img.elf" 1 1 2>&1); rc=$?
ck "bad final check: exit" "$rc" 1
ck "bad final check: message" "$(printf '%s\n' "$out" | grep -c 'NOT confirmed')" 1

# 5: sha mismatch -> 125, driver non-zero, run script not executed
setup offline
FAKE_SCP_CORRUPT=1 AM62P_SSH_DEST=board sh "$drv" "$tmp/img.elf" 1 1 >/dev/null 2>&1; rc=$?
ck "sha mismatch: exit" "$rc" 1
ck "sha mismatch: recorded" "$(cat "$(resdir)/run-1.exit")" 125
ck "sha mismatch: run.sh not run" "$(grep -c 'sudo -n sh' "$tmp/state/ssh.log")" 0

# 6: usage errors
setup offline
sh "$drv" "$tmp/img.elf" 1 1 >/dev/null 2>&1; ck "no board usage" "$?" 2
AM62P_SSH_DEST=board sh "$drv" "$tmp/img.elf" 0 1 >/dev/null 2>&1; ck "N=0 usage" "$?" 2
AM62P_SSH_DEST=board sh "$drv" "$tmp/img.elf" x 1 >/dev/null 2>&1; ck "N=x usage" "$?" 2
AM62P_SSH_DEST=board sh "$drv" "$tmp/none.elf" 1 1 >/dev/null 2>&1; ck "missing image" "$?" 2
exit $fail
