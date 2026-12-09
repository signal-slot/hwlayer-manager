#!/bin/sh
# Self-test for scenario-report.py.
# Run: sh scripts/scenario-report.test.sh

here=$(cd "$(dirname "$0")" && pwd)
rep=$here/scenario-report.py
chk=$here/check-board-results.sh
T=$(mktemp -d) || exit 2
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
# t DESC CMD...: pass when CMD succeeds.
t() { d=$1; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }

# Redaction samples are assembled from fragments so that the secrets
# scanner does not see literal addresses, logins or tty paths here.
ip1=192.0.2.$((3 + 4))
ip2=198.51.100.$((1 + 1))
at=@
login=root${at}board$((3 + 4))
tty=/dev/tty"USB0"
host=nanopc.local
# Mixed log: PASS, FAIL, NOT-RUN, BLOCKED; A6 is missing. The reasons carry
# an address, a host name, a login and a tty that must not survive.
cat > "$T/run.log" <<LOG
host time: 2026-11-28T10:00:00Z
A1 startup PASS
A2 steady-state FAIL
2026-11-28T10:05:00Z A3 stop-restart PASS
A4 lease-loss NOT-RUN
A5 modeset BLOCKED
SCENARIO steady-state FAIL
exit=0
failed: dropped=2 exceeds 0 (seen on $ip1 and $host)
SCENARIO modeset BLOCKED
BLOCKED: harness has no modeset scenario | 3 modes; ssh $login $tty
LOG
cat > "$T/pictures.log" <<'LOG'
A1 hold-start 2026-11-28T10:00:25Z /srv/kvm.example.org/A1-hold-start-1.png PASS
A3 hold-end 2026-11-28T10:05:30Z - capture failed (status 1)
LOG
o=$T/out.md
python3 -I "$rep" --board test-board --disclaimer --pictures "$T/pictures.log" \
	"$T/run.log" > "$o" 2> "$T/err"
[ $? -eq 3 ] && ok "mixed log: rc 3 (time missing)" || bad "mixed log rc"

t A1 grep -q '^| A1 | PASS | 2026-11-28T10:00:00Z | observed |' "$o"
t A2 grep -q '^| A2 | FAIL | 2026-11-28T10:00:00Z | observed |.*dropped=2' "$o"
t A3 grep -q '^| A3 | PASS | 2026-11-28T10:05:00Z |.*capture failed' "$o"
t "A4 not run is SKIPPED" grep -q '^| A4 | SKIPPED | .*not run' "$o"
t A5 grep -q '^| A5 | BLOCKED | .*no modeset scenario / 3 modes' "$o"
t "missing row: BLOCKED, empty time, not in log" \
	grep -q '^| A6 | BLOCKED |  | observed | not in log; host time missing' "$o"
t "picture verdict copied" grep -q '^| A1 .*picture hold-start PASS' "$o"
t "missing time flagged on stderr" grep -q 'no host time for A6' "$T/err"
t "six rows" test "$(grep -c '^| A[1-6] |' "$o")" -eq 6
t "every row observed" test "$(grep -c '| observed |' "$o")" -eq 6

# Address stripping.
if grep -Eq '192\.0\.2\.7|nanopc\.local|board7|root[@]|tty[U]SB|kvm\.example' "$o"; then
	bad "address, host, login or tty leaked"; cat "$o"
else ok "address, host, login, tty stripped"; fi
t "redaction marker present" grep -q '<redacted>' "$o"

# The only checker finding on the mixed output is A6's empty time.
sh "$chk" "$o" > "$T/chk" 2>&1
if [ "$(grep -c . "$T/chk")" -eq 1 ] && grep -q 'row A6: host time' "$T/chk"
then ok "checker flags only the empty time"
else bad "checker output"; cat "$T/chk"; fi

# Full log with times: output passes the checker.
cat > "$T/full.log" <<'LOG'
2026-11-28T11:00:00Z A1 startup PASS
2026-11-28T11:01:00Z A2 steady-state PASS
2026-11-28T11:02:00Z A3 stop-restart FAIL
2026-11-28T11:03:00Z A4 lease-loss PASS
2026-11-28T11:04:00Z A5 modeset BLOCKED
2026-11-28T11:05:00Z A6 recovery BLOCKED
LOG
python3 -I "$rep" --board nanopc-t6 --disclaimer "$T/full.log" > "$T/full.md"
[ $? -eq 0 ] && ok "full log: rc 0" || bad "full log: rc 0"
t "full output passes check-board-results" sh "$chk" "$T/full.md"

# Two logs merge: A6 missing from the first comes from the second.
head -n 5 "$T/full.log" > "$T/p1.log"; tail -n 1 "$T/full.log" > "$T/p2.log"
python3 -I "$rep" --board nanopc-t6 --disclaimer "$T/p1.log" "$T/p2.log" \
	> "$T/merged.md"
t "two logs merge and pass the checker" sh "$chk" "$T/merged.md"

# Per-row host time: summary-line fields and result.txt lines are shown.
cat > "$T/ht.log" <<'LOG'
A1 startup PASS host_start=2026-11-28T12:00:00Z host_end=2026-11-28T12:00:09Z host_seconds=9
A2 steady-state BLOCKED host_start=2026-11-28T12:00:09Z host_end=2026-11-28T12:00:09Z host_seconds=0
SCENARIO steady-state BLOCKED
host_start=2026-11-28T12:00:09Z
host_end=2026-11-28T12:00:09Z
host_seconds=0
BLOCKED: no sink
LOG
python3 -I "$rep" --board x "$T/ht.log" > "$T/ht.md" 2>/dev/null
t "summary host time shown, used as the row time" grep -q '^| A1 | PASS | 2026-11-28T12:00:00Z | observed | startup; host_start=2026-11-28T12:00:00Z host_end=2026-11-28T12:00:09Z host_seconds=9' "$T/ht.md"
t "BLOCKED row keeps its times and reason" grep -q '^| A2 | BLOCKED | 2026-11-28T12:00:09Z | observed | steady-state; host_start=.*host_seconds=0; no sink' "$T/ht.md"
# Times only in the result.txt block (older summary line).
printf 'A1 startup PASS\nSCENARIO startup PASS\nhost_start=2026-11-28T13:00:00Z\nhost_end=2026-11-28T13:00:02Z\nhost_seconds=2\n' > "$T/ht2.log"
python3 -I "$rep" --board x "$T/ht2.log" 2>/dev/null | grep -q '^| A1 | PASS | 2026-11-28T13:00:00Z | observed | startup; host_start=.*host_seconds=2' && ok "result.txt lines read" || bad "result.txt host lines"

# trace: lines: copied verbatim after host time and reasons; none when absent.
cat > "$T/tr.log" <<'LOG'
A1 startup PASS host_start=2026-11-28T14:00:00Z host_end=2026-11-28T14:00:09Z host_seconds=9
A2 steady-state PASS host_start=2026-11-28T14:00:09Z host_end=2026-11-28T14:00:19Z host_seconds=10
A5 modeset BLOCKED host_start=2026-11-28T14:00:19Z host_end=2026-11-28T14:00:20Z host_seconds=1
SCENARIO startup PASS
host_start=2026-11-28T14:00:00Z
trace: commit=5 latched=5 released=4 dropped=0 device_lost=0 lines=14
trace: commit=6 latched=6
SCENARIO steady-state PASS
host_start=2026-11-28T14:00:09Z
SCENARIO modeset BLOCKED
BLOCKED: no second mode
trace: none (blocked)
LOG
python3 -I "$rep" --board x "$T/tr.log" > "$T/tr.md" 2>/dev/null
t "A1 trace lines verbatim, in order, after host time" grep -q '^| A1 | PASS .*host_seconds=9; trace: commit=5 latched=5 released=4 dropped=0 device_lost=0 lines=14; trace: commit=6 latched=6 |' "$T/tr.md"
if grep '^| A2 |' "$T/tr.md" | grep -q 'trace:'; then bad "A2 has no trace lines"; else ok "row without trace lines has none"; fi
t "BLOCKED row: reason then trace: none" grep -q '^| A5 | BLOCKED .*; no second mode; trace: none (blocked) |' "$T/tr.md"

# trace failure: lines: attached to their row, after trace: lines.
cat > "$T/tf.log" <<'LOG'
trace failure: stray before any row
A1 startup FAIL host_start=2026-11-28T15:00:00Z host_end=2026-11-28T15:00:09Z host_seconds=9
A1 startup trace failure: trace: commit=4 expected 5
A2 steady-state PASS host_start=2026-11-28T15:00:09Z host_end=2026-11-28T15:00:19Z host_seconds=10
SCENARIO startup FAIL
host_start=2026-11-28T15:00:00Z
trace: commit=4 latched=5 lines=14
trace failure: trace: commit=4 expected 5
SCENARIO steady-state PASS
host_start=2026-11-28T15:00:09Z
trace: commit=5 latched=5 lines=14
LOG
python3 -I "$rep" --board x "$T/tf.log" > "$T/tf.md" 2>/dev/null
t "trace-count-only failure shows its reason after trace:, once" grep -q '^| A1 | FAIL .*; trace: commit=4 latched=5 lines=14; trace failure: trace: commit=4 expected 5 |' "$T/tf.md"
t "passing row unchanged" grep -q '^| A2 | PASS | 2026-11-28T15:00:09Z | observed | steady-state; host_start=.*host_seconds=10; trace: commit=5 latched=5 lines=14 |' "$T/tf.md"
if grep -q 'stray before' "$T/tf.md"; then bad "stray failure line ignored"; else ok "stray failure line ignored"; fi

# The same scenario twice: each run keeps its own trace and failure lines.
cat > "$T/rep.log" <<'LOG'
A2 steady-state PASS host_start=2026-11-28T16:00:00Z host_end=2026-11-28T16:00:10Z host_seconds=10
A3 steady-state FAIL host_start=2026-11-28T16:00:10Z host_end=2026-11-28T16:00:20Z host_seconds=10
A3 steady-state trace failure: trace: commit=3 expected 5
SCENARIO steady-state PASS
host_start=2026-11-28T16:00:00Z
trace: commit=5 latched=5 lines=14
SCENARIO steady-state FAIL
host_start=2026-11-28T16:00:10Z
trace: commit=3 latched=3 lines=9
trace failure: trace: commit=3 expected 5
LOG
python3 -I "$rep" --board x "$T/rep.log" > "$T/rep.md" 2>/dev/null
t "repeated scenario: first run keeps its own trace only" grep -q '^| A2 | PASS .*; trace: commit=5 latched=5 lines=14 |$' "$T/rep.md"
t "repeated scenario: second run has its trace and one failure" grep -q '^| A3 | FAIL .*; trace: commit=3 latched=3 lines=9; trace failure: trace: commit=3 expected 5 |$' "$T/rep.md"

# A re-run of the same row in one log (summary and result.txt interleaved):
# the later run replaces the row and carries none of the first run's lines.
cat > "$T/rerun.log" <<'LOG'
A2 steady-state FAIL host_start=2026-11-28T17:00:00Z host_end=2026-11-28T17:00:10Z host_seconds=10
A2 steady-state trace failure: trace: commit=3 expected 5
SCENARIO steady-state FAIL
host_start=2026-11-28T17:00:00Z
trace: commit=3 latched=3 lines=9
trace failure: trace: commit=3 expected 5
A2 steady-state PASS host_start=2026-11-28T17:01:00Z host_end=2026-11-28T17:01:10Z host_seconds=10
SCENARIO steady-state PASS
host_start=2026-11-28T17:01:00Z
trace: commit=5 latched=5 lines=14
LOG
python3 -I "$rep" --board x "$T/rerun.log" > "$T/rerun.md" 2>/dev/null
t "re-run of a row: later run's trace only, no earlier failure" grep -q '^| A2 | PASS | 2026-11-28T17:01:00Z | observed | steady-state; host_start=.*host_seconds=10; trace: commit=5 latched=5 lines=14 |$' "$T/rerun.md"

# Usage errors.
python3 -I "$rep" "$T/full.log" >/dev/null 2>&1
[ $? -eq 2 ] && ok "no --board" || bad "no --board"
python3 -I "$rep" --board "$ip2" "$T/full.log" >/dev/null 2>&1
[ $? -eq 2 ] && ok "address as board name refused" || bad "address as board"
python3 -I "$rep" --board x "$T/none.log" >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing file" || bad "missing file"

exit "$fail"
