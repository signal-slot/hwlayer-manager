import math
pairs = [((0x20,0x20,0x20),(44,44,44)), ((255,0,0),(219,1,15)), ((0,255,0),(28,254,20)),
         ((0,0,255),(18,1,230)), ((255,255,0),(233,250,21)), ((255,255,255),(235,235,235))]
def solve(A, b):
    n = len(A); M = [r[:] + [v] for r, v in zip(A, b)]
    for i in range(n):
        p = max(range(i, n), key=lambda r: abs(M[r][i])); M[i], M[p] = M[p], M[i]
        for r in range(n):
            if r != i:
                f = M[r][i] / M[i][i]; M[r] = [a - f * c for a, c in zip(M[r], M[i])]
    return [M[i][n] / M[i][i] for i in range(n)]
X = [list(i) + [1.0] for i, _ in pairs]
XtX = [[sum(x[a] * x[b] for x in X) for b in range(4)] for a in range(4)]
coef = [solve(XtX, [sum(x[a] * o[c] for x, (_, o) in zip(X, pairs)) for a in range(4)]) for c in range(3)]
def m(rgb): return tuple(sum(k * v for k, v in zip(coef[c], list(rgb) + [1.0])) for c in range(3))
def d(a, b): return math.sqrt(sum((x - y) ** 2 for x, y in zip(a, b)))
def h(s): return tuple(int(s[i:i+2], 16) for i in (1, 3, 5))
print("# Host analysis (inferred), 2026-12-26: affine capture-colour fit (least squares, per output channel) from the six")
print("# opaque colour pairs of this session's stills (input -> measured: #202020, #ff0000, #00ff00, #0000ff, #ffff00, #ffffff),")
print("# then each prediction mapped through it. Measured values: camera-check output of q01a-normal-g1/g2 and q01b-alpha-g1/g2.")
print("fit residuals:", [round(d(m(i), o), 1) for i, o in pairs])
rows = [("Q1a translucent over green", (76,134,73), "#807f80", "#407f40"),
        ("Q1a translucent over background", (81,19,86), "#901090", "#501050"),
        ("Q1b opaque over green", (129,255,21), "#80ff00", "#80ff00"),
        ("Q1b opaque over background", (138,147,32), "#909010", "#8f8f0f"),
        ("Q1b translucent over green", (50,206,45), "#40bf40", "#20bf20"),
        ("Q1b translucent over background", (61,32,62), "#581858", "#381838")]
print("| Region | Measured | EXPECT (premultiplied model) through the fit | distance | straight-hardware prediction through the fit | distance |")
for n, meas, e, s in rows:
    me, ms = m(h(e)), m(h(s))
    f = lambda t: "(%.1f, %.1f, %.1f)" % t
    print("| %s | %s | %s -> %s | %.1f | %s -> %s | %.1f |" % (n, meas, e, f(me), d(me, meas), s, f(ms), d(ms, meas)))
