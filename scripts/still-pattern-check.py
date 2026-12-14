#!/usr/bin/env python3
"""still-pattern-check: judge KVM stills (colour regions, locate a box).

Modes:
  regions PNG SPEC.json [--mode WxH]
  locate  PNG --color R,G,B [--tol N] [--expect-box x,y,w,h±tol] [--mode WxH]
Exit: 0 PASS, 1 FAIL, 2 usage/input error. Standard library only; Pillow is
used to decode if installed, otherwise a built-in PNG decoder is used.
"""
import argparse, json, struct, sys, zlib

try:
    from PIL import Image as _PIL
except Exception:
    _PIL = None


def decoder_name():
    return "PIL" if _PIL else "builtin"


def _paeth(a, b, c):
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def decode_png(data):
    """Return (w, h, rows) with rows a list of bytes, RGB triples, 3 B/pixel."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG file")
    pos, idat, plte, hdr = 8, [], None, None
    while pos + 8 <= len(data):
        n, typ = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        pos += 12 + n
        if typ == b"IHDR":
            hdr = struct.unpack(">IIBBBBB", body)
        elif typ == b"PLTE":
            plte = body
        elif typ == b"IDAT":
            idat.append(body)
        elif typ == b"IEND":
            break
    if hdr is None or not idat:
        raise ValueError("truncated PNG")
    w, h, depth, ctype, _, _, interlace = hdr
    if depth != 8 or interlace != 0 or ctype not in (0, 2, 3, 4, 6):
        raise ValueError("unsupported PNG (need 8-bit, non-interlaced gray/RGB/palette/alpha)")
    bpp = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[ctype]
    if ctype == 3 and plte is None:
        raise ValueError("palette PNG without PLTE")
    raw = zlib.decompress(b"".join(idat))
    stride = w * bpp
    if len(raw) < h * (stride + 1):
        raise ValueError("truncated PNG data")
    prev = bytearray(stride)
    rows = []
    for y in range(h):
        off = y * (stride + 1)
        f = raw[off]
        cur = bytearray(raw[off + 1:off + 1 + stride])
        if f == 1:
            for i in range(bpp, stride):
                cur[i] = (cur[i] + cur[i - bpp]) & 255
        elif f == 2:
            for i in range(stride):
                cur[i] = (cur[i] + prev[i]) & 255
        elif f == 3:
            for i in range(stride):
                a = cur[i - bpp] if i >= bpp else 0
                cur[i] = (cur[i] + ((a + prev[i]) >> 1)) & 255
        elif f == 4:
            for i in range(stride):
                a = cur[i - bpp] if i >= bpp else 0
                c = prev[i - bpp] if i >= bpp else 0
                cur[i] = (cur[i] + _paeth(a, prev[i], c)) & 255
        elif f != 0:
            raise ValueError("bad PNG filter type %d" % f)
        prev = cur
        if ctype == 2:
            rows.append(bytes(cur))
        elif ctype == 6:
            r = bytearray()
            for i in range(0, stride, 4):
                r += cur[i:i + 3]
            rows.append(bytes(r))
        elif ctype == 0:
            rows.append(bytes(b for v in cur for b in (v, v, v)))
        elif ctype == 4:
            rows.append(bytes(b for i in range(0, stride, 2) for b in (cur[i],) * 3))
        else:
            r = bytearray()
            for v in cur:
                r += plte[3 * v:3 * v + 3]
            rows.append(bytes(r))
    return w, h, rows


def load(path):
    if _PIL:
        im = _PIL.open(path).convert("RGB")
        w, h = im.size
        b = im.tobytes()
        return w, h, [b[y * w * 3:(y + 1) * w * 3] for y in range(h)]
    with open(path, "rb") as f:
        return decode_png(f.read())


def parse_mode(s):
    try:
        a, b = s.lower().split("x")
        m = (int(a), int(b))
        if m[0] > 0 and m[1] > 0:
            return m
    except Exception:
        pass
    raise ValueError("bad --mode %r (want WxH)" % s)


def parse_rgb(s):
    s = s.strip()
    if s.startswith("#") and len(s) == 7:
        return tuple(int(s[i:i + 2], 16) for i in (1, 3, 5))
    p = [int(x) for x in s.split(",")]
    if len(p) != 3 or any(not 0 <= v <= 255 for v in p):
        raise ValueError("bad colour %r" % s)
    return tuple(p)


def dist(a, b):
    return sum((x - y) ** 2 for x, y in zip(a, b)) ** 0.5


def cmd_regions(a):
    w, h, rows = load(a.png)
    with open(a.spec) as f:
        spec = json.load(f)
    unit = spec.get("unit", "frac")
    deftol = float(spec.get("tolerance", 40))
    defstd = spec.get("max_stddev", 60)
    mode = parse_mode(a.mode) if a.mode else (w, h)
    sx, sy = w / mode[0], h / mode[1]
    ok = True
    regs = spec.get("regions") or []
    if not regs:
        raise ValueError("spec has no regions")
    for r in regs:
        name = r.get("name", "region")
        x, y, rw, rh = [float(v) for v in r["rect"]]
        if unit == "frac":
            x0, y0, x1, y1 = x * w, y * h, (x + rw) * w, (y + rh) * h
        else:
            x0, y0, x1, y1 = x * sx, y * sy, (x + rw) * sx, (y + rh) * sy
        x0, y0 = max(0, int(round(x0))), max(0, int(round(y0)))
        x1, y1 = min(w, max(x0 + 1, int(round(x1)))), min(h, max(y0 + 1, int(round(y1))))
        if x0 >= w or y0 >= h:
            raise ValueError("region %s outside the picture" % name)
        n = s = 0
        sums = [0, 0, 0]
        sq = [0, 0, 0]
        for yy in range(y0, y1):
            row = rows[yy]
            for xx in range(x0, x1):
                for c in range(3):
                    v = row[3 * xx + c]
                    sums[c] += v
                    sq[c] += v * v
                n += 1
        mean = [s_ / n for s_ in sums]
        sd = max(max(0.0, sq[c] / n - mean[c] ** 2) ** 0.5 for c in range(3))
        exp = parse_rgb(",".join(str(v) for v in r["expect"])) if isinstance(r["expect"], list) else parse_rgb(r["expect"])
        tol = float(r.get("tolerance", deftol))
        mstd = r.get("max_stddev", defstd)
        d = dist(mean, exp)
        good = d <= tol and (mstd is None or sd <= float(mstd))
        ok &= good
        print("PATTERN: %s region=%s mean=%d,%d,%d expected=%d,%d,%d dist=%.1f tol=%g stddev=%.1f"
              % ("PASS" if good else "FAIL", name, round(mean[0]), round(mean[1]),
                 round(mean[2]), exp[0], exp[1], exp[2], d, tol, sd))
    print("VERDICT: %s" % ("PASS" if ok else "FAIL"))
    return 0 if ok else 1


def parse_box(s):
    body, _, t = s.partition("±")
    if not t and "+-" in s:
        body, _, t = s.partition("+-")
    v = [float(x) for x in body.split(",")]
    if len(v) != 4:
        raise ValueError("bad --expect-box %r (want x,y,w,h±tol)" % s)
    return v, float(t) if t else 0.0


def cmd_locate(a):
    w, h, rows = load(a.png)
    col = parse_rgb(a.color)
    mode = parse_mode(a.mode) if a.mode else (w, h)
    sx, sy = w / mode[0], h / mode[1]
    t2 = a.tol ** 2
    n = sxs = sys_ = 0
    x0 = y0 = 1 << 30
    x1 = y1 = -1
    for y in range(h):
        row = rows[y]
        for x in range(w):
            i = 3 * x
            if (row[i] - col[0]) ** 2 + (row[i + 1] - col[1]) ** 2 + (row[i + 2] - col[2]) ** 2 <= t2:
                n += 1
                sxs += x
                sys_ += y
                x0, x1, y0, y1 = min(x0, x), max(x1, x), min(y0, y), max(y1, y)
    if n == 0:
        print("LOCATE: none colour=%d,%d,%d tol=%g count=0" % (col + (a.tol,)))
        found = False
    else:
        # report in display-mode pixels
        bx, by = x0 / sx, y0 / sy
        bw, bh = (x1 - x0 + 1) / sx, (y1 - y0 + 1) / sy
        print("LOCATE: bbox=%d,%d,%d,%d centroid=%.1f,%.1f count=%d colour=%d,%d,%d tol=%g mode=%dx%d"
              % (round(bx), round(by), round(bw), round(bh), sxs / n / sx, sys_ / n / sy,
                 n, col[0], col[1], col[2], a.tol, mode[0], mode[1]))
        found = n >= a.min_pixels
    ok = found
    if a.expect_box:
        (ex, ey, ew, eh), tol = parse_box(a.expect_box)
        if n == 0:
            good = False
            print("LOCATE: FAIL expect-box=%g,%g,%g,%g tol=%g (no match)" % (ex, ey, ew, eh, tol))
        else:
            diffs = (bx - ex, by - ey, bw - ew, bh - eh)
            good = all(abs(d) <= tol for d in diffs)
            print("LOCATE: %s expect-box=%g,%g,%g,%g tol=%g diff=%.1f,%.1f,%.1f,%.1f"
                  % ("PASS" if good else "FAIL", ex, ey, ew, eh, tol, *diffs))
        ok = ok and good
    print("VERDICT: %s" % ("PASS" if ok else "FAIL"))
    return 0 if ok else 1


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.split("\n")[1])
    sub = p.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("regions")
    r.add_argument("png"); r.add_argument("spec"); r.add_argument("--mode")
    l = sub.add_parser("locate")
    l.add_argument("png"); l.add_argument("--color", required=True)
    l.add_argument("--tol", type=float, default=30)
    l.add_argument("--expect-box"); l.add_argument("--mode")
    l.add_argument("--min-pixels", type=int, default=1)
    try:
        a = p.parse_args(argv)
        return cmd_regions(a) if a.cmd == "regions" else cmd_locate(a)
    except SystemExit as e:
        return 2 if e.code else 0
    except (OSError, ValueError, KeyError, zlib.error, json.JSONDecodeError) as e:
        print("ERROR: %s" % e, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
