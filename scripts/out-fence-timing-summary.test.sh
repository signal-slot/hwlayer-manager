#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Host test for out-fence-timing-summary.py with synthetic fixtures. No board.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/out-fence-timing-summary.py
fx=$here/testdata/out-fence-timing-summary
root=$(mktemp -d "${TMPDIR:-.}/oft-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }

for n in good noverdict-nofence; do
    py "$fx/$n.txt" > "$root/$n.out" 2> "$root/$n.err"; rc=$?
    [ $rc -eq 0 ] && ok "$n exit 0" || bad "$n exit $rc"
    if diff "$fx/$n.expected" "$root/$n.out" > "$root/$n.diff"; then ok "$n output"; else bad "$n output"; cat "$root/$n.diff"; fi
done

py "$fx/empty.txt" > /dev/null 2> "$root/e.err"; rc=$?
[ $rc -eq 1 ] && ok "no records is exit 1" || bad "no records exit $rc"

py "$fx/bad-int.txt" > /dev/null 2> "$root/e.err"; rc=$?
[ $rc -eq 1 ] && ok "bad integer is exit 1" || bad "bad integer exit $rc"
grep -q "bad-int.txt:3:" "$root/e.err" && ok "bad integer names file:line" || { bad "bad integer file:line"; cat "$root/e.err"; }

py "$fx/bad-missing.txt" > /dev/null 2> "$root/e.err"; rc=$?
[ $rc -eq 1 ] && ok "missing field is exit 1" || bad "missing field exit $rc"
grep -q "bad-missing.txt:2:" "$root/e.err" && ok "missing field names file:line" || bad "missing field file:line"

py > /dev/null 2>&1; [ $? -eq 2 ] && ok "no argument is exit 2" || bad "no argument"
py a b > /dev/null 2>&1; [ $? -eq 2 ] && ok "two arguments is exit 2" || bad "two arguments"
py --help > /dev/null 2>&1; [ $? -eq 2 ] && ok "option is exit 2" || bad "option"
py "$root/missing.txt" > /dev/null 2>&1; [ $? -eq 2 ] && ok "unreadable file is exit 2" || bad "unreadable file"

exit $fail
