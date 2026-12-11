#!/bin/sh
# Host dry run of am62p-r5f-run.sh with the output of tests/board/am62p_r5f_hello,
# an app that prints a hello line, ten tick lines and a done line, and never a
# RESULT line. The capture must therefore end on --run-secs (here the poll
# count) with the "note: no RESULT line" message, keep every line once and in
# order, and leave the core running with the firmware name kept. The ticks
# below are made-up numbers, not a board result. No board access.
#
# Usage: sh scripts/am62p-r5f-run-hello.test.sh

here=$(cd "$(dirname "$0")" && pwd)
script=$here/am62p-r5f-run.sh
base=${TMPDIR:-$here/../target}
mkdir -p "$base" || exit 1
T=$(mktemp -d "$base/am62p-r5f-hello.XXXXXX") || exit 1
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
img=$T/fw/hello.elf
mkdir -p "$RP" "$ROOT/sys/module/firmware_class/parameters" "$DRV" \
	"$ROOT/sys/kernel/debug/remoteproc/remoteproc1" "$T/fw" "$T/bin" "$T/units"
: > "$img"
printf 'mcu-r5f0\n' > "$RP/name"
printf 'dmesg 1\n' > "$T/dmesg.txt"
printf '#!/bin/sh\ncat "%s/dmesg.txt"\n' "$T" > "$T/bin/dmesg"
cat > "$T/bin/systemctl" <<SYS
#!/bin/sh
f=$T/units/\$2
case \$1 in
is-active) [ -f "\$f" ] && cat "\$f" || echo inactive ;;
stop) echo inactive > "\$f" ;;
start) echo active > "\$f" ;;
esac
SYS
chmod +x "$T/bin/dmesg" "$T/bin/systemctl"

# what the hello app prints (tests/board/am62p_r5f_hello/src), no RESULT line
{
	echo "R5F: hello from am62p_evm/am62px/mcu_r5"
	i=0
	while [ $i -lt 10 ]; do
		echo "R5F: tick $i uptime $((100 + i * 1000)) ms"
		i=$((i + 1))
	done
	echo "R5F: done"
} > "$T/console.txt"
ntotal=$(wc -l < "$T/console.txt" | tr -d ' ')

: > "$DRV/unbind"
: > "$DRV/bind"

# "start" turns into running; 3 lines are appended to trace0 every third pass
CHUNK=3
sim() {
	k=0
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
		if [ "$s" = start ]; then
			echo running > "$RP/state"
			: > "$TR"
			echo 0 > "$T/pos"
		fi
		if [ "$s" = stop ]; then
			echo offline > "$RP/state"
			rm -f "$TR"
		fi
		k=$((k + 1))
		if [ $((k % 3)) -eq 0 ]; then
			p=$(cat "$T/pos" 2>/dev/null)
			if [ -n "$p" ] && [ "$p" -lt "$ntotal" ]; then
				sed -n "$((p + 1)),$((p + CHUNK))p" "$T/console.txt" >> "$TR"
				echo $((p + CHUNK)) > "$T/pos"
			fi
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
has() { grep -q "$1" "$T/out"; }
rc_is() { [ "$rcode" -eq "$1" ]; }
reset_all() {
	printf 'offline\n' > "$RP/state"
	printf 'orig-fw\n' > "$RP/firmware"
	printf '/lib/firmware\n' > "$PARAM"
	printf 'active\n' > "$T/units/weston"
	rm -f "$TR" "$T/pos"
	: > "$DRV/display-dev"
	: > "$DRV/unbind"
	: > "$DRV/bind"
	rm -rf "$SD"
}
reset_all
sim &
simpid=$!

run() { # args...
	ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
		RPROC_POLLS_PER_SEC=20 AM62P_TRACE_POLL=0.05 AM62P_TRACE_POLLS=40 \
		SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
		sh "$script" --timeout 1 --run-secs 2 --interval 1 "$@" > "$T/out" 2>&1
	rcode=$?
}
sub() {
	ROOT=$ROOT RPROC_FW_ROOT=$T SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
		sh "$script" "$@" > "$T/out" 2>&1
	rcode=$?
}
stopfile=$T/stop.list
: > "$stopfile"

log_is_console() { cmp -s "$T/console.txt" "$logf"; }
each_once_in_order() { # every console line exactly once, in order
	n=0
	while IFS= read -r l; do
		n=$((n + 1))
		c=$(grep -cxF "$l" "$logf")
		[ "$c" -eq 1 ] || { echo "line seen $c times: $l" >&2; return 1; }
		[ "$(sed -n "${n}p" "$logf")" = "$l" ] || { echo "out of order: $l" >&2; return 1; }
	done < "$T/console.txt"
	[ "$(wc -l < "$logf" | tr -d ' ')" -eq "$ntotal" ]
}
echoed_once() { [ "$(grep -c '^trace: R5F: done$' "$T/out")" -eq 1 ]; }
no_result_in_log() { ! grep -q '^RESULT' "$logf"; }
fw_kept() { [ "$(cat "$RP/firmware")" = hello.elf ]; }
path_ok() { [ "$(cat "$PARAM")" = /lib/firmware ]; }
core_running() { [ "$(cat "$RP/state")" = running ]; }

case_run() { # label stopfile-or-empty
	lbl=$1
	sf=$2
	reset_all
	if [ -n "$sf" ]; then run "$img" 1 "$sf"; else run "$img" 1; fi
	check "$lbl: exit 0" rc_is 0
	check "$lbl: note, no RESULT line" has 'note: no RESULT line in the log after'
	check "$lbl: no RESULT report" sh -c "! grep -q '^result: RESULT' '$T/out'"
	check "$lbl: log is exactly the console" log_is_console
	check "$lbl: every line once, in order" each_once_in_order
	check "$lbl: hello line present" grep -qxF 'R5F: hello from am62p_evm/am62px/mcu_r5' "$logf"
	check "$lbl: done line echoed once" echoed_once
	check "$lbl: no RESULT in the log" no_result_in_log
	check "$lbl: firmware name reported kept" has 'restored: firmware=kept firmware_class.path=restored'
	check "$lbl: firmware name is the image" fw_kept
	check "$lbl: firmware_class path restored" path_ok
	check "$lbl: core left running" core_running
}

# 1. empty STOPFILE
case_run "empty stopfile" "$stopfile"
check "empty stopfile: unit untouched" sh -c "[ \"\$(cat '$T/units/weston')\" = active ]"
check "empty stopfile: state file written" test -f "$SD/state"
sub restore "$SD/state"
check "empty stopfile: restore exit 0" rc_is 0
check "empty stopfile: restore removes state file" sh -c "[ ! -e '$SD/state' ]"

# 2. no STOPFILE (the script allows it)
case_run "no stopfile" ""
check "no stopfile: state file written" test -f "$SD/state"
sub restore "$SD/state"
check "no stopfile: restore exit 0" rc_is 0
check "no stopfile: restore removes state file" sh -c "[ ! -e '$SD/state' ]"

if [ "$fails" -eq 0 ]; then echo "all passed"; else echo "$fails failed"; exit 1; fi
