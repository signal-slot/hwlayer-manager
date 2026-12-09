#!/bin/sh
# Self-test of check-am62p-m3-03-params.sh: the default set and one set that
# must fail to compile on a static assertion. Skips (exit 0) without cc/cargo.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
out=${TMPDIR:-$root/target}/am62p-m3-03-params-test.$$
trap 'rm -rf "$out"' EXIT
log=$out/log
mkdir -p "$out"
rc=0
PARAMS_SETS="default fail-stop-c-equal" sh "$here/check-am62p-m3-03-params.sh" "$out/run" >"$log" 2>&1 || rc=$?
cat "$log"
if grep -q '^skipped' "$log"; then exit 0; fi
[ "$rc" -eq 0 ] || { echo "FAIL: expected exit 0, got $rc"; exit 1; }
grep -q '^PARAMS default: PASS' "$log" || { echo "FAIL: default"; exit 1; }
grep -q '^PARAMS fail-stop-c-equal: PASS' "$log" || { echo "FAIL: must-fail set"; exit 1; }
grep -q '^PARAMS PASS' "$log" || { echo "FAIL: final line"; exit 1; }
# an unknown set name selects nothing and must fail
rc=0
PARAMS_SETS="nosuchset" sh "$here/check-am62p-m3-03-params.sh" "$out/run2" >"$log" 2>&1 || rc=$?
[ "$rc" -ne 0 ] || { echo "FAIL: empty selection must exit nonzero"; exit 1; }
echo "ok: check-am62p-m3-03-params self-test"
