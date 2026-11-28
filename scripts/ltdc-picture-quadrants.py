#!/usr/bin/env python3
"""Draw a synthetic panel picture (binary PPM) of plane_commit's `quadrants`
pattern for ltdc-picture-quadrants.test.sh. Standard library only.

  ltdc-picture-quadrants.py OUT.ppm WxH X,Y,WxH TRANSFORM

TRANSFORM is one of upright, 90, 180, 270, reflect-x, reflect-y. The screen
layout of each is a hard-coded table (tl, tr, bl, br colour letters) worked
out by hand from docs/stm32mp257-ltdc-transform-source.md (buffer turned
counter-clockwise, then reflected); no arithmetic is shared with
ltdc-picture-expect.py. The plane is drawn as four flat blocks on black.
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


def main(argv):
    if len(argv) != 4 or argv[3] not in LAYOUT:
        print(__doc__, file=sys.stderr)
        return 2
    out, mode, plane, t = argv
    mw, mh = (int(v) for v in mode.split("x"))
    xy, size = plane.rsplit(",", 1)
    px, py = (int(v) for v in xy.split(","))
    pw, ph = (int(v) for v in size.split("x"))
    lay = LAYOUT[t]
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
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
