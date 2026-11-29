#!/usr/bin/env python3
"""Draw synthetic panel pictures (binary PPM) of the three SoW WP0 'Later'
scenes for wp0-later-synthetic.test.sh. Standard library only.

  wp0-later-synthetic.py OUT.ppm --scene SCENE [--variant VARIANT] [--step STEP]
        [--mode WxH]

  video-ui         variants: good, ui-under-video
  priority-hold    steps: before, after
                   variants: good, priority-missing
  producer-crash   steps: stale, fallback, recovered
                   variants: good, plane-gone (stale/fallback step only)

Layers are composited bottom to top, pixel by pixel, in 8-bit RGB with
premultiplied-alpha source-over (as the ARGB UI plane is blended). Colours and
the premultiplied red are those of tools/drm-harness/src/draw.rs; the
rectangles are fractions of the mode, documented in
scripts/wp0-later-synthetic-README.md. The video layer is an NV12-like
picture: its colours go through limited-range BT.601 YCbCr and back.
Synthetic pictures are test fixtures, never hardware observations.
"""
import sys

# tools/drm-harness/src/draw.rs colour:: (0xAARRGGBB, here as r, g, b)
BLUE = (0x00, 0x20, 0x80)
RED = (0xE0, 0x10, 0x10)
GREEN = (0x10, 0xC0, 0x10)
WHITE = (0xFF, 0xFF, 0xFF)
GREY = (0x60, 0x60, 0x60)
YELLOW = (0xF0, 0xE0, 0x00)
RED_HALF_PREMULTIPLIED = (0x80, (0x70, 0x08, 0x08))  # alpha, premultiplied rgb


def nv12_roundtrip(c):
    """RGB -> limited-range BT.601 YCbCr -> RGB, as a YUV plane shows it."""
    r, g, b = c
    y = 16 + 0.257 * r + 0.504 * g + 0.098 * b
    cb = 128 - 0.148 * r - 0.291 * g + 0.439 * b
    cr = 128 + 0.439 * r - 0.368 * g - 0.071 * b
    yy = (y - 16) * 255.0 / 219.0
    v = (yy + 1.402 * (cr - 128), yy - 0.344136 * (cb - 128) - 0.714136 * (cr - 128),
         yy + 1.772 * (cb - 128))
    return tuple(max(0, min(255, int(round(x)))) for x in v)


def frac(mode, r):
    """Rectangle (x0, y0, x1, y1) in pixels from fractions of the mode."""
    w, h = mode
    return (int(r[0] * w), int(r[1] * h), int(r[2] * w), int(r[3] * h))


# Rectangles as fractions (x0, y0, x1, y1) of the mode.
VIDEO = (0.0625, 0.0833, 0.9375, 0.9167)      # 40,40 .. 600,440 at 640x480
UI_BAND = (0.0, 0.75, 1.0, 1.0)               # bottom band, overlaps the video
UI_PATCH = (0.125, 0.2083, 0.4375, 0.4583)    # half-alpha red over the video
PRIORITY = (0.025, 0.0333, 0.175, 0.2333)     # fixed, top left
APP_A = (0.25, 0.4167, 0.50, 0.6667)          # application rectangle, before
APP_B = (0.5625, 0.5417, 0.8125, 0.7917)      # application rectangle, after
PLANE = (0.125, 0.125, 0.875, 0.875)          # producer plane
BAND_STALE = (0.30, 0.125, 0.35, 0.875)       # white band, last frame
BAND_NEW = (0.70, 0.125, 0.75, 0.875)         # white band, recovered frame
SAFE = (0.0, 0.0, 1.0, 0.0833)                # UI strip on top, producer scene


def solid(c):
    return lambda x, y: c


def video_pixel(rect):
    x0, _, x1, _ = rect
    left, right = nv12_roundtrip(GREEN), nv12_roundtrip(YELLOW)
    return lambda x, y: left if x < (x0 + x1) // 2 else right


def scene(name, variant, step, mode):
    """Layers bottom to top: (rect fractions, pixel function or alpha tuple)."""
    if name == "video-ui":
        video = (VIDEO, video_pixel(frac(mode, VIDEO)))
        ui = [(UI_BAND, solid(BLUE)), (UI_PATCH, RED_HALF_PREMULTIPLIED)]
        if variant == "good":
            return [video] + ui
        if variant == "ui-under-video":
            return ui + [video]
    elif name == "priority-hold":
        prio = [] if variant == "priority-missing" else [(PRIORITY, solid(YELLOW))]
        app = APP_A if step == "before" else APP_B
        col = BLUE if step == "before" else RED
        if variant in ("good", "priority-missing"):
            return [(app, solid(col))] + prio
    elif name == "producer-crash":
        strip = (SAFE, solid(BLUE))
        if step == "stale" and variant == "good":
            return [(PLANE, solid(GREEN)), (BAND_STALE, solid(WHITE)), strip]
        if step == "fallback" and variant == "good":
            return [(PLANE, solid(GREY)), strip]
        if step in ("stale", "fallback") and variant == "plane-gone":
            return [strip]
        if step == "recovered" and variant == "good":
            return [(PLANE, solid(GREEN)), (BAND_NEW, solid(WHITE)), strip]
    raise SystemExit("no such scene/variant/step: %s %s %s" % (name, variant, step))


def pixel(layers, mode, x, y):
    rgb = (0, 0, 0)
    for rect, what in layers:
        x0, y0, x1, y1 = frac(mode, rect)
        if not (x0 <= x < x1 and y0 <= y < y1):
            continue
        if callable(what):
            rgb = what(x, y)
        else:
            alpha, pre = what
            rgb = tuple(int(round(pre[i] + rgb[i] * (255 - alpha) / 255.0))
                        for i in range(3))
    return rgb


def main(argv):
    if not argv or argv[0].startswith("-"):
        sys.stderr.write(__doc__)
        return 2
    out, opt, i = argv[0], {}, 1
    while i + 1 < len(argv) and argv[i].startswith("--"):
        opt[argv[i][2:]] = argv[i + 1]
        i += 2
    if i != len(argv) or "scene" not in opt:
        sys.stderr.write(__doc__)
        return 2
    w, h = (int(v) for v in opt.get("mode", "640x480").split("x"))
    layers = scene(opt["scene"], opt.get("variant", "good"), opt.get("step", "before"), (w, h))
    rows = []
    for y in range(h):
        row = bytearray(3 * w)
        for x in range(w):
            row[3 * x:3 * x + 3] = bytes(pixel(layers, (w, h), x, y))
        rows.append(bytes(row))
    with open(out, "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (w, h) + b"".join(rows))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
