#!/bin/sh
# Host test for display-guard.sh against the stub systemctl in
# testdata/display-guard/ (never a real systemctl). No systemd, no board.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/display-guard.sh
# State files must live under /tmp (board rule), so the test does too.
T=$(mktemp -d /tmp/display-guard-test.XXXXXX) || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

mkdir "$T/bin" "$T/state"
cp "$here/testdata/display-guard/systemctl" "$T/bin/systemctl"
chmod +x "$T/bin/systemctl"
PATH=$T/bin:$PATH
MOCK_DIR=$T/state
export MOCK_DIR
# Never look at the host's /etc/init.d: an empty directory unless a case
# below fills it.
mkdir "$T/initd"
DISPLAY_GUARD_INITDIR=$T/initd
export DISPLAY_GUARD_INITDIR

fails=0
# check DESCRIPTION CONDITION...: run the condition, count a failure.
check() {
	d=$1
	shift
	if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi
}
reset() {
	rm -f "$MOCK_DIR"/* "$T/sf"
	MOCK_NOSTART=
	MOCK_FAILSTOP=
	export MOCK_NOSTART MOCK_FAILSTOP
}
has() { printf '%s\n' "$1" | grep -qx "$2"; }
lacks() { ! has "$1" "$2"; }
eq() { [ "$1" = "$2" ]; }
is_empty() { [ ! -s "$1" ]; }
nonzero() { [ "$1" -ne 0 ]; }
state_is() { [ "$(cat "$MOCK_DIR/$1")" = "$2" ]; }
logged() { grep -qx "$1" "$MOCK_DIR/log" 2> /dev/null; }
not_logged() { ! logged "$1"; }

# 1. none active
reset
out=$(sh "$script" detect)
check "detect: none active prints nothing" eq "$out" ""
out=$(sh "$script" stop "$T/sf")
rc=$?
check "none: DISPLAY-GUARD none" eq "$out" "DISPLAY-GUARD none"
check "none: exit 0" eq $rc 0
check "none: empty state file written" is_empty "$T/sf"
out=$(sh "$script" restore "$T/sf")
rc=$?
check "none: restore of empty state is none" eq "$out" "DISPLAY-GUARD none"
check "none: restore exit 0" eq $rc 0

# 2. two active, one inactive: stop and restore
reset
echo active > "$MOCK_DIR/u.gdm"
echo active > "$MOCK_DIR/u.weston"
echo inactive > "$MOCK_DIR/u.sddm"
out=$(sh "$script" detect)
check "detect: lists gdm" has "$out" gdm.service
check "detect: lists weston" has "$out" weston.service
check "detect: omits inactive sddm" lacks "$out" sddm.service
out=$(sh "$script" stop "$T/sf")
rc=$?
check "stop: exit 0" eq $rc 0
check "stop: gdm inactive" state_is u.gdm inactive
check "stop: weston inactive" state_is u.weston inactive
check "stop: state file records both" eq "$(sort "$T/sf" | tr '\n' ' ')" "gdm.service weston.service "
check "stop: inactive unit never stopped" not_logged "stop sddm.service"
out=$(sh "$script" restore "$T/sf")
rc=$?
check "restore: exit 0" eq $rc 0
check "restore: gdm line" has "$out" "DISPLAY-GUARD restored gdm.service active"
check "restore: weston line" has "$out" "DISPLAY-GUARD restored weston.service active"
check "restore: gdm active again" state_is u.gdm active
check "restore: weston confirmed with is-active weston" logged "is-active weston"
check "no enable/disable/mask or other verb used" test ! -f "$MOCK_DIR/bad"

# 2b. weston-graphical-session and seatd-weston: detected, compositor session
# stopped before the seat daemon, restored in reverse (seat daemon first)
reset
echo active > "$MOCK_DIR/u.weston-graphical-session"
echo active > "$MOCK_DIR/u.seatd-weston"
echo active > "$MOCK_DIR/u.weston"
out=$(sh "$script" detect)
check "detect: lists weston-graphical-session" has "$out" weston-graphical-session.service
check "detect: lists seatd-weston" has "$out" seatd-weston.service
out=$(sh "$script" stop "$T/sf")
rc=$?
check "units: stop exit 0" eq $rc 0
check "units: stopped lines" has "$out" "DISPLAY-GUARD stopped seatd-weston.service"
check "units: session inactive" state_is u.weston-graphical-session inactive
check "units: seatd inactive" state_is u.seatd-weston inactive
check "units: stop order session, weston, seatd" eq "$(tr '\n' ' ' < "$T/sf")" "weston-graphical-session.service weston.service seatd-weston.service "
check "units: log stops session before seatd" eq "$(grep '^stop ' "$MOCK_DIR/log" | tr '\n' ' ')" "stop weston-graphical-session.service stop weston.service stop seatd-weston.service "
rm -f "$MOCK_DIR/log"
out=$(sh "$script" restore "$T/sf")
rc=$?
check "units: restore exit 0" eq $rc 0
check "units: restore session line" has "$out" "DISPLAY-GUARD restored weston-graphical-session.service active"
check "units: restore seatd line" has "$out" "DISPLAY-GUARD restored seatd-weston.service active"
check "units: restore start order is reversed" eq "$(grep '^start ' "$MOCK_DIR/log" | tr '\n' ' ')" "start seatd-weston.service start weston.service start weston-graphical-session.service "
check "units: weston still confirmed with is-active weston" logged "is-active weston"
# only what was active: seatd alone active leaves the session alone
reset
echo active > "$MOCK_DIR/u.seatd-weston"
sh "$script" stop "$T/sf" > /dev/null
sh "$script" restore "$T/sf" > /dev/null
check "units: inactive session never started" not_logged "start weston-graphical-session.service"
check "units: seatd restored" state_is u.seatd-weston active

# 3. a restore that never comes back
reset
echo active > "$MOCK_DIR/u.lightdm"
echo active > "$MOCK_DIR/u.weston"
sh "$script" stop "$T/sf" > /dev/null
MOCK_NOSTART=lightdm
export MOCK_NOSTART
out=$(sh "$script" --wait 2 restore "$T/sf")
rc=$?
check "restore-failed: nonzero exit" nonzero $rc
check "restore-failed: line carries state" has "$out" "DISPLAY-GUARD restore-failed lightdm.service failed"
check "restore-failed: other unit still restored" has "$out" "DISPLAY-GUARD restored weston.service active"

# 4. missing and empty state file, bad usage
reset
out=$(sh "$script" restore "$T/nonexistent")
rc=$?
check "missing state file: no-state-file" eq "$out" "DISPLAY-GUARD no-state-file"
check "missing state file: exit 2" eq $rc 2
: > "$T/sf"
out=$(sh "$script" restore "$T/sf")
rc=$?
check "empty state file: none" eq "$out" "DISPLAY-GUARD none"
check "empty state file: exit 0" eq $rc 0
sh "$script" restore > /dev/null 2>&1
check "restore without STATEFILE fails" nonzero $?
sh "$script" --wait x detect > /dev/null 2>&1
check "non-numeric --wait fails" nonzero $?

# 5. run without --drm-master never touches a display unit
reset
echo active > "$MOCK_DIR/u.weston"
sh "$script" run "$T/sf" -- sh -c 'exit 3'
rc=$?
check "no --drm-master: command status passed through" eq $rc 3
check "no --drm-master: weston not stopped" state_is u.weston active
check "no --drm-master: no stop issued" not_logged "stop weston.service"
check "no --drm-master: no state file written" test ! -e "$T/sf"

# 6. run --drm-master: weston stopped during the command, started after
reset
echo active > "$MOCK_DIR/u.weston"
out=$(sh "$script" run --drm-master "$T/sf" -- sh -c 'cat "$MOCK_DIR/u.weston" > "$MOCK_DIR/during"')
rc=$?
check "run: exit 0" eq $rc 0
check "run: weston was inactive while the command ran" eq "$(cat "$MOCK_DIR/during")" inactive
check "run: weston active afterwards" state_is u.weston active
check "run: reports restored" has "$out" "DISPLAY-GUARD restored weston.service active"
check "run: confirmed with is-active weston" logged "is-active weston"

# 7. restore after a failing wrapped command
reset
echo active > "$MOCK_DIR/u.weston"
sh "$script" run --drm-master "$T/sf" -- sh -c 'exit 7' > /dev/null
rc=$?
check "failing command: its status is returned" eq $rc 7
check "failing command: weston active again" state_is u.weston active

# 8. restore after SIGTERM and SIGINT while the command runs
for sg in TERM INT; do
	reset
	echo active > "$MOCK_DIR/u.weston"
	# A background job of a non-interactive sh has SIGINT ignored, and `set -m`
	# (job control) needs a tty, which dash refuses without one. So exec the
	# guard from python3 with SIGINT back at its default.
	python3 -I -c 'import os, signal, sys
signal.signal(signal.SIGINT, signal.SIG_DFL)
os.execvp(sys.argv[1], sys.argv[1:])' sh "$script" run --drm-master "$T/sf" -- sleep 30 > "$T/out" 2>&1 &
	gp=$!
	i=0
	while [ ! -s "$T/sf" ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
	sleep 0.5
	check "SIG$sg: weston stopped while the command runs" state_is u.weston inactive
	kill -$sg $gp
	wait $gp
	rc=$?
	check "SIG$sg: weston active again" state_is u.weston active
	if [ $sg = TERM ]; then want=143; else want=130; fi
	check "SIG$sg: exit status 128+signal" eq $rc $want
	check "SIG$sg: restore reported" has "$(cat "$T/out")" "DISPLAY-GUARD restored weston.service active"
done

# 9. weston that does not come back fails loudly
reset
echo active > "$MOCK_DIR/u.weston"
MOCK_NOSTART=weston
export MOCK_NOSTART
sh "$script" --wait 1 run --drm-master "$T/sf" -- true > "$T/out" 2> "$T/err"
rc=$?
check "no-restart: exit 70 though the command succeeded" eq $rc 70
check "no-restart: restore-failed on stdout" has "$(cat "$T/out")" "DISPLAY-GUARD restore-failed weston.service failed"
check "no-restart: loud message on stderr" grep -q FAILED "$T/err"

# 10. a failed stop still restores, and the command does not run
reset
echo active > "$MOCK_DIR/u.weston"
MOCK_FAILSTOP=1
export MOCK_FAILSTOP
sh "$script" run --drm-master "$T/sf" -- touch "$MOCK_DIR/ran" > /dev/null
rc=$?
check "stop failure: nonzero exit" nonzero $rc
check "stop failure: command did not run" test ! -e "$MOCK_DIR/ran"
check "stop failure: weston still active" state_is u.weston active
check "stop failure: restore attempted" logged "start weston.service"

# 11. state files outside /tmp are refused; nothing is written there
reset
echo active > "$MOCK_DIR/u.weston"
for p in /var/tmp/dg-state /tmp/../var/tmp/dg-state relative-state; do
	sh "$script" stop "$p" > /dev/null 2>&1
	check "path $p refused by stop" nonzero $?
	sh "$script" run --drm-master "$p" -- true > /dev/null 2>&1
	check "path $p refused by run" nonzero $?
done
check "refused paths: weston never stopped" state_is u.weston active
check "refused paths: nothing written" test ! -e /var/tmp/dg-state
check "refused paths: no relative file" test ! -e relative-state

# starts UNIT: how many times `systemctl start UNIT` was issued.
starts() { grep -cx "start $1" "$MOCK_DIR/log" 2> /dev/null; }
# wait_for FILE-TEST...: poll up to 5 s for a condition.
wait_for() {
	i=0
	while ! "$@" && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
}

# 13. a failing guarded command: the EXIT trap restores, its status is kept
reset
echo active > "$MOCK_DIR/u.weston"
out=$(sh "$script" run --drm-master "$T/sf" -- sh -c 'exit 42')
rc=$?
check "trap/failure: exit status 42 kept" eq $rc 42
check "trap/failure: weston active again" state_is u.weston active
check "trap/failure: restore reported" has "$out" "DISPLAY-GUARD restored weston.service active"
check "trap/failure: confirmed with is-active weston" logged "is-active weston"
check "trap/failure: started exactly once" eq "$(starts weston.service)" 1

# 14. the guarded command itself is killed with TERM (not the helper)
reset
echo active > "$MOCK_DIR/u.weston"
sh "$script" run --drm-master "$T/sf" -- \
	sh -c 'echo $$ > "$MOCK_DIR/cpid"; exec sleep 30' > "$T/out" 2>&1 &
gp=$!
wait_for test -s "$MOCK_DIR/cpid"
check "child TERM: weston stopped while the command runs" state_is u.weston inactive
kill -TERM "$(cat "$MOCK_DIR/cpid")"
wait $gp
rc=$?
check "child TERM: exit status 143 (128+TERM)" eq $rc 143
check "child TERM: weston active again" state_is u.weston active
check "child TERM: restore reported" has "$(cat "$T/out")" "DISPLAY-GUARD restored weston.service active"
check "child TERM: started exactly once" eq "$(starts weston.service)" 1

# 15. no double restart: more signals while the restore is under way, then
# the EXIT trap, still give one start per unit. A wrapper slows `start` so
# the second and third signals land inside the restore.
reset
echo active > "$MOCK_DIR/u.weston"
echo active > "$MOCK_DIR/u.gdm"
mkdir -p "$T/slowbin"
cat > "$T/slowbin/systemctl" << EOF
#!/bin/sh
[ "\$1" = start ] && { : > "\$MOCK_DIR/starting"; sleep 1; }
exec "$T/bin/systemctl" "\$@"
EOF
chmod +x "$T/slowbin/systemctl"
PATH=$T/slowbin:$PATH python3 -I -c 'import os, signal, sys
signal.signal(signal.SIGINT, signal.SIG_DFL)
os.execvp(sys.argv[1], sys.argv[1:])' sh "$script" run --drm-master "$T/sf" -- sleep 30 > "$T/out" 2>&1 &
gp=$!
wait_for grep -qsx 'stop weston.service' "$MOCK_DIR/log"
sleep 0.3
kill -TERM $gp
wait_for test -e "$MOCK_DIR/starting"
kill -TERM $gp 2> /dev/null
kill -INT $gp 2> /dev/null
wait $gp
rc=$?
check "repeat signals: exit status 143 from the first TERM" eq $rc 143
check "repeat signals: weston started exactly once" eq "$(starts weston.service)" 1
check "repeat signals: gdm started exactly once" eq "$(starts gdm.service)" 1
check "repeat signals: weston active again" state_is u.weston active
check "repeat signals: gdm active again" state_is u.gdm active
check "repeat signals: one restored line per unit" eq "$(grep -c '^DISPLAY-GUARD restored' "$T/out")" 2
# The plain success path must not restart twice either (finish + EXIT trap).
reset
echo active > "$MOCK_DIR/u.weston"
sh "$script" run --drm-master "$T/sf" -- true > /dev/null
check "success path: weston started exactly once" eq "$(starts weston.service)" 1

# 16. no systemctl on PATH: an explicit no-systemd record, never "none"
reset
mkdir -p "$T/nobin"
for c in cat sleep; do ln -sf "$(command -v $c)" "$T/nobin/$c"; done
nosys="PATH=$T/nobin"
NS="DISPLAY-GUARD no-systemd: units not managed"
out=$(env "$nosys" /bin/sh "$script" stop "$T/sf" 2>&1)
rc=$?
check "no-systemd: stop prints the explicit line" eq "$out" "$NS"
check "no-systemd: stop exit 0" eq $rc 0
check "no-systemd: stop writes an empty state file" is_empty "$T/sf"
check "no-systemd: stop is not the none form" lacks "$out" "DISPLAY-GUARD none"
out=$(env "$nosys" /bin/sh "$script" restore "$T/sf" 2>&1)
rc=$?
check "no-systemd: restore prints the explicit line" eq "$out" "$NS"
check "no-systemd: restore exit 0" eq $rc 0
check "no-systemd: restore is not the none form" lacks "$out" "DISPLAY-GUARD none"
check "no-systemd: restore is not restore-failed" test -z "$(printf '%s\n' "$out" | grep restore-failed)"
out=$(env "$nosys" /bin/sh "$script" restore "$T/nonexistent" 2>&1)
check "no-systemd: restore without state file still explicit" eq "$out" "$NS"
out=$(env "$nosys" /bin/sh "$script" detect 2>&1)
check "no-systemd: detect prints nothing" eq "$out" ""
out=$(env "$nosys" /bin/sh "$script" run --drm-master "$T/sf" -- true 2>&1)
rc=$?
check "no-systemd: run --drm-master passes the command status" eq $rc 0
check "no-systemd: run reports the explicit line" has "$out" "$NS"

# 17. no systemd, SysV init script S49weston (Forlinx Buildroot image):
# detected through pidof, stopped with "S49weston stop", restored with
# "S49weston start" and confirmed running.
reset
mkdir -p "$T/initbin"
for c in cat sleep grep rm; do ln -sf "$(command -v $c)" "$T/initbin/$c"; done
cat > "$T/initbin/pidof" << 'EOF2'
#!/bin/sh
# stub pidof: a process "runs" while $MOCK_DIR/p.NAME exists
echo "pidof $*" >> "$MOCK_DIR/log"
[ -f "$MOCK_DIR/p.$1" ] && echo 4242
EOF2
cat > "$T/initd/S49weston" << 'EOF2'
#!/bin/sh
# stub init script: logs its verb, starts or kills the mock weston
echo "init $1" >> "$MOCK_DIR/log"
case $1 in
stop) [ "${MOCK_FAILSTOP:-}" = 1 ] || rm -f "$MOCK_DIR/p.weston" ;;
start) case " $MOCK_NOSTART " in *" weston "*) ;; *) : > "$MOCK_DIR/p.weston" ;; esac ;;
esac
exit 0
EOF2
chmod +x "$T/initbin/pidof" "$T/initd/S49weston"
initp="PATH=$T/initbin"
: > "$MOCK_DIR/p.weston"
out=$(env "$initp" /bin/sh "$script" detect 2>&1)
check "init: detect lists init.d/S49weston" eq "$out" "init.d/S49weston"
out=$(env "$initp" /bin/sh "$script" stop "$T/sf" 2>&1)
rc=$?
check "init: stop exit 0" eq $rc 0
check "init: stopped line" eq "$out" "DISPLAY-GUARD stopped init.d/S49weston"
check "init: state file records it" eq "$(cat "$T/sf")" "init.d/S49weston"
check "init: weston gone after stop" test ! -e "$MOCK_DIR/p.weston"
check "init: stop through the init script" logged "init stop"
out=$(env "$initp" /bin/sh "$script" restore "$T/sf" 2>&1)
rc=$?
check "init: restore exit 0" eq $rc 0
check "init: restored line" eq "$out" "DISPLAY-GUARD restored init.d/S49weston active"
check "init: weston running again" test -e "$MOCK_DIR/p.weston"
check "init: started exactly once" eq "$(grep -cx 'init start' "$MOCK_DIR/log")" 1
# weston not running: nothing to stop, still the explicit no-systemd line
reset
out=$(env "$initp" /bin/sh "$script" stop "$T/sf" 2>&1)
check "init: weston not running gives no-systemd" eq "$out" "$NS"
check "init: and an empty state file" is_empty "$T/sf"
check "init: init script never called" not_logged "init stop"
# weston that does not come back
reset
: > "$MOCK_DIR/p.weston"
env "$initp" /bin/sh "$script" stop "$T/sf" > /dev/null 2>&1
out=$(env "$initp" MOCK_NOSTART=weston /bin/sh "$script" --wait 1 restore "$T/sf" 2>&1)
rc=$?
check "init: no restart is exit 1" eq $rc 1
check "init: restore-failed line" eq "$out" "DISPLAY-GUARD restore-failed init.d/S49weston inactive"
# weston that does not stop: stop-failed, still recorded for restore
reset
: > "$MOCK_DIR/p.weston"
out=$(env "$initp" MOCK_FAILSTOP=1 /bin/sh "$script" --wait 1 stop "$T/sf" 2>&1)
rc=$?
check "init: stop failure is exit 1" eq $rc 1
check "init: stop-failed line" eq "$out" "DISPLAY-GUARD stop-failed init.d/S49weston"
check "init: failed stop still recorded" eq "$(cat "$T/sf")" "init.d/S49weston"
# run --drm-master: weston down while the command runs, back afterwards
reset
: > "$MOCK_DIR/p.weston"
out=$(env "$initp" /bin/sh "$script" run --drm-master "$T/sf" -- /bin/sh -c 'test -e "$MOCK_DIR/p.weston" && echo up || echo down > "$MOCK_DIR/during"' 2>&1)
rc=$?
check "init run: exit 0" eq $rc 0
check "init run: weston down during the command" eq "$(cat "$MOCK_DIR/during" 2>/dev/null)" down
check "init run: weston running afterwards" test -e "$MOCK_DIR/p.weston"
check "init run: restored line" has "$out" "DISPLAY-GUARD restored init.d/S49weston active"
# an executable init script that is not listed is never run
reset
cp "$T/initd/S49weston" "$T/initd/S50other"
: > "$MOCK_DIR/p.other"
out=$(env "$initp" /bin/sh "$script" detect 2>&1)
check "init: unlisted init script not detected" eq "$out" ""
rm -f "$T/initd/S50other"

# 18. restore never runs what a state file names unless it is listed: a
# state file under /tmp can be written by anyone, so an unlisted executable
# init script, a name with "..", or an unlisted systemd unit is ignored.
reset
cat > "$T/evil" << 'EOF2'
#!/bin/sh
: > "$MOCK_DIR/evil-ran"
EOF2
chmod +x "$T/evil"
cat > "$T/initd/S50other" << 'EOF2'
#!/bin/sh
: > "$MOCK_DIR/other-ran"
EOF2
chmod +x "$T/initd/S50other"
printf '%s\n' init.d/S50other "init.d/../${T#/tmp/}/evil" "init.d/../../..$T/evil" > "$T/sf"
out=$(env "$initp" /bin/sh "$script" --wait 1 restore "$T/sf" 2> "$T/err")
rc=$?
check "unlisted init: unlisted executable script not run" test ! -e "$MOCK_DIR/other-ran"
check "unlisted init: path with .. not run" test ! -e "$MOCK_DIR/evil-ran"
check "unlisted init: listed one not started either" not_logged "init start"
check "unlisted init: nothing restored, none line" eq "$out" "DISPLAY-GUARD no-systemd: units not managed"
check "unlisted init: exit 0" eq $rc 0
# a listed entry beside unlisted ones: only the listed one is started
reset
printf '%s\n' init.d/S50other init.d/S49weston > "$T/sf"
out=$(env "$initp" /bin/sh "$script" restore "$T/sf" 2> "$T/err")
rc=$?
check "mixed init: unlisted script not run" test ! -e "$MOCK_DIR/other-ran"
check "mixed init: listed script restored" eq "$out" "DISPLAY-GUARD restored init.d/S49weston active"
check "mixed init: exit 0" eq $rc 0
check "mixed init: unlisted entry reported" has "$(cat "$T/err")" "display-guard: ignoring unlisted entry init.d/S50other"
# with systemd: same rule, the init.d/ entry and an unlisted unit are skipped
reset
printf '%s\n' init.d/S50other evil.service weston.service > "$T/sf"
out=$(sh "$script" restore "$T/sf" 2> "$T/err")
rc=$?
check "unlisted unit: unlisted unit never started" not_logged "start evil.service"
check "unlisted unit: init script not run" test ! -e "$MOCK_DIR/other-ran"
check "unlisted unit: listed unit restored" eq "$out" "DISPLAY-GUARD restored weston.service active"
check "unlisted unit: exit 0" eq $rc 0
rm -f "$T/initd/S50other" "$T/evil"

# 12. only is-active/stop/start were used; the script has no forbidden command
check "no other systemctl verb in any run" test ! -f "$MOCK_DIR/bad"
check "script has no forbidden commands or hosts" test -z "$(grep -vE '^[[:space:]]*#' "$script" | grep -E 'fw_setenv|saveenv|mmcblk|apt-get|dpkg|opkg|ssh|@[a-z]')"

if [ $fails -eq 0 ]; then
	echo "display-guard tests passed"
else
	echo "$fails failed"
	exit 1
fi
