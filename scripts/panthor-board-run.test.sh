#!/bin/bash
# Host test for panthor-board-run.sh with a fake harness and guard (PATH-free:
# both are passed by path).
here=$(cd "$(dirname "$0")" && pwd)
run=$here/panthor-board-run.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/pbr.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT
fail=0
check() { if [ "$2" = "$3" ]; then echo "ok $1"; else echo "FAIL $1: got '$2' want '$3'"; fail=1; fi; }

cat > "$t/guard" <<'EOS'
#!/bin/sh
echo "guard $1" >> "$CALL_LOG"
[ "$1" = stop ] && : > "$2"
exit "${GUARD_EXIT:-0}"
EOS
cat > "$t/harness" <<'EOS'
#!/bin/sh
echo "harness $*" >> "$CALL_LOG"
echo "output of $1"
exit "${HEXIT:-0}"
EOS
chmod +x "$t/guard" "$t/harness"
export DISPLAY_GUARD=$t/guard CALL_LOG=$t/calls

# order of calls
: > "$CALL_LOG"
sh "$run" "$t/harness" "$t/o1" > "$t/o1.log" 2>&1
check exit0 "$?" 0
want="harness fence-caps
harness panthor-probe
guard stop
harness fences --fence-source panthor --hold-ms 3000 --trace $t/o1/fences-trace.txt
harness fences --fence-source panthor --hold-ms 5000
harness implicit --fence-source panthor --hold-ms 3000
guard restore"
check order "$(cat "$CALL_LOG")" "$want"
for f in environment.txt fence-caps.txt panthor-probe.txt fences.txt fences-hold5000.txt implicit-sync.txt exit-status.txt fence-order.txt; do
	[ -f "$t/o1/$f" ] && r=yes || r=no
	check "file $f" "$r" yes
done
# wording: the no-connector line says what each tool prints (host sysfs decides whether it appears)
if grep -q "no connector is connected" "$t/o1/environment.txt"; then
	grep "no connector is connected" "$t/o1/environment.txt" | grep -q "print FAIL no connected output.*summary.*BLOCKED"; r=$?
else
	r=0
fi
check env-wording-line "$r" 0
grep -q "the harness scenarios will print FAIL no connected output, and the run summary counts that as BLOCKED" "$run"; check env-wording-source "$?" 0
[ -e "$t/o1/display-guard-state" ] && r=left || r=removed
check state-removed "$r" removed

# HOLD_MS honoured, 4000 allowed
: > "$CALL_LOG"
HOLD_MS=4000 sh "$run" "$t/harness" "$t/o2" > /dev/null 2>&1
check hold4000 "$(grep -c -- '--hold-ms 4000' "$CALL_LOG")" 2

# refusals: nothing runs
for h in 4001 5000 abc 0 -1; do
	: > "$CALL_LOG"
	HOLD_MS=$h sh "$run" "$t/harness" "$t/o3" > /dev/null 2>&1
	check "refuse $h rc" "$?" 2
	check "refuse $h calls" "$(wc -c < "$CALL_LOG" | tr -d ' ')" 0
done

# a failing scenario does not skip the restore
: > "$CALL_LOG"
HEXIT=1 sh "$run" "$t/harness" "$t/o4" > /dev/null 2>&1
check fail-still-restores "$(tail -n 1 "$CALL_LOG")" "guard restore"

# guard stop failure: no scenario, still a restore, exit 1
: > "$CALL_LOG"
GUARD_EXIT=1 sh "$run" "$t/harness" "$t/o5" > /dev/null 2>&1
check stopfail-rc "$?" 1
check stopfail-calls "$(grep -c 'harness fences\|implicit' "$CALL_LOG")" 0

# dry run touches nothing
: > "$CALL_LOG"
DRY_RUN=1 sh "$run" "$t/harness" "$t/o6" > "$t/dry.log" 2>&1
check dry-rc "$?" 0
check dry-calls "$(wc -c < "$CALL_LOG" | tr -d ' ')" 0
[ -e "$t/o6" ] && r=made || r=none
check dry-nodir "$r" none

# no address, user name or device path in the script
grep -Eq '(/dev/tty|[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+|[a-z]@[a-z])' "$run" && r=found || r=none
check no-secrets "$r" none
if command -v shellcheck > /dev/null 2>&1; then
	shellcheck -s sh "$run" > /dev/null 2>&1
	check shellcheck "$?" 0
fi
exit "$fail"
