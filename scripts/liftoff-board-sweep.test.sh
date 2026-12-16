#!/bin/bash
# Host test for liftoff-board-sweep.sh with a stub runner. No board is used.
set -u
here=$(cd "$(dirname "$0")" && pwd)
sweep=$here/liftoff-board-sweep.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/liftoff-sweep-test.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }
has() { if grep -q -e "$2" <<<"$1"; then ok "$3"; else bad "$3"; fi; }
hasnt() { if grep -q -e "$2" <<<"$1"; then bad "$3"; else ok "$3"; fi; }

bash -n "$sweep" && ok "bash -n" || bad "bash -n"
bash -n "$0" && ok "bash -n test" || bad "bash -n test"
if command -v shellcheck > /dev/null 2>&1; then
	shellcheck -x "$sweep" "$0" && ok shellcheck || bad shellcheck
fi

sd=$work/sweep
mkdir -p "$sd/findings"
for n in t.o.b.0001 t.o.a.0002 t.o.a.0001; do echo "frame $n" > "$sd/$n.xcheck"; done
echo x > "$sd/findings/f.xcheck"
echo x > "$sd/notes.txt"

# stub runner: logs its arguments; FAIL_RESTORE / FAIL_RUN name a chunk
stub=$work/stub.sh
cat > "$stub" <<'STUB'
#!/bin/bash
echo "$*" >> "$STUB_LOG"
frames= dry=0
while [ $# -gt 0 ]; do
	case $1 in --frames) frames=$2; shift 2 ;; --dry-run) dry=1; shift ;; *) shift ;; esac
done
n=$(basename "$frames" .xcheck)
if [ $dry -eq 1 ]; then echo "restore: ok|FAILED"; echo "run: ok|FAILED"; exit 0; fi
if [ "${FAIL_RESTORE:-}" = "$n" ]; then echo "restore: FAILED"; echo "run: FAILED"; exit 3; fi
if [ "${FAIL_RUN:-}" = "$n" ]; then echo "restore: ok"; echo "run: FAILED"; exit 1; fi
if [ "${NO_VERDICT:-}" = "$n" ]; then exit 2; fi
echo "restore: ok"; echo "run: ok"
STUB
export LIFTOFF_BOARD_RUN=$stub STUB_LOG=$work/log

# --- order, pass-through, success
: > "$work/log"
out=$("$sweep" --sweep-dir "$sd" --out "$work/o" --bin-dir /b --device /dev/dri/card1 \
	--iterations 3 --timeout-ns 500 --display-unit weston 2>&1)
rc=$?
[ $rc -eq 0 ] && ok "success exit 0" || bad "success exit $rc"
[ "$(wc -l < "$work/log")" -eq 3 ] && ok "3 runner calls (no findings/, no txt)" || bad "runner call count"
order=$(sed -E 's/.*--frames [^ ]*\/([^ ]*)\.xcheck.*/\1/' "$work/log" | tr '\n' ' ')
[ "$order" = "t.o.a.0001 t.o.a.0002 t.o.b.0001 " ] && ok "sorted order" || bad "order: $order"
has "$(head -n 1 "$work/log")" '^--bin-dir /b --device /dev/dri/card1 --iterations 3 --timeout-ns 500 --display-unit weston --frames .*t.o.a.0001.xcheck --out '"$work"'/o/t.o.a.0001$' "pass-through unchanged, out per chunk"
has "$out" '^restore: ok$' "final restore ok"
has "$out" '^run: ok$' "final run ok"
has "$out" 'chunk t.o.b.0001: restore: ok run: ok' "per-chunk verdict"
hasnt "$out" 'findings' "findings/ untouched"

# --- restore failure stops
: > "$work/log"
out=$(FAIL_RESTORE=t.o.a.0002 "$sweep" --sweep-dir "$sd" --out "$work/o" --bin-dir /b 2>&1)
rc=$?
[ $rc -eq 3 ] && ok "restore failure exit 3" || bad "restore failure exit $rc"
[ "$(wc -l < "$work/log")" -eq 2 ] && ok "stopped after failing chunk" || bad "did not stop"
has "$out" '^restore: FAILED$' "final restore FAILED"
has "$out" '^run: FAILED$' "final run FAILED"
hasnt "$out" 'chunk t.o.b.0001' "later chunk not run"

# --- run failure with restore ok continues
: > "$work/log"
out=$(FAIL_RUN=t.o.a.0001 "$sweep" --sweep-dir "$sd" --out "$work/o" --bin-dir /b 2>&1)
rc=$?
[ $rc -eq 1 ] && ok "run failure exit 1" || bad "run failure exit $rc"
[ "$(wc -l < "$work/log")" -eq 3 ] && ok "continued after run failure" || bad "stopped on run failure"
has "$out" '^restore: ok$' "restore ok"
has "$out" '^run: FAILED$' "run FAILED"

# --- missing verdict counts as restore failure
: > "$work/log"
out=$(NO_VERDICT=t.o.a.0001 "$sweep" --sweep-dir "$sd" --out "$work/o" --bin-dir /b 2>&1)
[ "$(wc -l < "$work/log")" -eq 1 ] && has "$out" '^restore: FAILED$' "missing verdict stops" || bad "missing verdict"

# --- dry run
: > "$work/log"
out=$("$sweep" --dry-run --sweep-dir "$sd" --out "$work/o" --bin-dir /b 2>&1)
rc=$?
[ $rc -eq 0 ] && ok "dry-run exit 0" || bad "dry-run exit $rc"
has "$out" 'chunk t.o.a.0001: dry-run' "dry-run verdict"
has "$(cat "$work/log")" '--dry-run' "dry-run passed through"
[ ! -e "$work/o" ] && ok "dry-run creates nothing" || bad "dry-run created output"

# --- refusals
for args in "--out $work/o" "--sweep-dir $work/none --out $work/o" "--sweep-dir $sd" \
	"--sweep-dir $sd --out $work/o --frames x.xcheck"; do
	# shellcheck disable=SC2086
	"$sweep" $args > /dev/null 2>&1
	[ $? -eq 2 ] && ok "refuses: $args" || bad "accepts: $args"
done
mkdir "$work/empty"
"$sweep" --sweep-dir "$work/empty" --out "$work/o" > /dev/null 2>&1
[ $? -eq 2 ] && ok "refuses empty dir" || bad "empty dir"

# --- default runner is the sibling script
grep -q 'here/liftoff-board-run.sh' "$sweep" && ok "default runner" || bad "default runner"

[ $fail -eq 0 ] && echo "all ok" || echo "FAILED"
exit $fail
