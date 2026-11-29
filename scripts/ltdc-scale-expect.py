#!/usr/bin/env python3
"""Judge whether a captured frame shows a plane upscaled to its destination.
Standard library only. Offline: reads a binary PPM (P6), touches no board.

  ltdc-scale-expect.py FRAME.ppm --dst X,Y,WxH --src WxH
        [--pattern quadrants|checker] [--cell N] [--tol N] [--blur N]
        [--background R,G,B] [--min-match F]

Verdicts (first line of stdout, one word; exit code in brackets):
  UPSCALED     [0] the pattern fills the destination rectangle, scaled.
  UNSCALED     [1] the pattern sits at its source size at the destination
               origin (shown unscaled; cropped if the source is larger).
  ABSENT       [2] the destination shows only the background.
  INCONCLUSIVE [3] no hypothesis matches well enough (wrong pattern, wrong
               rectangle, rotation, colour shift). Never a pass.
Usage errors exit 64. See ltdc-scale-expect-README.md.
"""
import argparse
import sys

QUAD = [[(255, 0, 0), (0, 255, 0)], [(0, 0, 255), (255, 255, 255)]]
CHK = [(255, 255, 255), (255, 0, 0)]


def read_ppm(path):
    with open(path, "rb") as f:
        data = f.read()
    pos = 0
    toks = []
    while len(toks) < 4:
        while data[pos:pos + 1].isspace():
            pos += 1
        if data[pos:pos + 1] == b"#":
            while data[pos:pos + 1] not in (b"\n", b""):
                pos += 1
            continue
        s = pos
        while pos < len(data) and not data[pos:pos + 1].isspace():
            pos += 1
        if s == pos:
            raise ValueError("truncated PPM header")
        toks.append(data[s:pos])
    pos += 1
    if toks[0] != b"P6" or toks[3] != b"255":
        raise ValueError("not a binary 8-bit PPM (P6)")
    w, h = int(toks[1]), int(toks[2])
    pix = data[pos:pos + w * h * 3]
    if len(pix) != w * h * 3:
        raise ValueError("truncated PPM")
    return w, h, pix


def src_colour(pattern, cell, sw, sh, sx, sy):
    """Colour at source coords and distance to the nearest region boundary,
    in source pixels."""
    if pattern == "quadrants":
        d = min(abs(sx - sw / 2.0), abs(sy - sh / 2.0))
        return QUAD[int(sy >= sh / 2.0)][int(sx >= sw / 2.0)], d
    cx, cy = int(sx // cell), int(sy // cell)
    d = min(sx % cell, cell - sx % cell, sy % cell, cell - sy % cell)
    return CHK[(cx + cy) & 1], d


def close(a, b, tol):
    return (abs(a[0] - b[0]) <= tol and abs(a[1] - b[1]) <= tol
            and abs(a[2] - b[2]) <= tol)


def score(frame, dst, hyp, pat, cell, src, tol, margin, bg):
    fw, fh, pix = frame
    dx, dy, dw, dh = dst
    sw, sh = src
    step = max(1, int((dw * dh / 30000.0) ** 0.5))
    ok = n = 0
    for y in range(max(dy, 0), min(dy + dh, fh), step):
        for x in range(max(dx, 0), min(dx + dw, fw), step):
            rx, ry = x - dx + 0.5, y - dy + 0.5
            if hyp == "absent":
                want, dist = bg, 1e9
            elif hyp == "scaled":
                want, d = src_colour(pat, cell, sw, sh,
                                     rx * sw / dw, ry * sh / dh)
                dist = d * dw / sw
            elif rx >= sw or ry >= sh:
                # inside dst but beyond the unscaled source: background
                want = bg
                dist = min(rx - sw if rx >= sw else 1e9,
                           ry - sh if ry >= sh else 1e9)
            else:
                want, d = src_colour(pat, cell, sw, sh, rx, ry)
                dist = min(d, sw - rx, sh - ry)
            if dist <= margin:
                continue
            i = (y * fw + x) * 3
            n += 1
            if close(want, (pix[i], pix[i + 1], pix[i + 2]), tol):
                ok += 1
    return (ok / n if n else 0.0), n


def parse_dst(s):
    xy, size = s.rsplit(",", 1)
    x, y = xy.split(",")
    w, h = size.split("x")
    return int(x), int(y), int(w), int(h)


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("frame")
    ap.add_argument("--dst", required=True)
    ap.add_argument("--src", required=True)
    ap.add_argument("--pattern", default="quadrants",
                    choices=["quadrants", "checker"])
    ap.add_argument("--cell", type=int, default=0,
                    help="checker cell size in source pixels")
    ap.add_argument("--tol", type=int, default=70,
                    help="per-channel colour tolerance (default 70)")
    ap.add_argument("--blur", type=int, default=3,
                    help="edge margin in frame pixels ignored (default 3)")
    ap.add_argument("--background", default=None, help="R,G,B (default 0,0,0)")
    ap.add_argument("--min-match", type=float, default=0.93)
    try:
        a = ap.parse_args(argv)
    except SystemExit as e:
        return 64 if e.code else 0
    try:
        dst = parse_dst(a.dst)
        sw, sh = (int(v) for v in a.src.split("x"))
        bg = tuple(int(v) for v in a.background.split(",")) \
            if a.background else (0, 0, 0)
        frame = read_ppm(a.frame)
    except (ValueError, OSError) as e:
        print("error: %s" % e, file=sys.stderr)
        return 64
    if min(dst[2], dst[3], sw, sh) <= 0 or len(bg) != 3:
        print("error: sizes must be positive", file=sys.stderr)
        return 64
    if a.pattern == "checker" and a.cell <= 0:
        print("error: --pattern checker needs --cell N", file=sys.stderr)
        return 64
    if (sw, sh) == (dst[2], dst[3]):
        print("error: src equals dst size: scaling cannot be told apart",
              file=sys.stderr)
        return 64
    cols = QUAD[0] + QUAD[1] if a.pattern == "quadrants" else CHK
    if any(close(c, bg, a.tol) for c in cols):
        print("error: background is within tolerance of a pattern colour",
              file=sys.stderr)
        return 64
    order = ("absent", "scaled", "unscaled")
    res = {h: score(frame, dst, h, a.pattern, a.cell, (sw, sh), a.tol,
                    a.blur, bg) for h in order}
    name = {"absent": "ABSENT", "scaled": "UPSCALED", "unscaled": "UNSCALED"}
    verdict = "INCONCLUSIVE"
    for h in order:
        if res[h][1] and res[h][0] >= a.min_match:
            verdict = name[h]
            break
    print(verdict)
    for h in order:
        print("  match %-8s %.3f (%d samples)" % ((h,) + res[h]))
    return {"UPSCALED": 0, "UNSCALED": 1, "ABSENT": 2}.get(verdict, 3)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
