#!/bin/sh
# Test of am62p-host-reference.sh. Runs the real cargo test (a few seconds).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
d=$(mktemp -d "${TMPDIR:-/tmp}/am62p-hostref-test.XXXXXX")
trap 'rm -rf "$d"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

sh "$here/am62p-host-reference.sh" "$d/host.txt" || fail "generator"
[ "$(grep -c '^SCENE ' "$d/host.txt")" -eq 8 ] || fail "need 8 SCENE lines"
grep -q '^RESULT PASS' "$d/host.txt" || fail "no RESULT PASS"
[ "$(grep -vcE '^(SCENE|RESULT) ' "$d/host.txt" || true)" -eq 0 ] || fail "extra lines"
sh "$here/am62p-host-reference.sh" >"$d/stdout.txt" || fail "stdout mode"
cmp "$d/host.txt" "$d/stdout.txt" || fail "stdout differs from file"
python3 -I "$here/am62p-console-compare.py" "$d/host.txt" "$d/host.txt" \
    >"$d/cmp.txt" || { cat "$d/cmp.txt"; fail "compare"; }
grep -q PASS "$d/cmp.txt" || fail "compare did not print PASS"

# --from: noise is dropped; too few scenes and a missing RESULT fail
( echo noise; cat "$d/host.txt"; echo "PANEL 1: x" ) >"$d/log.txt"
sh "$here/am62p-host-reference.sh" --from "$d/log.txt" >"$d/from.txt" || fail "--from"
cmp "$d/host.txt" "$d/from.txt" || fail "--from output"
head -n 5 "$d/host.txt" >"$d/short.txt"
if sh "$here/am62p-host-reference.sh" --from "$d/short.txt" >/dev/null 2>&1; then
    fail "short log accepted"
fi
grep -v '^RESULT' "$d/host.txt" >"$d/nores.txt"
if sh "$here/am62p-host-reference.sh" --from "$d/nores.txt" >/dev/null 2>&1; then
    fail "log without RESULT accepted"
fi
echo "PASS"
