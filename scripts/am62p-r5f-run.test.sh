#!/bin/sh
# Host test for am62p-r5f-run.sh against a fake sysfs/debugfs tree, a fake
# systemctl and a fake docker. No board access. A background loop turns writes to the fake
# remoteproc "state" file into transitions and fills the fake trace buffer.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/am62p-r5f-run.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/am62p-r5f-test.XXXXXX") || exit 1
simpid=
trap '[ -n "$simpid" ] && kill "$simpid" 2>/dev/null; rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

ROOT=$T/root
RP=$ROOT/sys/class/remoteproc/remoteproc1
PARAM=$ROOT/sys/module/firmware_class/parameters/path
DRV=$ROOT/sys/bus/platform/drivers/display-drv
TR=$ROOT/sys/kernel/debug/remoteproc/remoteproc1/trace0
SD=$T/state
logf=$SD/log
img=$T/fw/r5f.elf
mkdir -p "$RP" "$ROOT/sys/module/firmware_class/parameters" "$DRV" \
	"$ROOT/sys/kernel/debug/remoteproc/remoteproc1" "$T/fw" "$T/bin" "$T/units" \
	"$T/ctrs"
: > "$img"
printf 'mcu-r5f0\n' > "$RP/name"
printf 'dmesg 1\ndmesg 2\n' > "$T/dmesg.txt"
printf '#!/bin/sh\ncat "%s/dmesg.txt"\n' "$T" > "$T/bin/dmesg"
cat > "$T/bin/systemctl" <<EOF
#!/bin/sh
f=$T/units/\$2
case \$2 in
missing)
	case \$1 in
	stop | start) exit 1 ;;
	*) echo unknown; exit 0 ;;
	esac
	;;
esac
case \$1 in
is-active) [ -f "\$f" ] && cat "\$f" || echo inactive ;;
stop) echo inactive > "\$f" ;;
start) echo active > "\$f" ;;
esac
EOF
# fake docker: a container exists when $T/ctrs/NAME exists and holds its
# State.Running (true/false). "stuck" ignores stop, "broken" ignores start.
cat > "$T/bin/docker" <<EOF
#!/bin/sh
cmd=\$1
shift
for n; do :; done
f=$T/ctrs/\$n
case \$cmd in
inspect)
	[ -f "\$f" ] || { echo "Error: No such container: \$n" >&2; exit 1; }
	cat "\$f"
	;;
stop)
	[ -f "\$f" ] || exit 1
	[ "\$n" = stuck ] || echo false > "\$f"
	echo "\$n"
	;;
start)
	[ -f "\$f" ] || exit 1
	[ "\$n" = broken ] && exit 1
	echo true > "\$f"
	echo "\$n"
	;;
*) exit 1 ;;
esac
EOF
: > "$DRV/unbind"
: > "$DRV/bind"
chmod +x "$T/bin/dmesg" "$T/bin/systemctl" "$T/bin/docker"

# mode: ok (SCENE and RESULT lines) | quiet (no RESULT) | crash (core crashes)
# The loop also dispatches writes to the fake bind/unbind attributes: a write
# to one of them (a device name) binds or unbinds, and the attribute empties,
# as a sysfs attribute would.
sim() {
	while :; do
		for _f in "$DRV/unbind" "$DRV/bind"; do
			_l=$(head -n 1 "$_f" 2>/dev/null | tr -d ' \t\r')
			[ -n "$_l" ] || continue
			: > "$_f"
			case $_f in
			*unbind) rm -f "$DRV/$_l" ;;
			*) : > "$DRV/$_l" ;;
			esac
		done
		s=$(cat "$RP/state" 2>/dev/null)
		case $s in
		start)
			echo "fw=$(cat "$RP/firmware") path=$(cat "$PARAM")" > "$T/seen"
			case $(cat "$T/mode") in
			ok)
				echo running > "$RP/state"
				: > "$TR"
				echo "SCENE 1 two-plane" >> "$TR"
				echo "RESULT scene=1 rc=0" >> "$TR"
				echo "remoteproc1: r5f up" >> "$T/dmesg.txt"
				;;
			quiet)
				echo running > "$RP/state"
				: > "$TR"
				echo "SCENE 1 two-plane" >> "$TR"
				;;
			notrace)
				echo running > "$RP/state"
				;;
			crash)
				echo crashed > "$RP/state"
				echo "remoteproc1: crash detected" >> "$T/dmesg.txt"
				;;
			esac
			;;
		stop)
			echo offline > "$RP/state"
			rm -f "$TR"
			;;
		esac
		sleep 0.02
	done
}

fails=0
check() { # desc cmd...
	d=$1
	shift
	if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi
}
has() { grep -q "$1" "$T/out"; }
hasnt() { ! grep -q "$1" "$T/out"; }
reset_all() { # mode
	printf 'offline\n' > "$RP/state"
	printf 'orig-fw\n' > "$RP/firmware"
	printf '/lib/firmware\n' > "$PARAM"
	printf 'active\n' > "$T/units/weston"
	printf 'inactive\n' > "$T/units/other-unit"
	rm -f "$T"/ctrs/*
	printf 'true\n' > "$T/ctrs/ui-demo"
	printf 'false\n' > "$T/ctrs/idle-demo"
	rm -f "$TR"
	printf '%s\n' "$1" > "$T/mode"
	printf 'dmesg 1\ndmesg 2\n' > "$T/dmesg.txt"
	: > "$DRV/display-dev"
	: > "$DRV/unbind"
	: > "$DRV/bind"
	rm -rf "$SD"
	rm -f "$T/seen"
}
printf 'offline\n' > "$RP/state"
printf 'orig-fw\n' > "$RP/firmware"
printf '/lib/firmware\n' > "$PARAM"
printf 'active\n' > "$T/units/weston"
printf 'inactive\n' > "$T/units/other-unit"
rm -f "$TR"
printf 'ok\n' > "$T/mode"
: > "$DRV/display-dev"
sim &
simpid=$!

run() { # args... (main path, short polls, capture ends on RESULT or 200 copies)
	ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
		RPROC_POLLS_PER_SEC=20 AM62P_TRACE_POLL=0.05 AM62P_TRACE_POLLS=200 \
		SYSTEMCTL=$T/bin/systemctl DOCKER=$T/bin/docker DMESG=$T/bin/dmesg \
		sh "$script" --timeout 1 --run-secs 60 --interval 1 "$@" > "$T/out" 2>&1
	rcode=$?
}
sub() { # args... (restore subcommand: no shared option prefix)
	ROOT=$ROOT RPROC_FW_ROOT=$T SYSTEMCTL=$T/bin/systemctl DOCKER=$T/bin/docker \
		DMESG=$T/bin/dmesg sh "$script" "$@" > "$T/out" 2>&1
	rcode=$?
}
stopfile=$T/stop.list
printf 'stop weston\nunbind display-drv display-dev\nstop other-unit\n' > "$stopfile"
rc_is() { [ "$rcode" -eq "$1" ]; }
untouched() {
	[ "$(cat "$RP/state")" = offline ] && [ "$(cat "$RP/firmware")" = orig-fw ] &&
		[ "$(cat "$PARAM")" = /lib/firmware ] && [ -e "$DRV/display-dev" ] &&
		[ "$(cat "$T/units/weston")" = active ] && [ ! -e "$SD/state" ] &&
		[ ! -e "$T/seen" ]
}

# 1. normal run with a stop file: stop, unbind, start, capture until RESULT
reset_all ok
run "$img" 1 "$stopfile"
check "normal: exit 0" rc_is 0
check "normal: firmware and path set at start" grep -q "fw=r5f.elf path=$T/fw" "$T/seen"
check "normal: RESULT ends capture" has 'result: RESULT line seen'
check "normal: SCENE and RESULT in log" sh -c "grep -q '^RESULT' '$logf' && grep -q '^SCENE' '$logf'"
check "normal: trace echoed live" has 'trace: RESULT scene=1 rc=0'
check "normal: dmesg since start only" sh -c "grep -q 'dmesg: remoteproc1: r5f up' $T/out && ! grep -q 'dmesg: dmesg 1' $T/out"
check "normal: firmware_class.path restored" sh -c "[ \"\$(cat '$PARAM')\" = /lib/firmware ]"
check "normal: path restored, name kept (core runs)" has 'restored: firmware=kept firmware_class.path=restored'
check "normal: firmware name still the image" sh -c "[ \"\$(cat '$RP/firmware')\" = r5f.elf ]"
check "normal: core left running (never stopped)" sh -c "[ \"\$(cat '$RP/state')\" = running ]"
check "normal: run never starts or rebinds" hasnt 'OK start:'
check "normal: run never rebinds" hasnt 'OK rebind:'
check "normal: weston stopped" sh -c "[ \"\$(cat '$T/units/weston')\" = inactive ]"
check "normal: device unbound" sh -c "[ ! -e '$DRV/display-dev' ]"
check "normal: state file records weston" grep -q '^unit weston active$' "$SD/state"
check "normal: state file records other-unit" grep -q '^unit other-unit inactive$' "$SD/state"
check "normal: state file records binding" grep -q "^bind $DRV display-dev bound\$" "$SD/state"
check "normal: state file records originals" sh -c "grep -q '^orig_path=/lib/firmware\$' '$SD/state' && grep -q '^orig_fw=orig-fw\$' '$SD/state'"
check "normal: log readable by other users" sh -c "[ \"\$(stat -c %a '$logf')\" = 644 ] && [ \"\$(stat -c %a '$SD')\" = 755 ]"
check "normal: state file stays private" sh -c "[ \"\$(stat -c %a '$SD/state')\" = 600 ]"
check "normal: state path printed" has "state: $SD/state"
check "normal: log path printed" has "log: $logf"

# 2. restore STATEFILE: rebind and restart what was stopped
sub restore "$SD/state"
check "restore: exit 0" rc_is 0
check "restore: rebinds device" has 'OK rebind: display-dev'
check "restore: device bound again" sh -c "[ -e '$DRV/display-dev' ]"
check "restore: starts active unit" has 'OK start: weston'
check "restore: weston active again" sh -c "[ \"\$(cat '$T/units/weston')\" = active ]"
check "restore: skips inactive unit" has 'skip start: other-unit (was inactive)'
check "restore: does not start the inactive unit" hasnt 'OK start: other-unit'
check "restore: state file removed" sh -c "[ ! -e '$SD/state' ]"

# 2b. containers: a running one is stopped and recorded as running, a
# stopped one is recorded and left alone; restore starts only the first,
# after the units
reset_all ok
printf 'stop weston\ncontainer ui-demo\ncontainer idle-demo\n' > "$T/ctr.list"
run "$img" 1 "$T/ctr.list"
check "container: exit 0" rc_is 0
check "container: running one stopped" has '^stop container: ui-demo$'
check "container: running one is stopped" sh -c "[ \"\$(cat '$T/ctrs/ui-demo')\" = false ]"
check "container: stopped one skipped" has 'skip stop container: idle-demo (not running)'
check "container: stopped before the start" sh -c "grep -n '^stop container: ui-demo\$\|^start:' '$T/out' | head -n 1 | grep -q ui-demo"
check "container: state records running" grep -q '^container ui-demo running$' "$SD/state"
check "container: state records stopped" grep -q '^container idle-demo stopped$' "$SD/state"
check "container: core running" sh -c "[ \"\$(cat '$RP/state')\" = running ]"
sub restore "$SD/state"
check "container restore: exit 0" rc_is 0
check "container restore: starts the running one" has '^OK start container: ui-demo$'
check "container restore: ui-demo running again" sh -c "[ \"\$(cat '$T/ctrs/ui-demo')\" = true ]"
check "container restore: skips the stopped one" has 'skip start container: idle-demo (was stopped)'
check "container restore: idle-demo still stopped" sh -c "[ \"\$(cat '$T/ctrs/idle-demo')\" = false ]"
check "container restore: units before containers" sh -c "grep -n 'OK start: weston\|OK start container' '$T/out' | head -n 1 | grep -q weston"
check "container restore: counts" has 'restored: bindings=0 units=1 containers=1 '
check "container restore: state file removed" sh -c "[ ! -e '$SD/state' ]"

# 2c. a container that does not stop: core untouched, state kept. Restore
# of a container that does not start fails and keeps the state file.
reset_all ok
printf 'true\n' > "$T/ctrs/stuck"
printf 'container stuck\n' > "$T/stuck.list"
run "$img" 1 "$T/stuck.list"
check "stuck container: exit 1" rc_is 1
check "stuck container: reported" has 'FAIL stop container: stuck still running'
check "stuck container: core untouched" sh -c "[ \"\$(cat '$RP/state')\" = offline ] && [ ! -e '$T/seen' ]"
check "stuck container: state file kept" grep -q '^container stuck running$' "$SD/state"
sub restore "$SD/state"
check "stuck container restore: exit 0" rc_is 0
check "stuck container restore: still running is restored" has 'OK start container: stuck (still running)'
reset_all ok
mkdir -p "$SD"
printf 'false\n' > "$T/ctrs/broken"
printf 'container broken running\n' > "$SD/state"
sub restore "$SD/state"
check "broken container restore: exit 1" rc_is 1
check "broken container restore: reported" has 'FAIL start container: broken'
check "broken container restore: state file kept" test -f "$SD/state"
printf 'container ../evil running\n' > "$SD/state"
sub restore "$SD/state"
check "restore: bad container name refused (1)" rc_is 1
check "restore: bad container name reported" has 'FAIL start container: bad container name'
rm -rf "$SD"

# 2d. docker stops answering between the check and the record: nothing is
# changed and no state file is left behind
cat > "$T/bin/docker-flaky" <<EOF
#!/bin/sh
n=\$(cat "$T/flaky.count" 2>/dev/null || echo 0)
echo \$((n + 1)) > "$T/flaky.count"
[ "\$n" -ge 1 ] && exit 1
exec "$T/bin/docker" "\$@"
EOF
chmod +x "$T/bin/docker-flaky"
reset_all ok
rm -f "$T/flaky.count"
printf 'stop weston\ncontainer ui-demo\n' > "$T/flaky.list"
ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
	RPROC_POLLS_PER_SEC=20 SYSTEMCTL=$T/bin/systemctl DOCKER=$T/bin/docker-flaky \
	DMESG=$T/bin/dmesg sh "$script" "$img" 1 "$T/flaky.list" > "$T/out" 2>&1
rcode=$?
check "unreadable container: exit 1" rc_is 1
check "unreadable container: reported" has 'container: cannot read the state of ui-demo'
check "unreadable container: nothing changed" untouched
check "unreadable container: container still running" sh -c "[ \"\$(cat '$T/ctrs/ui-demo')\" = true ]"

# 3. selection by remoteproc name, no stop file
reset_all ok
run "$img" mcu-r5f0
check "by name: exit 0" rc_is 0
check "by name: core running" sh -c "[ \"\$(cat '$RP/state')\" = running ]"

# 4. trace capture runs out of copies without RESULT
reset_all quiet
ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
	RPROC_POLLS_PER_SEC=20 AM62P_TRACE_POLL=0.05 AM62P_TRACE_POLLS=3 \
	SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
	sh "$script" --timeout 1 --run-secs 60 --interval 1 "$img" 1 > "$T/out" 2>&1
rcode=$?
check "quiet: exit 0" rc_is 0
check "quiet: note about missing RESULT" has 'note: no RESULT line'
check "quiet: SCENE captured" grep -q '^SCENE' "$logf"
check "quiet: restored" has 'restored: firmware=kept firmware_class.path=restored'

# 5. core crashes on start
reset_all crash
run "$img" 1
check "crash: exit 1" rc_is 1
check "crash: not running reported" has 'start: not running'
check "crash: dmesg shown" has 'dmesg: remoteproc1: crash detected'
check "crash: path restored" sh -c "[ \"\$(cat '$PARAM')\" = /lib/firmware ]"
check "crash: firmware kept (crashed)" has 'restored: firmware=kept firmware_class.path=restored'
check "crash: state file kept for restore" test -f "$SD/state"

# 5a. the kernel refuses the start write. The fake dmesg is the hook: its
# first call (the line count just before the start) turns the state file
# read-only, so the write fails (as non-root); later calls show the kernel's reason.
cat > "$T/bin/dmesg" <<EOF
#!/bin/sh
cat "$T/dmesg.txt"
if [ -f "$T/refuse" ]; then
	if [ -f "$T/refuse.seen" ]; then
		echo "remoteproc1: Image is too small"
	else
		: > "$T/refuse.seen"
		chmod 444 "$RP/state"
	fi
fi
EOF
reset_all ok
: > "$T/refuse"
rm -f "$T/refuse.seen"
run "$img" 1
check "refused start: exit 1" rc_is 1
check "refused start: write failed kept" has 'start: write failed'
check "refused start: no raw shell error" hasnt 'cannot create\|write error\|Permission denied'
check "refused start: kernel reason printed" has 'dmesg: remoteproc1: Image is too small'
check "refused start: old dmesg lines not repeated" hasnt 'dmesg: dmesg 1'
check "refused start: path restored" sh -c "[ \"\$(cat '$PARAM')\" = /lib/firmware ]"
rm -f "$T/refuse" "$T/refuse.seen"
chmod 644 "$RP/state"
printf 'offline\n' > "$RP/state"

# (exit 4 stderr line: covered in am62p-r5f-run-signals.test.sh)

# 5b. trace0 never appears after the start: exit 1, firmware_class path restored
reset_all notrace
ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
	RPROC_POLLS_PER_SEC=20 AM62P_TRACE_WAIT=1 \
	SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
	sh "$script" --timeout 1 --run-secs 60 --interval 1 "$img" 1 > "$T/out" 2>&1
rcode=$?
check "no trace0: exit 1" rc_is 1
check "no trace0: message" has "trace buffer missing: $TR"
check "no trace0: path restored" sh -c "[ \"\$(cat '$PARAM')\" = /lib/firmware ]"
check "no trace0: restore line recorded" has 'restored: firmware=kept firmware_class.path=restored'

# 6. refusals and bad usage change nothing
reset_all ok
run /etc/passwd 1 "$stopfile"
check "image outside /tmp refused (2)" rc_is 2
run "$T/fw/../fw/r5f.elf" 1
check ".. in image path refused (2)" rc_is 2
run "$T/fw/nope.elf" 1
check "missing ELF refused (2)" rc_is 2
run "$img" 9
check "unknown remoteproc refused (2)" rc_is 2
run --log /etc/evil.log "$img" 1
check "log outside /tmp refused (2)" rc_is 2
printf 'frobnicate x\n' > "$T/bad1.list"
run "$img" 1 "$T/bad1.list"
check "bad stop file line refused (2)" rc_is 2
printf 'unbind nosuchdrv x\n' > "$T/bad2.list"
run "$img" 1 "$T/bad2.list"
check "unknown driver refused (2)" rc_is 2
printf 'container no-such-ctr\n' > "$T/bad3.list"
run "$img" 1 "$T/bad3.list"
check "unknown container refused (2)" rc_is 2
check "unknown container reported" has 'stop file: container not found: no-such-ctr'
printf 'container ui-demo extra\n' > "$T/bad4.list"
run "$img" 1 "$T/bad4.list"
check "container line with two names refused (2)" rc_is 2
printf 'container ../x\n' > "$T/bad5.list"
run "$img" 1 "$T/bad5.list"
check "container name with a path refused (2)" rc_is 2
check "container refusals: container still running" sh -c "[ \"\$(cat '$T/ctrs/ui-demo')\" = true ]"
printf 'running\n' > "$RP/state"
run "$img" 1 "$stopfile"
check "core not offline refused (3)" rc_is 3
printf 'offline\n' > "$RP/state"
check "refusals: nothing changed" untouched
printf 'offline\n' > "$RP/state"
mkdir -p "$SD"
printf 'stale=1\n' > "$SD/state"
run "$img" 1 "$stopfile"
check "previous run not restored refused (5)" rc_is 5
check "stale state file kept" sh -c "[ \"\$(cat '$SD/state')\" = 'stale=1' ]"
rm -rf "$SD"

# 6b. option parsing and usage exits change nothing
reset_all ok
run
check "no arguments: usage (2)" rc_is 2
run "$img"
check "one argument: usage (2)" rc_is 2
run "$img" 1 "$stopfile" extra
check "four arguments: usage (2)" rc_is 2
run --bogus "$img" 1
check "unknown option (2)" rc_is 2
run --timeout abc "$img" 1
check "non-numeric --timeout (2)" rc_is 2
run --run-secs -1 "$img" 1
check "negative --run-secs (2)" rc_is 2
run --interval "" "$img" 1
check "empty --interval (2)" rc_is 2
run --log
check "--log without value (2)" rc_is 2
run "$img" 1 "$T/no-such-stop.list"
check "missing stop file (2)" rc_is 2
check "usage errors: nothing changed" untouched

# 7. a failing stop keeps the core untouched and the state file for restore
reset_all ok
printf 'stop weston\nstop missing\n' > "$T/partial.list"
run "$img" 1 "$T/partial.list"
check "failing stop: exit 1" rc_is 1
check "failing stop: weston was stopped" sh -c "[ \"\$(cat '$T/units/weston')\" = inactive ]"
check "failing stop: core untouched" sh -c "[ \"\$(cat '$RP/state')\" = offline ] && [ \"\$(cat '$PARAM')\" = /lib/firmware ] && [ ! -e '$T/seen' ]"
check "failing stop: state file kept" grep -q '^unit weston active$' "$SD/state"
sub restore "$SD/state"
check "failing stop: exit 0" rc_is 0
check "failing stop: restore restarts weston" sh -c "[ \"\$(cat '$T/units/weston')\" = active ]"

# 7b. a signal while the stop file is applied (before the start traps): exit
# 128+n with the restore hint, core untouched, state file kept. Regression for
# the board run of 2026-12-12 (docs/am62p-r5f-exit-paths-run-report-2026-12-12.md),
# where a HUP in this phase killed the shell with no hint (ssh status 255).
# A slow fake "stop" gives the window. INT is not tested here: a background
# job of a non-interactive shell starts with SIGINT ignored.
cat > "$T/bin/systemctl-slow" <<EOF
#!/bin/sh
case \$1 in
stop) [ "\$2" = slow ] && { : > "$T/slow-stopping"; sleep 1; } ;;
esac
exec "$T/bin/systemctl" "\$@"
EOF
chmod +x "$T/bin/systemctl-slow"
printf 'stop weston\nstop slow\n' > "$T/slow.list"
for spec in HUP:129 TERM:143; do
	sig=${spec%:*}
	want=${spec#*:}
	reset_all ok
	rm -f "$T/slow-stopping"
	ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
		RPROC_POLLS_PER_SEC=20 SYSTEMCTL=$T/bin/systemctl-slow DMESG=$T/bin/dmesg \
		sh "$script" "$img" 1 "$T/slow.list" > "$T/out" 2> "$T/err" < /dev/null &
	pid=$!
	_i=0
	while [ ! -e "$T/slow-stopping" ] && [ "$_i" -lt 200 ]; do _i=$((_i + 1)); sleep 0.05; done
	kill -"$sig" "$pid"
	wait "$pid"
	rcode=$?
	p="$sig while the stop file is applied"
	check "$p: exit $want" rc_is "$want"
	check "$p: restore hint on stderr" grep -q "^interrupted before the start; core untouched; run: .* restore $SD/state\$" "$T/err"
	check "$p: core never started" hasnt '^start:'
	check "$p: core untouched" sh -c "[ \"\$(cat '$RP/state')\" = offline ] && [ \"\$(cat '$RP/firmware')\" = orig-fw ] && [ \"\$(cat '$PARAM')\" = /lib/firmware ] && [ ! -e '$T/seen' ]"
	check "$p: state file kept" grep -q '^unit weston active$' "$SD/state"
	sub restore "$SD/state"
	check "$p: restore exit 0" rc_is 0
	check "$p: restore restarts weston" sh -c "[ \"\$(cat '$T/units/weston')\" = active ]"
done

# 8. restore argument validation
reset_all ok
sub restore "$SD/nothing"
check "restore: missing file (2)" rc_is 2
sub restore /etc/passwd
check "restore: outside /tmp (2)" rc_is 2
sub restore /etc/../state
check "restore: .. in path (2)" rc_is 2
sub restore
check "restore: no argument (2)" rc_is 2

# 9. a planted state file or state directory is not trusted
reset_all ok
mkdir -p "$SD" "$T/victim"
printf 'bind %s evil bound\nunit ../evil active\n' "$T/victim" > "$SD/state"
sub restore "$SD/state"
check "restore: foreign driver path refused (1)" rc_is 1
check "restore: nothing written outside sys" sh -c "[ ! -e '$T/victim/bind' ]"
rm -rf "$SD"
mkdir -p "$SD" "$T/elsewhere"
ln -s "$T/elsewhere/s" "$SD/state"
: > "$T/elsewhere/s"
sub restore "$SD/state"
check "restore: symlinked state file refused (2)" rc_is 2
rm -rf "$SD"
mkdir -p "$T/realdir"
ln -s "$T/realdir" "$SD"
run "$img" 1 "$stopfile"
check "start: symlinked state dir refused (1)" rc_is 1
check "start: nothing written through symlinked dir" sh -c "[ ! -e '$T/realdir/state' ]"
rm -f "$SD"
mkdir -p "$SD"
: > "$T/elsewhere/log"
ln -s "$T/elsewhere/log" "$SD/log"
printf 'keep\n' > "$T/elsewhere/log"
run "$img" 1
check "start: symlinked log refused (1)" rc_is 1
check "start: symlinked log target intact" sh -c "[ \"\$(cat '$T/elsewhere/log')\" = keep ]"
check "start: refused log leaves core untouched" sh -c "[ \"\$(cat '$RP/state')\" = offline ]"
rm -rf "$SD"

if [ "$fails" -eq 0 ]; then echo "all passed"; else echo "$fails failed"; exit 1; fi
