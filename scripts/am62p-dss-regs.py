#!/usr/bin/env python3
"""Parse a saved, read-only AM62P DSS snapshot into per-VP and per-plane tables.

Run: python3 -I scripts/am62p-dss-regs.py [--json] [--irq] [FILE]
Reads FILE (or stdin). --irq adds the VP IRQSTATUS value and its decoded bit
names to the Markdown video-port table (JSON always carries them). Two text formats, detected from the content:
  drm-state  /sys/kernel/debug/dri/N/state (DRM atomic state dump)
  regdump    a register dump in the line format of the README
For regdump it also decodes, when the lines are present, the per-plane
scaler (resize bits, vertical taps, FIR increments, PICTURE_SIZE,
PIXEL_INC/ROW_INC with xinc and an inferred yinc), the overlay default
colour, VP IRQSTATUS_RAW and the '# route:' header. Unknown labels are ignored.
A plane's overlay layer is looked up among all layers whose CHANNELIN names
it, preferring the enabled layer and the overlay manager of the enabled video
port; the size of the lite plane comes from PICTURE_SIZE, not from the SIZE
register tidss never writes for it (fixed 2026-12-17, see the README).
Exit status: 0 parsed, 2 unknown format or usage error.
The script only parses text; it never reads /dev/mem or any device.
Python 3 standard library only.
"""
import json
import re
import sys

# Bit fields of the regdump format. Each field was first checked against the
# Linux tidss driver at tag v6.12 (drivers/gpu/drm/tidss/tidss_dispc.c, the
# literal (start, end) arguments of *_REG_FLD_MOD / *_REG_GET / FLD_VAL), and
# re-checked on 2026-12-09 against the *_MASK macros of tidss_dispc_regs.h at
# Linux tag v7.3 and in the Toradex toradex_ti-linux-6.18.y tree, and against
# dispc_am62p51_feats of the Toradex toradex_ti-linux-6.6.y tree (commits in
# scripts/am62p-dss-regdump-README.md, "AM62P table"). Status: matched /
# fixed / not found in source. Per-field table:
# scripts/am62p-dss-regs-README.md ("Register fields").

# DISPC_VP_CONTROL: dispc_vp_enable / dispc_vp_disable, (.., 0, 0). matched
VP_CONTROL_ENABLE = (0, 0)
# DISPC_VP_CONTROL: dispc_vp_go_busy / dispc_vp_go, (.., 5, 5). matched
VP_CONTROL_GOBIT = (5, 5)
# DISPC_VP_SIZE_SCREEN: dispc_vp_enable, FLD_VAL(hdisplay - 1, 11, 0). matched
VP_SIZE_SCREEN_W = (11, 0)       # width - 1
# DISPC_VP_SIZE_SCREEN: dispc_vp_enable, FLD_VAL(vdisplay - 1, 27, 16). matched
VP_SIZE_SCREEN_H = (27, 16)      # height - 1
# DISPC_VID_ATTRIBUTES: dispc_plane_enable, (.., !!enable, 0, 0). matched
VID_ATTR_ENABLE = (0, 0)
# DISPC_VID_ATTRIBUTES: dispc_plane_set_pixel_format, (.., dss_code, 6, 1).
# matched
VID_ATTR_FORMAT = (6, 1)
# DISPC_VID_GLOBAL_ALPHA: dispc_plane_setup, 0xFF & (state->alpha >> 8).
# matched
VID_GLOBAL_ALPHA = (7, 0)
# DISPC_VID_POSITION does not exist for the AM62P in tidss_dispc_regs.h; only
# DISPC_VID_K2G_POSITION (K2G, written x | (y << 16) with no masks). NOT FOUND
# in source for AM62P. Kept for regdump files that carry a non-zero VID
# POSITION line (the shift 16 agrees with the K2G write; the widths are the
# script's own). On AM62P the position is in OVR ATTRIBUTES, see
# OVR_ATTR_POS_* below: a zero or absent VID POSITION line yields to the OVR
# position, because am62p-dss-regdump.sh reads the missing register's offset
# and prints 0x00000000, so a zero line carries no information (see the
# position choice in parse_regdump).
VID_POS_X = (13, 0)
VID_POS_Y = (29, 16)
# DISPC_VID_SIZE and DISPC_VID_PICTURE_SIZE: dispc_plane_setup writes
# (w - 1) | ((h - 1) << 16). FIXED: the widths were 13:0 and 29:16 (the
# script's own); tidss_dispc_regs.h @ v7.3 has DISPC_VID_SIZE_SIZEX_MASK
# GENMASK(11, 0), DISPC_VID_SIZE_SIZEY_MASK GENMASK(27, 16) and the same
# widths for DISPC_VID_PICTURE_SIZE_MEMSIZEX/Y_MASK.
# The driver writes DISPC_VID_SIZE only for non-lite planes (vid, not vidl1):
# the VID0 (= vidl1) SIZE line is not written by Linux tidss.
VID_SIZE_W = (11, 0)             # width - 1
VID_SIZE_H = (27, 16)            # height - 1
# DISPC_OVR_ATTRIBUTES(n): dispc_ovr_enable_layer, (.., !!enable, 0, 0).
# matched
OVR_ATTR_ENABLE = (0, 0)
# DISPC_OVR_ATTRIBUTES(n): dispc_am65x_ovr_set_plane and
# dispc_j721e_ovr_set_plane, (.., hw_plane, 4, 1); v7.3 names it
# DISPC_OVR_ATTRIBUTES_CHANNELIN_MASK GENMASK(4, 1). matched
OVR_ATTR_PLANE = (4, 1)          # CHANNELIN: hardware plane in this layer
# FIXED: the value of CHANNELIN is the driver's hw_plane, an index into
# dispc_am62p51_feats.vid_name = { "vid", "vidl1" } (tidss_crtc.c passes
# tplane->hw_plane_id; dispc base_vid[i] maps vid_name[i]). So CHANNELIN 0 is
# the "vid" region and 1 the "vidl1" region. am62p-dss-regdump.sh names
# vidl1 VID0 and vid VID1, so CHANNELIN c is regdump plane VID<map[c]>. The
# script used to compare CHANNELIN with the VID number directly, which
# swapped the two planes' zorder, layer and position. Toradex 6.18 and Linux
# v7.3 make it explicit: CHANNELIN = vid_info[hw_plane].hw_id, with vid
# hw_id 0 and vidl1 hw_id 1. Not settled by the sources: the TI shared mode
# of the 6.6 tree (ti,dss-shared-mode-planes), and what the R5F firmware
# writes.
CHANNELIN_TO_VID = {0: 1, 1: 0}
# AM62P (DISPC_AM625 case of dispc_ovr_set_plane = dispc_am65x_ovr_set_plane):
# layer position in DISPC_OVR_ATTRIBUTES(layer), (.., x, 17, 6) and
# (.., y, 30, 19). Added: the script had no position decode that exists on
# AM62P.
OVR_ATTR_POS_X = (17, 6)
OVR_ATTR_POS_Y = (30, 19)
# FIXED: the script decoded the layer's video port as bits 13:10 of
# DISPC_OVR_ATTRIBUTES. No such field is in the driver; on AM62P bits 13:10
# lie inside the x position (17:6). The driver selects the overlay by video
# port: every OVR_REG_FLD_MOD passes hw_videoport as the overlay index, so the
# overlay number is the video port number.

# VP interrupt status, DISPC_VP_IRQSTATUS(n) in the common region (0x7c + 4n,
# tidss_am65x_common_regs). Bit names from dispc_vp_irq_from_raw in
# tidss_dispc.c (raw bit -> DSS_IRQ_VP_* of tidss_irq.h); tidss_irq.c treats
# VSYNC_EVEN or VSYNC_ODD as the vblank, FRAMEDONE as frame done and
# SYNC_LOST as an error. Other bits (3, 5..31) are not named by the sources
# and decode as "bit<N>".
VP_IRQ_BITS = {0: "FRAMEDONE", 1: "VSYNC_EVEN", 2: "VSYNC_ODD",
               4: "SYNC_LOST"}
SYNC_LOST_BIT = 4
# "VPn IRQSTATUS_RAW": NOT FOUND in source. tidss_dispc_regs.h (v6.12, TDX-6.6
# and v7.3) has no per-VP raw status register, only the global
# DISPC_IRQSTATUS_RAW (v6.12 line 61). If a regdump carries the line, its bits
# are named with VP_IRQ_BITS above: inferred, not read from source.

# ---- scaler, increments, default colour (added 2026-12-16) ----------------
# Checked on 2026-12-16 against Linux tag v6.12 (adc218676eef), the Toradex
# toradex_ti-linux-6.6.y tree (6518833b0f3c, "TDX-6.6") and Linux tag v7.3
# (c03c1a14507d, masks only). All tidss_dispc.c functions cited below are
# textually identical in v6.12 and TDX-6.6; line numbers are given as
# v6.12 / TDX-6.6.
#
# DISPC_VID_ATTRIBUTES: dispc_vid_set_scaling, "HORIZONTAL RESIZE ENABLE"
# (.., sp->scale_x, 7, 7), v6.12:1890-1892 / TDX-6.6:2035-2037; v7.3
# tidss_dispc_regs.h:124 HRESIZEENABLE_MASK GENMASK(7, 7). matched
VID_ATTR_HRESIZE = (7, 7)
# DISPC_VID_ATTRIBUTES: "VERTICAL RESIZE ENABLE" (.., sp->scale_y, 8, 8),
# v6.12:1894-1896 / TDX-6.6:2039-2041; v7.3 regs.h:123 VRESIZEENABLE_MASK
# GENMASK(8, 8). matched. Together bits 8:7 are the RESIZEENABLE pair.
VID_ATTR_VRESIZE = (8, 8)
# DISPC_VID_ATTRIBUTES: "VERTICAL 5-TAPS" (.., sp->five_taps, 21, 21),
# v6.12:1902-1904 / TDX-6.6:2047-2049; v7.3 regs.h:120 VERTICALTAPS_MASK
# GENMASK(21, 21). 1 = 5 taps, 0 = 3 taps. Written only when the plane scales
# (the function returns before it otherwise), so with both resize bits clear
# the bit may be stale and the tap choice is reported as n/a. tidss picks
# 5 taps when in_w <= in_width_max_5tap_rgb (1280 on AM62P, TDX-6.6
# dispc_am62p51_feats :398) in dispc_vid_calc_scaling (v6.12:1761-1769 /
# TDX-6.6:1906-1914). Horizontal: tidss always asks for 5-tap coefficients
# (tidss_get_scale_coefs(.., fir_xinc, true), v6.12:1875 / TDX-6.6:2020); no
# horizontal tap field is written. matched
VID_ATTR_VTAPS = (21, 21)
# DISPC_VID_FIRH / FIRV / FIRH2 / FIRV2: whole-register writes of fir_xinc,
# fir_yinc and the UV variants (v6.12:1908, 1915, 1924, 1931 / TDX-6.6:2053,
# 2060, 2069, 2076). dispc_calc_fir_inc = 0x200000 * in / out (v6.12:1640-1643
# / TDX-6.6:1785-1788), so 0x200000 is unity (in == out) and the value is the
# input/output ratio in fixed point with 21 fraction bits; the driver's own
# dev_dbg prints fir / 0x200000 and fir & 0x1FFFFF (v6.12:1848-1851 /
# TDX-6.6:1993-1996). matched. The register width is not found in source
# (no FIRH/FIRV mask in v7.3 regs.h), so the whole 32-bit value is used.
FIR_ONE = 0x200000
FIR_FRAC_BITS = 21
# Not written by tidss on a lite plane (vidl1 = VID0): dispc_plane_setup
# calls dispc_vid_set_scaling and writes DISPC_VID_SIZE only under
# "if (!lite)" (v6.12:2151 / TDX-6.6:2296), and dispc_vid_calc_scaling
# returns with xinc = yinc = 1 for a lite plane (v6.12:1758 / TDX-6.6:1903).
# PICTURE_SIZE, PIXEL_INC and ROW_INC ARE written for both planes.
LITE_VIDS = {0}
LITE_NOT_WRITTEN = ("FIRH", "FIRV", "FIRH2", "FIRV2", "SIZE")
# DISPC_VID_PICTURE_SIZE: dispc_plane_setup writes (in_w - 1) |
# ((in_h - 1) << 16) (v6.12:2115-2116 / TDX-6.6:2260-2261), in_w/in_h being
# the input after decimation by xinc/yinc; masks MEMSIZEX 11:0, MEMSIZEY
# 27:16 (v7.3 regs.h:177-178). matched (same as VID_SIZE_W/H above).
PICT_SIZE_W = (11, 0)
PICT_SIZE_H = (27, 16)
# DISPC_VID_PIXEL_INC = pixinc(xinc, ps), ps = cpp, or 2 * cpp for YUYV/UYVY
# (v6.12:2118-2124 / TDX-6.6:2263-2269). DISPC_VID_ROW_INC =
# pixinc(1 + yinc * fb_width - xinc * in_w, cpp) (v6.12:2126-2129 /
# TDX-6.6:2271-2274). pixinc(p, ps) = 1 if p == 1, 1 + (p - 1) * ps if p > 1,
# 1 - (-p + 1) * ps if p < 0 (v6.12:2011-2021 / TDX-6.6:2156-2166). The s32
# is written as a whole register, so both are read as signed 32-bit values.
# matched. Width not found in source (no mask); the feats comment says the
# max pixel inc is 255 (dispc_am625_feats,
# v6.12:291-297; TDX-6.6 dispc_am62p51_feats :405-412).
# xinc is recovered exactly from PIXEL_INC and the format's cpp. ROW_INC only
# gives yinc * fb_width (the row stride in pixels); yinc itself needs
# fb_width, which no register holds, so yinc is INFERRED as
# stride / (xinc * in_w), i.e. assuming the framebuffer is exactly as wide as
# the source rectangle (src_x 0, no pitch padding). Reported with that basis.
#
# dss_code -> (DRM fourcc, cpp[0]): codes from dispc_color_formats
# (v6.12:1942-1985 / TDX-6.6:2087-2130), cpp from the DRM core format table
# drivers/gpu/drm/drm_fourcc.c @ v6.12 (:175-250). matched
FORMAT_CPP = {
    0x00: ("ARGB4444", 2), 0x01: ("ABGR4444", 2), 0x02: ("RGBA4444", 2),
    0x03: ("RGB565", 2), 0x04: ("BGR565", 2),
    0x05: ("ARGB1555", 2), 0x06: ("ABGR1555", 2),
    0x07: ("ARGB8888", 4), 0x08: ("ABGR8888", 4), 0x09: ("RGBA8888", 4),
    0x0a: ("BGRA8888", 4),
    0x0b: ("RGB888", 3), 0x0c: ("BGR888", 3),
    0x0e: ("ARGB2101010", 4), 0x0f: ("ABGR2101010", 4),
    0x20: ("XRGB4444", 2), 0x21: ("XBGR4444", 2), 0x22: ("RGBX4444", 2),
    0x25: ("XRGB1555", 2), 0x26: ("XBGR1555", 2),
    0x27: ("XRGB8888", 4), 0x28: ("XBGR8888", 4), 0x29: ("RGBX8888", 4),
    0x2a: ("BGRX8888", 4),
    0x2e: ("XRGB2101010", 4), 0x2f: ("XBGR2101010", 4),
    0x3d: ("NV12", 1), 0x3e: ("YUYV", 2), 0x3f: ("UYVY", 2),
}
MACROPIXEL_CODES = {0x3e, 0x3f}   # YUYV, UYVY: PIXEL_INC uses cpp * 2
# DISPC_VID_ACCU*: tidss_dispc_regs.h defines ACCUH_0/1, ACCUH2_0/1,
# ACCUV_0/1, ACCUV2_0/1 (v6.12:96-103) but tidss_dispc.c never writes them.
# No field is found in source: shown raw only.
#
# DISPC_OVR_DEFAULT_COLOR / DEFAULT_COLOR2: dispc_vp_set_default_color writes
# the low 32 bits and bits 47:32 of argb8888_to_argb12121212(color,
# C8_TO_C12_REPLICATE) (v6.12:1190-1217 / TDX-6.6:1314-1341): a 64-bit value
# A[47:36] R[35:24] G[23:12] B[11:0], 12 bits per channel, c12 = c8 << 4 |
# c8 >> 4 (c8_to_c12, v6.12:1168 / TDX-6.6:1292). So DEFAULT_COLOR holds B,
# G and R[7:0], and DEFAULT_COLOR2 R[11:8] (bits 3:0) and A (bits 15:4).
# tidss calls it with 0 only (v6.12:2661 / TDX-6.6:2951). matched
DEFCOL_B = (11, 0)
DEFCOL_G = (23, 12)
DEFCOL_R = (35, 24)
DEFCOL_A = (47, 36)


def irq_names(val):
    """Names of the set bits of a VP IRQSTATUS value, low bit first."""
    return [VP_IRQ_BITS.get(b, "bit%d" % b) for b in range(32)
            if val >> b & 1]


def field(val, bits):
    hi, lo = bits
    return (val >> lo) & ((1 << (hi - lo + 1)) - 1)


def signed(text):
    return int(text.replace("+", ""))


def s32(val):
    return val - (1 << 32) if val & 0x80000000 else val


def hexv(val):
    return None if val is None else "0x%08x" % val


def fir_ratio(val):
    """input/output ratio of a FIR increment (0x200000 = 1.0)."""
    return None if val is None else round(val / FIR_ONE, 6)


def unpixinc(val, ps):
    """Inverse of tidss pixinc(): the pixel count p, or None."""
    if val == 1:
        return 1
    if val > 1:
        return None if (val - 1) % ps else (val - 1) // ps + 1
    if val < 1 and (1 - val) % ps == 0 and (1 - val) // ps >= 2:
        return 1 - (1 - val) // ps
    return None


# ---- DRM atomic state ----------------------------------------------------

def parse_drm_state(lines):
    planes, vps = [], []
    cur = None
    for raw in lines:
        line = raw.rstrip("\n")
        m = re.match(r"^(plane|crtc)\[(\d+)\]: (.*)$", line)
        if m:
            kind, num, name = m.group(1), int(m.group(2)), m.group(3).strip()
            cur = {"object_id": num, "name": name}
            if kind == "plane":
                cur.update(crtc=None, fb=0, format=None, size=None,
                           position=None, src_size=None, zorder=None,
                           alpha=None, enabled=False)
                planes.append(cur)
            else:
                cur.update(enable=None, active=None, mode=None,
                           plane_mask=None, go=None)
                vps.append(cur)
            cur["_kind"] = kind
            continue
        if cur is None:
            continue
        s = line.strip()
        if cur["_kind"] == "plane":
            if s.startswith("crtc="):
                v = s[5:]
                cur["crtc"] = None if v.startswith("(null)") else v
            elif s.startswith("fb="):
                cur["fb"] = int(s[3:] or 0)
            elif s.startswith("format="):
                cur["format"] = s[7:]
            elif s.startswith("crtc-pos="):
                m = re.match(r"crtc-pos=(\d+)x(\d+)([+-]\d+)([+-]\d+)", s)
                if m:
                    cur["size"] = [int(m.group(1)), int(m.group(2))]
                    cur["position"] = [signed(m.group(3)), signed(m.group(4))]
            elif s.startswith("src-pos="):
                m = re.match(r"src-pos=(\d+)\.\d+x(\d+)\.\d+", s)
                if m:
                    cur["src_size"] = [int(m.group(1)), int(m.group(2))]
            elif s.startswith("normalized-zpos="):
                cur["zorder"] = int(s.split("=", 1)[1], 16)
            elif s.startswith("alpha="):
                cur["alpha"] = int(s.split("=", 1)[1], 0)
        else:
            if s.startswith("enable="):
                cur["enable"] = bool(int(s[7:]))
            elif s.startswith("active="):
                cur["active"] = bool(int(s[7:]))
            elif s.startswith("plane_mask="):
                cur["plane_mask"] = int(s[11:], 16)
            elif s.startswith("mode:"):
                m = re.match(r'mode: "([^"]*)"', s)
                if m:
                    cur["mode"] = m.group(1)
    for p in planes:
        p["enabled"] = p["fb"] != 0 and p["crtc"] is not None
        del p["_kind"]
    for v in vps:
        del v["_kind"]
    return {"format": "drm-state", "vps": vps, "planes": planes}


# ---- register dump -------------------------------------------------------

REG_RE = re.compile(
    r"^(VP|VID|OVR)(\d+)(?:\.L(\d+))?\s+([A-Z][A-Z0-9_]*)\s*=\s*"
    r"(0x[0-9a-fA-F]+)\s*$")
# Header comment of am62p-dss-regdump.sh naming its read route
# (devmem, devmem2 or python3-mmap).
ROUTE_RE = re.compile(r"^#\s*route:\s*(\S+)")


def plane_scaler(n, attr, vregs):
    """Scaler, increment and tap decode of plane VIDn (see the constants)."""
    lite = n in LITE_VIDS
    get = vregs.get
    pict = get("PICTURE_SIZE")
    pinc = get("PIXEL_INC")
    rinc = get("ROW_INC")
    firh, firv = get("FIRH"), get("FIRV")
    firh2, firv2 = get("FIRH2"), get("FIRV2")
    hres = None if attr is None else bool(field(attr, VID_ATTR_HRESIZE))
    vres = None if attr is None else bool(field(attr, VID_ATTR_VRESIZE))
    five = None if attr is None else bool(field(attr, VID_ATTR_VTAPS))
    vtaps = None
    if attr is not None and (hres or vres):
        vtaps = 5 if five else 3
    code = None if attr is None else field(attr, VID_ATTR_FORMAT)
    fmt = FORMAT_CPP.get(code)
    cpp = None if fmt is None else fmt[1]
    in_size = None if pict is None else [field(pict, PICT_SIZE_W) + 1,
                                         field(pict, PICT_SIZE_H) + 1]
    xinc = yinc = stride = None
    if pinc is not None and cpp is not None:
        ps = cpp * 2 if code in MACROPIXEL_CODES else cpp
        xinc = unpixinc(s32(pinc), ps)
        if xinc is not None and xinc < 1:   # tidss never writes this
            xinc = None
    if rinc is not None and cpp is not None and xinc is not None \
            and in_size is not None:
        p = unpixinc(s32(rinc), cpp)
        if p is not None:
            stride = p - 1 + xinc * in_size[0]
            span = xinc * in_size[0]
            if stride > 0 and stride % span == 0:
                yinc = stride // span
    accu = dict((k, hexv(v)) for k, v in sorted(vregs.items())
                if k.startswith("ACCU"))
    return {
        "lite": lite,
        "fourcc": None if fmt is None else fmt[0],
        "cpp": cpp,
        "picture_size": in_size,
        "hresize": hres,
        "vresize": vres,
        "five_taps_bit": five,
        "vtaps": vtaps,
        "firh_raw": hexv(firh), "firh_ratio": fir_ratio(firh),
        "firv_raw": hexv(firv), "firv_ratio": fir_ratio(firv),
        "firh2_raw": hexv(firh2), "firh2_ratio": fir_ratio(firh2),
        "firv2_raw": hexv(firv2), "firv2_ratio": fir_ratio(firv2),
        "pixel_inc_raw": hexv(pinc),
        "pixel_inc": None if pinc is None else s32(pinc),
        "row_inc_raw": hexv(rinc),
        "row_inc": None if rinc is None else s32(rinc),
        "xinc": xinc,
        "row_stride_px": stride,     # = yinc * fb_width (exact)
        "yinc": yinc,
        "yinc_basis": None if yinc is None else
        "inferred: row_stride_px / (xinc * in_w), assumes fb_width == "
        "xinc * in_w",
        "accu": accu,
        "not_written_by_tidss": sorted(r for r in LITE_NOT_WRITTEN
                                       if r in vregs) if lite else [],
    }


def default_color(c1, c2):
    if c1 is None:
        return None
    v = c1 | ((c2 & 0xffff) << 32 if c2 is not None else 0)
    out = {"b12": field(v, DEFCOL_B), "g12": field(v, DEFCOL_G),
           "r12": None, "a12": None, "rgb": None, "alpha8": None,
           "tidss_replicated": None}
    if c2 is not None:
        out["r12"] = field(v, DEFCOL_R)
        out["a12"] = field(v, DEFCOL_A)
        ch = [out["a12"], out["r12"], out["g12"], out["b12"]]
        out["rgb"] = "#%02x%02x%02x" % tuple(c >> 4 for c in ch[1:])
        out["alpha8"] = ch[0] >> 4
        # C8_TO_C12_REPLICATE: low nibble = high nibble of the 8-bit value
        out["tidss_replicated"] = all((c & 0xf) == c >> 8 for c in ch)
    return out


def parse_regdump(lines):
    regs = {}
    route = None
    for raw in lines:
        m = ROUTE_RE.match(raw.strip())
        if m and route is None:
            route = m.group(1)
        line = raw.split("#", 1)[0].strip()
        m = REG_RE.match(line)
        if m:
            kind, n, layer, name, val = m.groups()
            regs[(kind, int(n), None if layer is None else int(layer),
                  name)] = int(val, 16)
    vps = []
    for n in sorted({k[1] for k in regs if k[0] == "VP"}):
        ctl = regs.get(("VP", n, None, "CONTROL"))
        scr = regs.get(("VP", n, None, "SIZE_SCREEN"))
        irq = regs.get(("VP", n, None, "IRQSTATUS"))
        irqr = regs.get(("VP", n, None, "IRQSTATUS_RAW"))
        vps.append({
            "id": n,
            "enable": None if ctl is None else bool(field(ctl, VP_CONTROL_ENABLE)),
            "go": None if ctl is None else bool(field(ctl, VP_CONTROL_GOBIT)),
            "size": None if scr is None else [field(scr, VP_SIZE_SCREEN_W) + 1,
                                              field(scr, VP_SIZE_SCREEN_H) + 1],
            "control_raw": None if ctl is None else "0x%08x" % ctl,
            "irqstatus_raw": None if irq is None else "0x%08x" % irq,
            "irqstatus": None if irq is None else irq_names(irq),
            "sync_lost": None if irq is None else bool(irq >> SYNC_LOST_BIT & 1),
            # VPn IRQSTATUS_RAW: register not in tidss source, bit names
            # inferred from IRQSTATUS (see VP_IRQ_BITS)
            "irqstatus_raw_reg": hexv(irqr),
            "irqstatus_raw_reg_bits": None if irqr is None else irq_names(irqr),
            "sync_lost_raw_reg": None if irqr is None else
            bool(irqr >> SYNC_LOST_BIT & 1),
        })
    # layer table: (ovr, layer) -> plane, vp, enable
    layers = {}
    for (kind, n, layer, name), val in regs.items():
        if kind == "OVR" and name == "ATTRIBUTES" and layer is not None:
            layers[(n, layer)] = val
    # VP id -> enable (None counts as not enabled; without VP CONTROL lines
    # no overlay is preferred and the (ovr, layer) order decides, as before)
    vp_on = dict((v["id"], bool(v["enable"])) for v in vps)
    planes = []
    for n in sorted({k[1] for k in regs if k[0] == "VID"}):
        attr = regs.get(("VID", n, None, "ATTRIBUTES"))
        pos = regs.get(("VID", n, None, "POSITION"))
        # FIXED 2026-12-17 (board page docs/am62p-dss-regdump-2026-12-16.md
        # §13): a lite pipe (VID0 = vidl1) has no scaler. tidss writes
        # DISPC_VID_SIZE only under "if (!lite)" (v6.12:2151 / TDX-6.6:2296),
        # so its SIZE register keeps the reset value 0, which decoded to 1x1.
        # The lite output equals the input, so its size comes from
        # PICTURE_SIZE (written for both planes); SIZE is the fallback only
        # when no PICTURE_SIZE line is there.
        size_names = (("PICTURE_SIZE", "SIZE") if n in LITE_VIDS
                      else ("SIZE", "PICTURE_SIZE"))
        sz = None
        for size_name in size_names:
            sz = regs.get(("VID", n, None, size_name))
            if sz is not None:
                break
        alpha = regs.get(("VID", n, None, "GLOBAL_ALPHA"))
        zorder = vp = ovr_pos = None
        layer_on = None
        # Layer lookup. Several layers can name the same pipe (CHANNELIN
        # keeps its old value when a layer is disabled, and the unused
        # overlay manager reads all zeros, whose CHANNELIN 0 maps to VID1).
        # FIXED 2026-12-17 (board page §13): the old lookup took the first
        # CHANNELIN match in (ovr, layer) order, so an all-zero disabled
        # OVR0.L0 beat the enabled OVR1 layer. Prefer the layer whose ENABLE
        # bit is set, then a layer of the overlay manager of the enabled VP,
        # then the lowest (ovr, layer).
        best = None
        for (ovr, layer), val in sorted(layers.items()):
            if CHANNELIN_TO_VID.get(field(val, OVR_ATTR_PLANE)) != n:
                continue
            rank = (not bool(field(val, OVR_ATTR_ENABLE)),
                    not vp_on.get(ovr, False), ovr, layer)
            if best is None or rank < best[0]:
                best = (rank, ovr, layer, val)
        if best is not None:
            _, ovr, layer, val = best
            zorder, vp = layer, ovr   # overlay n belongs to VP n
            ovr_pos = [field(val, OVR_ATTR_POS_X),
                       field(val, OVR_ATTR_POS_Y)]
            layer_on = bool(field(val, OVR_ATTR_ENABLE))
        # FIXED 2026-12-17 (item regs-layer-finish; board page
        # docs/am62p-dss-regdump-2026-12-16.md §13): a VID POSITION line only
        # wins when it is non-zero. AM62P has no DISPC_VID_POSITION and
        # am62p-dss-regdump.sh prints the read of the missing register's
        # offset as 0x00000000, so a zero line is indistinguishable from
        # "register absent" and carries no information; the OVR ATTRIBUTES
        # position is the source truth there (Case A: OVR1.L1 0x06407801 =
        # 480,200, the requested position of plane 41). A non-zero line keeps
        # priority for files that carry a real position (the synthetic
        # fixture regdump.txt pins 100,50 for plane 1).
        if pos:
            position = [field(pos, VID_POS_X), field(pos, VID_POS_Y)]
        elif ovr_pos is not None:
            position = ovr_pos
        elif pos is not None:
            position = [field(pos, VID_POS_X), field(pos, VID_POS_Y)]
        else:
            position = None
        planes.append({
            "id": n,
            "enabled": None if attr is None else bool(field(attr, VID_ATTR_ENABLE)),
            "format_code": None if attr is None else "0x%02x" % field(attr, VID_ATTR_FORMAT),
            "size": None if sz is None else [field(sz, VID_SIZE_W) + 1,
                                             field(sz, VID_SIZE_H) + 1],
            "position": position,
            "zorder": zorder,
            "vp": vp,
            "layer_enabled": layer_on,
            "alpha": None if alpha is None else field(alpha, VID_GLOBAL_ALPHA),
            "scaler": plane_scaler(n, attr, dict(
                (k[3], v) for k, v in regs.items()
                if k[0] == "VID" and k[1] == n and k[2] is None)),
        })
    overlays = []
    for n in sorted({k[1] for k in regs if k[0] == "OVR"}):
        c1 = regs.get(("OVR", n, None, "DEFAULT_COLOR"))
        c2 = regs.get(("OVR", n, None, "DEFAULT_COLOR2"))
        lay = []
        for (ovr, layer), val in sorted(layers.items()):
            if ovr == n:
                chan = field(val, OVR_ATTR_PLANE)
                lay.append({"layer": layer,
                            "enabled": bool(field(val, OVR_ATTR_ENABLE)),
                            "channelin": chan,
                            "plane": CHANNELIN_TO_VID.get(chan)})
        overlays.append({
            "id": n,
            "vp": n,                  # overlay n belongs to VP n
            "default_color_raw": hexv(c1),
            "default_color2_raw": hexv(c2),
            "default_color": default_color(c1, c2),
            "layers": lay,
            "layers_enabled": sum(1 for x in lay if x["enabled"]),
        })
    return {"format": "regdump", "route": route, "vps": vps,
            "planes": planes, "overlays": overlays}


def detect(lines):
    for raw in lines:
        if re.match(r"^(plane|crtc)\[\d+\]: ", raw):
            return "drm-state"
        if REG_RE.match(raw.split("#", 1)[0].strip()):
            return "regdump"
    return None


# ---- output --------------------------------------------------------------

def cell(v):
    if v is None:
        return "n/a"
    if isinstance(v, bool):
        return "yes" if v else "no"
    if isinstance(v, list):
        if len(v) == 2 and all(isinstance(x, int) for x in v):
            return "%dx%d" % tuple(v) if v is not None else "n/a"
        return ",".join(str(x) for x in v) if v else "none"
    return str(v)


def table(title, rows, cols):
    out = ["### " + title, ""]
    if not rows:
        return out + ["(none)", ""]
    out.append("| " + " | ".join(h for h, _ in cols) + " |")
    out.append("|" + "|".join("---" for _ in cols) + "|")
    for r in rows:
        out.append("| " + " | ".join(cell(r.get(k)) for _, k in cols) + " |")
    return out + [""]


def pos_cell(r):
    p = r.get("position")
    return None if p is None else "%d,%d" % tuple(p)


def markdown(doc, irq=False):
    out = ["Source format: " + doc["format"], ""]
    if doc.get("route"):
        out += ["Read route: " + doc["route"], ""]
    if doc["format"] == "drm-state":
        out += table("Video ports (CRTCs)", doc["vps"], [
            ("crtc", "name"), ("id", "object_id"), ("enable", "enable"),
            ("active", "active"), ("mode", "mode"),
            ("plane mask", "plane_mask"), ("GO bit", "go")])
        rows = [dict(p, pos=pos_cell(p)) for p in doc["planes"]]
        out += table("Planes", rows, [
            ("plane", "name"), ("id", "object_id"), ("enabled", "enabled"),
            ("crtc", "crtc"), ("format", "format"), ("size", "size"),
            ("position", "pos"), ("zorder", "zorder"), ("alpha", "alpha")])
    else:
        cols = [("vp", "id"), ("enable", "enable"), ("GO bit", "go"),
                ("size", "size"), ("CONTROL", "control_raw")]
        if irq:
            cols += [("IRQSTATUS", "irqstatus_raw"), ("IRQ bits", "irqstatus")]
            if any(v.get("irqstatus_raw_reg") for v in doc["vps"]):
                cols += [("IRQSTATUS_RAW", "irqstatus_raw_reg"),
                         ("RAW bits (inferred names)",
                          "irqstatus_raw_reg_bits")]
        out += table("Video ports", doc["vps"], cols)
        rows = [dict(p, pos=pos_cell(p)) for p in doc["planes"]]
        out += table("Planes", rows, [
            ("plane", "id"), ("enabled", "enabled"),
            ("format code", "format_code"), ("size", "size"),
            ("position", "pos"), ("zorder", "zorder"), ("vp", "vp"),
            ("layer on", "layer_enabled"), ("alpha", "alpha")])
        out += scaler_tables(doc)
        out += overlay_table(doc)
    return "\n".join(out)


SCALER_KEYS = ("picture_size", "firh_raw", "firv_raw", "firh2_raw",
               "firv2_raw", "pixel_inc_raw", "row_inc_raw")


def scaler_tables(doc):
    rows = []
    for p in doc["planes"]:
        sc = p.get("scaler") or {}
        if not any(sc.get(k) is not None for k in SCALER_KEYS) \
                and not sc.get("accu"):
            continue
        r = dict(sc, id=p["id"], size=p["size"])
        r["resize"] = None if sc["hresize"] is None else "%s/%s" % (
            "H" if sc["hresize"] else "-", "V" if sc["vresize"] else "-")
        for k in ("firh", "firv", "firh2", "firv2"):
            if sc[k + "_raw"] is not None:
                r[k] = "%s (%s)" % (sc[k + "_raw"], sc[k + "_ratio"])
        if sc["yinc"] is not None:
            r["yinc"] = "%d (inferred)" % sc["yinc"]
        r["accu"] = None if not sc["accu"] else " ".join(
            "%s=%s" % kv for kv in sorted(sc["accu"].items()))
        r["nw"] = None if not sc["not_written_by_tidss"] else \
            ",".join(sc["not_written_by_tidss"])
        rows.append(r)
    if not rows:
        return []
    return table("Plane scaler and increments (FIR in/out ratio, "
                 "0x200000 = 1.0)", rows, [
        ("plane", "id"), ("lite", "lite"), ("fourcc", "fourcc"),
        ("in (PICTURE_SIZE)", "picture_size"), ("out (SIZE)", "size"),
        ("resize H/V", "resize"), ("vtaps", "vtaps"),
        ("FIRH", "firh"), ("FIRV", "firv"), ("FIRH2", "firh2"),
        ("FIRV2", "firv2"), ("PIXEL_INC", "pixel_inc"),
        ("ROW_INC", "row_inc"), ("xinc", "xinc"),
        ("row stride px", "row_stride_px"), ("yinc", "yinc"),
        ("ACCU (raw)", "accu"), ("not written by tidss", "nw")])


def overlay_table(doc):
    ovs = doc.get("overlays") or []
    if not any(o["default_color_raw"] is not None for o in ovs):
        return []
    rows = []
    for o in ovs:
        c = o["default_color"] or {}
        r = dict(o)
        r["rgb"] = c.get("rgb")
        r["alpha8"] = c.get("alpha8")
        r["argb12"] = None if c.get("r12") is None else \
            "0x%03x,0x%03x,0x%03x,0x%03x" % (c["a12"], c["r12"], c["g12"],
                                             c["b12"])
        r["repl"] = c.get("tidss_replicated")
        r["on"] = ",".join("L%d=VID%s" % (x["layer"], cell(x["plane"]))
                           for x in o["layers"] if x["enabled"]) or "none"
        rows.append(r)
    return table("Overlays (default colour)", rows, [
        ("ovr", "id"), ("vp", "vp"), ("DEFAULT_COLOR", "default_color_raw"),
        ("DEFAULT_COLOR2", "default_color2_raw"), ("colour", "rgb"),
        ("alpha", "alpha8"), ("A,R,G,B 12-bit", "argb12"),
        ("tidss c8->c12 form", "repl"), ("layers on", "on")])


def main(argv):
    args = argv[1:]
    as_json = "--json" in args
    irq = "--irq" in args
    args = [a for a in args if a not in ("--json", "--irq")]
    if len(args) > 1 or any(a.startswith("-") for a in args):
        sys.stderr.write("usage: am62p-dss-regs.py [--json] [--irq] [FILE]\n")
        return 2
    try:
        if args:
            with open(args[0], encoding="utf-8", errors="replace") as f:
                lines = f.read().splitlines()
        else:
            lines = sys.stdin.read().splitlines()
    except OSError as e:
        sys.stderr.write("am62p-dss-regs: %s\n" % e)
        return 2
    fmt = detect(lines)
    if fmt is None:
        sys.stderr.write("am62p-dss-regs: unknown input format\n")
        return 2
    doc = parse_drm_state(lines) if fmt == "drm-state" else parse_regdump(lines)
    if as_json:
        print(json.dumps(doc, indent=2, sort_keys=True))
    else:
        print(markdown(doc, irq))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
