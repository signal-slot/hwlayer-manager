#!/usr/bin/env python3
"""Synthetic harness frames for scripts/fence-frame-colour.test.sh.

  gen.py OUT.(jpg|ppm) A|B|black|green|grey|mix|noise [WxH] [ppm]

Frame A: GREEN full screen with a RED rectangle at (w/4, h/4) size w/2 x h/2;
frame B: YELLOW and BLUE the same way (tools/drm-harness fences.rs setup()).
JPEGs use testdata/jpeg-decode/encode.py. Standard library only.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jpeg-decode"))
import encode  # noqa: E402

C = {"A": ((0x10, 0xC0, 0x10), (0xE0, 0x10, 0x10)),
     "B": ((0xF0, 0xE0, 0x00), (0x00, 0x20, 0x80)),
     "black": ((0, 0, 0), (0, 0, 0)),
     "green": ((0x10, 0xC0, 0x10),) * 2,
     "grey": ((0x60, 0x60, 0x60),) * 2,
     "mix": ((0x10, 0xC0, 0x10), (0x00, 0x20, 0x80))}


def rows(kind, w, h):
    if kind == "noise":
        return [[((x * 37 + y * 11) % 256, (x * 5) % 256, (y * 29) % 256) for x in range(w)]
                for y in range(h)]
    bottom, top = C[kind]
    return [[top if (w // 4 <= x < 3 * w // 4 and h // 4 <= y < 3 * h // 4) else bottom
             for x in range(w)] for y in range(h)]


def main(argv):
    out, kind = argv[1], argv[2]
    w, h = (int(v) for v in (argv[3] if len(argv) > 3 else "192x108").split("x"))
    pix = rows(kind, w, h)
    if out.endswith(".ppm"):
        with open(out, "wb") as f:
            f.write(b"P6\n%d %d\n255\n" % (w, h))
            for r in pix:
                f.write(bytes(v for p in r for v in p))
        return 0
    encode.pattern_rgb = lambda pattern, w, h: pix
    with open(out, "wb") as f:
        f.write(encode.encode("x", w, h, "420", 90))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
