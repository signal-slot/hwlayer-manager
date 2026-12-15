#!/bin/bash
# Host test for liftoff-report-lint.sh: runs it on the samples under
# scripts/testdata/liftoff-report-lint/ and checks exit codes and messages.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/liftoff-report-lint.sh
data=$here/testdata/liftoff-report-lint
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
# The private-data sample is written at run time so no address literal is stored.
ip=$(printf "%s.%s.%s.%s" 192 168 1 20)
kind=USB; tty=/dev/tty${kind}0; at=@; tsnet=".ts"".net"
printf '%s\n' "# Board run report 2026-11-29" "" "Connected to $ip over $tty." "Login root${at}board${tsnet} and pi${at}raspberrypi.local." > "$tmp/fail-private.md"
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }
has() { if grep -q -e "$2" <<<"$1"; then ok "$3"; else bad "$3"; fi; }
hasnt() { if grep -q -e "$2" <<<"$1"; then bad "$3"; else ok "$3"; fi; }
expect_rc() { if [ "$1" -eq "$2" ]; then ok "$3"; else bad "$3 (exit $1)"; fi; }
run() { bash "$script" "$@"; }

if bash -n "$script"; then ok "bash -n"; else bad "bash -n"; fi

out=$(run "$data/pass.md" 2>&1); rc=$?
expect_rc $rc 0 "pass.md exit 0"
if [ -z "$out" ]; then ok "pass.md silent"; else bad "pass.md output: $out"; fi

out=$(run "$data/fail-undated.md" 2>&1); rc=$?
expect_rc $rc 1 "undated exit 1"
has "$out" "fail-undated.md:7: timing without a date" "undated table row reported"
has "$out" "fail-undated.md:9: timing without a date" "undated sentence reported"

out=$(run "$tmp/fail-private.md" 2>&1); rc=$?
expect_rc $rc 1 "private exit 1"
has "$out" "fail-private.md:3: private data" "line 3 reported"
has "$out" "fail-private.md:4: private data" "line 4 reported"

out=$(run "$data/pass.md" "$tmp/fail-private.md" 2>&1); rc=$?
expect_rc $rc 1 "mixed exit 1"
hasnt "$out" "pass.md:" "clean file not named"

out=$(run "$data/liftoff-board-test-2026-12-14.md" 2>&1); rc=$?
expect_rc $rc 0 "(c) passing dated page exit 0"
if [ -z "$out" ]; then ok "(c) passing page silent"; else bad "(c) passing page output: $out"; fi

out=$(run "$data/liftoff-board-nophrase-2026-12-14.md" 2>&1); rc=$?
expect_rc $rc 1 "(c) no phrase exit 1"
has "$out" "nophrase-2026-12-14.md:1: missing the phrase" "(c) missing phrase reported"

out=$(run "$data/liftoff-board-claim-2026-12-14.md" 2>&1); rc=$?
expect_rc $rc 1 "(c) milestone claim exit 1"
has "$out" "claim-2026-12-14.md:4: claims a hardware milestone" "(c) claim line reported"

out=$(run "$data/liftoff-board-nodate-2026-12-14.md" 2>&1); rc=$?
expect_rc $rc 1 "(c) undated heading exit 1"
has "$out" "nodate-2026-12-14.md:1: first heading has no ISO date" "(c) heading reported"

out=$(run "$data/fail-undated.md" 2>&1)
hasnt "$out" "portability evidence" "(c) skipped for non-matching names"

run >/dev/null 2>&1; expect_rc $? 2 "no args exit 2"
run "$data/missing.md" >/dev/null 2>&1; expect_rc $? 2 "missing file exit 2"

if [ $fail -eq 0 ]; then echo "all ok"; else echo "FAILED"; fi
exit $fail
