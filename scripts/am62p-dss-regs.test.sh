#!/bin/sh
# Self-test for am62p-dss-regs.py.
# Run: sh scripts/am62p-dss-regs.test.sh
# Uses the synthetic inputs in scripts/testdata/am62p-dss-regs/.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-dss-regs.py
data=$here/testdata/am62p-dss-regs
root=$(mktemp -d "${TMPDIR:-.}/dssregs-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }
has() { grep -qF -- "$2" "$1" && ok "$3" || bad "$3"; }

# regdump: Markdown
py "$data/regdump.txt" > "$root/reg.md" || bad "regdump exit"
has "$root/reg.md" "| 0 | yes | yes | 800x480 | 0x00000021 |" "regdump VP0 enabled, GO set"
has "$root/reg.md" "| 1 | no | no | n/a | 0x00000000 |" "regdump VP1 disabled"
has "$root/reg.md" "| 1 | yes | 0x07 | 200x100 | 100,50 | 1 | 0 | yes | 128 |" "regdump plane 1"
has "$root/reg.md" "| 0 | yes | 0x27 | 800x480 | 0,0 | 0 | 0 | yes | 255 |" "regdump plane 0 (vidl1, CHANNELIN 1)"
has "$root/reg.md" "| 2 | no | 0x27 | 200x100 | 0,0 | n/a | n/a | n/a | 255 |" "regdump disabled plane, no AM62P layer"

# regdump: JSON
py --json "$data/regdump.txt" > "$root/reg.json" || bad "regdump json exit"
python3 -I - "$root/reg.json" <<'EOF' && ok "regdump json" || bad "regdump json"
import json, sys
d = json.load(open(sys.argv[1]))
assert d["format"] == "regdump"
assert d["vps"][0]["go"] is True and d["vps"][1]["go"] is False
p = d["planes"]
assert [x["enabled"] for x in p] == [True, True, False]
assert p[1]["position"] == [100, 50] and p[1]["size"] == [200, 100]
assert p[1]["alpha"] == 128 and p[1]["zorder"] == 1
assert p[0]["zorder"] == 0 and p[2]["zorder"] is None
# no IRQSTATUS lines in the fixture
assert d["vps"][0]["irqstatus"] is None and d["vps"][0]["irqstatus_raw"] is None
EOF

# drm-state
py "$data/drm-state.txt" > "$root/drm.md" || bad "drm-state exit"
has "$root/drm.md" "| crtc-0 | 44 | yes | yes | 800x480 | 3 | n/a |" "drm-state crtc"
has "$root/drm.md" "| plane-1 | 36 | yes | crtc-0 | AR24 little-endian (0x34325241) | 200x100 | 100,50 | 1 | n/a |" "drm-state plane 1"
has "$root/drm.md" "| plane-2 | 41 | no | n/a | n/a |" "drm-state disabled plane"
py --json "$data/drm-state.txt" > "$root/drm.json" || bad "drm-state json exit"
python3 -I - "$root/drm.json" <<'EOF' && ok "drm-state json" || bad "drm-state json"
import json, sys
d = json.load(open(sys.argv[1]))
assert d["format"] == "drm-state"
assert [p["enabled"] for p in d["planes"]] == [True, True, False]
assert d["planes"][0]["zorder"] == 0 and d["vps"][0]["plane_mask"] == 3
EOF

# stdin
py < "$data/drm-state.txt" > "$root/stdin.md" && has "$root/stdin.md" "drm-state" "stdin input"

# Field positions against tidss v6.12 and v7.3 (see the comments in am62p-dss-regs.py).
cat > "$root/fields.txt" <<'EOT'
VP0 CONTROL = 0x00000020
VP0 SIZE_SCREEN = 0x01df031f
VP1 CONTROL = 0x00000001
VID0 ATTRIBUTES = 0x0000000d
VID0 SIZE = 0x006300c7
VID0 GLOBAL_ALPHA = 0x000000ab
VID1 ATTRIBUTES = 0x00000000
VID1 SIZE = 0x30633c7f
OVR1.L0 ATTRIBUTES = 0x01901901
OVR1.L1 ATTRIBUTES = 0x00003c06
EOT
py --json "$root/fields.txt" > "$root/fields.json" || bad "fields exit"
python3 -I - "$root/fields.json" <<'EOT' && ok "field positions" || bad "field positions"
import json, sys
d = json.load(open(sys.argv[1]))
v0, v1 = d["vps"]
# GO is bit 5 only; ENABLE is bit 0 only
assert (v0["go"], v0["enable"]) == (True, False)
assert (v1["go"], v1["enable"]) == (False, True)
assert v0["size"] == [800, 480]
p0, p1 = d["planes"]
# ATTRIBUTES 0xd: enable bit 0, format bits 6:1 = 6
assert p0["enabled"] is True and p0["format_code"] == "0x06"
assert p0["size"] == [200, 100] and p0["alpha"] == 0xab
assert p1["enabled"] is False
# VID SIZE widths 11:0 and 27:16 (DISPC_VID_SIZE_SIZEX/Y_MASK @ v7.3):
# 0x30633c7f has junk in bits 13:12 and 29:28 that must not count.
assert p1["size"] == [0xc7f + 1, 0x063 + 1]
# OVR1 layer 0 = 0x01901901: enable bit 0 = 1, CHANNELIN bits 4:1 = 0,
# x bits 17:6 = 100, y bits 30:19 = 50 (AM62P/AM65X layout). CHANNELIN 0 is
# "vid" (vid_name[0]), which the regdump calls VID1. The layer's video port is
# the overlay number (1). VID1 has no POSITION line.
assert p1["zorder"] == 0 and p1["vp"] == 1 and p1["layer_enabled"] is True
assert p1["position"] == [100, 50]
# OVR1 layer 1 = 0x3c06: CHANNELIN 3, no AM62P plane; VID0 has no layer.
assert p0["zorder"] is None and p0["vp"] is None
EOT

# CHANNELIN mapping both ways: 1 -> VID0 (vidl1), 0 -> VID1 (vid).
cat > "$root/chan.txt" <<'EOT'
VID0 ATTRIBUTES = 0x00000001
VID1 ATTRIBUTES = 0x00000001
OVR0.L0 ATTRIBUTES = 0x00000001
OVR0.L1 ATTRIBUTES = 0x00000003
EOT
py --json "$root/chan.txt" > "$root/chan.json" || bad "channelin exit"
python3 -I - "$root/chan.json" <<'EOT' && ok "CHANNELIN mapping vid/vidl1" || bad "CHANNELIN mapping vid/vidl1"
import json, sys
p = json.load(open(sys.argv[1]))["planes"]
assert (p[0]["id"], p[0]["zorder"]) == (0, 1)   # vidl1 on layer 1
assert (p[1]["id"], p[1]["zorder"]) == (1, 0)   # vid on layer 0
EOT

# VP IRQSTATUS decode (dispc_vp_irq_from_raw: bit 0 FRAMEDONE, 1 VSYNC_EVEN,
# 2 VSYNC_ODD, 4 SYNC_LOST; others unnamed).
cat > "$root/irq.txt" <<'EOT'
VP0 CONTROL = 0x00000021
VP0 IRQSTATUS = 0x00000013
VP1 CONTROL = 0x00000000
VP1 IRQSTATUS = 0x00000000
EOT
py --json "$root/irq.txt" > "$root/irq.json" || bad "irq json exit"
python3 -I - "$root/irq.json" <<'EOT' && ok "IRQSTATUS decode (json)" || bad "IRQSTATUS decode (json)"
import json, sys
v0, v1 = json.load(open(sys.argv[1]))["vps"]
assert v0["irqstatus_raw"] == "0x00000013"
assert v0["irqstatus"] == ["FRAMEDONE", "VSYNC_EVEN", "SYNC_LOST"]
assert v1["irqstatus"] == []
EOT
py "$root/irq.txt" > "$root/irq-plain.md" || bad "irq plain exit"
grep -q 'IRQSTATUS' "$root/irq-plain.md" && bad "IRQ columns without --irq" || ok "no IRQ columns without --irq"
has "$root/irq-plain.md" "| 0 | yes | yes | n/a | 0x00000021 |" "VP table unchanged without --irq"
py --irq "$root/irq.txt" > "$root/irq.md" || bad "irq md exit"
has "$root/irq.md" "| vp | enable | GO bit | size | CONTROL | IRQSTATUS | IRQ bits |" "--irq header"
has "$root/irq.md" "| 0 | yes | yes | n/a | 0x00000021 | 0x00000013 | FRAMEDONE,VSYNC_EVEN,SYNC_LOST |" "--irq VP0 decode"
has "$root/irq.md" "| 1 | no | no | n/a | 0x00000000 | 0x00000000 | none |" "--irq VP1 none"
printf 'VP0 IRQSTATUS = 0x80000028\n' > "$root/irq2.txt"
py --irq "$root/irq2.txt" > "$root/irq2.md" || bad "irq2 exit"
has "$root/irq2.md" "| 0x80000028 | bit3,bit5,bit31 |" "--irq unnamed bits"
py --irq --bogus "$root/irq.txt" >/dev/null 2>&1
[ "$?" = 2 ] && ok "unknown option exits 2" || bad "unknown option"

# Scaler, increments, taps, default colour, IRQSTATUS_RAW, route header
# (tidss v6.12 / TDX-6.6, see the 2026-12-16 comments in am62p-dss-regs.py).
# SYNTHETIC values computed by hand with the tidss formulas; not from a board.
# regdump-upscale16.txt: overlay-only (VID0 = vidl1 disabled, its layer off, one OVR layer
# on), vid (VID1) XRGB8888 50x30 -> 800x480 = 16x upscale, 5 taps
# (in_w 50 <= 1280): FIR 0x200000 * 50 / 800 = 0x20000, xinc = yinc = 1.
# SYNC_LOST (bit 4) set in VP0 IRQSTATUS and IRQSTATUS_RAW.
# regdump-downscale64.txt: two planes. vid (VID1) XRGB8888 1280x768 -> 20x12 = 64x
# downscale, 5 taps (in_w 1280 <= 1280, downscale limit 4): xinc = yinc =
# ceil(64 / 4) = 16, in 80x48, FIR 0x200000 * 80 / 20 = 0x800000 (4.0),
# PIXEL_INC = 1 + 15 * 4 = 61, ROW_INC = pixinc(1 + 16 * 1280 - 16 * 80, 4)
# = 76801. vidl1 (VID0) 800x480 unscaled at layer 0. Default colour
# ARGB8888 0xff224488 in tidss' replicated 12-bit form: low word
# 0x22444888, high word 0xfff2. No IRQSTATUS_RAW lines, no route header.
py --json "$data/regdump-upscale16.txt" > "$root/up.json" || bad "upscale json exit"
python3 -I - "$root/up.json" <<'EOT' && ok "scaler decode: 16x upscale, overlay-only, SYNC_LOST (json)" || bad "scaler decode: 16x upscale, overlay-only, SYNC_LOST (json)"
import json, sys
d = json.load(open(sys.argv[1]))
assert d["format"] == "regdump" and d["route"] == "python3-mmap"
v0, v1 = d["vps"]
assert v0["irqstatus"] == ["FRAMEDONE", "VSYNC_EVEN", "SYNC_LOST"]
assert v0["sync_lost"] is True and v1["sync_lost"] is False
assert v0["irqstatus_raw_reg"] == "0x00000017"
assert v0["irqstatus_raw_reg_bits"] == ["FRAMEDONE", "VSYNC_EVEN",
                                        "VSYNC_ODD", "SYNC_LOST"]
assert v0["sync_lost_raw_reg"] is True and v1["sync_lost_raw_reg"] is False
assert v1["irqstatus_raw_reg_bits"] == []
p0, p1 = d["planes"]
assert p0["enabled"] is False and p0["layer_enabled"] is False
assert p1["enabled"] is True and p1["layer_enabled"] is True
s0, s1 = p0["scaler"], p1["scaler"]
assert s0["lite"] is True and s1["lite"] is False
assert s0["not_written_by_tidss"] == ["FIRH"] and s1["not_written_by_tidss"] == []
assert (s0["hresize"], s0["vresize"], s0["vtaps"]) == (False, False, None)
assert (s0["xinc"], s0["yinc"], s0["row_stride_px"]) == (1, 1, 800)
assert s1["fourcc"] == "XRGB8888" and s1["cpp"] == 4
assert s1["picture_size"] == [50, 30] and p1["size"] == [800, 480]
assert (s1["hresize"], s1["vresize"]) == (True, True)
assert s1["five_taps_bit"] is True and s1["vtaps"] == 5
assert s1["firh_raw"] == "0x00020000" and s1["firh_ratio"] == 0.0625
assert s1["firv_raw"] == "0x00020000" and s1["firv_ratio"] == 0.0625
assert s1["firh2_raw"] == "0x00000000" and s1["firh2_ratio"] == 0.0
assert (s1["pixel_inc"], s1["row_inc"]) == (1, 1)
assert (s1["xinc"], s1["yinc"], s1["row_stride_px"]) == (1, 1, 50)
assert s1["yinc_basis"].startswith("inferred")
assert s1["accu"] == {"ACCUH_0": "0x00000000", "ACCUV_0": "0x00000000"}
(o,) = d["overlays"]
assert (o["id"], o["vp"], o["layers_enabled"]) == (0, 0, 1)
assert o["layers"] == [
    {"layer": 0, "enabled": True, "channelin": 0, "plane": 1},
    {"layer": 1, "enabled": False, "channelin": 1, "plane": 0}]
assert o["default_color_raw"] == "0x00000000"
assert o["default_color2_raw"] == "0x00000000"
assert o["default_color"] == {"a12": 0, "r12": 0, "g12": 0, "b12": 0,
                              "rgb": "#000000", "alpha8": 0,
                              "tidss_replicated": True}
EOT
py --irq "$data/regdump-upscale16.txt" > "$root/up.md" || bad "upscale md exit"
has "$root/up.md" "Read route: python3-mmap" "markdown route header"
has "$root/up.md" "| vp | enable | GO bit | size | CONTROL | IRQSTATUS | IRQ bits | IRQSTATUS_RAW | RAW bits (inferred names) |" "--irq header with IRQSTATUS_RAW"
has "$root/up.md" "| 0 | yes | yes | 800x480 | 0x00000021 | 0x00000013 | FRAMEDONE,VSYNC_EVEN,SYNC_LOST | 0x00000017 | FRAMEDONE,VSYNC_EVEN,VSYNC_ODD,SYNC_LOST |" "--irq VP0 SYNC_LOST in IRQSTATUS and IRQSTATUS_RAW"
has "$root/up.md" "| 1 | no | no | n/a | 0x00000000 | 0x00000000 | none | 0x00000000 | none |" "--irq VP1 raw none"
has "$root/up.md" "| 0 | no | 0x27 | 800x480 | 0,0 | 1 | 0 | no | n/a |" "overlay-only: VID0 off, its layer off"
has "$root/up.md" "| 1 | yes | 0x27 | 800x480 | 0,0 | 0 | 0 | yes | n/a |" "overlay-only: VID1 on layer 0"
has "$root/up.md" "| plane | lite | fourcc | in (PICTURE_SIZE) | out (SIZE) | resize H/V | vtaps | FIRH | FIRV | FIRH2 | FIRV2 | PIXEL_INC | ROW_INC | xinc | row stride px | yinc | ACCU (raw) | not written by tidss |" "scaler table header"
has "$root/up.md" "| 0 | yes | XRGB8888 | 800x480 | 800x480 | -/- | n/a | 0x00200000 (1.0) | n/a | n/a | n/a | 1 | 1 | 1 | 800 | 1 (inferred) | n/a | FIRH |" "scaler row VID0 (lite)"
has "$root/up.md" "| 1 | no | XRGB8888 | 50x30 | 800x480 | H/V | 5 | 0x00020000 (0.0625) | 0x00020000 (0.0625) | 0x00000000 (0.0) | 0x00000000 (0.0) | 1 | 1 | 1 | 50 | 1 (inferred) | ACCUH_0=0x00000000 ACCUV_0=0x00000000 | n/a |" "scaler row VID1 16x upscale"
has "$root/up.md" "| 0 | 0 | 0x00000000 | 0x00000000 | #000000 | 0 | 0x000,0x000,0x000,0x000 | yes | L0=VID1 |" "overlay default colour black, one layer on"
py "$data/regdump-upscale16.txt" > "$root/up-noirq.md" || bad "upscale md (no --irq) exit"
grep -q 'IRQSTATUS' "$root/up-noirq.md" && bad "IRQ columns without --irq (raw)" || ok "no IRQ columns without --irq (raw)"

py --json "$data/regdump-downscale64.txt" > "$root/down.json" || bad "downscale json exit"
python3 -I - "$root/down.json" <<'EOT' && ok "scaler decode: 64x downscale, two planes, default colour (json)" || bad "scaler decode: 64x downscale, two planes, default colour (json)"
import json, sys
d = json.load(open(sys.argv[1]))
assert d["route"] is None
(v0,) = d["vps"]
assert v0["sync_lost"] is False and v0["irqstatus_raw_reg"] is None
assert v0["irqstatus_raw_reg_bits"] is None and v0["sync_lost_raw_reg"] is None
p0, p1 = d["planes"]
s0, s1 = p0["scaler"], p1["scaler"]
assert (s0["xinc"], s0["yinc"]) == (1, 1) and s0["not_written_by_tidss"] == []
assert s1["picture_size"] == [80, 48] and p1["size"] == [20, 12]
assert s1["vtaps"] == 5 and (s1["hresize"], s1["vresize"]) == (True, True)
assert s1["firh_raw"] == "0x00800000" and s1["firh_ratio"] == 4.0
assert s1["firv_raw"] == "0x00800000" and s1["firv_ratio"] == 4.0
assert s1["firh2_raw"] is None and s1["firh2_ratio"] is None
assert (s1["pixel_inc"], s1["row_inc"]) == (61, 76801)
assert s1["xinc"] == 16 and s1["row_stride_px"] == 20480 and s1["yinc"] == 16
assert s1["accu"] == {}
(o,) = d["overlays"]
assert o["layers_enabled"] == 2
assert [(x["layer"], x["plane"]) for x in o["layers"]] == [(0, 0), (1, 1)]
assert o["default_color"] == {"a12": 0xfff, "r12": 0x222, "g12": 0x444,
                              "b12": 0x888, "rgb": "#224488", "alpha8": 255,
                              "tidss_replicated": True}
EOT
py --irq "$data/regdump-downscale64.txt" > "$root/down.md" || bad "downscale md exit"
has "$root/down.md" "| vp | enable | GO bit | size | CONTROL | IRQSTATUS | IRQ bits |" "--irq header without IRQSTATUS_RAW lines"
grep -q 'IRQSTATUS_RAW\|Read route' "$root/down.md" && bad "no raw/route lines expected" || ok "no IRQSTATUS_RAW or route without the lines"
has "$root/down.md" "| 1 | no | XRGB8888 | 80x48 | 20x12 | H/V | 5 | 0x00800000 (4.0) | 0x00800000 (4.0) | n/a | n/a | 61 | 76801 | 16 | 20480 | 16 (inferred) | n/a | n/a |" "scaler row VID1 64x downscale"
has "$root/down.md" "| 0 | 0 | 0x22444888 | 0x0000fff2 | #224488 | 255 | 0xfff,0x222,0x444,0x888 | yes | L0=VID0,L1=VID1 |" "overlay default colour, two layers on"

# Layer lookup and lite-pipe size, fixed 2026-12-17 (board session
# 2026-12-16, docs/am62p-dss-regdump-2026-12-16.md §13). The fixture
# regdump-two-plane-caseA.txt is derived from the committed raw dump
# 3ec4792b:docs/am62p-dss-regdump-2026-12-16/regdump-A-two-plane-1.txt: the all-zero
# OVR0 layers (the unused overlay manager) name VID1 with CHANNELIN 0, and
# VID0 (lite) has SIZE 0x00000000 with PICTURE_SIZE 1024x600. The old parser
# gave VID1 the first CHANNELIN match (OVR0.L0: zorder 0, vp 0, layer off)
# and VID0 the size 1x1. FIXED 2026-12-17 (regs-layer-finish): the position
# column follows §13 too — the dump prints the VID POSITION line as
# 0x00000000 (AM62P has no DISPC_VID_POSITION), so plane 1's position now
# comes from OVR1.L1 (0x06407801 = 480,200).
py "$data/regdump-two-plane-caseA.txt" > "$root/caseA.md" || bad "caseA exit"
has "$root/caseA.md" "Read route: python3-mmap" "caseA route header"
has "$root/caseA.md" "| 0 | yes | 0x27 | 1024x600 | " "caseA VID0 size from PICTURE_SIZE (lite pipe, no scaler)"
has "$root/caseA.md" "| 1 | yes | 0x27 | 400x240 | " "caseA VID1 output size from SIZE"
has "$root/caseA.md" "| 1 | yes | 0x27 | 400x240 | 480,200 | 1 | 1 | yes | 255 |" "caseA VID1 position 480,200 from OVR1.L1 (VID POSITION line is 0)"
has "$root/caseA.md" "| 0 | yes | 0x27 | 1024x600 | 0,0 | 0 | 1 | yes | 255 |" "caseA VID0 position 0,0"
has "$root/caseA.md" "| 1 | 1 | yes | 255 |" "caseA VID1 layer: enabled OVR1.L1 wins over the all-zero OVR0 layers (zorder 1, vp 1, on)"
has "$root/caseA.md" "| 0 | 1 | yes | 255 |" "caseA VID0 layer OVR1.L0 (zorder 0, vp 1, on)"
has "$root/caseA.md" "| 0 | yes | XRGB8888 | 1024x600 | 1024x600 | -/- | n/a | 0x00000000 (0.0) | 0x00000000 (0.0) | n/a | n/a | 1 | 1 | 1 | 1024 | 1 (inferred) | ACCU_H0=0x00000000 ACCU_V0=0x00000000 | FIRH,FIRV,SIZE |" "caseA scaler row VID0 (out from PICTURE_SIZE; SIZE, FIRH, FIRV not written by tidss)"
py --json "$data/regdump-two-plane-caseA.txt" > "$root/caseA.json" || bad "caseA json exit"
python3 -I - "$root/caseA.json" <<'EOT' && ok "caseA layer lookup and lite size (json)" || bad "caseA layer lookup and lite size (json)"
import json, sys
d = json.load(open(sys.argv[1]))
assert d["format"] == "regdump" and d["route"] == "python3-mmap"
v0, v1 = d["vps"]
assert (v0["enable"], v1["enable"]) == (False, True)
p0, p1 = d["planes"]
assert (p0["zorder"], p0["vp"], p0["layer_enabled"]) == (0, 1, True)
assert (p1["zorder"], p1["vp"], p1["layer_enabled"]) == (1, 1, True)
assert p0["size"] == [1024, 600] and p1["size"] == [400, 240]
assert p0["position"] == [0, 0] and p1["position"] == [480, 200]
s0, s1 = p0["scaler"], p1["scaler"]
assert s0["lite"] is True
assert s0["not_written_by_tidss"] == ["FIRH", "FIRV", "SIZE"]
assert s0["picture_size"] == [1024, 600]
assert s0["xinc"] == 1 and s0["yinc"] == 1 and s0["row_stride_px"] == 1024
assert s1["picture_size"] == [400, 240] and s1["not_written_by_tidss"] == []
assert s1["firh_raw"] == "0x00200000" and s1["firh_ratio"] == 1.0
(o0, o1) = d["overlays"]
assert (o0["id"], o0["layers_enabled"]) == (0, 0)
assert (o1["id"], o1["layers_enabled"]) == (1, 2)
assert [(x["layer"], x["plane"], x["enabled"]) for x in o1["layers"]] == \
    [(0, 0, True), (1, 1, True)]
EOT

# Position precedence, fixed 2026-12-17 (regs-layer-finish): a non-zero VID
# POSITION line still wins over the OVR ATTRIBUTES position (older files with
# a real position keep decoding as before); a zero line yields to OVR; with
# neither, the position is n/a.
cat > "$root/posprec.txt" <<'EOT'
VID1 ATTRIBUTES = 0x0000000f
VID1 POSITION = 0x00320064
VID1 SIZE = 0x006300c7
OVR0.L1 ATTRIBUTES = 0x06407801
VID0 ATTRIBUTES = 0x0000000f
VID0 POSITION = 0x00000000
VID0 SIZE = 0x006300c7
OVR0.L0 ATTRIBUTES = 0x00000000
EOT
py --json "$root/posprec.txt" > "$root/posprec.json" || bad "posprec json exit"
python3 -I - "$root/posprec.json" <<'EOT' && ok "position precedence: non-zero VID POSITION wins, zero line defers to OVR" || bad "position precedence"
import json, sys
d = json.load(open(sys.argv[1]))
p0, p1 = d["planes"]
# VID1 POSITION 0x00320064 is non-zero -> wins over OVR0.L1's 480,200
assert p1["position"] == [100, 50], p1["position"]
# VID0 POSITION is 0 and its OVR layer is all zeros -> 0,0 (as before)
assert p0["position"] == [0, 0], p0["position"]
EOT
cat > "$root/posnone.txt" <<'EOT'
VID1 ATTRIBUTES = 0x0000000f
VID1 SIZE = 0x006300c7
EOT
py --json "$root/posnone.txt" > "$root/posnone.json" || bad "posnone json exit"
python3 -I - "$root/posnone.json" <<'EOT' && ok "position n/a without any position source" || bad "position n/a"
import json, sys
d = json.load(open(sys.argv[1]))
assert d["planes"][0]["position"] is None
EOT

# Default colour without DEFAULT_COLOR2: R and A are not decodable; 3-tap
# choice (VERTICALTAPS bit 21 clear) with only horizontal resize.
cat > "$root/partial.txt" <<'EOT'
VID1 ATTRIBUTES = 0x000000cf
VID1 PICTURE_SIZE = 0x001d0031
OVR1 DEFAULT_COLOR = 0x22444888
EOT
py --json "$root/partial.txt" > "$root/partial.json" || bad "partial json exit"
python3 -I - "$root/partial.json" <<'EOT' && ok "3 taps, default colour without DEFAULT_COLOR2" || bad "3 taps, default colour without DEFAULT_COLOR2"
import json, sys
d = json.load(open(sys.argv[1]))
s = d["planes"][0]["scaler"]
assert (s["hresize"], s["vresize"], s["five_taps_bit"], s["vtaps"]) == (True, False, False, 3)
assert s["xinc"] is None and s["yinc"] is None   # no PIXEL_INC/ROW_INC lines
c = d["overlays"][0]["default_color"]
assert (c["g12"], c["b12"]) == (0x444, 0x888)
assert c["r12"] is None and c["a12"] is None and c["rgb"] is None
EOT

# The older fixture gets no new tables.
grep -q 'Plane scaler\|Overlays' "$root/reg.md" && bad "new tables on old fixture" || ok "old fixture: no scaler/overlay tables"

# unknown format: exit 2, nothing on stdout
py "$data/unknown.txt" > "$root/unk.out" 2> "$root/unk.err"
rc=$?
[ "$rc" = 2 ] && [ ! -s "$root/unk.out" ] && ok "unknown format exits 2" || bad "unknown format exits $rc"
py "$root/missing" >/dev/null 2>&1
[ "$?" = 2 ] && ok "missing file exits 2" || bad "missing file"

[ "$fail" = 0 ] && echo "all passed"
exit "$fail"
