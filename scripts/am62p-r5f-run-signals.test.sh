#!/bin/sh
# Host test for the exits of am62p-r5f-run.sh that the board runs of
# 2026-12-12 never caused (docs/am62p-r5f-unbind-run-report-2026-12-12.md):
# signal exits 129/130/143, a failed unbind, a --timeout expiry and exit 4.
# Same fake sysfs/debugfs tree and test hooks as am62p-r5f-run.test.sh
# (ROOT, RPROC_FW_ROOT, AM62P_STATE_DIR, RPROC_POLL, RPROC_POLLS_PER_SEC,
# AM62P_TRACE_POLL, AM62P_TRACE_POLLS, SYSTEMCTL, DMESG). No board access.
#
# Expected behaviour, read from scripts/am62p-r5f-run.sh (the contract of
# every case below; stdout and stderr are captured apart):
#  - After the start flow wrote the firmware_class path and the firmware
#    name, `trap cleanup EXIT` and traps INT -> rc=130, TERM -> rc=143,
#    HUP -> rc=129 (each `exit`s with that code) are active. The traps run
#    when the shell is between commands, so a signal sent during `sleep`
#    takes effect when that sleep ends (poll 0.05s here).
#  - cleanup: ignores further signals; when the core state reads `offline` it
#    restores the firmware name ("restored: firmware=restored"), otherwise it
#    prints "firmware: name not restored (core state '...'...)" to stdout and
#    reports firmware=kept; it always restores the firmware_class path; it
#    chmods the log 0644 and, when the log lives in the state dir, the state
#    file 0600 and the dir 0755 (only when the log exists); it never removes
#    the state file (that is what `restore` does); it exits with rc.
#  - A signal prints nothing to stderr.
#  - Start wait: the log is created only after trace0 appears, so a signal
#    (or a timeout) during the start wait leaves no log.
#  - Unbind: after writing the device to DRIVER/unbind, wait_file waits
#    (2 + PPS) polls for DRIVER/DEVICE to vanish; if it stays, stderr gets
#    "FAIL unbind: DEV still bound to DRV", then "stop file: failed to stop
#    or unbind; core untouched; run: ... restore STATE" and the script exits
#    1 before touching the core, the firmware name or the path. The state
#    file was written before and is kept.
#  - Timeout: wait_state gives up after timeout*PPS polls; stderr gets
#    "start: not running after Ns (state=X)", exit 1; cleanup runs (path
#    restored; name restored only if the core reads offline).
#  - Exit 4: cleanup turns rc 0 into 4 when the name (core offline) or the
#    path could not be restored. It prints "restore failed: WHAT" on
#    stderr and "restored: firmware=FAILED|... firmware_class.path=FAILED|..."
#    on stdout. A signal or exit 1 keeps its own rc even if the restore
#    failed (rc is only replaced when it is 0).
# Cases that contradict the script's header or README are skipped with a
# "KNOWN-BUG:" line (none found when this was written).

here=$(cd "$(dirname "$0")" && pwd)
script=$here/am62p-r5f-run.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/am62p-r5f-signals.XXXXXX") || exit 1
simpid=
trap '[ -n "$simpid" ] && kill "$simpid" 2>/dev/null; rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

ROOT=$T/root
RP=$ROOT/sys/class/remoteproc/remoteproc1
PARAM=$ROOT/sys/module/firmware_class/parameters/path
DRV=$ROOT/sys/bus/platform/drivers/stuck-drv
TR=$ROOT/sys/kernel/debug/remoteproc/remoteproc1/trace0
SD=$T/state
logf=$SD/log
img=$T/fw/r5f.elf
mkdir -p "$RP" "$ROOT/sys/module/firmware_class/parameters" "$DRV" \
	"$ROOT/sys/kernel/debug/remoteproc/remoteproc1" "$T/fw" "$T/bin" "$T/units"
: > "$img"
printf 'mcu-r5f0\n' > "$RP/name"
: > "$DRV/unbind"
: > "$DRV/bind"
printf '#!/bin/sh\necho "dmesg 1"\n' > "$T/bin/dmesg"
cat > "$T/bin/systemctl" <<EOF
#!/bin/sh
f=$T/units/\$2
case \$1 in
is-active) [ -f "\$f" ] && cat "\$f" || echo inactive ;;
stop) echo inactive > "\$f" ;;
start) echo active > "\$f" ;;
esac
EOF
chmod +x "$T/bin/dmesg" "$T/bin/systemctl"

# fake core: a write of "start" to state gives, by mode,
#   stall    state stays "start" (never reads running)
#   stalloff state falls back to "offline" (a start that did not take)
#   quiet    state "running", trace0 with a SCENE line and no RESULT
# The stuck-drv unbind attribute is deliberately not simulated: the device
# link stays after the write.
sim() {
	while :; do
		if [ "$(cat "$RP/state" 2>/dev/null)" = start ]; then
			case $(cat "$T/mode") in
			stall) : ;;
			stalloff) echo offline > "$RP/state" ;;
			quiet)
				echo running > "$RP/state"
				echo "SCENE 1 two-plane" > "$TR"
				;;
			esac
			: > "$T/started"	# the start write was handled (after any flip)
		fi
		sleep 0.02
	done
}

fails=0
check() { # desc cmd...
	d=$1
	shift
	if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi
}
has() { grep -q -e "$1" "$T/out"; }
hasnt() { ! grep -q -e "$1" "$T/out"; }
ehas() { grep -q -e "$1" "$T/err"; }
rc_is() { [ "$rcode" -eq "$1" ]; }
val() { [ "$(cat "$1")" = "$2" ]; }
mode_is() { [ "$(stat -c %a "$1")" = "$2" ]; }
# known_bug DESC DETAILS: skip a case a script bug blocks (never counted)
known_bug() {
	echo "skip $1"
	echo "KNOWN-BUG: $2"
}

reset_all() { # mode
	printf '%s\n' "$1" > "$T/mode"
	sleep 0.1	# let the fake core finish an iteration that saw the old mode
	rm -f "$T/started"
	rm -rf "$PARAM" "$RP/firmware"
	printf 'offline\n' > "$RP/state"
	printf 'orig-fw\n' > "$RP/firmware"
	printf '/lib/firmware\n' > "$PARAM"
	printf 'active\n' > "$T/units/weston"
	rm -f "$TR" "$T/err" "$T/out"
	: > "$DRV/stuck-dev"
	: > "$DRV/unbind"
	rm -rf "$SD"
}
reset_all quiet
umask 077	# so the log's 0644 and the dir's 0755 below are the script's doing
sim &
simpid=$!

# A background job of a non-interactive shell starts with INT (and QUIT)
# ignored, and no trap can undo that. DFL puts SIGINT back to its default
# before the script starts: coreutils `env --default-signal=INT`, else perl.
# With neither, the INT cases are skipped (HUP and TERM are not affected).
if env --default-signal=INT true 2>/dev/null; then
	DFL="env --default-signal=INT"
elif perl -e 1 2>/dev/null; then
	DFL="LC_ALL=C perl -e \$SIG{INT}=q(DEFAULT);exec@ARGV --"
else
	DFL=
fi
BGENV="ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
RPROC_POLLS_PER_SEC=20 AM62P_TRACE_POLL=0.05 AM62P_TRACE_POLLS=0 \
SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg"

bg() { # args... : the script in the background, pid in $pid
	# shellcheck disable=SC2086
	# shellcheck disable=SC2086
	env $BGENV $DFL sh "$script" "$@" > "$T/out" 2> "$T/err" < /dev/null &
	pid=$!
}
waitbg() { # reap with a 20 s watchdog; sets rcode
	( sleep 20; kill -9 "$pid" 2>/dev/null ) &
	_wd=$!
	wait "$pid"
	rcode=$?
	kill "$_wd" 2>/dev/null
	wait "$_wd" 2>/dev/null
	return 0
}
waitout() { # pattern: up to 10 s for it to appear on stdout
	_i=0
	while ! grep -q -e "$1" "$T/out" 2>/dev/null; do
		_i=$((_i + 1))
		[ "$_i" -gt 200 ] && return 1
		sleep 0.05
	done
}
waitfile() { # path: up to 10 s
	_i=0
	while [ ! -e "$1" ]; do
		_i=$((_i + 1))
		[ "$_i" -gt 200 ] && return 1
		sleep 0.05
	done
}
run() { # args... (foreground, stdout and stderr apart)
	# shellcheck disable=SC2086
	env $BGENV sh "$script" "$@" > "$T/out" 2> "$T/err" < /dev/null
	rcode=$?
}
sub() { # restore subcommand
	ROOT=$ROOT RPROC_FW_ROOT=$T SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
		sh "$script" "$@" > "$T/out" 2> "$T/err" < /dev/null
	rcode=$?
}
noerr() { [ ! -s "$T/err" ] && return 0; sed "s/^/       stderr: /" "$T/err"; return 1; }
# signal SIG when PATTERN shows on stdout; then reap
sigat() { # sig pattern
	if waitout "$2" && waitfile "$T/started"; then
		kill -"$1" "$pid"
		waitbg
	else
		kill -9 "$pid" 2>/dev/null
		waitbg
		rcode=999
	fi
}

# --- (a) signals during the start wait and during the trace copy ------------
for spec in HUP:129 INT:130 TERM:143; do
	sig=${spec%:*}
	want=${spec#*:}
	if [ "$sig" = INT ] && [ -z "$DFL" ]; then
		echo "skip INT cases: no way to reset an ignored SIGINT (need env --default-signal or perl)"
		continue
	fi

	# start wait: core never reads running; it falls back to offline, so
	# the firmware name is restorable
	reset_all stalloff
	bg --timeout 30 "$img" 1
	sigat "$sig" 'start: firmware=r5f.elf'
	p="$sig in start wait"
	check "$p: exit $want" rc_is "$want"
	check "$p: no stderr message" noerr
	check "$p: never reached running" hasnt '^running$'
	check "$p: firmware_class path restored" val "$PARAM" /lib/firmware
	check "$p: firmware name restored" val "$RP/firmware" orig-fw
	check "$p: cleanup report" has 'restored: firmware=restored firmware_class.path=restored'
	check "$p: state file kept for restore" test -f "$SD/state"
	check "$p: state file private" mode_is "$SD/state" 600
	check "$p: state file records originals" sh -c "grep -q '^orig_fw=orig-fw\$' '$SD/state' && grep -q '^orig_path=/lib/firmware\$' '$SD/state'"
	check "$p: no log yet (written after trace0)" test ! -e "$logf"
	check "$p: restore hint printed" has "state: $SD/state (restore"
	sub restore "$SD/state"
	check "$p: restore exit 0" rc_is 0
	check "$p: restore removes the state file" test ! -e "$SD/state"

	# start wait, core state stays "start": the name cannot be restored
	# (the kernel writes it only while offline) and is reported as kept
	reset_all stall
	bg --timeout 30 "$img" 1
	sigat "$sig" 'start: firmware=r5f.elf'
	p="$sig in start wait, core not offline"
	check "$p: exit $want" rc_is "$want"
	check "$p: no stderr message" noerr
	check "$p: path restored, name kept" has 'restored: firmware=kept firmware_class.path=restored'
	check "$p: kept-name explanation" has "firmware: name not restored (core state 'start'"
	check "$p: firmware_class path restored" val "$PARAM" /lib/firmware
	check "$p: state file kept for restore" test -f "$SD/state"

	# trace copy: core running, no RESULT line, no copy limit
	reset_all quiet
	bg --run-secs 0 "$img" 1
	sigat "$sig" 'trace: SCENE 1 two-plane'
	p="$sig in trace copy"
	check "$p: exit $want" rc_is "$want"
	check "$p: no stderr message" noerr
	check "$p: no RESULT note (copy was cut)" hasnt '^result:'
	check "$p: firmware_class path restored" val "$PARAM" /lib/firmware
	check "$p: name kept, core running" has 'restored: firmware=kept firmware_class.path=restored'
	check "$p: firmware name is still the image" val "$RP/firmware" r5f.elf
	check "$p: core left running" val "$RP/state" running
	check "$p: state file kept for restore" test -f "$SD/state"
	check "$p: state file private (0600)" mode_is "$SD/state" 600
	check "$p: log kept with the trace" grep -q '^SCENE 1' "$logf"
	check "$p: log mode 0644" mode_is "$logf" 644
	check "$p: state dir mode 0755" mode_is "$SD" 755
	sub restore "$SD/state"
	check "$p: restore exit 0" rc_is 0
	check "$p: restore removes the state file" test ! -e "$SD/state"
done

# --- (b) an unbind that fails ------------------------------------------------
reset_all quiet
stop1=$T/stop.list
printf 'stop weston\nunbind stuck-drv stuck-dev\n' > "$stop1"
run "$img" 1 "$stop1"
check "failed unbind: exit 1" rc_is 1
check "failed unbind: the write was attempted" val "$DRV/unbind" stuck-dev
check "failed unbind: stderr names the device" ehas 'FAIL unbind: stuck-dev still bound to stuck-drv'
check "failed unbind: stderr says core untouched" ehas "stop file: failed to stop or unbind; core untouched; run: .* restore $SD/state"
check "failed unbind: core never started" hasnt '^start:'
check "failed unbind: core offline" val "$RP/state" offline
check "failed unbind: firmware name untouched" val "$RP/firmware" orig-fw
check "failed unbind: firmware_class path untouched" val "$PARAM" /lib/firmware
check "failed unbind: weston was stopped before" val "$T/units/weston" inactive
check "failed unbind: state file kept" test -f "$SD/state"
check "failed unbind: state records the binding" grep -q "^bind $DRV stuck-dev bound\$" "$SD/state"
check "failed unbind: state records the unit" grep -q '^unit weston active$' "$SD/state"
sub restore "$SD/state"
check "restore after failed unbind: exit 0" rc_is 0
check "restore after failed unbind: device still bound is OK" has 'OK rebind: stuck-dev (still bound)'
check "restore after failed unbind: weston started" has 'OK start: weston'
check "restore after failed unbind: weston active" val "$T/units/weston" active
check "restore after failed unbind: state file removed" test ! -e "$SD/state"

# --- (c) --timeout expiry ----------------------------------------------------
reset_all stall
run --timeout 1 "$img" 1
check "timeout: exit 1" rc_is 1
check "timeout: stderr message" ehas 'start: not running after 1s (state=start)'
check "timeout: core never ran" hasnt '^running$'
check "timeout: path restored" val "$PARAM" /lib/firmware
check "timeout: name kept (core state is start, not offline)" has 'restored: firmware=kept firmware_class.path=restored'
check "timeout: no log" test ! -e "$logf"
check "timeout: state file kept" test -f "$SD/state"
sub restore "$SD/state"
check "timeout: restore exit 0" rc_is 0

reset_all stalloff
run --timeout 1 "$img" 1
check "timeout, core offline: exit 1" rc_is 1
check "timeout, core offline: stderr message" ehas 'start: not running after 1s (state=offline)'
check "timeout, core offline: name restored" has 'restored: firmware=restored firmware_class.path=restored'
check "timeout, core offline: firmware name back" val "$RP/firmware" orig-fw
check "timeout, core offline: path back" val "$PARAM" /lib/firmware

# --- (d) exit 4: the restore itself fails after a clean run -------------------
# The run is held in the trace copy (no RESULT yet); the test then breaks
# the restore target (a directory in place of the file, which fails for any
# user, root included) and appends RESULT so the script ends with rc 0.
exit4() { # what
	reset_all quiet
	bg --run-secs 0 "$img" 1
	waitout 'trace: SCENE 1 two-plane' || kill -9 "$pid" 2>/dev/null
	case $1 in
	path) rm -f "$PARAM"; mkdir "$PARAM" ;;
	name) rm -f "$RP/firmware"; mkdir "$RP/firmware"; echo offline > "$RP/state" ;;
	esac
	echo "RESULT scene=1 rc=0" >> "$TR"
	waitbg
}
exit4 path
check "exit 4 (path): exit 4" rc_is 4
check "exit 4 (path): report on stdout" has 'restored: firmware=kept firmware_class.path=FAILED'
check "exit 4 (path): the run itself had ended on RESULT" has '^result: RESULT line seen'
check "exit 4 (path): stderr names what failed" ehas 'restore failed: firmware_class.path'
rm -rf "$PARAM"
exit4 name
check "exit 4 (name): exit 4" rc_is 4
check "exit 4 (name): report on stdout" has 'restored: firmware=FAILED firmware_class.path=restored'
check "exit 4 (name): the run itself had ended on RESULT" has '^result: RESULT line seen'
check "exit 4 (name): stderr names what failed" ehas 'restore failed: firmware name'
rm -rf "$RP/firmware"

if [ "$fails" -eq 0 ]; then
	echo "PASS: am62p-r5f-run signal, failed-unbind, timeout and exit 4 cases"
	exit 0
fi
echo "FAIL: $fails check(s)"
exit 1
