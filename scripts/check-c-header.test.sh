#!/bin/sh
# Host test for check-c-header.sh.
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/check-c-header.sh
base=${TMPDIR:-}
if [ -z "$base" ] || [ ! -d "$base" ]; then
    echo "TMPDIR must be set"
    exit 2
fi
tmp=$(mktemp -d "$base/check-c-header-test.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0
ok()  { echo "PASS: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# 1. real header: the current outcome is expected to be a pass; diagnostics are printed otherwise
out=$(sh "$S" 2>&1); rc=$?
echo "$out"
if [ $rc -eq 0 ]; then ok "real header"; else bad "real header (diagnostics above)"; fi

# 2. small valid header
cat >"$tmp/good.h" <<'H'
#ifndef GOOD_H
#define GOOD_H
#ifdef __cplusplus
extern "C" {
#endif
int good_add(int a, int b);
#ifdef __cplusplus
}
#endif
#endif
H
out=$(sh "$S" "$tmp/good.h" 2>&1); rc=$?
if [ $rc -eq 0 ]; then ok "valid header"; else echo "$out"; bad "valid header"; fi

# 3. broken header (undeclared type)
printf 'int broken(undeclared_t x);\n' >"$tmp/broken.h"
out=$(sh "$S" "$tmp/broken.h" 2>&1); rc=$?
if [ $rc -ne 0 ] && printf '%s' "$out" | grep -q '^FAIL'; then
    ok "broken header fails"
else
    echo "$out"; bad "broken header should fail"
fi

exit $fail
