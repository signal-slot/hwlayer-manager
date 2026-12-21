#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Recorded NanoPC-T6 logs plus synthetic fixtures (not board measurements).
set -u
here=$(cd "$(dirname "$0")" && pwd)
py="python3 -I $here/out-fence-timing-summary.py"
d=$here/testdata/out-fence-timing-summary
fail=0

check() { # name, condition result
    if [ "$2" = 0 ]; then echo "ok $1"; else echo "FAIL $1"; fail=1; fi
}

# Recorded logs (observed 2026-12-12, docs/fences/out-fence-nanopc-t6-2026-12-12.md):
# numbers agree with the page's summary lines.
for n in "" -2; do
    case $n in "") want=299 ;; *) want=599 ;; esac
    out=$($py "$d/nanopc-t6-2026-12-12-harness$n.log"); rc=$?
    [ $rc = 0 ] && echo "$out" | grep -q "^frames $want " && echo "$out" | grep -q "^release_missing 0$" \
        && echo "$out" | grep -q "^same_wakeup yes=$want$" && echo "$out" | grep -q "^kernel timestamp: not measured$" \
        && echo "$out" | grep -q "^records $((want + 1)) " && echo "$out" | grep -q "^out_fence yes=$((want + 1)) no=0$" \
        && echo "$out" | grep -q "^release_fence yes=$want no=0 none=1$"
    check "recorded nanopc-t6-2026-12-12-harness$n.log ($want frames)" $?
done

# Synthetic fixtures: run inside the fixture directory so paths are bare.
for f in kernel trailing allnone failrun atcommit; do
    got=$(cd "$d" && python3 -I "$here/out-fence-timing-summary.py" $f.txt); rc=$?
    [ $rc = 0 ] && [ "$got" = "$(cat "$d/$f.expected")" ]
    check "fixture $f" $?
done

multi=$(cd "$d" && python3 -I "$here/out-fence-timing-summary.py" trailing.txt kernel.txt | grep -c '^log ')
[ "$multi" = 2 ]; check "two logs" $?

(cd "$d" && python3 -I "$here/out-fence-timing-summary.py" malformed.txt) >/dev/null 2>&1; rc=$?
[ $rc = 1 ]; check "malformed exits 1" $?
err=$(cd "$d" && python3 -I "$here/out-fence-timing-summary.py" malformed.txt 2>&1 >/dev/null)
[ "$err" = "malformed.txt:4: malformed out_fence_timing record: bad field 'bogus'" ]; check "malformed names file:line" $?
err=$(cd "$d" && python3 -I "$here/out-fence-timing-summary.py" badvalue.txt 2>&1 >/dev/null); rc=$?
[ $rc = 1 ] && [ "$err" = "badvalue.txt:2: malformed out_fence_timing record: out_fence must be yes or no: 'maybe'" ]
check "bad yes/no value exits 1 with file:line" $?
(cd "$d" && python3 -I "$here/out-fence-timing-summary.py" empty.txt) >/dev/null 2>&1; rc=$?
[ $rc = 1 ]; check "no records exits 1" $?
$py >/dev/null 2>&1; rc=$?
[ $rc = 2 ]; check "no args exits 2" $?
$py --bad >/dev/null 2>&1; rc=$?
[ $rc = 2 ]; check "option exits 2" $?

exit $fail
