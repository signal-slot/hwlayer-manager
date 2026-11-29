#!/usr/bin/env python3
"""Expected RGB of NV12 test colours per COLOR_ENCODING and COLOR_RANGE, and a
judge for captured frame regions (STM32MP257 LTDC plane 42). PREDICTIONS only
(inferred from the coefficients read from source); see
ltdc-nv12-colour-expect-README.md.

  ltdc-nv12-colour-expect.py table [--yuv Y,Cb,Cr | --pattern quadrants]
  ltdc-nv12-colour-expect.py judge FRAME (--yuv Y,Cb,Cr | --pattern quadrants)
        (--region X,Y,W,H | --plane X,Y,WxH) [--tolerance N]

FRAME is a binary PPM (P6) or an 8-bit non-interlaced PNG.
  --yuv      one flat colour; needs --region (the pixels to average).
  --pattern quadrants  plane_commit's NV12 quadrants (red, green, blue, white
             as BT.601 limited Y,Cb,Cr); needs --plane X,Y,WxH, the plane's
             destination on the frame (no rotation or reflection). The
             region judged is the central half of each quadrant.
Per combination the error is the largest per-channel difference over all
colours (region means). The best combination has the smallest error; every
combination within --tolerance (default 12) is listed, and a tie is reported
(white, for one, does not tell the encodings apart).
Exit status: 0 = best combination within tolerance, 1 = none within
tolerance, 2 = input error. Python 3, standard library only.
"""
import re
import struct
import sys
import zlib

# docs/stm32mp257-ltdc-yuv-csc-short.md, "Coefficients and registers written"
# (ltdc.c ltdc_ycbcr2rgb_coeffs): (LTDC_L1CYR0R, LTDC_L1CYR1R) words.
# CYR0R = b_cb<<16 | r_cr, CYR1R = g_cb<<16 | g_cr, each /256.
COEFFS = {
    ("bt601", "limited"): (0x02040199, 0x006400D0),
    ("bt601", "full"): (0x01C60167, 0x005800B7),
    ("bt709", "limited"): (0x021D01CB, 0x00370089),
    ("bt709", "full"): (0x01DB0193, 0x00300078),
}
COMBOS = list(COEFFS)
# plane_commit.rs QUADRANTS (tl, tr, bl, br).
QUADRANTS = [("tl red", (255, 0, 0)), ("tr green", (0, 255, 0)),
             ("bl blue", (0, 0, 255)), ("br white", (255, 255, 255))]


class InputError(Exception):
    pass


def yuv_of(rgb):
    """plane_commit.rs `yuv`: integer BT.601 limited-range (Y, Cb, Cr)."""
    r, g, b = rgb
    y = ((66 * r + 129 * g + 25 * b + 128) >> 8) + 16
    cb = ((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128
    cr = ((112 * r - 94 * g - 18 * b + 128) >> 8) + 128
    return y, cb, cr


def yuv_to_rgb(y, cb, cr, enc, rng):
    """Model (inferred): luma rescaled by 255/219 when limited, chroma factors
    from the coefficient words / 256, clamp, round to nearest."""
    w0, w1 = COEFFS[(enc, rng)]
    b_cb, r_cr = (w0 >> 16) / 256.0, (w0 & 0xFFFF) / 256.0
    g_cb, g_cr = (w1 >> 16) / 256.0, (w1 & 0xFFFF) / 256.0
    yy = (y - 16) * 255.0 / 219.0 if rng == "limited" else float(y)
    r = yy + r_cr * (cr - 128)
    g = yy - (g_cb * (cb - 128) + g_cr * (cr - 128))
    b = yy + b_cb * (cb - 128)
    return tuple(max(0, min(255, int(v + 0.5))) for v in (r, g, b))


def parse_ints(text, n, what):
    parts = text.split(",")
    if len(parts) != n or not all(re.fullmatch(r"-?\d+", p) for p in parts):
        raise InputError("bad %s %r" % (what, text))
    return [int(p) for p in parts]


def parse_yuv(text):
    v = parse_ints(text, 3, "--yuv (use Y,Cb,Cr)")
    if not all(0 <= x <= 255 for x in v):
        raise InputError("--yuv values must be 0..255")
    return tuple(v)


def parse_plane(text):
    m = re.fullmatch(r"(-?\d+),(-?\d+),(\d+)x(\d+)", text)
    if not m or int(m.group(3)) < 2 or int(m.group(4)) < 2:
        raise InputError("bad --plane %r: use X,Y,WxH" % text)
    return tuple(int(g) for g in m.groups())


def expected(yuv):
    return {c: yuv_to_rgb(*yuv, *c) for c in COMBOS}


def read_frame(path):
    """Return (w, h, rows) with rows a list of bytes, 3 bytes per pixel."""
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError as e:
        raise InputError("cannot read %s: %s" % (path, e))
    if data[:2] == b"P6":
        m = re.match(rb"P6\s+(?:#[^\n]*\n\s*)*(\d+)\s+(\d+)\s+(\d+)\s", data)
        if not m or int(m.group(3)) != 255:
            raise InputError("%s: only 8-bit binary PPM is supported" % path)
        w, h = int(m.group(1)), int(m.group(2))
        pix = data[m.end():]
        if len(pix) < w * h * 3:
            raise InputError("%s: PPM data truncated" % path)
        return w, h, [pix[y * w * 3:(y + 1) * w * 3] for y in range(h)]
    if data[:8] == b"\x89PNG\r\n\x1a\n":
        return read_png(data, path)
    raise InputError("%s: not a PPM (P6) or PNG file" % path)


def read_png(data, path):
    pos, idat, hdr = 8, b"", None
    while pos + 8 <= len(data):
        ln, typ = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + ln]
        pos += 12 + ln
        if typ == b"IHDR":
            hdr = struct.unpack(">IIBBBBB", body)
        elif typ == b"IDAT":
            idat += body
        elif typ == b"IEND":
            break
    if hdr is None:
        raise InputError("%s: PNG without IHDR" % path)
    w, h, depth, ctype, _, _, interlace = hdr
    if depth != 8 or interlace or ctype not in (0, 2, 4, 6):
        raise InputError("%s: only 8-bit non-interlaced gray/RGB/RGBA PNG" % path)
    bpp = {0: 1, 2: 3, 4: 2, 6: 4}[ctype]
    try:
        raw = zlib.decompress(idat)
    except zlib.error as e:
        raise InputError("%s: bad PNG data: %s" % (path, e))
    stride = w * bpp
    if len(raw) < h * (stride + 1):
        raise InputError("%s: PNG data truncated" % path)
    rows, prev = [], bytearray(stride)
    for y in range(h):
        f = raw[y * (stride + 1)]
        cur = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = cur[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if f == 1:
                cur[i] = (cur[i] + a) & 255
            elif f == 2:
                cur[i] = (cur[i] + b) & 255
            elif f == 3:
                cur[i] = (cur[i] + ((a + b) >> 1)) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                cur[i] = (cur[i] + pr) & 255
            elif f != 0:
                raise InputError("%s: bad PNG filter %d" % (path, f))
        prev = cur
        if ctype == 2:
            rows.append(bytes(cur))
        elif ctype == 6:
            rows.append(bytes(v for i in range(w) for v in cur[i * 4:i * 4 + 3]))
        elif ctype == 0:
            rows.append(bytes(v for g in cur for v in (g, g, g)))
        else:
            rows.append(bytes(v for i in range(w) for v in (cur[i * 2],) * 3))
    return w, h, rows


def region_mean(frame, x, y, rw, rh):
    w, h, rows = frame
    if rw < 1 or rh < 1 or x < 0 or y < 0 or x + rw > w or y + rh > h:
        raise InputError("region %d,%d,%dx%d is outside the %dx%d frame"
                         % (x, y, rw, rh, w, h))
    s = [0, 0, 0]
    for yy in range(y, y + rh):
        row = rows[yy]
        for c in range(3):
            s[c] += sum(row[x * 3 + c:(x + rw) * 3:3])
    n = rw * rh
    return tuple(v / n for v in s)


def judge(frame, items):
    """items: list of (name, yuv, (x, y, w, h)). Returns (meas, errors, best)."""
    meas = [(n, yuv, region_mean(frame, *reg)) for n, yuv, reg in items]
    results = {}
    for c in COMBOS:
        errs = []
        for _, yuv, m in meas:
            exp = yuv_to_rgb(*yuv, *c)
            errs.append(max(abs(m[i] - exp[i]) for i in range(3)))
        results[c] = max(errs)
    best = min(COMBOS, key=lambda c: results[c])
    return meas, results, best


def cmd_table(opts):
    if "pattern" in opts:
        rows = [(n, rgb, yuv_of(rgb)) for n, rgb in QUADRANTS]
    else:
        rows = [("flat", None, opts["yuv"])]
    print("# expected RGB (inferred; coefficients read from source)")
    print("%-9s %-13s %-14s %s" % ("colour", "source RGB", "Y,Cb,Cr",
          "  ".join("%s-%s" % c for c in COMBOS)))
    for n, rgb, yuv in rows:
        exp = expected(yuv)
        print("%-9s %-13s %-14s %s" % (
            n, "%d,%d,%d" % rgb if rgb else "-", "%d,%d,%d" % yuv,
            "  ".join("%d,%d,%d" % exp[c] for c in COMBOS)))
    return 0


def cmd_judge(path, opts):
    frame = read_frame(path)
    tol = opts.get("tolerance", 12.0)
    if "pattern" in opts:
        if "plane" not in opts:
            raise InputError("--pattern quadrants needs --plane X,Y,WxH")
        px, py, pw, ph = opts["plane"]
        hw, hh = pw // 2, ph // 2
        items = []
        for i, (n, rgb) in enumerate(QUADRANTS):
            qx, qy = px + (i % 2) * hw, py + (i // 2) * hh
            items.append((n, yuv_of(rgb),
                          (qx + hw // 4, qy + hh // 4, hw // 2, hh // 2)))
    else:
        if "region" not in opts:
            raise InputError("--yuv needs --region X,Y,W,H")
        items = [("flat", opts["yuv"], tuple(opts["region"]))]
    meas, results, best = judge(frame, items)
    for n, yuv, m in meas:
        print("measured %-9s Y,Cb,Cr %d,%d,%d  RGB %.1f,%.1f,%.1f"
              % ((n,) + tuple(yuv) + m))
    for c in sorted(COMBOS, key=lambda c: results[c]):
        print("%-8s %-8s max error %6.1f  %s" % (
            c[0], c[1], results[c], "within" if results[c] <= tol else "outside"))
    within = [c for c in COMBOS if results[c] <= tol]
    if not within:
        print("VERDICT: no combination within tolerance %g (best %s %s, error %.1f)"
              % (tol, best[0], best[1], results[best]))
        return 1
    print("VERDICT: best %s %s (error %.1f, tolerance %g)"
          % (best[0], best[1], results[best], tol))
    if len(within) > 1:
        print("TIE: also within tolerance: " + ", ".join(
            "%s %s" % c for c in within if c != best))
    return 0


def main(argv):
    if not argv or argv[0] not in ("table", "judge"):
        print(__doc__)
        return 2
    cmd, rest, opts, pos = argv[0], argv[1:], {}, []
    i = 0
    while i < len(rest):
        a = rest[i]
        if a.startswith("--"):
            if i + 1 >= len(rest):
                raise InputError("%s needs a value" % a)
            v, i = rest[i + 1], i + 2
            if a == "--yuv":
                opts["yuv"] = parse_yuv(v)
            elif a == "--pattern":
                if v != "quadrants":
                    raise InputError("--pattern: only 'quadrants'")
                opts["pattern"] = v
            elif a == "--region":
                opts["region"] = parse_ints(v, 4, "--region (use X,Y,W,H)")
            elif a == "--plane":
                opts["plane"] = parse_plane(v)
            elif a == "--tolerance":
                try:
                    opts["tolerance"] = float(v)
                except ValueError:
                    raise InputError("bad --tolerance %r" % v)
            else:
                raise InputError("unknown option %s" % a)
        else:
            pos.append(a)
            i += 1
    if ("yuv" in opts) == ("pattern" in opts):
        raise InputError("give exactly one of --yuv and --pattern")
    if cmd == "table":
        return cmd_table(opts)
    if len(pos) != 1:
        raise InputError("judge needs one FRAME file")
    return cmd_judge(pos[0], opts)


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except InputError as e:
        print("error: %s" % e, file=sys.stderr)
        sys.exit(2)
