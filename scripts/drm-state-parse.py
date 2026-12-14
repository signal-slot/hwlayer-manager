#!/usr/bin/env python3
"""drm-state-parse.py - one line per plane from a DRM debugfs atomic state dump.

Reads the text of dri/<N>/state from a file or stdin. Never touches a device,
debugfs, DRM, udev or seat configuration. Python 3 standard library only.
Run with: python3 -I scripts/drm-state-parse.py [--json] [--expect P=MOD]... [FILE]
See drm-state-parse-README.md.
"""
import argparse
import json
import re
import sys

# drm_fourcc.h: fourcc_mod_code(vendor, val) = (vendor << 56) | (val & 0x00ffffffffffffff)
VENDOR_ARM = 0x08
ARM_TYPE_AFBC = 0x0
ARM_TYPE_MISC = 0x1
AFBC_BLOCK = {0x1: "16x16", 0x2: "32x8", 0x3: "64x4", 0x4: "32x8_64x4"}
AFBC_FLAGS = [
    (1 << 4, "YTR"), (1 << 5, "SPLIT"), (1 << 6, "SPARSE"), (1 << 7, "CBR"),
    (1 << 8, "TILED"), (1 << 9, "SC"), (1 << 10, "DB"), (1 << 11, "BCH"),
    (1 << 12, "USM"),
]
ROT = [(1 << 0, "rotate-0"), (1 << 1, "rotate-90"), (1 << 2, "rotate-180"),
       (1 << 3, "rotate-270"), (1 << 4, "reflect-x"), (1 << 5, "reflect-y")]


def afbc_name(mod):
    """Name for an Arm AFBC modifier, else None."""
    if (mod >> 56) != VENDOR_ARM:
        return None
    if ((mod >> 52) & 0xf) != ARM_TYPE_AFBC:
        return None
    low = mod & ((1 << 52) - 1)
    blk = low & 0xf
    parts = ["AFBC_" + AFBC_BLOCK.get(blk, "BLOCK%#x" % blk)]
    rest = low >> 4 << 4
    for bit, n in AFBC_FLAGS:
        if rest & bit:
            parts.append(n)
            rest &= ~bit
    if rest:
        parts.append("UNKNOWN_BITS_%#x" % rest)
    return "|".join(parts)


def mod_name(mod):
    if mod == 0:
        return "LINEAR"
    if mod == 0x00ffffffffffffff:
        return "INVALID"
    return afbc_name(mod)


def rot_name(rot):
    names = [n for b, n in ROT if rot & b]
    extra = rot & ~0x3f
    if extra:
        names.append("bits_%#x" % extra)
    return "|".join(names) or "none"


def parse(text):
    planes = []
    cur = None
    in_fb = False
    for raw in text.splitlines():
        m = re.match(r"^plane\[(\d+)\]:\s*(.*?)\s*$", raw)
        if m:
            cur = {"id": int(m.group(1)), "name": m.group(2), "crtc": None,
                   "fb": 0, "format": None, "format_hex": None,
                   "modifier": None, "modifier_name": None, "size": None,
                   "src": None, "crtc_rect": None, "rotation": None,
                   "rotation_name": None}
            planes.append(cur)
            continue
        if cur is None:
            continue
        if raw and not raw[0].isspace():
            cur = None  # next top-level section (crtc[..], connector[..])
            continue
        line = raw.strip()
        k, sep, v = line.partition("=")
        if not sep:
            continue
        v = v.strip()
        if k == "crtc":
            cur["crtc"] = None if v == "(null)" else v
        elif k == "fb":
            cur["fb"] = int(v)
        elif k == "format":
            mm = re.match(r"^(.{4})(?: (?:little|big)-endian)? \(0x([0-9a-fA-F]+)\)", v)
            if mm:
                cur["format"] = mm.group(1)
                cur["format_hex"] = "0x" + mm.group(2).lower()
            else:
                cur["format"] = v
        elif k == "modifier":
            cur["modifier"] = int(v, 16)
            cur["modifier_name"] = mod_name(cur["modifier"])
        elif k == "size" and cur["size"] is None:
            mm = re.match(r"^(\d+)x(\d+)$", v)
            if mm:
                cur["size"] = [int(mm.group(1)), int(mm.group(2))]
        elif k == "crtc-pos":
            cur["crtc_rect"] = v
        elif k == "src-pos":
            cur["src"] = v
        elif k == "rotation":
            cur["rotation"] = int(v, 16)
            cur["rotation_name"] = rot_name(cur["rotation"])
    return planes


def fmt_line(p):
    if p["modifier"] is None:
        mod = "-"
    else:
        mod = "0x%016x" % p["modifier"]
        if p["modifier_name"]:
            mod += " (%s)" % p["modifier_name"]
    size = "%dx%d" % tuple(p["size"]) if p["size"] else "-"
    rot = "-" if p["rotation"] is None else "%#x (%s)" % (p["rotation"], p["rotation_name"])
    return "plane[%d] %s crtc=%s fb=%d format=%s modifier=%s size=%s src=%s crtc-pos=%s rotation=%s" % (
        p["id"], p["name"], p["crtc"] or "(null)", p["fb"], p["format"] or "-",
        mod, size, p["src"] or "-", p["crtc_rect"] or "-", rot)


def parse_mod_expect(s):
    u = s.strip().upper()
    if u in ("AFBC", "LINEAR", "NONE"):
        return u
    try:
        return int(s, 0)
    except ValueError:
        return None


def find_plane(planes, key):
    key = key.strip()
    m = re.fullmatch(r"(?:plane\[)?(\d+)\]?", key)
    for p in planes:
        if p["name"] == key or (m and p["id"] == int(m.group(1))):
            return p
    return None


def check(planes, spec):
    key, sep, want = spec.partition("=")
    if not sep or not key.strip():
        return False, "%s: expected PLANE=MODIFIER" % spec
    w = parse_mod_expect(want)
    if w is None:
        return False, "%s: unparsable modifier %r" % (key, want)
    p = find_plane(planes, key)
    if p is None:
        return False, "%s: plane not found" % key
    if p["fb"] == 0 or p["modifier"] is None:
        have_none = True
        have = "no framebuffer"
    else:
        have_none = False
        have = "0x%016x%s" % (p["modifier"], " (%s)" % p["modifier_name"] if p["modifier_name"] else "")
    if w == "NONE":
        ok = have_none
    elif have_none:
        ok = False
    elif w == "AFBC":
        ok = afbc_name(p["modifier"]) is not None
    elif w == "LINEAR":
        ok = p["modifier"] == 0
    else:
        ok = p["modifier"] == w
    return ok, "%s want=%s have=%s" % (p["name"], want.strip(), have)


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("file", nargs="?", help="state text file (default: stdin)")
    ap.add_argument("--json", action="store_true", help="print JSON instead of lines")
    ap.add_argument("--expect", action="append", default=[], metavar="PLANE=MODIFIER",
                    help="PLANE is a name or id; MODIFIER is hex, AFBC, LINEAR or NONE")
    a = ap.parse_args(argv)
    try:
        if a.file and a.file != "-":
            with open(a.file, "r", errors="replace") as f:
                text = f.read()
        else:
            text = sys.stdin.read()
    except OSError as e:
        print("drm-state-parse: %s" % e, file=sys.stderr)
        return 2
    planes = parse(text)
    results = [check(planes, s) for s in a.expect]
    if a.json:
        print(json.dumps({"planes": planes,
                          "checks": [{"pass": ok, "detail": d} for ok, d in results]},
                         indent=2))
    else:
        for p in planes:
            print(fmt_line(p))
    out = sys.stderr if a.json else sys.stdout
    for ok, d in results:
        print("STATE-CHECK: %s %s" % ("PASS" if ok else "FAIL", d), file=out)
    if not planes:
        print("drm-state-parse: no plane[] entries found", file=sys.stderr)
        return 1
    return 0 if all(ok for ok, _ in results) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
