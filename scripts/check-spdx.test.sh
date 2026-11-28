#!/bin/sh
# Host test for check-spdx.sh, using a temporary git repository.
here=$(cd "$(dirname "$0")" && pwd)
base=${TMPDIR:-.}
work=$(mktemp -d "$base/check-spdx-test.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

cd "$work" || exit 1
git init -q . || exit 1
mkdir sub
printf '// SPDX-License-Identifier: MIT\nfn main() {}\n' > good.rs
printf 'fn main() {}\n' > bad.rs
printf 'no header\n' > notes.txt
printf 'int x;\n' > sub/bad.c
git add good.rs bad.rs notes.txt sub/bad.c

out=$(sh "$here/check-spdx.sh"); rc=$?
[ "$rc" -eq 0 ] && ok "default exit 0" || bad "default exit $rc"
echo "$out" | grep -qx 'missing SPDX: bad.rs' && ok "reports bad.rs" || bad "bad.rs not reported"
echo "$out" | grep -qx 'missing SPDX: sub/bad.c' && ok "reports sub/bad.c" || bad "sub/bad.c not reported"
echo "$out" | grep -q 'good.rs' && bad "good.rs reported" || ok "good.rs passes"
echo "$out" | grep -q 'notes.txt' && bad "notes.txt scanned" || ok "txt ignored"
echo "$out" | tail -n 1 | grep -q '2 of 3 files' && ok "summary line" || bad "summary: $(echo "$out" | tail -n 1)"

sh "$here/check-spdx.sh" --strict >/dev/null; rc=$?
[ "$rc" -eq 1 ] && ok "strict exit 1" || bad "strict exit $rc"

sh "$here/check-spdx.sh" --strict good.rs >/dev/null; rc=$?
[ "$rc" -eq 0 ] && ok "strict clean path exit 0" || bad "strict clean exit $rc"
out=$(sh "$here/check-spdx.sh" sub)
echo "$out" | tail -n 1 | grep -q '1 of 1 files' && ok "path limit" || bad "path limit: $out"

# a header after line 10 does not count
printf 'x\nx\nx\nx\nx\nx\nx\nx\nx\nx\n// SPDX-License-Identifier: MIT\n' > late.h
git add late.h
sh "$here/check-spdx.sh" late.h | grep -qx 'missing SPDX: late.h' && ok "line 11 header rejected" || bad "late header accepted"

sh "$here/check-spdx.sh" --bogus >/dev/null 2>&1; rc=$?
[ "$rc" -eq 2 ] && ok "usage error exit 2" || bad "usage exit $rc"

exit $fail
