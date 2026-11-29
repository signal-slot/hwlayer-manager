#!/usr/bin/env bash
# Host test pinning the CURRENT behaviour of probe-table.py on its fixture.
# Fixture: testdata/probe-table/vkms-sample.txt (synthetic vkms dump).
# Not a hardware result.
set -u
cd "$(dirname "$0")"
F=testdata/probe-table/vkms-sample.txt
T="python3 -I probe-table.py --date 2026-01-01 --kernel 6.1"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/pt.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
has() { grep -qF -- "$2" "$1" && ok "$3" || bad "$3"; }

# happy path
$T $F >"$tmp/out.txt" 2>"$tmp/err.txt"
rc=$?
[ "$rc" -eq 0 ] && ok "happy exit 0" || bad "happy exit 0 (got $rc)"
has "$tmp/out.txt" '#### Device (observed 2026-01-01, kernel 6.1)' "device heading"
has "$tmp/out.txt" '| driver | vkms 1.0.0 (date 20180514): Virtual Kernel Mode-Setting | observed 2026-01-01, kernel 6.1 |' "driver row"
has "$tmp/out.txt" '#### Planes' "planes heading"
has "$tmp/out.txt" '| 35 | cursor | plane format list (linear only) | 0x0 | 1: AR24 | observed 2026-01-01, kernel 6.1 |' "cursor format row"
# stdin gives the same output as a file argument
$T <$F >"$tmp/stdin.txt" 2>/dev/null
cmp -s "$tmp/out.txt" "$tmp/stdin.txt" && ok "stdin == file" || bad "stdin == file"

# error 1: missing input file.
# one-line message on stderr, exit status 1, no traceback.
$T "$tmp/missing.txt" >"$tmp/o1" 2>"$tmp/e1"
rc=$?
[ "$rc" -eq 1 ] && ok "missing file exit 1" || bad "missing file exit 1 (got $rc)"
has "$tmp/e1" "probe-table: cannot read $tmp/missing.txt: No such file or directory" "missing file message"
grep -q Traceback "$tmp/e1" && bad "missing file: no traceback" || ok "missing file: no traceback"
[ "$(wc -l <"$tmp/e1")" -eq 1 ] && ok "missing file: one line" || bad "missing file: one line"

# error 2: empty input has no 'raw' line
: >"$tmp/empty.txt"
$T "$tmp/empty.txt" >"$tmp/o2" 2>"$tmp/e2"
rc=$?
[ "$rc" -ne 0 ] && ok "empty input non-zero exit" || bad "empty input non-zero exit"
has "$tmp/e2" "probe-table: no 'raw' line: was the probe run with --raw?" "empty input message"
[ -s "$tmp/o2" ] && bad "empty input: no stdout" || ok "empty input: no stdout"

if [ "$fail" -eq 0 ]; then echo "probe-table.test.sh: all passed"; else echo "probe-table.test.sh: FAILED"; fi
exit "$fail"
