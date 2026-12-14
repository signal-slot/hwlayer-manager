#!/bin/sh
# Self-test for decode-modifiers.py.
# Run: bash scripts/decode-modifiers.test.sh
# Compares the output on the synthetic inputs in scripts/testdata/decode-modifiers/
# with the .expected files (pass --regen to rewrite them after a reviewed change).

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/decode-modifiers.py
data=$here/testdata/decode-modifiers
root=$(mktemp -d "${TMPDIR:-.}/decmod-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }

# arguments: every family, hex and decimal
py $(cat "$data/values.txt") > "$root/values.out"
# stdin: tokens picked out of a dump
py < "$data/dump.txt" > "$root/dump.out"

if [ "$1" = "--regen" ]; then
    cp "$root/values.out" "$data/values.expected"
    cp "$root/dump.out" "$data/dump.expected"
fi

for n in values dump; do
    if diff -u "$data/$n.expected" "$root/$n.out"; then ok "$n output"; else bad "$n output"; fi
done

# line format
if grep -qvE '^MODIFIER 0x[0-9a-f]{16} .+$' "$root/values.out" "$root/dump.out"; then
    bad "line format"
else
    ok "line format"
fi

# the Pi 5 conflict check: raw Broadcom codes 1, 3, 4, 5
got=$(py 0x0700000000000001 0x0700000000000003 0x0700000000000004 0x0700000000000005 | cut -d' ' -f3 | tr '\n' ' ')
want="BROADCOM_VC4_T_TILED BROADCOM_SAND64 BROADCOM_SAND128 BROADCOM_SAND256 "
if [ "$got" = "$want" ]; then ok "broadcom codes 1,3,4,5"; else bad "broadcom codes: $got"; fi

# every family and the unknown vendor are present in the expected data
for pat in LINEAR INVALID ARM_AFBC ARM_AFRC ARM_16X16_BLOCK BROADCOM_VC4_T_TILED \
    BROADCOM_SAND32 BROADCOM_SAND64 BROADCOM_SAND128 BROADCOM_SAND256 BROADCOM_UIF \
    'param=' 'vendor-0x42' 'INTEL 0x'; do
    if grep -q "$pat" "$data/values.expected"; then ok "covers $pat"; else bad "covers $pat"; fi
done

# vendor byte 0x0b: mainline (MTK) by default, Rockchip vendor names with the flag
rk="0x0b10000000000001 0x0b00000000000002 0x0b00000000000003 0x0b00000000000001 0x0b10000000000007 0x0b20000000000001"
got=$(py $rk | cut -d' ' -f3- | tr '\n' ' ')
want="MTK 0x10000000000001 MTK 0x2 MTK 0x3 MTK 0x1 MTK 0x10000000000007 MTK 0x20000000000001 "
if [ "$got" = "$want" ]; then ok "0x0b default is MTK"; else bad "0x0b default: $got"; fi
got=$(py --vendor-rockchip $rk | cut -d' ' -f3- | tr '\n' ' ')
want="ROCKCHIP_RFBC(64x4) ROCKCHIP_TILED(4x4_MODE0) ROCKCHIP_TILED(4x4_MODE1) ROCKCHIP_TILED(8x8) ROCKCHIP 0x10000000000007 ROCKCHIP 0x20000000000001 "
if [ "$got" = "$want" ]; then ok "0x0b with --vendor-rockchip"; else bad "0x0b rockchip: $got"; fi
# flag after the values, other vendors unchanged by the flag, stdin works too
got=$(py 0x0b00000000000002 --vendor-rockchip 0x0800000000000001 0x0700000000000003 | cut -d' ' -f3 | tr '\n' ' ')
want="ROCKCHIP_TILED(4x4_MODE0) ARM_AFBC(16x16) BROADCOM_SAND64 "
if [ "$got" = "$want" ]; then ok "flag position, other vendors"; else bad "flag position: $got"; fi
got=$(echo "modifier 0x0b10000000000001" | py --vendor-rockchip | cut -d' ' -f3)
if [ "$got" = "ROCKCHIP_RFBC(64x4)" ]; then ok "stdin with flag"; else bad "stdin with flag: $got"; fi

# bad input is refused
if py zzz 2>/dev/null; then bad "bad value accepted"; else ok "bad value refused"; fi

exit $fail
