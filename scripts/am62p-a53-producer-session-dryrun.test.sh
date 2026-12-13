#!/bin/sh
# Host rehearsal of am62p-a53-producer-session.sh against a fake ssh/scp. No
# device, no network; everything lives in a mktemp directory below $TMPDIR.
# usage: sh scripts/am62p-a53-producer-session-dryrun.test.sh
here=$(cd "$(dirname "$0")" && pwd)
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "TMPDIR must name a directory" >&2; exit 2; }
tmp=$(mktemp -d "$base/a53session-dryrun.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir "$tmp/bin" "$tmp/state" "$tmp/state/remote"
# Fake ssh: logs the remote command, answers the Torizon check, emulates the
# run/producer completion files and the reboot.
cat >"$tmp/bin/ssh" <<'SH'
#!/bin/sh
S=$FAKE_STATE
a="$*"
lg() { echo "SSH $a" >>"$S/cmds"; }
case $a in
*"systemctl reboot"*)
	lg; echo "REBOOT" >>"$S/events"; echo 2 >"$S/boots"; : >"$S/lag"; exit 255 ;;
*"( sudo -n sh "*) lg; echo "RUNBG" >>"$S/events"; touch "$S/remote/run.exit"; exit 0 ;;
*"/producer'"*"producer.exit"*) lg; echo "PRODUCER" >>"$S/events"; exit "${FAKE_PRC:-0}" ;;
*"[ -f "*run.exit*) lg; [ -f "$S/remote/run.exit" ] && exit 0; exit 1 ;;
*"[ -e "*run.out*) lg; [ -f "$S/remote/run.exit" ] && exit 0; exit 1 ;;
*"rm -rf"*"restore"*|*"restore"*"rm -rf"*) lg; echo "CLEANUP" >>"$S/events"; exit 0 ;;
*"mkdir -m 700"*) lg; echo "MKDIR" >>"$S/events"; exit 0 ;;
*"chmod 755"*) lg; exit 0 ;;
esac
boots=$(cat "$S/boots")
echo CHECK >>"$S/events"
if [ -f "$S/lag" ]; then
	n=$(( $(cat "$S/lagn") + 1 )); echo $n >"$S/lagn"
	[ "$n" -le "${FAKE_LAGS:-1}" ] && boots=1 || rm -f "$S/lag"
fi
printf 'OS_ID torizon\nOS_NAME Torizon OS\nBOOT_ID boot-%s\nSYSTEMD running\n' "$boots"
echo "REMOTEPROC remoteproc0 name m4f state running firmware x.elf"
echo END
SH
cat >"$tmp/bin/scp" <<'SH'
#!/bin/sh
S=$FAKE_STATE
src= dst=
for x; do case $x in -q|-o|BatchMode=yes) ;; *) if [ -z "$src" ]; then src=$x; else dst=$x; fi ;; esac; done
case $src in *:*) echo "SCP-GET ${src#*:}" >>"$S/cmds" ;; esac
case $dst in *:*) echo "SCP-PUT ${dst#*:}" >>"$S/cmds" ;; esac
case $src in
*:*) f=${src#*:}; f=${f##*/}
	case $f in
	run.exit) echo 0 >"$dst" ;;
	run.log) echo "RESULT PASS" >"$dst" ;;
	run.out) echo "running" >"$dst" ;;
	producer.out) echo "producer done" >"$dst" ;;
	*) exit 1 ;;
	esac ;;
*) echo COPY >>"$S/events" ;;
esac
SH
chmod +x "$tmp/bin/ssh" "$tmp/bin/scp"
PATH=$tmp/bin:$PATH; export PATH
FAKE_STATE=$tmp/state; export FAKE_STATE
SESSION_SLEEP=0 SESSION_POLLS=4; export SESSION_SLEEP SESSION_POLLS
AM62P_SSH=board-under-test; export AM62P_SSH
echo 1 >"$tmp/state/boots"; echo 0 >"$tmp/state/lagn"; : >"$tmp/state/events"; : >"$tmp/state/cmds"
echo img >"$tmp/img.elf"; echo prod >"$tmp/prod"; echo "stop x" >"$tmp/stop"

fail=0
ck() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: got '$2' want '$3'"; fail=1; fi; }

# usage errors
sh "$here/am62p-a53-producer-session.sh" run >/dev/null 2>&1; ck "missing args exit" "$?" 2
(unset AM62P_SSH; sh "$here/am62p-a53-producer-session.sh" run "$tmp/img.elf" "$tmp/prod" >/dev/null 2>&1); ck "no AM62P_SSH exit" "$?" 2
AM62P_SESSION_DIR=/var/x sh "$here/am62p-a53-producer-session.sh" restore >/dev/null 2>&1; ck "dir outside /tmp refused" "$?" 2
sh "$here/am62p-a53-producer-session.sh" run "$tmp/img.elf" "$tmp/prod" 0x1 >/dev/null 2>&1; ck "args without -- refused" "$?" 2
ck "usage errors ran no command" "$(wc -l <"$tmp/state/cmds" | tr -d ' ')" 0

# run
outdir=$tmp/out
o=$(sh "$here/am62p-a53-producer-session.sh" run --delay 0 --out "$outdir" --stopfile "$tmp/stop" "$tmp/img.elf" "$tmp/prod" -- 0x1234 "two words" --n 5 2>&1); rc=$?
ck "run exit" "$rc" 0
ck "run exit printed" "$(printf '%s\n' "$o" | grep -c '^RUN-EXIT 0$')" 1
ck "producer exit printed" "$(printf '%s\n' "$o" | grep -c '^PRODUCER-EXIT 0$')" 1
ck "event order" "$(grep -v CHECK "$tmp/state/events" | tr '\n' ' ')" "MKDIR COPY COPY COPY COPY RUNBG PRODUCER "
ck "log collected" "$(cat "$outdir/run.log")" "RESULT PASS"
ck "producer stdout collected" "$(cat "$outdir/producer.out")" "producer done"
grep -q "run-secs 60 --log '/tmp/am62p-a53-producer-session/run.log' '/tmp/am62p-a53-producer-session/img.elf' '0' '/tmp/am62p-a53-producer-session/stopfile'" "$tmp/state/cmds"; ck "run command" "$?" 0
grep -q "sudo -n '/tmp/am62p-a53-producer-session/producer' '0x1234' 'two words' '--n' '5' >" "$tmp/state/cmds"; ck "producer args verbatim" "$?" 0
grep -q "sudo -n sh '/tmp/am62p-a53-producer-session/am62p-r5f-run.sh'" "$tmp/state/cmds"; ck "run uses sudo -n" "$?" 0
ck "no reboot in run" "$(grep -c REBOOT "$tmp/state/events")" 0

# producer failure is reported
: >"$tmp/state/events"; rm -f "$tmp/state/remote/run.exit"
o=$(FAKE_PRC=3 sh "$here/am62p-a53-producer-session.sh" run --delay 0 --out "$tmp/out2" "$tmp/img.elf" "$tmp/prod" -- 1 2>&1); rc=$?
ck "producer failure exit" "$rc" 1
ck "producer failure printed" "$(printf '%s\n' "$o" | grep -c '^PRODUCER-EXIT 3$')" 1

# no address anywhere in output or collected files
ck "no dest in output" "$(printf '%s\n' "$o" | grep -c board-under-test)" 0
ck "no dest in files" "$(grep -rl board-under-test "$outdir" "$tmp/out2" | wc -l | tr -d ' ')" 0

# restore
: >"$tmp/state/events"
o=$(sh "$here/am62p-a53-producer-session.sh" restore 2>&1); rc=$?
ck "restore exit" "$rc" 0
ck "restore ends TORIZON UP" "$(printf '%s\n' "$o" | tail -n 1)" "TORIZON UP"
ck "restore order" "$(grep -v CHECK "$tmp/state/events" | tr '\n' ' ')" "CLEANUP REBOOT "
ck "restore waited through a stale boot" "$(grep -c CHECK "$tmp/state/events")" 3
grep -q "am62p-r5f-run.sh' restore '/tmp/am62p-r5f-run/state'" "$tmp/state/cmds"; ck "restore runs run-script restore" "$?" 0

# restore with Torizon never coming back
echo 1 >"$tmp/state/boots"; echo 0 >"$tmp/state/lagn"
o=$(FAKE_LAGS=99 sh "$here/am62p-a53-producer-session.sh" restore 2>&1); rc=$?
ck "restore timeout exit" "$rc" 1
ck "restore timeout no TORIZON UP" "$(printf '%s\n' "$o" | grep -c '^TORIZON UP$')" 0

# every command that touches the board stays under /tmp
bad=$(grep -E '^(SSH|SCP-)' "$tmp/state/cmds" |
	sed 's/board-under-test//g' |
	grep -oE "(^|[ '=:\"])/[A-Za-z0-9_./-]+" | sed "s/^[ '=:\"]//" |
	grep -vE '^/(tmp/|dev/null$)' | sort -u | tr '\n' ' ')
ck "no board path outside /tmp" "$bad" ""
# the read-only Torizon check is a separate script and is not logged by the fake ssh
cp "$tmp/state/cmds" "$tmp/state/own"
for w in drm udev seat dtb fw_setenv fw_printenv /boot /etc /sys /dev/mem; do
	ck "no $w in commands" "$(grep -c -- "$w" "$tmp/state/own")" 0
done
[ "$fail" = 0 ] && echo "ALL OK"
exit $fail
