#!/usr/bin/env bash
# Offline test of drm-crc-parse.py with synthetic fixtures (no hardware; the
# CRC values below are invented and say nothing about any board).
set -u
here=$(cd "$(dirname "$0")" && pwd)
tool="$here/drm-crc-parse.py"
d=$(mktemp -d "${TMPDIR:-/tmp}/drm-crc-parse.XXXXXX") || exit 1
trap 'rm -rf "$d"' EXIT
fail=0
# expect NAME CODE ARGS...  (stdout is kept in $d/out)
expect() {
  local name=$1 code=$2; shift 2
  python3 -I "$tool" "$@" >"$d/out" 2>"$d/err"; local rc=$?
  if [ "$rc" != "$code" ]; then echo "FAIL $name: exit $rc, want $code"; cat "$d/out" "$d/err"; fail=1
  else echo "ok   $name"; fi
}
has() { grep -q -- "$2" "$d/out" || { echo "FAIL $1: output lacks '$2'"; cat "$d/out"; fail=1; }; }

# stable after settle; first frames differ, unknown counter and junk skipped
cat >"$d/a.txt" <<'X'
0x00000001 0x11111111 0x22222222
0x00000002 0x33333333 0x22222222
XXXXXXXX 0xdeadbeef 0xdeadbeef
garbage line
0x00000003
0x00000004 0xaaaaaaaa 0xbbbbbbbb
0x00000005 0xaaaaaaaa 0xbbbbbbbb
0x00000006 0xAAAAAAAA 0xBBBBBBBB
X
cp "$d/a.txt" "$d/same.txt"
cat >"$d/b.txt" <<'X'
0x00000001 0x00000000 0x00000000
0x00000002 0x00000000 0x00000000
0x00000003 0xcccccccc 0xbbbbbbbb
0x00000004 0xcccccccc 0xbbbbbbbb
X
cat >"$d/u.txt" <<'X'
0x00000001 0x1 0x2
0x00000002 0x1 0x2
0x00000003 0x1 0x2
0x00000004 0x9 0x2
X
printf '0x00000001 0x1\n' >"$d/short.txt"
: >"$d/empty.txt"

expect show-stable 0 show "$d/a.txt"; has show-stable 'TUPLE: 0xaaaaaaaa 0xbbbbbbbb'
has show-stable 'unknown=1 malformed=2'
expect show-unstable 3 show "$d/u.txt"; has show-unstable 'UNSTABLE'
expect show-settle-hides 0 show "$d/u.txt" --settle 3
expect show-too-short 2 show "$d/short.txt"
expect show-empty 2 show "$d/empty.txt"
expect show-missing 2 show "$d/nope.txt"
expect show-json 0 show "$d/a.txt" --json; has show-json '"verdict": "STABLE"'
expect cmp-match 0 compare "$d/a.txt" "$d/same.txt"; has cmp-match 'CRC: MATCH'
expect cmp-differ 1 compare "$d/a.txt" "$d/b.txt"; has cmp-differ 'CRC: DIFFER'
expect cmp-unstable-a 3 compare "$d/u.txt" "$d/a.txt"; has cmp-unstable-a 'CRC: UNSTABLE'
expect cmp-unstable-b 3 compare "$d/a.txt" "$d/u.txt"; has cmp-unstable-b 'CRC: UNSTABLE'

printf '%s\n' '["0xaaaaaaaa","0xbbbbbbbb"]' >"$d/e1.json"
printf '%s\n' '{"crc":[2863311530,"bbbbbbbb"]}' >"$d/e2.json"
printf '%s\n' '{"tuples":[["0x1","0x2"],["0xaaaaaaaa","0xbbbbbbbb"]]}' >"$d/e3.json"
printf '%s\n' '["0xaaaaaaaa"]' >"$d/e4.json"
printf '%s\n' '{"x":1}' >"$d/e5.json"
printf '%s\n' 'not json' >"$d/e6.json"
expect exp-list 0 compare "$d/a.txt" --expect "$d/e1.json"
expect exp-crc-obj 0 compare "$d/a.txt" --expect "$d/e2.json"
expect exp-tuples 0 compare "$d/a.txt" --expect "$d/e3.json"
expect exp-differ-len 1 compare "$d/a.txt" --expect "$d/e4.json"; has exp-differ-len 'CRC: DIFFER'
expect exp-bad-key 2 compare "$d/a.txt" --expect "$d/e5.json"
expect exp-bad-json 2 compare "$d/a.txt" --expect "$d/e6.json"
expect exp-unstable 3 compare "$d/u.txt" --expect "$d/e1.json"
expect usage-none 2
expect usage-opt 2 show "$d/a.txt" --bogus
expect usage-settle 2 show "$d/a.txt" --settle x

if [ "$fail" = 0 ]; then echo "drm-crc-parse.test: PASS"; else echo "drm-crc-parse.test: FAIL"; exit 1; fi
