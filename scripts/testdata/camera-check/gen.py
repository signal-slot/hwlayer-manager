"""Synthetic pictures for scripts/camera-check.test.sh (stdlib only).
usage: gen.py OUT.(ppm|png|jpg) LAYOUT [progressive]  LAYOUT = b-top | a-top | b-moved | black | all-red
200x100, panel = whole picture (use rotation 0, panel full). Not a camera capture."""
import os, struct, sys, zlib
RED, BLUE = (220, 20, 20), (20, 20, 220)
A = (0.10, 0.30, 0.60, 0.90, RED)
B = (0.40, 0.10, 0.90, 0.70, BLUE)
Bm = (0.45, 0.10, 0.95, 0.70, BLUE)
layers = {"b-top": [A, B], "a-top": [B, A], "b-moved": [A, Bm],
          "black": [], "all-red": [(0, 0, 1, 1, RED)]}[sys.argv[2]]
w, h = 200, 100
rows = []
for y in range(h):
    row = b""
    for x in range(w):
        c = (0, 0, 0)
        for u0, v0, u1, v1, col in layers:
            if u0 * w <= x < u1 * w and v0 * h <= y < v1 * h:
                c = col
        row += bytes(c)
    rows.append(row)
out = sys.argv[1]
if out.endswith(".png"):
    def ch(t, b):
        return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b) & 0xFFFFFFFF)
    raw = b"".join(b"\0" + r for r in rows)
    data = (b"\x89PNG\r\n\x1a\n" + ch(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + ch(b"IDAT", zlib.compress(raw)) + ch(b"IEND", b""))
elif out.endswith(".jpg"):
    # baseline 4:4:4 q100 via the jpeg-decode test encoder; "progressive" writes
    # only a SOF2 header (an input the decoder must refuse)
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jpeg-decode"))
    import encode
    encode.pattern_rgb = lambda pat, ww, hh: [[tuple(px) for px in
        (r[i:i + 3] for i in range(0, len(r), 3))] for r in rows]
    prog = len(sys.argv) > 3 and sys.argv[3] == "progressive"
    data = encode.encode("x", w, h, sof=2 if prog else None)
else:
    data = b"P6\n%d %d\n255\n" % (w, h) + b"".join(rows)
open(out, "wb").write(data)
