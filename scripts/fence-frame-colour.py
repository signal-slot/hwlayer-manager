#!/usr/bin/env python3
"""fence-frame-colour: classify a KVM still as drm-harness frame A or B.

Colour match only; see fence-frame-colour-README.md. Standard library only
(Pillow is used for decoding when installed). Run with python3 -I.

  fence-frame-colour.py [--rotation 0|180] [--mode WxH]
                        [--bottom-region X0,Y0,X1,Y1] [--top-region X0,Y0,X1,Y1]
                        PICTURE...

Prints one line per picture:
  SCREEN-FRAME file=<name> frame=A|B|none|unknown bottom=R,G,B top=R,G,B
Exit 0 when every picture was classified, 2 on usage or an unreadable file.
"""
import os
import sys

# drm-harness draw.rs colour:: values (XRGB8888), as R, G, B.
GREEN = (0x10, 0xC0, 0x10)
RED = (0xE0, 0x10, 0x10)
YELLOW = (0xF0, 0xE0, 0x00)
BLUE = (0x00, 0x20, 0x80)
FRAME_A = (GREEN, RED)  # (bottom plane, top plane)
FRAME_B = (YELLOW, BLUE)

# Regions as fractions of the picture (x0, y0, x1, y1). The harness top plane
# is w/2 x h/2 at (w/4, h/4), so only the bottom plane shows left of 0.25.
BOTTOM_REGION = (0.0625, 0.40, 0.1875, 0.60)
TOP_REGION = (0.40, 0.40, 0.60, 0.60)

BLACK_MAX = 24      # every channel of both patches below this: no picture
SAME_MAX = 40.0     # bottom and top patch closer than this: uniform picture
PLANE_MAX = 110.0   # a patch farther than this from its reference: no match
MARGIN = 80.0       # best frame must beat the other by this much (sum of distances)
SIZE_EXPECTED = (1920, 1080)


class Error(Exception):
    pass


def usage():
    sys.stderr.write(__doc__.split("\n\n")[1] + "\n")
    return 2


def decode_ppm(raw):
    toks, pos = [], 2
    while len(toks) < 3:
        while pos < len(raw) and raw[pos:pos + 1].isspace():
            pos += 1
        if raw[pos:pos + 1] == b"#":
            while pos < len(raw) and raw[pos:pos + 1] != b"\n":
                pos += 1
            continue
        s = pos
        while pos < len(raw) and not raw[pos:pos + 1].isspace():
            pos += 1
        toks.append(raw[s:pos])
    pos += 1
    try:
        w, h, mx = (int(t) for t in toks)
    except ValueError:
        raise Error("bad PPM header")
    if mx != 255 or w <= 0 or h <= 0 or len(raw) - pos < w * h * 3:
        raise Error("unsupported or truncated PPM")
    return w, h, raw[pos:pos + w * h * 3]


def load(path):
    try:
        with open(path, "rb") as f:
            raw = f.read()
    except OSError as e:
        raise Error("cannot read %s: %s" % (path, e.strerror))
    if raw[:2] == b"P6":
        return decode_ppm(raw)
    try:
        from PIL import Image  # optional
        import io
        try:
            im = Image.open(io.BytesIO(raw)).convert("RGB")
            return im.size[0], im.size[1], im.tobytes()
        except Exception as e:
            raise Error("%s: cannot decode picture: %s" % (path, e))
    except ImportError:
        pass
    if raw[:2] == b"\xff\xd8":
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import jpeg_decode
        try:
            return jpeg_decode.decode_jpeg(raw)
        except ValueError as e:
            raise Error("%s: cannot decode JPEG: %s" % (path, e))
    raise Error("%s: not a JPEG or PPM (install Pillow for other formats)" % path)


def patch_mean(w, h, data, region, rotation):
    x0, y0, x1, y1 = region
    if rotation == 180:
        x0, y0, x1, y1 = 1 - x1, 1 - y1, 1 - x0, 1 - y0
    px0, px1 = int(x0 * w), max(int(x0 * w) + 1, int(x1 * w))
    py0, py1 = int(y0 * h), max(int(y0 * h) + 1, int(y1 * h))
    px1, py1 = min(px1, w), min(py1, h)
    if px0 >= px1 or py0 >= py1:
        raise Error("region is outside the picture")
    sx, sy = max(1, (px1 - px0) // 16), max(1, (py1 - py0) // 16)
    tot, n = [0, 0, 0], 0
    for y in range(py0, py1, sy):
        for x in range(px0, px1, sx):
            o = (y * w + x) * 3
            tot[0] += data[o]
            tot[1] += data[o + 1]
            tot[2] += data[o + 2]
            n += 1
    return tuple(round(t / n) for t in tot)


def dist(a, b):
    return sum((p - q) ** 2 for p, q in zip(a, b)) ** 0.5


def classify(bottom, top):
    if max(bottom + top) < BLACK_MAX:
        return "none"
    if dist(bottom, top) < SAME_MAX:
        return "none"
    best = {}
    for name, (rb, rt) in (("A", FRAME_A), ("B", FRAME_B)):
        db, dt = dist(bottom, rb), dist(top, rt)
        best[name] = (db + dt, max(db, dt))
    ranked = sorted(best, key=lambda k: best[k][0])
    win, other = ranked[0], ranked[1]
    if best[win][1] > PLANE_MAX or best[other][0] - best[win][0] < MARGIN:
        return "unknown"
    return win


def parse_region(text):
    try:
        v = tuple(float(p) for p in text.split(","))
    except ValueError:
        raise Error("bad region %r" % text)
    if len(v) != 4 or not (0 <= v[0] < v[2] <= 1 and 0 <= v[1] < v[3] <= 1):
        raise Error("region must be X0,Y0,X1,Y1 as fractions with X0<X1, Y0<Y1")
    return v


def main(argv):
    args = argv[1:]
    rotation, bottom_r, top_r, files = 0, BOTTOM_REGION, TOP_REGION, []
    try:
        while args:
            a = args.pop(0)
            if a in ("-h", "--help"):
                return usage()
            if a in ("--rotation", "--bottom-region", "--top-region", "--mode"):
                if not args:
                    raise Error("%s needs a value" % a)
                v = args.pop(0)
                if a == "--rotation":
                    if v not in ("0", "180"):
                        raise Error("--rotation must be 0 or 180")
                    rotation = int(v)
                elif a == "--bottom-region":
                    bottom_r = parse_region(v)
                elif a == "--top-region":
                    top_r = parse_region(v)
                else:  # accepted for the record; fractions already map the mode
                    if "x" not in v or not all(p.isdigit() for p in v.split("x", 1)):
                        raise Error("--mode must be WxH")
            elif a.startswith("-") and a != "-":
                raise Error("unknown option %s" % a)
            else:
                files.append(a)
        if not files:
            raise Error("no pictures given")
    except Error as e:
        sys.stderr.write("fence-frame-colour: %s\n" % e)
        usage()
        return 2
    lines = []
    for path in files:
        try:
            w, h, data = load(path)
            bottom = patch_mean(w, h, data, bottom_r, rotation)
            top = patch_mean(w, h, data, top_r, rotation)
        except Error as e:
            sys.stderr.write("fence-frame-colour: %s\n" % e)
            return 2
        name = os.path.basename(path)
        if any(c.isspace() or c in '"=' for c in name):
            name = name.replace(" ", "_").replace('"', "_").replace("=", "_")
        lines.append("SCREEN-FRAME file=%s frame=%s bottom=%d,%d,%d top=%d,%d,%d"
                     % ((name, classify(bottom, top)) + bottom + top))
    sys.stdout.write("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
