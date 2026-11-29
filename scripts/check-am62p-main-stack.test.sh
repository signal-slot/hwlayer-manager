#!/bin/sh
# Self-test of check-am62p-main-stack.sh with synthetic prj.conf and figures.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-am62p-main-stack.sh
d=$(mktemp -d "${TMPDIR:-$here/../target}/mstack.XXXXXX")
trap 'rm -rf "$d"' EXIT
fail=0
t() { # name want_exit want_text conf figures
	out=$(sh "$chk" --conf "$4" --figures "$5" 2>&1) && rc=0 || rc=$?
	if [ "$rc" != "$2" ] || ! printf '%s\n' "$out" | grep -q "$3"; then
		echo "FAIL $1 (rc=$rc): $out"; fail=1
	else echo "ok $1"; fi
}
printf 'CONFIG_MAIN_STACK_SIZE=32768\n' > "$d/big.conf"
printf 'CONFIG_FOO=y\n' > "$d/unset.conf"
printf 'CONFIG_MAIN_STACK_SIZE=16384\n' > "$d/small.conf"
printf 'STACK ce_a frame=100 depth=100\nSTACK ce_b frame=16736 depth=16800\n' > "$d/bounded.txt"
printf 'STACK ce_a frame=100 depth=100\nSTACK ce_b frame=16736 depth=not-bounded (indirect call)\n' > "$d/unb.txt"
printf 'STACK SKIP: no nightly\n' > "$d/skip.txt"
t pass 0 '^PASS' "$d/big.conf" "$d/bounded.txt"
t warn 0 'WARN: not bounded' "$d/big.conf" "$d/unb.txt"
t fail 1 '^FAIL' "$d/small.conf" "$d/unb.txt"
t default 1 'Zephyr default' "$d/unset.conf" "$d/bounded.txt"
t skip 0 'MAIN-STACK SKIP' "$d/small.conf" "$d/skip.txt"
t margin 0 'margin=15968' "$d/big.conf" "$d/bounded.txt"
[ $fail = 0 ] && echo "check-am62p-main-stack self-test PASS"
exit $fail
