#!/usr/bin/env python3
"""Compare scripts/jpeg_decode.py output with the encoder's source pattern.

  check.py FILE.jpg PATTERN WxH TOL [--gray]

Decodes FILE.jpg with jpeg_decode.decode_jpeg, rebuilds PATTERN with
encode.pattern_rgb (with --gray: the JFIF luma of each pixel, as r=g=b) and
checks every channel of every pixel is within TOL. Prints the largest
difference. Exit 0 = within TOL, 1 = outside or wrong size, 2 = decode error.
Standard library only.
"""
import os
import sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
sys.path.insert(0, os.path.normpath(os.path.join(here, "..", "..")))

import encode  # noqa: E402
import jpeg_decode  # noqa: E402


def main(argv):
    args = [a for a in argv[1:] if a != "--gray"]
    gray = "--gray" in argv[1:]
    if len(args) != 4:
        sys.stderr.write(__doc__)
        return 2
    path, pattern, size, tol = args
    w, h = (int(v) for v in size.split("x"))
    tol = int(tol)
    with open(path, "rb") as f:
        raw = f.read()
    try:
        dw, dh, data = jpeg_decode.decode_jpeg(raw)
    except ValueError as e:
        print("decode error: %s" % e)
        return 2
    if (dw, dh) != (w, h) or len(data) != w * h * 3:
        print("size %dx%d (%d bytes), want %dx%d" % (dw, dh, len(data), w, h))
        return 1
    rows = jpeg_decode.rows(dw, dh, data)
    src = encode.pattern_rgb(pattern, w, h)
    worst, where = 0, None
    for y in range(h):
        for x in range(w):
            want = src[y][x]
            if gray:
                v = round(encode.to_ycc(*want)[0])
                want = (v, v, v)
            d = max(abs(a - b) for a, b in zip(rows[y][x], want))
            if d > worst:
                worst, where = d, (x, y, rows[y][x], want)
    print("max diff %d%s" % (worst, "" if where is None else
                             " at %d,%d got %s want %s" % where))
    return 0 if worst <= tol else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
