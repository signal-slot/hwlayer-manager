#!/bin/sh
# Host test for imx95-m7-rproc.sh against a fake sysfs tree. No board access.
# A background loop turns writes to the fake "state" file into transitions.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/imx95-m7-rproc.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/rproc-test.XXXXXX") || exit 1
simpid=
trap '[ -n "$simpid" ] && kill "$simpid" 2>/dev/null; rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

ROOT=$T/root
RP=$ROOT/sys/class/remoteproc/remoteproc3
PARAM=$ROOT/sys/module/firmware_class/parameters/path
mkdir -p "$RP" "$ROOT/sys/module/firmware_class/parameters" "$T/fw" "$T/bin"
: > "$T/fw/m7.elf"
printf 'fake-m7\n' > "$RP/name"
printf 'dmesg 1\ndmesg 2\n' > "$T/dmesg.txt"
printf '#!/bin/sh\ncat "%s/dmesg.txt"\n' "$T" > "$T/bin/dmesg"
chmod +x "$T/bin/dmesg"
FIX=$here/testdata/imx95-m7-rproc
WESTON_FILE=$T/weston
export WESTON_FILE
echo active > "$WESTON_FILE"
# mktemp wrapper that logs its arguments (scratch must stay under the root)
REALMKTEMP=$(command -v mktemp)
printf '#!/bin/sh\necho "$*" >> "%s/mktemp.log"\nexec %s "$@"\n' "$T" "$REALMKTEMP" > "$T/bin/mktemp"
chmod +x "$T/bin/mktemp"

# mode: ok | fail (core crashes on start) | hang (never leaves "start")
sim() {
	while :; do
		s=$(cat "$RP/state")
		case $s in
		start)
			echo "fw=$(cat "$RP/firmware") path=$(cat "$PARAM")" > "$T/seen"
			case $(cat "$T/mode") in
			ok) echo running > "$RP/state"; echo "remoteproc3: m7 up" >> "$T/dmesg.txt" ;;
			fail) echo crashed > "$RP/state" ;;
			esac ;;
		stop) echo offline > "$RP/state" ;;
		esac
		sleep 0.05
	done
}
sim &
simpid=$!

fails=0
check() { # desc cmd...
	d=$1; shift
	if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi
}
has() { grep -q "$1" "$T/out"; }
reset() { # state mode
	printf '%s\n' "$1" > "$RP/state"
	printf '%s\n' "$2" > "$T/mode"
	printf 'orig.elf\n' > "$RP/firmware"
	printf '/lib/firmware\n' > "$PARAM"
	rm -f "$T/seen"
}
run() {
	ROOT=$ROOT RPROC_FW_ROOT=$T RPROC_POLL=0.05 RPROC_POLLS_PER_SEC=20 \
		SYSTEMCTL="sh $FIX/systemctl" PATH=$T/bin:$PATH \
		DMESG=$T/bin/dmesg sh "$script" --timeout 1 --run-secs 0 "$@" > "$T/out" 2>&1
	rcode=$?
}
rc_is() { [ "$rcode" -eq "$1" ]; }
restored() {
	[ "$(cat "$RP/firmware")" = orig.elf ] &&
		[ "$(cat "$PARAM")" = /lib/firmware ] &&
		[ "$(cat "$RP/state")" = offline ] &&
		has 'restored: core=ok firmware=ok firmware_class.path=ok'
}
untouched() { # state
	[ "$(cat "$RP/state")" = "$1" ] && [ "$(cat "$RP/firmware")" = orig.elf ] &&
		[ "$(cat "$PARAM")" = /lib/firmware ] && [ ! -e "$T/seen" ]
}

# 1. normal load/stop, selected by index; log file captured
reset offline ok
printf 'hello from m7\n' > "$T/rpmsg.log"
run --log "$T/rpmsg.log" "$T/fw/m7.elf" 3
check "normal: exit 0" rc_is 0
check "normal: fw and path set at start" grep -q "fw=m7.elf path=$T/fw" "$T/seen"
check "normal: dmesg since start only" sh -c "grep -q 'dmesg: remoteproc3: m7 up' $T/out && ! grep -q 'dmesg: dmesg 1' $T/out"
check "normal: log captured" has 'log: hello from m7'
check "normal: restored" restored

# 2. selection by name
reset offline ok
run "$T/fw/m7.elf" fake-m7
check "by name: exit 0" rc_is 0
check "by name: restored" restored

# 3. failed start (core crashes)
reset offline fail
run "$T/fw/m7.elf" 3
check "failed start: exit 1" rc_is 1
check "failed start: restored" restored

# 4. start never completes (timeout)
reset offline hang
run "$T/fw/m7.elf" 3
check "timeout: exit 1" rc_is 1
check "timeout: restored" restored

# 5. refusal when already running: nothing changed
reset running ok
run "$T/fw/m7.elf" 3
check "running: refused (3)" rc_is 3
check "running: untouched" untouched running

# 6. --force-stop when running
reset running ok
run --force-stop "$T/fw/m7.elf" 3
check "force-stop: exit 0" rc_is 0
check "force-stop: recorded state" has 'before: state=running'
check "force-stop: restored" restored

# 7. input validation changes nothing
reset offline ok
run /etc/passwd 3
check "path outside root rejected" rc_is 2
run "$T/fw/../fw/m7.elf" 3
check ".. rejected" rc_is 2
run "$T/fw/nope.elf" 3
check "missing ELF rejected" rc_is 2
run "$T/fw/m7.elf" 9
check "unknown remoteproc rejected" rc_is 2
check "validation: nothing changed" untouched offline

# 8. start / stop subcommands (SYSFS_ROOT, fake systemctl)
SD=$T/state
sub() { # args...
	SYSFS_ROOT=$ROOT/sys SYSTEMCTL="sh $FIX/systemctl" M7_STATE_DIR=$SD \
		RPROC_FW_ROOT=$T RPROC_POLL=0.05 RPROC_POLLS_PER_SEC=20 M7_TIMEOUT=1 \
		sh "$script" "$@" > "$T/out" 2>&1
	rcode=$?
}
sub_restored() {
	[ "$(cat "$RP/firmware")" = orig.elf ] && [ "$(cat "$PARAM")" = /lib/firmware ] &&
		[ "$(cat "$RP/state")" = offline ] && [ ! -e "$SD/state" ] && [ ! -e "$SD/fw" ]
}
seen_is() { [ "$(cat "$T/seen")" = "fw=m7.elf path=$SD/fw" ]; }
fresh() { rm -rf "$SD"; reset offline ok; echo active > "$T/weston"; }

fresh
sub start "$T/fw/m7.elf"
check "sub start: exit 0" rc_is 0
check "sub start: sees firmware and path" seen_is
check "sub start: image copied" test -f "$SD/fw/m7.elf"
check "sub start: running" test "$(cat "$RP/state")" = running
check "sub start: state file" grep -q '^orig_path=/lib/firmware$' "$SD/state"
sub stop
check "sub stop: exit 0" rc_is 0
check "sub stop: restored firmware, path, state" sub_restored
check "sub stop: verdict lines" has 'OK firmware-class-path-restored'
check "sub stop: firmware verdict" has 'OK firmware-restored'
check "sub stop: weston verdict" has 'OK weston-active'

fresh
sub start "$T/fw/m7.elf"
echo inactive > "$T/weston"
: > "$T/weston.stuck"
sub stop
rm -f "$T/weston.stuck"
check "sub stop: weston down is FAIL (1)" rc_is 1
check "sub stop: FAIL weston line" has 'FAIL weston-active'
check "sub stop: still restored" test "$(cat "$PARAM")" = /lib/firmware

fresh
printf 'm33-core\n' > "$RP/name"
sub start "$T/fw/m7.elf"
check "sub start: no M7 remoteproc (3)" rc_is 3
check "sub start: no M7 changed nothing" untouched offline
printf 'fake-m7\n' > "$RP/name"

fresh
printf 'running\n' > "$RP/state"
sub start "$T/fw/m7.elf"
check "sub start: already running (4)" rc_is 4
check "sub start: running untouched" untouched running

fresh
sub start "$T/fw/m7.elf"
sub start "$T/fw/m7.elf"
check "sub start: twice refused (5)" rc_is 5
sub stop

fresh
sub stop
check "sub stop: without start (1)" rc_is 1

fresh
sub start /etc/passwd
check "sub start: image outside root (2)" rc_is 2
sub start "$T/fw/../fw/m7.elf"
check "sub start: .. rejected (2)" rc_is 2
SD=/var/tmp/outside-state
sub start "$T/fw/m7.elf"
check "sub start: state dir outside root (2)" rc_is 2
check "sub start: nothing created outside" test ! -e "$SD"
SD=$T/state

fresh
printf 'fail\n' > "$T/mode"
sub start "$T/fw/m7.elf"
check "sub start: crash exits 1" rc_is 1
check "sub start: crash rolled back" sub_restored

# --- board-rule cases (one per fix) ----------------------------------------
# R1. forbidden targets are refused before anything changes
for bad in /dev/mmcblk0boot0 fw_setenv saveenv update_uboot; do
	reset offline ok
	run "$T/fw/$bad" 3
	check "R1 one-shot refuses $bad (2)" rc_is 2
	check "R1 $bad: nothing changed" untouched offline
done
reset offline ok
mkdir -p "$T/fw/mmcblk0boot1"
: > "$T/fw/mmcblk0boot1/m7.elf"
run "$T/fw/mmcblk0boot1/m7.elf" 3
check "R1 boot-partition path refused (2)" rc_is 2
run --log /dev/mmcblk0boot0 "$T/fw/m7.elf" 3
check "R1 boot-partition --log refused (2)" rc_is 2
check "R1 refusal text" has 'forbidden target'
SD=$T/state-mmcblk0boot0
fresh
sub start "$T/fw/m7.elf"
check "R1 sub start: forbidden state dir refused (2)" rc_is 2
check "R1 sub start: nothing created" test ! -e "$SD"
SD=$T/state

# R2. scratch dir of the one-shot mode is under the root, not TMPDIR
reset offline ok
rm -f "$T/mktemp.log"
TMPDIR=/var/tmp run "$T/fw/m7.elf" 3
check "R2 mktemp template under root" grep -q "^-d $T/imx95-m7-rproc" "$T/mktemp.log"
check "R2 no scratch left" sh -c "! ls -d $T/imx95-m7-rproc.* 2>/dev/null | grep -q ."

# R3. one-shot: signal during the run still stops the core and restores
reset offline ok
ROOT=$ROOT RPROC_FW_ROOT=$T RPROC_POLL=0.05 RPROC_POLLS_PER_SEC=20 SYSTEMCTL="sh $FIX/systemctl" \
	DMESG=$T/bin/dmesg sh "$script" --timeout 1 --run-secs 30 "$T/fw/m7.elf" 3 > "$T/out" 2>&1 &
pid=$!
n=0
while ! has '^running' && [ $n -lt 100 ]; do sleep 0.05; n=$((n + 1)); done
kill -TERM "$pid"
wait "$pid"
rcode=$?
check "R3 TERM: exit 143" rc_is 143
check "R3 TERM: restored" restored

# R4. one-shot: Weston stopped meanwhile is started again and checked
reset offline ok
echo active > "$WESTON_FILE"
rm -f "$WESTON_FILE.calls" "$WESTON_FILE.stuck"
printf '#!/bin/sh\necho inactive > "%s"\nexec cat /dev/null\n' "$WESTON_FILE" > "$T/bin/dmesg"
run "$T/fw/m7.elf" 3
check "R4 weston started again" grep -q '^start weston' "$WESTON_FILE.calls"
check "R4 weston active at the end" test "$(cat "$WESTON_FILE")" = active
check "R4 exit 0, restored" sh -c "[ $rcode -eq 0 ]" 
check "R4 reports OK weston-active" has 'OK weston-active'
# ... and failing to restore it is an error (4)
reset offline ok
echo active > "$WESTON_FILE"
: > "$WESTON_FILE.stuck"
run "$T/fw/m7.elf" 3
check "R4 weston stuck: exit 4" rc_is 4
check "R4 weston stuck: FAIL line" has 'FAIL weston-active'
check "R4 weston stuck: core still restored" test "$(cat "$PARAM")" = /lib/firmware
rm -f "$WESTON_FILE.stuck"
printf '#!/bin/sh\ncat "%s/dmesg.txt"\n' "$T" > "$T/bin/dmesg"
echo active > "$WESTON_FILE"

# R5. sub stop: Weston down is started again when it was active before
fresh
sub start "$T/fw/m7.elf"
echo inactive > "$WESTON_FILE"
rm -f "$WESTON_FILE.calls"
sub stop
check "R5 sub stop: weston started again" grep -q '^start weston' "$WESTON_FILE.calls"
check "R5 sub stop: exit 0" rc_is 0
check "R5 sub stop: OK weston line" has 'OK weston-active'
# a Weston that was already down before start is not started by us
fresh
echo inactive > "$WESTON_FILE"
sub start "$T/fw/m7.elf"
rm -f "$WESTON_FILE.calls"
sub stop
check "R5 weston down before: not started" sh -c "! grep -q '^start' $WESTON_FILE.calls"
echo active > "$WESTON_FILE"

# R6. sub start: signal during start rolls everything back
fresh
printf 'hang\n' > "$T/mode"
SYSFS_ROOT=$ROOT/sys SYSTEMCTL="sh $FIX/systemctl" M7_STATE_DIR=$SD RPROC_FW_ROOT=$T \
	RPROC_POLL=0.05 RPROC_POLLS_PER_SEC=20 M7_TIMEOUT=30 sh "$script" start "$T/fw/m7.elf" > "$T/out" 2>&1 &
pid=$!
n=0
while [ ! -e "$T/seen" ] && [ $n -lt 100 ]; do sleep 0.05; n=$((n + 1)); done
kill -TERM "$pid"
wait "$pid"
rcode=$?
check "R6 TERM during start: exit 1" rc_is 1
check "R6 TERM during start: rolled back" sub_restored
check "R6 rollback message" has 'rolling back'

# R7. sub stop refuses a state file that points outside the remoteproc class
fresh
sub start "$T/fw/m7.elf"
sed "s|^rproc=.*|rproc=$T/evil|" "$SD/state" > "$SD/state.new" && mv "$SD/state.new" "$SD/state"
mkdir -p "$T/evil"
echo running > "$T/evil/state"
sub stop
check "R7 tampered rproc: exit 1" rc_is 1
check "R7 tampered rproc: file outside untouched" test "$(cat "$T/evil/state")" = running
sed "s|^rproc=.*|rproc=$RP|" "$SD/state" > "$SD/state.new" && mv "$SD/state.new" "$SD/state"
sub stop
check "R7 real rproc: cleaned up" sub_restored

# R8. state dir that is a symlink is refused
fresh
mkdir -p "$T/real-state"
ln -s "$T/real-state" "$SD"
sub start "$T/fw/m7.elf"
check "R8 symlinked state dir: exit 2" rc_is 2
check "R8 nothing changed" untouched offline
rm -f "$SD"

# R9. no board address, user or forbidden command is hard-coded or run
check "R9 no user@host or IPv4 in script" sh -c "! grep -E '[A-Za-z0-9_]+@[A-Za-z0-9_.-]+|[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+' '$script'"
check "R9 forbidden names only in the guard" sh -c "[ \$(grep -E 'fw_setenv|saveenv|mmcblk0boot|update_uboot' '$script' | grep -vE '^#|case|\*fw_setenv' | wc -l) -eq 0 ]"
check "R9 no package manager" sh -c "! grep -E '(opkg|dnf|apt-get|pip) (install|add)' '$script'"

if [ "$fails" -eq 0 ]; then echo "all passed"; else echo "$fails failed"; exit 1; fi
