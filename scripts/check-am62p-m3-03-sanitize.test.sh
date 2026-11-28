#!/bin/sh
# Self-test of check-am62p-m3-03-sanitize.sh: the real check says PASS or SKIP,
# and a copy with a planted out-of-bounds read says FAIL.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
chk=$root/scripts/check-am62p-m3-03-sanitize.sh
tmp=$(mktemp -d "${TMPDIR:-.}/m3-03-sanitize-test.XXXXXX")
trap 'rm -rf "$tmp"' EXIT INT TERM

if ! out=$(sh "$chk" 2>&1); then
	echo "not ok: real check failed"
	echo "$out"
	exit 1
fi
case $out in
SKIP:*) echo "ok: $out"; echo "skipped the planted-bug case"; exit 0 ;;
PASS:*) echo "ok: $out" ;;
*) echo "not ok: neither PASS nor SKIP"; echo "$out"; exit 1 ;;
esac

# Plant a read past a 4-element array at the start of main().
cp -R "$root/tests/board/am62p_r5f_m3_03" "$tmp/app"
awk '
/^int main\(void\)/ { want = 1 }
{ print }
want && /^\{/ {
	print "\tvolatile int planted[4] = { 0 };"
	print "\tvolatile int planted_idx = 4 + 8;"
	print "\tvolatile int planted_v = planted[planted_idx];"
	print "\t(void)planted_v;"
	want = 0
}' "$root/tests/board/am62p_r5f_m3_03/host/m3_03_host.c" >"$tmp/app/host/m3_03_host.c"
grep -q planted_idx "$tmp/app/host/m3_03_host.c" || { echo "not ok: plant failed"; exit 1; }

rc=0
out=$(M3_03_APP_DIR="$tmp/app" sh "$chk" 2>&1) || rc=$?
if [ "$rc" -ne 1 ]; then echo "not ok: planted bug exit $rc, want 1"; echo "$out"; exit 1; fi
case $out in FAIL:*) ;; *) echo "not ok: no FAIL line"; echo "$out"; exit 1 ;; esac
echo "$out" | grep -qE 'AddressSanitizer|runtime error:' || { echo "not ok: no sanitizer report"; echo "$out"; exit 1; }
echo "ok: planted out-of-bounds read reported as FAIL"
