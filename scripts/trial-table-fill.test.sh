#!/bin/sh
# Test for trial-table-fill.py. Run: sh scripts/trial-table-fill.test.sh
here=$(cd "$(dirname "$0")" && pwd)
py=$here/trial-table-fill.py
fx=$here/trial-table-fill-fixtures
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
run() { python3 -I "$py" "$@"; }
has() { # name text file
  if grep -qF -- "$2" "$3"; then ok "$1"; else bad "$1: missing '$2'"; fi
}
out=${TMPDIR:-.}/ttf.$$
trap 'rm -f "$out" "$out.err"' EXIT

run "$fx/ui-video-mix.table" "$fx/accepted.verdicts" >"$out"; [ $? = 0 ] && ok accepted-exit || bad accepted-exit
has acc-plane '| desktop | plane 31 | plane 31 (zpos 0) | yes | yes (observed) |' "$out"
has acc-compose '| tiled | not recorded | compose (blocker: static, FORMAT) | - | n/a (composed) |' "$out"
has acc-footer 'timing: not measured' "$out"
[ "$(grep -c 'not measured' "$out")" = 1 ] && ok acc-no-leftover || bad acc-no-leftover

run "$fx/ui-video-mix.table" "$fx/refused.verdicts" >"$out"
has ref-named '| video | plane 51 | plane 51 (zpos 1) | yes | no, errno=EINVAL (observed), plane named in refusal |' "$out"
has ref-named2 '| panel | renderer | plane 59 (zpos 2) | no | no, errno=EINVAL (observed), plane named in refusal |' "$out"
has ref-unnamed '| desktop | plane 31 | plane 31 (zpos 0) | yes | no, errno=EINVAL (observed) |' "$out"
has ref-compose 'n/a (composed) |' "$out"

run "$fx/ui-video-mix.table" "$fx/refused-num.verdicts" >"$out"
has ref-num '| desktop | plane 31 | plane 31 (zpos 0) | yes | no, errno=22 (observed) |' "$out"

run "$fx/hidden.table" "$fx/other.verdicts" >"$out"
has hidden '| ghost | not recorded | hidden | n/a | n/a |' "$out"

# scene missing among several: unchanged
run "$fx/ui-video-mix.table" "$fx/other.verdicts" >"$out"; rc=$?
[ $rc = 0 ] && cmp -s "$out" "$fx/ui-video-mix.table" && ok missing-unchanged || bad missing-unchanged

# mismatch: single other scene
run "$fx/ui-video-mix.table" "$fx/mismatch.verdicts" >"$out" 2>"$out.err"; rc=$?
[ $rc = 1 ] && ok mismatch-exit || bad "mismatch-exit ($rc)"

run "$fx/ui-video-mix.table" "$fx/bad.verdicts" >"$out" 2>"$out.err"; rc=$?
[ $rc = 2 ] && ok bad-exit || bad "bad-exit ($rc)"
run "$fx/nope" "$fx/accepted.verdicts" >"$out" 2>"$out.err"; rc=$?
[ $rc = 2 ] && ok unreadable-exit || bad "unreadable-exit ($rc)"
# already filled table is refused
run "$fx/ui-video-mix.table" "$fx/accepted.verdicts" >"$out"
run "$out" "$fx/accepted.verdicts" >/dev/null 2>&1; rc=$?
[ $rc = 2 ] && ok refill-exit || bad "refill-exit ($rc)"

[ $fail = 0 ] && echo "all ok"
exit $fail
