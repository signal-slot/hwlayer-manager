#!/bin/bash
# Host test for release-producer-board-run.sh with a fake harness and guard.
here=$(cd "$(dirname "$0")" && pwd)
run=$here/release-producer-board-run.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/rpbr.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT
fail=0
check() { if [ "$2" = "$3" ]; then echo "ok $1"; else echo "FAIL $1: got '$2' want '$3'"; fail=1; fi; }

cat > "$t/guard" <<'EOS'
#!/bin/sh
echo "$1" >> "$GUARD_LOG"
[ "$1" = stop ] && : > "$2"
exit 0
EOS
cat > "$t/harness" <<'EOS'
#!/bin/sh
[ "$1" = fence-caps ] && { echo "plane 1: OUT_FENCE_PTR yes"; exit 0; }
echo "release_fence buffer=1 signalled_on_receipt=no"
echo "release_fence buffer=2 signalled_on_receipt=yes"
echo "release_fence_wait buffer=1 signalled=yes wait_us=40 was_pending=yes"
echo "release_fence_wait buffer=2 signalled=yes wait_us=7 was_pending=no"
echo "release_fence buffer=3 signalled_on_receipt=no"
echo "release_fence_wait buffer=3 signalled=yes wait_us=1200 was_pending=yes"
[ "$HMODE" = sleep ] && { : > "$HSTARTED"; sleep 30; }
exit "${HEXIT:-0}"
EOS
chmod +x "$t/guard" "$t/harness"
export DISPLAY_GUARD=$t/guard

go() { out=$t/$1; export GUARD_LOG=$t/$1.log; : > "$GUARD_LOG"; }
files="pending-counts.txt environment.txt fence-caps.txt board-tmp-before.txt board-tmp-after.txt run-output.txt exit-status.txt dmesg.txt"
haveall() { for f in $files; do [ -f "$out/$f" ] || { echo "missing $f"; return; }; done; echo all; }

go ok; HEXIT=0 sh "$run" "$t/harness" "$out" -- run --producers external >"$t/ok.stdout" 2>&1; rc=$?
check success-rc "$rc" 0
check success-calls "$(tr '\n' ' ' < "$GUARD_LOG")" "stop restore "
check success-files "$(haveall)" all
check success-status "$(cat "$out/exit-status.txt")" 0
grep -q release_fence "$out/run-output.txt"; check success-output $? 0
grep -q OUT_FENCE_PTR "$out/fence-caps.txt"; check success-caps $? 0

want="release_fences_received=3 signalled_on_receipt_no=2 waits=3 waits_was_pending_yes=2 pending_wait_us_max=1200"
check counts-file "$(tr '\n' ' ' < "$out/pending-counts.txt" | sed 's/ $//')" "$want"
for l in $want; do grep -qx "$l" "$t/ok.stdout" || echo "FAIL counts-stdout $l"; done
check counts-stdout "$(grep -cE '^(release_fences_received|signalled_on_receipt_no|waits|waits_was_pending_yes|pending_wait_us_max)=' "$t/ok.stdout")" 5

go fail; HEXIT=1 sh "$run" "$t/harness" "$out" -- run >/dev/null 2>&1; rc=$?
check fail-rc "$rc" 1
check fail-calls "$(tr '\n' ' ' < "$GUARD_LOG")" "stop restore "
check fail-files "$(haveall)" all
check fail-status "$(cat "$out/exit-status.txt")" 1

go term; export HSTARTED=$t/started; rm -f "$HSTARTED"
HMODE=sleep sh "$run" "$t/harness" "$out" -- run >/dev/null 2>&1 &
pid=$!
i=0; while [ ! -f "$HSTARTED" ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done
kill -TERM "$pid"; wait "$pid"; rc=$?
check term-rc "$rc" 143
check term-calls "$(tr '\n' ' ' < "$GUARD_LOG")" "stop restore "
check term-after "$([ -f "$out/board-tmp-after.txt" ] && echo yes)" yes
unset HMODE

go dry; DRY_RUN=1 sh "$run" "$t/harness" "$out" -- run > "$t/dry.txt" 2>&1; rc=$?
check dry-rc "$rc" 0
check dry-no-calls "$(wc -c < "$GUARD_LOG" | tr -d ' ')" 0
check dry-no-dir "$([ -e "$out" ] && echo yes || echo no)" no
check dry-steps "$(grep -c ' [1-7] ' "$t/dry.txt")" 7
check dry-step-6b "$(grep -c ' 6b .*pending-counts.txt' "$t/dry.txt")" 1

"$here/check-busybox-sh.sh" "$run" >/dev/null; check busybox-lint $? 0
"$here/check-board-scripts-posix.sh" "$run" | grep -q '^ok'; check posix-lint $? 0
exit $fail
