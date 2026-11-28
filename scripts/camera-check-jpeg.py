#!/usr/bin/env python3
"""Write a clean synthetic 'quadrants' frame and JPEG-like degraded copies
(binary PPM) for camera-check-jpeg.test.sh. Standard library only.

  camera-check-jpeg.py OUTDIR [--mode WxH] [--plane X,Y,WxH] [--seed N]

Writes OUTDIR/clean.ppm, low.ppm, medium.ppm, high.ppm. The clean frame is the
pattern of ltdc-picture-synthetic.py (no transform, no scaling). Artefacts:
8x8 block-mean quantisation (pull each block toward its mean), 2x2 chroma
averaging, 3x3 box blur and seeded noise, at three fixed strengths.
Synthetic frames are test fixtures: they say nothing about real NanoKVM frames.
"""
import random
import sys

QUAD = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 255)]
# strength: (block pull toward mean, chroma 2x2 averaging, blur passes, noise amp)
STRENGTHS = {"low": (0.15, True, 0, 2), "medium": (0.4, True, 1, 6),
             "high": (0.7, True, 2, 14)}


def wh(s):
    a, b = s.split("x")
    return int(a), int(b)


def draw(mw, mh, px, py, pw, ph):
    """Three channel planes (lists of rows of floats)."""
    ch = [[[0.0] * mw for _ in range(mh)] for _ in range(3)]
    for y in range(py, py + ph):
        q = (y - py >= ph // 2) * 2
        for x in range(px, px + pw):
            c = QUAD[q + (x - px >= pw // 2)]
            for k in range(3):
                ch[k][y][x] = float(c[k])
    return ch


def to_ycc(ch):
    r, g, b = ch
    h, w = len(r), len(r[0])
    Y = [[0.0] * w for _ in range(h)]
    U = [[0.0] * w for _ in range(h)]
    V = [[0.0] * w for _ in range(h)]
    for y in range(h):
        for x in range(w):
            R, G, B = r[y][x], g[y][x], b[y][x]
            Y[y][x] = 0.299 * R + 0.587 * G + 0.114 * B
            U[y][x] = 128 - 0.168736 * R - 0.331264 * G + 0.5 * B
            V[y][x] = 128 + 0.5 * R - 0.418688 * G - 0.081312 * B
    return [Y, U, V]


def to_rgb(ycc):
    Y, U, V = ycc
    h, w = len(Y), len(Y[0])
    out = [[[0.0] * w for _ in range(h)] for _ in range(3)]
    for y in range(h):
        for x in range(w):
            yy, u, v = Y[y][x], U[y][x] - 128, V[y][x] - 128
            out[0][y][x] = yy + 1.402 * v
            out[1][y][x] = yy - 0.344136 * u - 0.714136 * v
            out[2][y][x] = yy + 1.772 * u
    return out


def block_pull(p, a, n=8):
    h, w = len(p), len(p[0])
    for by in range(0, h, n):
        for bx in range(0, w, n):
            ys, xs = range(by, min(by + n, h)), range(bx, min(bx + n, w))
            m = sum(p[y][x] for y in ys for x in xs) / (len(ys) * len(xs))
            for y in ys:
                row = p[y]
                for x in xs:
                    row[x] += a * (m - row[x])


def chroma_avg(p):
    h, w = len(p), len(p[0])
    for by in range(0, h - 1, 2):
        for bx in range(0, w - 1, 2):
            m = (p[by][bx] + p[by][bx + 1] + p[by + 1][bx] + p[by + 1][bx + 1]) / 4
            p[by][bx] = p[by][bx + 1] = p[by + 1][bx] = p[by + 1][bx + 1] = m


def blur(p):
    h, w = len(p), len(p[0])
    out = []
    for y in range(h):
        ya, yb, yc = p[max(y - 1, 0)], p[min(y + 1, h - 1)], p[y]
        row = []
        for x in range(w):
            xa, xb = max(x - 1, 0), min(x + 1, w - 1)
            row.append((ya[xa] + ya[x] + ya[xb] + yc[xa] + yc[x] + yc[xb]
                        + yb[xa] + yb[x] + yb[xb]) / 9.0)
        out.append(row)
    return out


def degrade(ch, strength, seed):
    pull, chroma, passes, amp = STRENGTHS[strength]
    ycc = to_ycc(ch)
    for p in ycc:
        block_pull(p, pull)
    if chroma:
        chroma_avg(ycc[1])
        chroma_avg(ycc[2])
    rgb = to_rgb(ycc)
    for _ in range(passes):
        rgb = [blur(p) for p in rgb]
    rng = random.Random(seed)
    for p in rgb:
        for row in p:
            for x in range(len(row)):
                row[x] += rng.uniform(-amp, amp)
    return rgb


def write_ppm(path, ch):
    h, w = len(ch[0]), len(ch[0][0])
    buf = bytearray()
    for y in range(h):
        row = bytearray(3 * w)
        for k in range(3):
            row[k::3] = bytes(max(0, min(255, int(round(v)))) for v in ch[k][y])
        buf += row
    with open(path, "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (w, h) + bytes(buf))


def main(argv):
    if not argv or argv[0].startswith("-"):
        print(__doc__, file=sys.stderr)
        return 2
    out, opt, i = argv[0], {}, 1
    while i + 1 < len(argv):
        opt[argv[i][2:]] = argv[i + 1]
        i += 2
    mw, mh = wh(opt.get("mode", "640x480"))
    p = opt.get("plane", "80,60,480x360").split(",")
    pw, ph = wh(p[2])
    ch = draw(mw, mh, int(p[0]), int(p[1]), pw, ph)
    seed = int(opt.get("seed", "1"))
    write_ppm("%s/clean.ppm" % out, ch)
    for s in STRENGTHS:
        write_ppm("%s/%s.ppm" % (out, s), degrade(ch, s, seed))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
