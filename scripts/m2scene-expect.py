#!/usr/bin/env python3
"""m2scene-expect: print the EXPECT.json scripts/camera-check.py takes for the
fixed two-layer scene of crates/composition-drm/examples/m2scene.rs.

  m2scene-expect.py --width W --height H [--plane-alpha A] [--top-format F]

W x H is the panel's mode. A is the plane alpha of the top layer, decimal or
0x-hex, as for m2scene (default 0x8000, the scene's own). F is the top layer's
buffer format, AR24 (default, the scene's own), NV12 or YUYV. Standard library
only; no picture, board or camera is touched. See scripts/m2scene-expect-README.md.
"""
import argparse
import json
import sys

# Mirrors crates/composition-drm/examples/m2scene.rs. Keep in step:
#   HALF_ALPHA      = 0x8000                      (default plane alpha of `top`)
#   BASE_PIXEL      = [0x20, 0x20, 0x20, 0xff]    (B, G, R, A in memory) -> RGB 32,32,32
#   TOP_PIXEL       = [0xff, 0xc0, 0x00, 0xff]    (B, G, R, A in memory) -> RGB 0,192,255
#   scene()         : base dst = full output; top dst x = W*500/1280, y = H*300/800
#   top_size()      : top size = max(W/3, 1) x max(H/3, 1), integer division
# The --top-format NV12/YUYV variant draws TOP_RGB as limited-range BT.601 with
# each top dimension rounded down to even (minimum 2). The expected colours
# stay the RGB ones.
HALF_ALPHA = 0x8000
BASE_RGB = (0x20, 0x20, 0x20)
TOP_RGB = (0x00, 0xC0, 0xFF)

TOLERANCE = 40  # camera-check default; room for camera and panel colour error
INSET = 0.25    # sample only the middle half of the top rectangle (each side 25% in)


def number(text):
    return int(text, 16) if text.lower().startswith("0x") else int(text)


def top_rect(w, h, top_format="AR24"):
    """Top layer destination in pixels: x, y, width, height (m2scene.rs scene())."""
    tw, th = max(w // 3, 1), max(h // 3, 1)
    if top_format != "AR24":
        tw, th = max(tw // 2 * 2, 2), max(th // 2 * 2, 2)
    return (w * 500 // 1280, h * 300 // 800, tw, th)


def blend(alpha):
    """Premultiplied blend of the opaque top pixel at plane alpha over base."""
    a = alpha / 65535.0
    return [int(round(t * a + b * (1.0 - a))) for t, b in zip(TOP_RGB, BASE_RGB)]


def frac(v):
    return round(v, 6)


def expect(w, h, alpha, top_format="AR24"):
    x, y, tw, th = top_rect(w, h, top_format)
    u0, v0, u1, v1 = x / w, y / h, (x + tw) / w, (y + th) / h
    du, dv = (u1 - u0) * INSET, (v1 - v0) * INSET
    return {
        "rotation": 0,
        "panel": "full",
        "tolerance": TOLERANCE,
        "regions": [
            # base only: top-left corner area and bottom-right corner area,
            # both clear of the top rectangle (it spans u .39-.72, v .375-.71)
            {"name": "base_tl", "rect": [0.02, 0.02, 0.2, 0.2], "expect": list(BASE_RGB)},
            {"name": "base_br", "rect": [0.85, 0.8, 0.98, 0.98], "expect": list(BASE_RGB)},
            # top over base: middle of the top rectangle
            {"name": "top_over_base",
             "rect": [frac(u0 + du), frac(v0 + dv), frac(u1 - du), frac(v1 - dv)],
             "expect": blend(alpha)},
        ],
    }


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--width", type=int, required=True)
    p.add_argument("--height", type=int, required=True)
    p.add_argument("--plane-alpha", type=number, default=HALF_ALPHA, metavar="A")
    p.add_argument("--top-format", choices=("AR24", "NV12", "YUYV"), default="AR24")
    a = p.parse_args(argv)
    if a.width < 3 or a.height < 3:
        p.error("width and height must be at least 3")
    if not 0 <= a.plane_alpha <= 0xFFFF:
        p.error("plane alpha must be 0..0xffff")
    print(json.dumps(expect(a.width, a.height, a.plane_alpha, a.top_format), indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
