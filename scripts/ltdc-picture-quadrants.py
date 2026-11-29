#!/usr/bin/env python3
"""Draw a synthetic panel picture (binary PPM) of plane_commit's `quadrants`
pattern for ltdc-picture-quadrants.test.sh. Standard library only.

  ltdc-picture-quadrants.py OUT.ppm WxH X,Y,WxH TRANSFORM

TRANSFORM is one of upright, 90, 180, 270, reflect-x, reflect-y. The screen
layout of each is a hard-coded table (tl, tr, bl, br colour letters) worked
out by hand from docs/stm32mp257-ltdc-transform-source.md (buffer turned
counter-clockwise, then reflected); no arithmetic is shared with
ltdc-picture-expect.py. The plane is drawn as four flat blocks on black.
TRANSFORM may also be a combination joined with "+", for example
180+reflect-x or reflect-x+reflect-y: at most one rotation (upright, 90,
180, 270) and the reflects, applied as the plain ones are: rotation first,
then the reflects. The script prints "TRANSFORM = PLAIN" on stdout, where
PLAIN is the plain transform that gives the same picture on four quadrants
(the equivalence class), or "none" for the two diagonal reflections (90 or
270 with one reflect), which no plain transform matches.
Synthetic pictures are test fixtures, never hardware observations.
"""
import sys

COL = {"R": (255, 0, 0), "G": (0, 255, 0), "B": (0, 0, 255),
       "W": (255, 255, 255)}
# Buffer is R G / B W (tl tr bl br). Screen layout after the transform:
LAYOUT = {
    "upright": "RGBW",
    "90": "GWRB",
    "180": "WBGR",
    "270": "BRWG",
    "reflect-x": "GRWB",
    "reflect-y": "BWRG",
}


def layout_of(t):
    """Layout string of a plain or combined transform name, else None."""
    rot, rx, ry = None, 0, 0
    for tok in t.split("+"):
        if tok in ("upright", "90", "180", "270"):
            if rot is not None:
                return None
            rot = tok
        elif tok == "reflect-x":
            rx ^= 1
        elif tok == "reflect-y":
            ry ^= 1
        else:
            return None
    lay = LAYOUT[rot or "upright"]
    if rx:  # swap columns
        lay = lay[1] + lay[0] + lay[3] + lay[2]
    if ry:  # swap rows
        lay = lay[2:] + lay[:2]
    return lay


def main(argv):
    if len(argv) != 4 or layout_of(argv[3]) is None:
        print(__doc__, file=sys.stderr)
        return 2
    out, mode, plane, t = argv
    mw, mh = (int(v) for v in mode.split("x"))
    xy, size = plane.rsplit(",", 1)
    px, py = (int(v) for v in xy.split(","))
    pw, ph = (int(v) for v in size.split("x"))
    lay = layout_of(t)
    rows = []
    for y in range(mh):
        row = bytearray(3 * mw)
        if py <= y < py + ph:
            qy = 2 * (y - py) // ph
            for x in range(px, px + pw):
                qx = 2 * (x - px) // pw
                row[3 * x:3 * x + 3] = bytes(COL[lay[2 * qy + qx]])
        rows.append(bytes(row))
    with open(out, "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (mw, mh) + b"".join(rows))
    same = [n for n in LAYOUT if LAYOUT[n] == lay]
    print("%s = %s" % (t, same[0] if same else "none"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
