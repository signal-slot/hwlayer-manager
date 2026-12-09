#!/bin/sh
# Host dry run of am62p-r5f-run.sh with the console of M3-03 scenes 9 to 12.
# A fake ROOT under $TMPDIR carries a remoteproc that goes offline -> running
# when "start" is written, and a trace0 that grows in chunks over several
# copy intervals with the console below (captured from
# scripts/check-am62p-m3-03-c.sh, host run behind the fake panel; it is not a
# board result). A stop file lists one unit and one unbind. No board access.
#
# Usage: sh scripts/am62p-r5f-run-m3-03.test.sh

here=$(cd "$(dirname "$0")" && pwd)
script=$here/am62p-r5f-run.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/am62p-r5f-m3-03.XXXXXX") || exit 1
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
img=$T/fw/m3_03.elf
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

# the console of scenes 9-12 (host run), then a line that must never be
# copied because the capture stops at the RESULT line (it is in the next chunk)
cat > "$T/console.txt" <<'CONSOLE'
BEGIN hwlayer-manager board test am62p_r5f_m3_03 (scenes 9-12, draft)
SETUP: panel 96x48, safety stride 384, commits 0 latched 0
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
HOLD 9 producer-stop-a: expect app blue, safety rect left; the magenta half-drawn frame must not appear
PANEL 9 producer-stop-a: every pixel as expected
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 9 producer-stop-a-restart: expect app green, safety rect left
PANEL 9 producer-stop-a-restart: every pixel as expected
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
HOLD 9 producer-stop-b: expect app green, safety rect left; the yellow frame must not appear
PANEL 9 producer-stop-b: every pixel as expected
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
HOLD 9 producer-stop-c: expect app yellow, safety rect left
PANEL 9 producer-stop-c: every pixel as expected
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
HOLD 9 producer-stop-c-restart: expect app blue, safety rect right
PANEL 9 producer-stop-c-restart: every pixel as expected
SWEEP 10 offset 0 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 2000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 4000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 6000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 8000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 10000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 12000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 14000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15800 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15810 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15820 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15830 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15840 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15850 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15860 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15870 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15880 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15890 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15900 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15910 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15920 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15930 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15940 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15950 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15960 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15970 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15980 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15990 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 16000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16010 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16020 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16030 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16040 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16050 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16060 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16070 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16080 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16090 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16100 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16110 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16120 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16130 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16140 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16150 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16160 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16170 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16180 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16190 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 20 mid-write 5 dropped 23, busy retries 0, commits 102 latched 102, failed runs 0: ok
HOLD 10 flip-sweep: expect app blue, safety rect right
PANEL 10 flip-sweep: every pixel as expected
BURST 11 rep 0: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 1: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 2: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 3: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
HOLD 11 burst: expect app blue, safety rect right; the other application colour must not stay on
PANEL 11 burst: every pixel as expected
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
HOLD 11 burst-long: expect app blue, safety rect left
PANEL 11 burst-long: every pixel as expected
FLUSH 12 cache-flush: 9216 bytes, start aligned yes, length aligned yes (line 32 bytes), returned 0: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-flush: expect app green, safety rect left
PANEL 12 cache-flush: every pixel as expected
SCENE 12 skipped (host): cache-no-flush: the fake panel reads the buffers directly, so a missing cache clean cannot show
RESULT PASS (scenes 9-12, 12b skipped on the host, flush errors 0, vsyncs 277)
HOST: holds 9 (panel wrong 0), cache cleans 9 (not a whole buffer 0), wakes 277, lock depth 0
CONSOLE
nres=$(grep -n '^RESULT' "$T/console.txt" | head -n 1 | cut -d: -f1)
ntotal=$(wc -l < "$T/console.txt" | tr -d ' ')
echo "POST-RESULT line after the result" >> "$T/console.txt"
ntotal=$((ntotal + 1))

: > "$DRV/unbind"
: > "$DRV/bind"

# The loop turns "start" into running and appends CHUNK lines of the console
# to trace0 every THIRD pass (so the buffer grows over several copy
# intervals); it also dispatches writes to the fake bind/unbind attributes.
CHUNK=8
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
			echo "fw=$(cat "$RP/firmware") path=$(cat "$PARAM")" > "$T/seen"
			echo running > "$RP/state"
			echo 0 > "$T/pos"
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
hasnt() { ! grep -q "$1" "$T/out"; }
rc_is() { [ "$rcode" -eq "$1" ]; }
reset_all() {
	printf 'offline\n' > "$RP/state"
	printf 'orig-fw\n' > "$RP/firmware"
	printf '/lib/firmware\n' > "$PARAM"
	printf 'active\n' > "$T/units/weston"
	: > "$TR"
	rm -f "$T/pos" "$T/seen"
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
		RPROC_POLLS_PER_SEC=20 AM62P_TRACE_POLL=0.05 AM62P_TRACE_POLLS=400 \
		SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
		sh "$script" --timeout 1 --run-secs 60 --interval 1 "$@" > "$T/out" 2>&1
	rcode=$?
}
sub() {
	ROOT=$ROOT RPROC_FW_ROOT=$T SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
		sh "$script" "$@" > "$T/out" 2>&1
	rcode=$?
}
stopfile=$T/stop.list
printf '# one unit, one unbind\nstop weston\nunbind display-drv display-dev\n' > "$stopfile"

copies() { sed -n 's/^result: RESULT line seen after \([0-9]*\) trace copies.*/\1/p' "$T/out"; }
many_copies() { n=$(copies); [ -n "$n" ] && [ "$n" -ge 3 ]; }
log_has_all() { # every SCENE and HOLD line of scenes 9..12 of the console
	grep -E '^(SCENE|HOLD) (9|10|11|12) ' "$T/console.txt" > "$T/want"
	[ -s "$T/want" ] || return 1
	while IFS= read -r l; do
		grep -qxF "$l" "$logf" || { echo "missing in log: $l" >&2; return 1; }
	done < "$T/want"
}
each_scene() { # SCENE n and HOLD n are in the log for n = 9..12
	for n in 9 10 11 12; do
		grep -q "^SCENE $n " "$logf" && grep -q "^HOLD $n " "$logf" || return 1
	done
}
log_stops_at_result() { # the whole poll that held RESULT is kept, no later poll
	grep -q '^RESULT' "$logf" && ! grep -q POST-RESULT "$logf"
}

# 1. normal run: stop, unbind, start, capture until RESULT
reset_all
run "$img" 1 "$stopfile"
check "run: exit 0" rc_is 0
check "run: firmware and path set at start" grep -q "fw=m3_03.elf path=$T/fw" "$T/seen"
check "run: capture stops at the RESULT line" has 'result: RESULT line seen'
check "run: nothing copied after the poll that held RESULT" log_stops_at_result
check "run: trace grew over several copies" many_copies
check "run: log holds SCENE and HOLD of scenes 9..12" each_scene
check "run: log holds every SCENE/HOLD line verbatim" log_has_all
check "run: log is the console without the late line" sh -c "head -n $((ntotal - 1)) '$T/console.txt' | cmp -s - '$logf'"
check "run: trace echoed live" has 'trace: HOLD 12 cache-flush'
check "run: firmware name reported kept (core runs)" has 'restored: firmware=kept firmware_class.path=restored'
check "run: firmware name is still the image" sh -c "[ \"\$(cat '$RP/firmware')\" = m3_03.elf ]"
check "run: firmware_class path restored" sh -c "[ \"\$(cat '$PARAM')\" = /lib/firmware ]"
check "run: core left running" sh -c "[ \"\$(cat '$RP/state')\" = running ]"
check "run: unit stopped" sh -c "[ \"\$(cat '$T/units/weston')\" = inactive ]"
check "run: device unbound" sh -c "[ ! -e '$DRV/display-dev' ]"
check "run: state file written" test -f "$SD/state"
check "run: state file records unit" grep -q '^unit weston active$' "$SD/state"
check "run: state file records binding" grep -q "^bind $DRV display-dev bound\$" "$SD/state"
check "run: state file records originals" sh -c "grep -q '^orig_fw=orig-fw\$' '$SD/state' && grep -q '^orig_path=/lib/firmware\$' '$SD/state'"

# 2. a second run before restore is refused (5), the state stays
printf 'offline\n' > "$RP/state"
run "$img" 1 "$stopfile"
check "second run before restore: exit 5" rc_is 5
check "second run before restore: state file kept" test -f "$SD/state"
check "second run before restore: restore hint" has 'previous run not restored'
printf 'running\n' > "$RP/state"

# 3. restore STATEFILE
sub restore "$SD/state"
check "restore: exit 0" rc_is 0
check "restore: rebinds the device" has 'OK rebind: display-dev'
check "restore: device bound again" sh -c "[ -e '$DRV/display-dev' ]"
check "restore: restarts the unit" has 'OK start: weston'
check "restore: unit active again" sh -c "[ \"\$(cat '$T/units/weston')\" = active ]"
check "restore: state file removed" sh -c "[ ! -e '$SD/state' ]"

# 4. core not offline: exit 3, nothing touched
reset_all
printf 'running\n' > "$RP/state"
run "$img" 1 "$stopfile"
check "core running: exit 3" rc_is 3
check "core running: refusal printed" has 'refused: core state is'
check "core running: nothing changed" sh -c "[ \"\$(cat '$PARAM')\" = /lib/firmware ] && [ \"\$(cat '$RP/firmware')\" = orig-fw ] && [ \"\$(cat '$T/units/weston')\" = active ] && [ -e '$DRV/display-dev' ] && [ ! -e '$SD/state' ] && [ ! -e '$T/seen' ]"

# 5. a run that ends with a RESULT line again after restore works (state gone)
reset_all
run "$img" mcu-r5f0 "$stopfile"
check "by name after restore: exit 0" rc_is 0
sub restore "$SD/state"
check "by name: restore exit 0" rc_is 0

if [ "$fails" -eq 0 ]; then echo "all passed"; else echo "$fails failed"; exit 1; fi
