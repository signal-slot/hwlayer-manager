import sys, os
sys.path.insert(0, sys.argv[1])           # repo scripts dir
import importlib.util
spec = importlib.util.spec_from_file_location("cc", os.path.join(sys.argv[1], "camera-check.py"))
cc = importlib.util.module_from_spec(spec); spec.loader.exec_module(cc)
st = sys.argv[2]                          # stills dir
mode = sys.argv[3]

def load(n): return cc.load_image(os.path.join(st, n))
def sad(a, b): return sum(abs(x - y) for x, y in zip(a, b))

def flecks(img, cols):
    rows = set()
    for x in cols:
        for y in range(2, img.h - 2):
            p, u, d = img.px(x, y), img.px(x, y - 2), img.px(x, y + 2)
            if sad(u, d) <= 30 and sad(p, u) > 120 and sad(p, d) > 120:
                rows.add(y // 4 * 4)
    return sorted(rows)

if mode == "flecks":
    print("# Host analysis, 2026-12-26: thin-fleck scan at vertical colour edges (pixel differs by >120 summed")
    print("# from the pixels 2 rows above and below, which agree within 30). Quadrant stills: column 960 +-4;")
    print("# twoplane stills: the block and overlay edges x = 192 576 768 960 1152 1344 1728, each +-4. Rows rounded down to 4.")
    for n in sys.argv[4:]:
        img = load(n)
        if n.startswith("q02"):
            cols = range(956, 965)
        else:
            cols = [c + d for c in (192, 576, 768, 960, 1152, 1344, 1728) for d in range(-4, 5)]
        r = flecks(img, cols)
        print("%s fleck rows %s count %d" % (n, r, len(r)))

elif mode == "frames":
    print("# Host analysis, 2026-12-26: twoplane frame number from the still. Counter: 8 squares at x = 1164 + 20k, y = 282")
    print("# (centres), MSB left, bright = 1, gives frame mod 256. Bar: left edge x in row 945, x = 16*frame mod 1872,")
    print("# gives frame mod 117. Combined: frame mod 29952, unique within a 1800-frame run.")
    for n in sys.argv[4:]:
        img = load(n)
        row = [img.px(x, 945) for x in range(1920)]
        xs = [x for x, p in enumerate(row) if sum(p) > 600]
        bx = xs[0] if xs else None
        bits = [sum(img.px(1164 + 20 * k, 282)) for k in range(8)]
        lo, hi = min(bits), max(bits)
        overlay = sum(img.px(1060, 400)) > 300 and img.px(1060, 400)[0] > 100
        res = "bar x %s" % bx
        if overlay and hi - lo > 60:
            thr = (lo + hi) / 2
            c = int("".join("1" if b > thr else "0" for b in bits), 2)
            res += ", counter %d" % c
            if bx is not None:
                m = (bx // 16) % 117
                f = [f for f in range(1800) if f % 256 == c and f % 117 == m]
                res += ", frame %s" % f
        elif bx is not None:
            m = (bx // 16) % 117
            res += ", no counter visible, frames fitting the bar %s" % [f for f in range(1800) if f % 117 == m]
        print("%s %s" % (n, res))

elif mode == "crop":
    # crop NAME X Y OUT : 64x32 around (X,Y), scaled 8x
    n, X, Y, out = sys.argv[4], int(sys.argv[5]), int(sys.argv[6]), sys.argv[7]
    img = load(n)
    b = bytearray()
    for y in range(Y - 16, Y + 16):
        line = bytearray()
        for x in range(X - 32, X + 32):
            line += bytes(img.px(x, y)) * 8
        b += bytes(line) * 8
    with open(out, "wb") as f:
        f.write(cc.encode_png(cc.Img(512, 256, b)))
    print("wrote", out)
