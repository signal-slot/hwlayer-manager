#!/usr/bin/env python3
"""Session tool: mean colours in the kept KVM captures, and the opacity of the
NV12 layer computed from them. Needs Pillow. Run: measure.py DIR

Opacity = projection of (measured - background) on (opaque - background),
RGB least squares. Background and opaque colour are the KVM's own:
background from the same capture beside the layer, opaque from the capture
at 8191. Mean over the inner region, 12 px away from every edge.
"""
import sys
from PIL import Image

d = sys.argv[1]
VALUES = [4096, 1023, 5119, 7167, 4095, 8191]


def mean(im, x0, y0, x1, y1):
    px = im.crop((x0 + 12, y0 + 12, x1 - 12, y1 - 12))
    raw = px.tobytes()
    px = [raw[i:i + 3] for i in range(0, len(raw), 3)]
    return tuple(sum(p[i] for p in px) / len(px) for i in range(3))


def opacity(m, b, t):
    n = sum((x - y) ** 2 for x, y in zip(t, b))
    return sum((x - y) * (z - y) for x, y, z in zip(m, b, t)) / n if n > 400 else None


def rgb(c):
    return "(%3.0f,%3.0f,%3.0f)" % c


def load(name):
    return Image.open(f"{d}/{name}.jpg").convert("RGB")


# background bar, its x range inside the layer; quadrant, its x range, y range
BARS = {"green": (750, 960), "magenta": (960, 1200), "red": (1200, 1390)}
QUADS = {"red": (750, 1070, 405, 585), "green": (1070, 1390, 405, 585),
         "blue": (750, 1070, 585, 765), "white": (1070, 1390, 585, 765)}
print("# m2scene: NV12 light blue over grey")
ref = mean(load("scene-8191"), 750, 405, 1390, 765)
for v in VALUES:
    im = load(f"scene-{v}")
    b, m = mean(im, 40, 40, 700, 380), mean(im, 750, 405, 1390, 765)
    print(f"scene value={v} background={rgb(b)} layer={rgb(m)} opacity={opacity(m, b, ref):.3f}")
print("# plane_commit: NV12 quadrants over RGB bars")
full = load("bars-8191")
for v in VALUES:
    im, fs = load(f"bars-{v}"), []
    for bn, (bx0, bx1) in BARS.items():
        b = mean(im, bx0, 100, bx1, 380)
        for qn, (qx0, qx1, y0, y1) in QUADS.items():
            x0, x1 = max(bx0, qx0), min(bx1, qx1)
            if x1 - x0 < 40:
                continue
            m, t = mean(im, x0, y0, x1, y1), mean(full, x0, y0, x1, y1)
            f = opacity(m, b, t)
            if f is not None:
                fs.append(f)
            print(f"bars value={v} background={bn}{rgb(b)} quadrant={qn} layer={rgb(m)} opacity=" + (f"{f:.3f}" if f is not None else "n/a (same colour)"))
    print(f"bars value={v} opacity min={min(fs):.3f} max={max(fs):.3f} mean={sum(fs) / len(fs):.3f} n={len(fs)}")
print("# after m2scene exit: what stays where the layer was")
for v in VALUES:
    im = load(f"after-scene-{v}")
    print(f"after value={v} outside={rgb(mean(im, 40, 40, 700, 380))} layer-place={rgb(mean(im, 750, 405, 1390, 765))}")
