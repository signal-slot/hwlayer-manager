#!/bin/bash
# Host test for liftoff-board-run.sh: bash -n, --dry-run checks and runs
# against a fake ssh. Nothing touches a board.
set -u
here=$(cd "$(dirname "$0")" && pwd)
run=$here/liftoff-board-run.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/liftoff-run-test.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }
has() { if grep -q -e "$2" <<<"$1"; then ok "$3"; else bad "$3"; fi; }
hasnt() { if grep -q -e "$2" <<<"$1"; then bad "$3"; else ok "$3"; fi; }

if bash -n "$run"; then ok "bash -n"; else bad "bash -n"; fi
if bash -n "$0"; then ok "bash -n test"; else bad "bash -n test"; fi
if command -v shellcheck > /dev/null 2>&1; then
	if shellcheck -x "$run" "$0"; then ok "shellcheck"; else bad "shellcheck"; fi
else
	echo "skip shellcheck (not installed)"
fi

bins=$work/bins
mkdir "$bins"
for b in driver_real liftoff-crosscheck; do
	printf '#!/bin/sh\necho fake\n' > "$bins/$b"
done
frames=$work/m1.xcheck
echo "frame m1" > "$frames"

# --- dry run (no BOARD_SSH needed, no ssh run)
out=$(env -u BOARD_SSH "$run" --dry-run --bin-dir "$bins" --frames "$frames" \
	--device /dev/dri/card1 --iterations 5 --display-unit weston --out "$work/o" 2>&1)
rc=$?
if [ $rc -eq 0 ]; then ok "dry-run exit 0"; else bad "dry-run exit $rc"; fi
has "$out" 'mktemp -d /tmp/liftoff-board' "dry-run: fresh /tmp dir"
has "$out" 'display-guard.sh detect' "dry-run: guard detect"
has "$out" 'systemctl stop weston.service' "dry-run: unit stop"
has "$out" 'systemctl start weston.service' "dry-run: unit start"
has "$out" 'driver_real --device /dev/dri/card1 frames.xcheck > liftoff.out' "dry-run: driver_real"
has "$out" 'liftoff-crosscheck real frames.xcheck --device /dev/dri/card1 --liftoff liftoff.out --iterations 5 --out result.txt' "dry-run: crosscheck"
has "$out" 'rm -rf /tmp/liftoff-board' "dry-run: cleanup"
if [ ! -e "$work/o" ]; then ok "dry-run creates no output dir"; else bad "dry-run created output dir"; fi
for w in reboot modprobe insmod udevadm flash; do
	hasnt "$out" "$w" "dry-run: no $w"
done

# --- argument refusals
refuse() {
	"$run" --dry-run --bin-dir "$bins" --frames "$frames" --out "$work/o" "$@" > /dev/null 2>&1
	rc=$?
	if [ $rc -eq 2 ]; then ok "refuses: $*"; else bad "accepts: $* (rc=$rc)"; fi
}
refuse --device /dev/dri/card0\;reboot
refuse --device /dev/sda
refuse --device /dev/dri/card0 --iterations 0
refuse --device /dev/dri/card0 --iterations '1;id'
refuse --device /dev/dri/card0 --display-unit 'weston;reboot'
refuse --device /dev/dri/card0 --display-unit 'a b'
"$run" --dry-run --bin-dir "$bins" --frames "$work/none.xcheck" --device /dev/dri/card0 --out "$work/o" > /dev/null 2>&1
if [ $? -eq 2 ]; then ok "refuses missing frames"; else bad "missing frames"; fi
mkdir "$work/empty"
"$run" --dry-run --bin-dir "$work/empty" --frames "$frames" --device /dev/dri/card0 --out "$work/o" > /dev/null 2>&1
if [ $? -eq 2 ]; then ok "refuses bin-dir without binaries"; else bad "empty bin-dir"; fi

# --- dry run with --timeout-ns
out=$(env -u BOARD_SSH "$run" --dry-run --bin-dir "$bins" --frames "$frames" \
	--device /dev/dri/card1 --timeout-ns 5000000000 --out "$work/o" 2>&1)
has "$out" 'driver_real --device /dev/dri/card1 --timeout-ns 5000000000 frames.xcheck > liftoff.out' "dry-run: timeout passed to driver_real"
out=$(env -u BOARD_SSH "$run" --dry-run --bin-dir "$bins" --frames "$frames" \
	--device /dev/dri/card1 --out "$work/o" 2>&1)
hasnt "$out" 'timeout' "dry-run: no timeout without the option"
refuse --device /dev/dri/card0 --timeout-ns 0
refuse --device /dev/dri/card0 --timeout-ns 000
refuse --device /dev/dri/card0 --timeout-ns -5
refuse --device /dev/dri/card0 --timeout-ns 1.5
refuse --device /dev/dri/card0 --timeout-ns '5;id'
refuse --device /dev/dri/card0 --timeout-ns ''
refuse --device /dev/dri/card0 --timeout-ns

# --- fake ssh
cat > "$work/ssh" <<'FAKE'
#!/bin/sh
for last; do :; done
echo "$last" >> "$FAKE_LOG"
case $last in
mktemp*) echo /tmp/liftoff-board.FAKE01 ;;
tar*) cat > /dev/null ;;
chmod*) ;;
'uname -r') echo 6.12.99-fake ;;
*display-guard.sh*detect*) echo weston.service ;;
'systemctl is-active'*)
	n=$(wc -l < "$FAKE_STATE" 2>/dev/null || echo 0)
	if [ -e "$FAKE_STOPPED" ] && [ ! -e "$FAKE_STARTED" ]; then echo inactive; exit 3; fi
	if [ -n "${FAKE_START_FAILS:-}" ] && [ -e "$FAKE_STARTED" ]; then echo failed; exit 3; fi
	[ -n "${FAKE_UNIT_INACTIVE:-}" ] && { echo inactive; exit 3; }
	echo active ;;
*'systemctl stop'*) touch "$FAKE_STOPPED" ;;
*'systemctl start'*) touch "$FAKE_STARTED" ;;
for*) echo "mode card1-HDMI-A-1 1920x1080" ;;
*driver_real*) echo "liftoff frame m1" > /dev/null; exit "${FAKE_DRV_RC:-0}" ;;
*liftoff-crosscheck*) exit "${FAKE_X_RC:-0}" ;;
'cat '*/result.txt) echo "result from secretuser at secrethost $FAKE_ADDR" ;;
'cat '*/liftoff.out) echo "frame m1 plane 31" ;;
'cat '*) echo "log secrethost" ;;
'rm -rf'*) touch "$FAKE_GONE" ;;
'ls -d'*) [ -e "$FAKE_GONE" ] && exit 1; exit 0 ;;
esac
FAKE
chmod +x "$work/ssh"
export SSH_BIN=$work/ssh FAKE_LOG=$work/log FAKE_GONE=$work/gone FAKE_STOPPED=$work/stopped
export FAKE_STARTED=$work/started FAKE_STATE=$work/state LIFTOFF_BOARD_WAIT=0
FAKE_ADDR=$(printf "%s.%s.%s.%s" 192 0 2 7); export FAKE_ADDR
at=@
export BOARD_SSH="-o BatchMode=yes secretuser${at}secrethost"
reset() { rm -f "$work/gone" "$work/stopped" "$work/started" "$work/log"; }

# --- good run with a display unit
reset
o=$work/run1
out=$("$run" --bin-dir "$bins" --frames "$frames" --device /dev/dri/card1 \
	--iterations 3 --display-unit weston --out "$o" 2>&1)
rc=$?
if [ $rc -eq 0 ]; then ok "run exit 0"; else bad "run exit $rc"; echo "$out" | sed 's/^/  | /'; fi
has "$out" '^run: ok$' "verdict run: ok"
has "$out" '^restore: ok$' "verdict restore: ok"
has "$out" 'kernel=6.12.99-fake' "summary has uname"
has "$out" 'UNIT weston.service: active again' "unit active again"
has "$out" 'CLEANUP: board work directory removed' "cleanup reported"
if [ -e "$work/stopped" ] && [ -e "$work/started" ]; then ok "unit stopped and started"; else bad "unit stop/start"; fi
if [ -s "$o/result.txt" ] && [ -s "$o/liftoff.out" ]; then ok "outputs fetched"; else bad "outputs fetched"; fi
if grep -rq -e secretuser -e secrethost -e "$FAKE_ADDR" "$o" || grep -q -e secretuser -e secrethost -e "$FAKE_ADDR" <<<"$out"; then
	bad "login or address found in outputs"
else ok "no login or address in outputs"; fi
if grep -q 'mode card1' "$o/summary.txt"; then ok "display mode recorded"; else bad "mode recorded"; fi

# --- header without --timeout-ns, and no passthrough
has "$(cat "$o/header.txt")" '^timeout_ns=default$' "header: timeout_ns=default"
hasnt "$(cat "$work/log")" 'timeout-ns' "no timeout passed to the board by default"

# --- with --timeout-ns: passthrough as seen by the fake ssh, and header
reset
out=$("$run" --bin-dir "$bins" --frames "$frames" --device /dev/dri/card1 \
	--timeout-ns 7000000000 --out "$work/run1t" 2>&1)
rc=$?
if [ $rc -eq 0 ]; then ok "timeout run exit 0"; else bad "timeout run exit $rc"; fi
has "$(cat "$work/log")" './driver_real --device /dev/dri/card1 --timeout-ns 7000000000 frames.xcheck > liftoff.out' "ssh sees --timeout-ns before the frames"
hasnt "$(grep liftoff-crosscheck "$work/log")" 'timeout-ns' "crosscheck gets no timeout"
has "$(cat "$work/run1t/header.txt")" '^timeout_ns=7000000000$' "header: timeout_ns=N"

# --- without a display unit nothing is stopped
reset
out=$("$run" --bin-dir "$bins" --frames "$frames" --device /dev/dri/card0 --out "$work/run1b" 2>&1)
rc=$?
if [ $rc -eq 0 ] && [ ! -e "$work/stopped" ]; then ok "no unit: nothing stopped"; else bad "no unit (rc=$rc)"; fi

# --- inactive unit is not stopped nor started
reset
FAKE_UNIT_INACTIVE=1 "$run" --bin-dir "$bins" --frames "$frames" --device /dev/dri/card0 \
	--display-unit weston --out "$work/run1c" > /dev/null 2>&1
if [ ! -e "$work/stopped" ] && [ ! -e "$work/started" ]; then ok "inactive unit left alone"; else bad "inactive unit touched"; fi

# --- failure paths: restore still runs
reset
out=$(FAKE_DRV_RC=7 "$run" --bin-dir "$bins" --frames "$frames" --device /dev/dri/card1 \
	--display-unit weston --out "$work/run2" 2>&1)
rc=$?
if [ $rc -eq 1 ]; then ok "driver failure exits 1"; else bad "driver failure rc=$rc"; fi
has "$out" '^run: FAILED$' "driver failure: run: FAILED"
has "$out" '^restore: ok$' "driver failure: restore: ok"
if [ -e "$work/started" ] && [ -e "$work/gone" ]; then ok "driver failure: unit started, dir removed"; else bad "driver failure: no restore"; fi

reset
out=$(FAKE_X_RC=9 "$run" --bin-dir "$bins" --frames "$frames" --device /dev/dri/card1 \
	--display-unit weston --out "$work/run3" 2>&1)
rc=$?
if [ $rc -eq 1 ] && [ -e "$work/started" ] && [ -e "$work/gone" ]; then ok "crosscheck failure: restored"; else bad "crosscheck failure (rc=$rc)"; fi
has "$out" '^run: FAILED$' "crosscheck failure: run: FAILED"

# interrupted run: the trap restores
reset
cat > "$work/ssh-int" <<'FAKE'
#!/bin/sh
for last; do :; done
case $last in
*'./driver_real '*) touch "$FAKE_STOPPED.seen"; kill -TERM "$PPID"; sleep 1; exit 0 ;;
esac
exec "$FAKE_REAL" "$@"
FAKE
chmod +x "$work/ssh-int"
FAKE_REAL=$work/ssh SSH_BIN=$work/ssh-int "$run" --bin-dir "$bins" --frames "$frames" \
	--device /dev/dri/card1 --display-unit weston --out "$work/run4" > "$work/run4.txt" 2>&1
if [ -e "$work/started" ] && [ -e "$work/gone" ]; then ok "SIGTERM: unit started, dir removed"; else bad "SIGTERM: no restore"; sed 's/^/  | /' "$work/run4.txt"; ls "$work"; fi
has "$(cat "$work/run4.txt")" '^restore: ok$' "SIGTERM: restore verdict"

# unit does not come back: restore FAILED, exit 3
reset
out=$(FAKE_START_FAILS=1 "$run" --bin-dir "$bins" --frames "$frames" --device /dev/dri/card1 \
	--display-unit weston --out "$work/run5" 2>&1)
rc=$?
if [ $rc -eq 3 ]; then ok "unit not active again exits 3"; else bad "unit failure rc=$rc"; fi
has "$out" '^restore: FAILED$' "restore: FAILED reported"
has "$out" 'NOT active after start' "unit failure reported"

# --- scrub is word-bounded for the user part (made-up names only)
eval "$(sed -n '/^scrub() {/,/^}/p' "$run")"
sc() { BOARD_SSH=$1 scrub; }
want() { # want TARGET INPUT EXPECTED NAME
	local got
	got=$(printf '%s\n' "$2" | sc "$1")
	if [ "$got" = "$3" ]; then ok "scrub: $4"; else bad "scrub: $4 (got '$got')"; fi
}
want "xy${at}labhost" 'alpha-pixel' 'alpha-pixel' "two-letter user keeps alpha-pixel"
want "xy${at}labhost" 'Linux 6.1.0-xy-arm64 rxy' 'Linux 6.1.0-xy-arm64 rxy' "two-letter user keeps kernel string"
want "pi${at}labhost" 'rpi-kernel 6.6.31+rpt-rpi-v8' 'rpi-kernel 6.6.31+rpt-rpi-v8' "user pi keeps rpi"
want "xy${at}labhost" 'login xy on tty' 'login <board> on tty' "standalone user replaced"
want "xy${at}labhost" 'xy xy xy' '<board> <board> <board>' "adjacent standalone users replaced"
want "xy${at}labhost" 'xy@labhost:~$ (xy)' '<board>:~$ (<board>)' "user@host and bracketed user replaced"
want "xy${at}labhost" 'host labhost.example labhost' 'host <board>.example <board>' "host replaced everywhere"
want "-o User=xy labhost" 'alpha-pixel labhost User=xy' 'alpha-pixel <board> <board>' "-o User=x host form"
want "-o BatchMode=yes" 'alpha-pixel' 'alpha-pixel' "options only: nothing scrubbed"

if [ $fail -eq 0 ]; then echo "PASS liftoff-board-run.test.sh"; else echo FAILED; exit 1; fi
