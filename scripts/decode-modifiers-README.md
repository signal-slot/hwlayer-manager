# decode-modifiers.py

Names 64-bit DRM format modifiers. Python 3 standard library only.

```
python3 -I scripts/decode-modifiers.py 0x0700000000000003 0x800000000000041 72057594037927935
python3 -I scripts/decode-modifiers.py --vendor-rockchip 0x0b10000000000001
python3 -I scripts/decode-modifiers.py < props-or-probe-dump.txt
bash scripts/decode-modifiers.test.sh
```

Arguments are hex (`0x...`) or decimal. With no arguments the script reads
stdin and decodes, line by line, every `0x` token of 9 to 16 hex digits, and
any `0x` token directly after the word `modifier` or `mod` (so `modifier=0x0`
gives `LINEAR`). Short hex tokens elsewhere (zpos, plane ids) are ignored.

Output is one line per value: `MODIFIER 0x<16 hex digits> <name>`.

The constants are copied from `include/uapi/drm/drm_fourcc.h` of Linux 6.18
(comment at the top of the script) and were checked against the file fetched
from git.kernel.org (tag v6.18).

## Names

| Value | Name |
| --- | --- |
| `0` | `LINEAR` |
| `0x00ffffffffffffff` | `INVALID` |
| vendor 8 (ARM), type 0 | `ARM_AFBC(<block>[\|YTR\|SPLIT\|SPARSE\|CBR\|TILED\|SC\|DB\|BCH\|USM])`, block is `16x16`, `32x8`, `64x4`, `32x8_64x4` or `BLOCK_0x<n>`; bits outside the known flags are appended as `0x<bits>` |
| vendor 8, type 2 | `ARM_AFRC(P0_<16\|24\|32>\|P12_<...>[\|LAYOUT_SCAN])` |
| vendor 8, type 1 (MISC), value 1 | `ARM_16X16_BLOCK_U_INTERLEAVED` |
| vendor 7 (Broadcom), code 1..6 | `BROADCOM_VC4_T_TILED`, `BROADCOM_SAND32`, `BROADCOM_SAND64`, `BROADCOM_SAND128`, `BROADCOM_SAND256`, `BROADCOM_UIF` |
| Broadcom with a parameter | `BROADCOM_SAND128(param=<n>)`; the parameter is bits 8..55 (`fourcc_mod_broadcom_param`), the SAND column height |
| any other vendor or code | `<vendor> 0x<code>`: vendor is `NONE`, `INTEL`, `AMD`, `NVIDIA`, `SAMSUNG`, `QCOM`, `VIVANTE`, `BROADCOM`, `ARM`, `ALLWINNER`, `AMLOGIC`, `MTK`, `APPLE`, or `vendor-0x<byte>` for an unknown vendor byte; code is the low 56 bits |

## The Pi 5 IN_FORMATS conflict

`docs/hvs-backend-design.md` §4/§5 says the `IN_FORMATS` blob observed on the
Pi 5 "lists the Broadcom codes 1, 3, 4 and 5", while the source says T-tiled
and SAND64 are refused on HVS6. Those raw codes (vendor byte 7, so
`0x0700000000000001`, `...03`, `...04`, `...05`) decode to:

| Code | Name |
| --- | --- |
| 1 | `BROADCOM_VC4_T_TILED` |
| 3 | `BROADCOM_SAND64` |
| 4 | `BROADCOM_SAND128` |
| 5 | `BROADCOM_SAND256` |

So the blob, as described, lists exactly T-tiled and SAND64 (the two the
source refuses on gen 6) plus SAND128 and SAND256 (the two it allows);
SAND32 (2) and UIF (6) are absent. The conflict can be checked mechanically by
feeding a recorded blob dump to the script and looking for
`BROADCOM_VC4_T_TILED` and `BROADCOM_SAND64`. This script only names values; it
does not decide which side is right (that needs a TEST_ONLY run on the board).

## Vendor byte 0x0b: MTK (mainline) or Rockchip (vendor kernel)

The same vendor byte means two things (both read from source):

- Mainline Linux 6.18 `include/uapi/drm/drm_fourcc.h`:
  `DRM_FORMAT_MOD_VENDOR_MTK 0x0b`. The script's default decoding follows it
  and prints `MTK 0x<code>`; it is unchanged.
- The Rockchip vendor kernel, `rockchip-linux/kernel` branch `develop-6.12`
  (Makefile 6.12.69), commit `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`, file
  `include/uapi/drm/drm_fourcc.h` (fetched 2026-12-14; this is the tree "VV2" of
  `docs/rk3572-display-source.md`): `DRM_FORMAT_MOD_VENDOR_ROCKCHIP 0x0b`
  (line 424), with `DRM_FORMAT_MOD_ROCKCHIP_CODE(type, val)` =
  `fourcc_mod_code(ROCKCHIP, type << 52 | val & 0xfffffffffffff)` (type in bits
  55..52, lines 1612-1634). Type 0 is TILED with block size in bits 3..0: 1 =
  8x8, 2 = 4x4_MODE0, 3 = 4x4_MODE1; type 1 is RFBC, block size 1 = 64x4.

The RK3572 Forlinx kernel (6.12.58) lists `0x0b10000000000001`,
`0x0b00000000000002` and `0x0b00000000000003` on its Cluster planes
(`docs/rk3572-vop2-session-2026-12-14.md` §2). Those are not MTK modifiers. With
the opt-in flag `--vendor-rockchip` they are named:

| Value | Default (mainline) | `--vendor-rockchip` |
| --- | --- | --- |
| `0x0b10000000000001` | `MTK 0x10000000000001` | `ROCKCHIP_RFBC(64x4)` |
| `0x0b00000000000002` | `MTK 0x2` | `ROCKCHIP_TILED(4x4_MODE0)` |
| `0x0b00000000000003` | `MTK 0x3` | `ROCKCHIP_TILED(4x4_MODE1)` |
| `0x0b00000000000001` | `MTK 0x1` | `ROCKCHIP_TILED(8x8)` |

Other 0x0b codes become `ROCKCHIP 0x<code>`. The flag changes nothing for other
vendors. The Forlinx tree itself was not read; the vendor-header reading is
inferred to hold for it because it lists exactly these three values on a
Rockchip VOP. Which of these a plane accepts at commit was not measured here.
