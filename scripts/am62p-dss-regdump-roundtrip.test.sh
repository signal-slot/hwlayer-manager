#!/bin/sh
# Round-trip host test: am62p-dss-regdump.sh (python3-mmap route, reading a
# sparse fake register file) -> am62p-dss-regs.py --irq --json. The file holds
# an overlay-only + 16x-upscale state; the decoded values are asserted, then
# the SKIP output is checked to be rejected by the parser (exit 2).
# Reads nothing real, touches no device. Needs python3.
set -e
here=$(cd "$(dirname "$0")" && pwd)
S=$here/am62p-dss-regdump.sh
P=$here/am62p-dss-regs.py
T=$(mktemp -d "${TMPDIR:-$HOME}/dssrt.XXXXXX")
trap 'rm -rf "$T"' EXIT
fail() { echo "FAIL: $1" >&2; exit 1; }
PY=$(command -v python3) || fail "python3 is needed"
SHBIN=$(command -v sh)

# State (tidss offsets, default bases): VP0 on (GO+ENABLE, 800x480, IRQSTATUS
# FRAMEDONE+VSYNC_EVEN+SYNC_LOST); VID0 (vidl1) off; VID1 (vid) on, ARGB8888,
# H+V resize, 3 taps, 25x15 source -> 400x240 (16x), xinc 1, FIR = 0x200000/16;
# OVR0 layer 0 enabled with CHANNELIN 0 (= VID1), layer 1 off (CHANNELIN 1 =
# VID0); default colour 0xff123456 replicated to 12 bits.
MEM=$T/mem.bin
"$PY" -I - "$MEM" <<'PY' || fail "building the fake register file"
import struct, sys
a_vp0, a_vp1, a_com = 0x3020a000, 0x3020b000, 0x30200000
v1, o0 = 0x30206000, 0x30207000
def c12(c): return c << 4 | c >> 4
col = (c12(0xff) << 36) | (c12(0x12) << 24) | (c12(0x34) << 12) | c12(0x56)
regs = {
    a_vp0 + 0x04: 0x21, a_vp0 + 0x50: (479 << 16) | 799,
    a_com + 0x7c: 0x13,
    a_com + 0x80: 0,
    v1 + 0x20: 1 | (0x07 << 1) | (1 << 7) | (1 << 8),
    v1 + 0x214: 0, v1 + 0x220: (239 << 16) | 399, v1 + 0x1fc: 0xff,
    v1 + 0x20c: (14 << 16) | 24, v1 + 0x5c: 0x200000 // 16,
    v1 + 0x64: 0x200000 // 16, v1 + 0x210: 1, v1 + 0x21c: 1,
    o0 + 0x20: 1 | (0 << 1), o0 + 0x24: (1 << 1),
    o0 + 0x08: col & 0xffffffff, o0 + 0x0c: col >> 32,
}
with open(sys.argv[1], "wb") as f:
    f.truncate(0x3020c000)
    for a, v in regs.items():
        f.seek(a)
        f.write(struct.pack("<I", v))
PY
[ "$(du -k "$MEM" | cut -f1)" -lt 1024 ] || fail "fake register file is not sparse"
sum0=$(cksum < "$MEM")

DSS_REGDUMP_FORCE_ROUTE=python3 DSS_DEVMEM_PATH=$MEM "$SHBIN" "$S" > "$T/dump.txt" \
    || fail "regdump exit"
grep -qx '# route: python3-mmap' "$T/dump.txt" || fail "route header"
[ "$(cksum < "$MEM")" = "$sum0" ] || fail "register file changed"
"$PY" -I "$P" --irq --json < "$T/dump.txt" > "$T/out.json" || fail "parser rejected dump"
echo "ok: dump parsed"

"$PY" -I - "$T/out.json" <<'PY' || fail "decoded values"
import json, sys
d = json.load(open(sys.argv[1]))
assert d["route"] == "python3-mmap", d["route"]
vp = d["vps"][0]
assert vp["irqstatus"] == ["FRAMEDONE", "VSYNC_EVEN", "SYNC_LOST"], vp["irqstatus"]
assert vp["sync_lost"] is True
assert d["vps"][1]["sync_lost"] is False
print("ok: VP0 IRQSTATUS bits and SYNC_LOST")
p = {x["id"]: x for x in d["planes"]}
assert p[0]["enabled"] is False and p[1]["enabled"] is True
print("ok: plane enables (VID0 off, VID1 on)")
assert p[1]["layer_enabled"] is True and p[1]["vp"] == 0 and p[1]["zorder"] == 0
o = d["overlays"][0]
l = {x["layer"]: x for x in o["layers"]}
assert l[0]["enabled"] and l[0]["plane"] == 1 and not l[1]["enabled"], l
assert o["layers_enabled"] == 1
print("ok: OVR0 layer 0 -> VID1 enabled, layer 1 off")
dc = o["default_color"]
assert dc["rgb"] == "#123456" and dc["alpha8"] == 0xff and dc["tidss_replicated"] is True, dc
print("ok: default colour #123456, alpha 255, replicated")
s = p[1]["scaler"]
assert s["fourcc"] == "ARGB8888" and s["cpp"] == 4
assert s["hresize"] and s["vresize"] and s["five_taps_bit"] is False and s["vtaps"] == 3
assert s["picture_size"] == [25, 15]
assert s["xinc"] == 1 and s["yinc"] == 1, (s["xinc"], s["yinc"])
assert s["firh_ratio"] == s["firv_ratio"] == 1 / 16, (s["firh_ratio"], s["firv_ratio"])
print("ok: 16x upscale: xinc 1, yinc 1, 3 taps, FIR 1/16")
assert p[0]["scaler"]["lite"] is True
PY


# Second and third fake states (written to separate sparse files, same route).
# State "64x": plane 41 (VID1) 64x downscale, H+V resize + vertical 5-tap bit
# 21 set, in 200x120 -> out 100x60, xinc = yinc = 32 (decimation, remaining
# FIR ratio 0x200000*in/out with the FIR in/out of 2/1), PIXEL_INC =
# pixinc(32, 4) = 1 + 31*4 = 125. Values modelled on regdump-F-downscale-64x-1.
# State "two": both pipes enabled 1:1 (ARGB8888), OVR0 layers 0 and 1 enabled.
build_state() { # name
"$PY" -I - "$T/$1.bin" "$1" <<'PY' || fail "building fake state $1"
import struct, sys
a_vp0, a_com = 0x3020a000, 0x30200000
v0, v1, o0 = 0x30202000, 0x30206000, 0x30207000
def pixinc(n, ps): return 1 + (n - 1) * ps
regs = {a_vp0 + 0x04: 0x21, a_vp0 + 0x50: (479 << 16) | 799, a_com + 0x7c: 0x13}
if sys.argv[2] == "64x":
    regs.update({
        v1 + 0x20: 1 | (0x07 << 1) | (1 << 7) | (1 << 8) | (1 << 21),
        v1 + 0x220: (59 << 16) | 99, v1 + 0x214: 0, v1 + 0x1fc: 0xff,
        v1 + 0x20c: (119 << 16) | 199,
        v1 + 0x5c: 0x200000 * 2 // 1, v1 + 0x64: 0x200000 * 2 // 1,
        v1 + 0x210: pixinc(32, 4), v1 + 0x21c: 793601,
        o0 + 0x20: 1, o0 + 0x24: 0,
    })
else:
    one = 1 | (0x07 << 1)
    regs.update({
        v0 + 0x20: one, v1 + 0x20: one,
        v0 + 0x220: (239 << 16) | 399, v1 + 0x220: (239 << 16) | 399,
        v0 + 0x20c: (239 << 16) | 399, v1 + 0x20c: (239 << 16) | 399,
        v0 + 0x210: 1, v1 + 0x210: 1, v0 + 0x21c: 1, v1 + 0x21c: 1,
        o0 + 0x20: 1 | (0 << 1), o0 + 0x24: 1 | (1 << 1),
    })
with open(sys.argv[1], "wb") as f:
    f.truncate(0x3020c000)
    for a, v in regs.items():
        f.seek(a)
        f.write(struct.pack("<I", v))
PY
    DSS_REGDUMP_FORCE_ROUTE=python3 DSS_DEVMEM_PATH=$T/$1.bin "$SHBIN" "$S" > "$T/$1.txt" \
        || fail "regdump exit ($1)"
    "$PY" -I "$P" --irq --json < "$T/$1.txt" > "$T/$1.json" || fail "parser rejected dump ($1)"
}
build_state 64x
build_state two
"$PY" -I - "$T/64x.json" "$T/two.json" <<'PY' || fail "decoded values (64x / two-plane)"
import json, sys
d = json.load(open(sys.argv[1]))
p = {x["id"]: x for x in d["planes"]}
assert p[1]["enabled"] is True and p[0]["enabled"] is False
s = p[1]["scaler"]
assert s["hresize"] and s["vresize"], s
assert s["five_taps_bit"] is True and s["vtaps"] == 5, (s["five_taps_bit"], s["vtaps"])
assert s["picture_size"] == [200, 120], s["picture_size"]
assert s["xinc"] == 32 and s["yinc"] == 32, (s["xinc"], s["yinc"])
assert s["firh_ratio"] == s["firv_ratio"] == 2.0, (s["firh_ratio"], s["firv_ratio"])
print("ok: 64x downscale: xinc 32, yinc 32, 5 taps, FIR 2.0")
# Plane 1 (VID1) is the target of OVR0 layer 0, and that layer is enabled:
# overlay side (layers[] plane/enabled) and plane side (layer_enabled, zorder
# holds the layer number, vp the overlay manager).
o = d["overlays"][0]
l = {x["layer"]: x for x in o["layers"]}
assert l[0]["enabled"] is True and l[0]["plane"] == 1, l
assert p[1]["layer_enabled"] is True and p[1]["vp"] == 0 and p[1]["zorder"] == 0, p[1]
print("ok: 64x downscale: OVR0 layer 0 -> VID1, layer enabled")
d = json.load(open(sys.argv[2]))
p = {x["id"]: x for x in d["planes"]}
assert p[0]["enabled"] is True and p[1]["enabled"] is True
for i in (0, 1):
    s = p[i]["scaler"]
    assert not s["hresize"] and not s["vresize"], (i, s)
    assert s["xinc"] == 1, (i, s["xinc"])
o = d["overlays"][0]
assert o["layers_enabled"] == 2, o["layers_enabled"]
assert all(x["enabled"] for x in o["layers"]), o["layers"]
print("ok: two-plane reference: both pipes on 1:1, two OVR layers enabled")
# Same target assertion as the 64x state: even with OVR0 layer 1 also enabled
# (CHANNELIN 1 = VID0), layer 0 names plane 1 (VID1) and is enabled, and the
# plane-side lookup (regs-layer-fix: prefer the enabled layer on the overlay
# manager of the enabled VP) puts plane 1 on layer 0, not on an all-zero layer.
l = {x["layer"]: x for x in o["layers"]}
assert l[0]["enabled"] is True and l[0]["plane"] == 1, l
assert p[1]["layer_enabled"] is True and p[1]["vp"] == 0 and p[1]["zorder"] == 0, p[1]
print("ok: two-plane reference: OVR0 layer 0 -> VID1, layer enabled")
PY

# SKIP path: the parser rejects it with exit 2.
out=$(PATH="$T" "$SHBIN" "$S") || fail "skip exit"
case $out in "REGDUMP SKIP: "*) ;; *) fail "no SKIP line: $out" ;; esac
printf '%s\n' "$out" > "$T/skip.txt"
rc=0
"$PY" -I "$P" --irq --json < "$T/skip.txt" > /dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || fail "parser exit $rc on SKIP output, expected 2"
echo "ok: SKIP output rejected with exit 2"
echo "all ok"
