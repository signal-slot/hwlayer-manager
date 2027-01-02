#!/usr/bin/env python3
"""presented-stills-compare: do KVM stills of two blender modes show the same picture?

The scene is `drm-harness rotate` (tools/drm-harness/src/scenarios.rs): a blue
base, a red (or premultiplied translucent red) rectangle at a quarter of the
output, and a white vertical bar moving in each of the two layers. The bars are
left out; the base region, the overlay region and the overlay's edges are
compared for every pair of stills. See presented-stills-compare-README.md.

Usage: presented-stills-compare.py [options] STILL STILL [STILL ...]
Exit: 0 VERDICT: PASS, 1 VERDICT: FAIL, 2 usage or input error.
Standard library only; JPEG (jpeg_decode.py) and PNG (still-pattern-check.py).
"""
import argparse
import importlib.util
import itertools
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

# Default tolerances (see the README for the measurements behind them).
TOL_MEAN = 1.0    # colour steps, largest channel difference of the region means
TOL_SPREAD = 1.0  # colour steps, difference of the largest channel stddev
TOL_EDGE = 2      # picture pixels, per edge of the overlay

# Scene detection (not tolerances of the comparison).
NEAR = 32         # a pixel within this of a colour (every channel) has it
GUARD = 16        # pixels left out beside edges and bars (JPEG ringing, one MCU)
BOTTOM = 8        # bottom rows left out: the captures are noisy there
MAX_BAR = 0.025   # widest bar, fraction of the width (32 of 1920 is 0.0167)
FLAT = 0.9        # share of a region's pixels that must have its colour


class NoScene(Exception):
    pass


def _load_module(name, filename):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, filename))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def load(path):
    """(width, height, rows) with rows a list of RGB bytes."""
    with open(path, "rb") as f:
        raw = f.read()
    if raw[:2] == b"\xff\xd8":
        w, h, data = _load_module("jpeg_decode", "jpeg_decode.py").decode_jpeg(raw)
        return w, h, [data[y * w * 3:(y + 1) * w * 3] for y in range(h)]
    return _load_module("still_pattern_check", "still-pattern-check.py").decode_png(raw)


def check_shape(w, h, rows):
    """The PNG decoder returns short rows for palette indexes past PLTE."""
    if w < 1 or h < 1 or len(rows) != h or any(len(r) != 3 * w for r in rows):
        raise ValueError("damaged picture: the pixels do not fill %dx%d" % (w, h))


def near(a, b):
    return all(abs(x - y) <= NEAR for x, y in zip(a, b))


def median_colour(rows, xs, ys):
    px = [rows[y][3 * x:3 * x + 3] for y in ys for x in xs]
    return tuple(sorted(p[c] for p in px)[len(px) // 2] for c in range(3))


def column_means(rows, ys):
    """Mean colour of every column over the rows ys."""
    total = [0] * len(rows[0])
    for y in ys:
        total = [a + b for a, b in zip(total, rows[y])]
    n = len(ys)
    return [tuple(v / n for v in total[i:i + 3]) for i in range(0, len(total), 3)]


def runs(flags):
    """[(first, last), ...] of the True runs in flags."""
    out = []
    for i, f in enumerate(flags):
        if not f:
            continue
        if out and out[-1][1] == i - 1:
            out[-1] = (out[-1][0], i)
        else:
            out.append((i, i))
    return out


def find_bars(means, xs, colour, max_width, max_runs, where):
    """Runs of columns among xs that are not `colour`; they must look like bars."""
    inside = set(xs)
    found = runs([x in inside and not near(m, colour) for x, m in enumerate(means)])
    total = sum(b - a + 1 for a, b in found)
    if len(found) > max_runs or total > max_runs * max_width:
        raise NoScene("the %s region has stripes that are not the moving bar" % where)
    for a, b in found:
        # the middle column: the ends may be half-covered pixels
        if sum(means[(a + b) // 2]) <= sum(colour) + 90:
            raise NoScene("the %s region has a stripe that is not brighter than "
                          "it, at x=%d..%d" % (where, a, b))
    return found


def find_overlay(w, h, rows, base, over):
    """(x0, y0, x1, y1), x1 and y1 exclusive."""
    step = max(1, w // 480)
    xs = range(0, w, step)

    def overlay_row(y):
        r = rows[y]
        return sum(near(r[3 * x:3 * x + 3], over) for x in xs) > len(xs) / 4

    if not overlay_row(h // 2):
        raise NoScene("no overlay rectangle in the middle")
    y0, y1 = h // 2, h // 2 + 1
    while y0 > 0 and overlay_row(y0 - 1):
        y0 -= 1
    while y1 < h and overlay_row(y1):
        y1 += 1
    ys = range(y0, y1)
    # Share of each column's overlay rows that have the overlay colour.
    n_over = [0] * w
    for y in ys:
        r = rows[y]
        for x in range(w):
            i = 3 * x
            if (abs(r[i] - over[0]) <= NEAR and abs(r[i + 1] - over[1]) <= NEAR
                    and abs(r[i + 2] - over[2]) <= NEAR):
                n_over[x] += 1
    core = [x for x in range(w) if n_over[x] > len(ys) / 2]
    if not core:
        raise NoScene("no overlay rectangle in the middle")
    x0, x1 = core[0], core[-1] + 1
    # The overlay's own bar may touch an edge: take in columns that are neither
    # base nor the base layer's bar (which looks the same above the overlay).
    inner = column_means(rows, ys)
    outer = column_means(rows, list(range(0, y0)) + list(range(y1, h)) or ys)

    def also_overlay(x):
        base_bar = not near(outer[x], base) and near(inner[x], outer[x])
        return not near(inner[x], base) and not base_bar

    while x0 > 0 and also_overlay(x0 - 1):
        x0 -= 1
    while x1 < w and also_overlay(x1):
        x1 += 1
    return x0, y0, x1, y1


def stats(rows, spans, colour):
    """Mean, largest channel stddev and share near colour over spans
    [(y, x0, x1), ...]."""
    n = good = 0
    sums, squares = [0, 0, 0], [0, 0, 0]
    lo = [v - NEAR for v in colour]
    hi = [v + NEAR for v in colour]
    for y, a, b in spans:
        seg = rows[y][3 * a:3 * b]
        n += b - a
        channels = (seg[0::3], seg[1::3], seg[2::3])
        for c, values in enumerate(channels):
            sums[c] += sum(values)
            squares[c] += sum(v * v for v in values)
        good += sum(lo[0] <= r <= hi[0] and lo[1] <= g <= hi[1] and lo[2] <= b_ <= hi[2]
                    for r, g, b_ in zip(*channels))
    if n == 0:
        raise NoScene("a region is empty")
    mean = tuple(s / n for s in sums)
    spread = max(max(0.0, q / n - m * m) ** 0.5 for q, m in zip(squares, mean))
    return mean, spread, good / n


def pieces(x0, x1, bars):
    """The parts of [x0, x1) that are more than GUARD away from every bar."""
    for a, b in bars:
        if x0 < a - GUARD:
            yield x0, min(x1, a - GUARD)
        x0 = max(x0, b + 1 + GUARD)
        if x0 >= x1:
            return
    if x0 < x1:
        yield x0, x1


def analyse(w, h, rows):
    if w < 128 or h < 72:
        raise NoScene("the picture is too small")
    step = max(1, w // 240)
    base = median_colour(rows, range(0, w, step),
                         list(range(0, h // 8, 4)) + list(range(h - h // 8, h, 4)))
    over = median_colour(rows, range(w * 3 // 8, w * 5 // 8, step),
                         range(h * 3 // 8, h * 5 // 8, 4))
    r, g, b = base
    if not (b > r + 20 and b > g + 20):
        raise NoScene("the base is not blue (median %d,%d,%d)" % base)
    r, g, b = over
    if not (r > g + 20 and r > b + 10):
        raise NoScene("the middle is not red (median %d,%d,%d)" % over)
    x0, y0, x1, y1 = box = find_overlay(w, h, rows, base, over)
    for got, want, size in ((x0, 0.25, w), (y0, 0.25, h), (x1, 0.75, w), (y1, 0.75, h)):
        if abs(got / size - want) > 0.1:
            raise NoScene("the overlay rectangle %d,%d..%d,%d is not where the "
                          "scene has it" % box)
    max_bar = int(w * MAX_BAR) + 1

    # Base: everything more than GUARD outside the overlay.
    ys_out = (list(range(0, max(0, y0 - GUARD)))
              + list(range(min(h, y1 + GUARD), h - BOTTOM)))
    if not ys_out:
        raise NoScene("no base around the overlay")
    base_bars = find_bars(column_means(rows, ys_out), range(w), base, max_bar, 1, "base")
    spans = [(y, a, b) for y in ys_out for a, b in pieces(0, w, base_bars)]
    for y in range(max(0, y0 - GUARD), min(h, y1 + GUARD)):
        for left, right in ((0, x0 - GUARD), (x1 + GUARD, w)):
            spans += [(y, a, b) for a, b in pieces(left, right, base_bars)]
    base_stats = stats(rows, spans, base)

    # Overlay: everything more than GUARD inside. Two bars can show here: the
    # overlay's own and, through a translucent overlay, the base's.
    ys_in = range(y0 + GUARD, y1 - GUARD)
    xs_in = range(x0 + GUARD, x1 - GUARD)
    if not ys_in or not xs_in:
        raise NoScene("the overlay rectangle is too small")
    over_bars = find_bars(column_means(rows, ys_in), xs_in, over, max_bar, 2, "overlay")
    spans = [(y, a, b) for y in ys_in
             for a, b in pieces(xs_in.start, xs_in.stop, over_bars)]
    over_stats = stats(rows, spans, over)

    for name, st in (("base", base_stats), ("overlay", over_stats)):
        if st[2] < FLAT:
            raise NoScene("the %s region is not one colour (%.0f%% of it is)"
                          % (name, 100 * st[2]))
    return {"size": (w, h), "box": box, "base": base_stats, "overlay": over_stats,
            "base_bars": base_bars, "overlay_bars": over_bars}


def rgb(colour):
    return "%.1f,%.1f,%.1f" % colour


def bar_text(bars):
    return ",".join("%d..%d" % b for b in bars) or "none"


def compare(a, b, pair, args):
    ok = True
    for name in ("base", "overlay"):
        (m1, s1, _), (m2, s2, _) = a[name], b[name]
        dm = max(abs(x - y) for x, y in zip(m1, m2))
        ds = abs(s1 - s2)
        good = dm <= args.tol_mean and ds <= args.tol_spread
        ok &= good
        print("%s region=%s pair=%s mean=%s/%s diff=%.2f tol=%g spread=%.2f/%.2f "
              "diff=%.2f tol=%g" % ("PASS" if good else "FAIL", name, pair, rgb(m1),
                                    rgb(m2), dm, args.tol_mean, s1, s2, ds,
                                    args.tol_spread))
    de = max(abs(x - y) for x, y in zip(a["box"], b["box"]))
    good = de <= args.tol_edge
    ok &= good
    print("%s region=edges pair=%s box=%d,%d,%d,%d/%d,%d,%d,%d diff=%d tol=%d"
          % (("PASS" if good else "FAIL", pair) + a["box"] + b["box"]
             + (de, args.tol_edge)))
    return ok


def non_negative(text):
    v = float(text)
    if not 0 <= v < float("inf"):
        raise argparse.ArgumentTypeError("%r is not a tolerance" % text)
    return v


def main(argv):
    p = argparse.ArgumentParser(
        prog="presented-stills-compare.py",
        description="Compare KVM stills of the rotate scene. Exit 0 PASS, 1 FAIL, "
                    "2 usage or input error.")
    p.add_argument("stills", nargs="+", metavar="STILL", help="JPEG or PNG, two or more")
    p.add_argument("--tol-mean", type=non_negative, default=TOL_MEAN,
                   help="colour steps between region means (default %(default)s)")
    p.add_argument("--tol-spread", type=non_negative, default=TOL_SPREAD,
                   help="colour steps between region spreads (default %(default)s)")
    p.add_argument("--tol-edge", type=int, default=TOL_EDGE,
                   help="pixels per overlay edge (default %(default)s)")
    try:
        args = p.parse_args(argv)
    except SystemExit as e:
        return 2 if e.code else 0
    if len(args.stills) < 2 or args.tol_edge < 0:
        p.print_usage(sys.stderr)
        print("presented-stills-compare: need two or more stills and tolerances >= 0",
              file=sys.stderr)
        return 2

    results, sizes, ok = [], {}, True
    for i, path in enumerate(args.stills):
        try:
            w, h, rows = load(path)
            check_shape(w, h, rows)
        # Everything: the decoders meet damaged files with many exception types,
        # and a traceback would exit 1, the FAIL verdict's code.
        except Exception as e:
            print("presented-stills-compare: %s: %s"
                  % (path, str(e) or type(e).__name__), file=sys.stderr)
            return 2
        sizes[path] = (w, h)
        try:
            r = analyse(w, h, rows)
        except NoScene as e:
            print("FAIL still=%s the scene is not visible: %s" % (path, e))
            ok = False
            results.append(None)
            continue
        results.append(r)
        print("STILL: %s size=%dx%d box=%d,%d,%d,%d base-bar=%s overlay-bar=%s"
              % ((path, w, h) + r["box"]
                 + (bar_text(r["base_bars"]), bar_text(r["overlay_bars"]))))
    if len(set(sizes.values())) > 1:
        print("presented-stills-compare: the stills differ in size: %s"
              % ", ".join("%s %dx%d" % ((k,) + v) for k, v in sizes.items()),
              file=sys.stderr)
        return 2
    for (i, a), (j, b) in itertools.combinations(enumerate(results), 2):
        if a is not None and b is not None:
            ok &= compare(a, b, "%s:%s" % (args.stills[i], args.stills[j]), args)
    print("VERDICT: %s" % ("PASS" if ok else "FAIL"))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
