#!/bin/sh
# Host test for galcore-orphan-ids.sh: dedup and order, --command (with and
# without --device), malformed lines, and exit codes 0, 1 and 2.
# Run: sh scripts/galcore-orphan-ids.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/galcore-orphan-ids.sh
root=$(mktemp -d "${TMPDIR:-.}/galcore-orphan-ids-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
run() {
    name=$1 want=$2; shift 2
    sh "$tool" "$@" >"$root/out" 2>"$root/err"
    got=$?
    if [ "$got" = "$want" ]; then ok "$name (exit $want)"; else
        bad "$name: exit $got, want $want"; cat "$root/out" "$root/err"; fi
}
out_is() {
    if [ "$(cat "$root/out")" = "$2" ]; then ok "$1"; else
        bad "$1: got '$(cat "$root/out")'"; fi
}

cat >"$root/a.log" <<'L'
noise line
galcore_fence point=1 signal_id=7
galcore_fence point=2 signal_id=9
galcore_fence point=3 signal_id=7
galcore_fence point=4 signal_id=
galcore_fence point=5 signal_id=abc
galcore_fence point=6
galcore_fence signal_id=12
galcore_fence_other point=1 signal_id=99
L
printf 'galcore_fence point=8 signal_id=3\ngalcore_fence point=9 signal_id=9\n' >"$root/b.log"
echo "nothing here" >"$root/none.log"
: >"$root/empty.log"

run "ids" 0 "$root/a.log"
out_is "dedup, in order" "7
9"
if [ "$(grep -c malformed "$root/err")" = 4 ]; then ok "four malformed warnings"; else
    bad "malformed warnings"; cat "$root/err"; fi
run "two logs" 0 "$root/a.log" "$root/b.log"
out_is "dedup across logs" "7
9
3"
run "--command" 0 --command "$root/a.log" "$root/b.log"
out_is "command line" "drm-harness galcore-release --signal-id 7 --signal-id 9 --signal-id 3"
run "--command --device" 0 --command --device /dev/galcore "$root/b.log"
out_is "command with device" "drm-harness galcore-release --device /dev/galcore --signal-id 3 --signal-id 9"
run "no galcore lines" 1 "$root/none.log"
run "empty log" 1 "$root/empty.log"
printf 'galcore_fence point=1\n' >"$root/m.log"
run "only malformed lines" 1 "$root/m.log"
# The harness's own records: tools/drm-harness/src/fences.rs test
# galcore_*(fake device) expects exactly these lines (fence_source.rs
# galcore_fence_record: "galcore_fence point={point} signal_id={signal_id}"),
# printed with println, so no prefix. Mixed with other harness output.
cat >"$root/h.log" <<'L'
FENCE-SOURCE galcore reason=opened
galcore_fence point=1 signal_id=2
galcore_fence point=2 signal_id=3
galcore_fence point=3 signal_id=4
L
run "harness-format ids" 0 --command "$root/h.log"
out_is "harness-format command" "drm-harness galcore-release --signal-id 2 --signal-id 3 --signal-id 4"
run "harness-format command with device" 0 --command --device /dev/galcore "$root/h.log"
out_is "harness-format device command" "drm-harness galcore-release --device /dev/galcore --signal-id 2 --signal-id 3 --signal-id 4"
[ ! -s "$root/err" ] && ok "harness-format: no warnings" || bad "harness-format warnings"

run "no args" 2
run "--command only" 2 --command
run "unknown option" 2 --bogus "$root/a.log"
run "missing file" 2 "$root/nonexistent.log"
run "one unreadable among good" 2 "$root/a.log" "$root/nonexistent.log"
[ -s "$root/out" ] && bad "usage error printed ids" || ok "no ids on error"

[ "$fail" = 0 ] && echo "PASS" || echo "FAILED"
exit "$fail"
