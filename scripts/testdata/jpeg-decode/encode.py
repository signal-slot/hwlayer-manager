#!/usr/bin/env python3
"""Tiny baseline JPEG encoder for scripts/jpeg_decode.test.sh only.

Standard library only. Slow (direct FDCT), meant for small synthetic pictures.

  encode.py OUT.jpg PATTERN WxH [--sub 444|422|420|gray] [--quality N]
            [--restart N] [--scans one|separate] [--sof N]

PATTERN (see pattern_rgb):
  solid:RRGGBB            one colour
  split:RRGGBB:RRGGBB     left half / right half, boundary at x = W // 2
  grad                    smooth gradient (r along x, g along y, b fixed)

--quality 100 uses all-ones quantisation tables (near lossless); lower values
scale the Annex K example tables the way libjpeg does. Huffman tables are
built from the symbol counts of the picture (code lengths <= 16, no all-ones
code). --scans separate writes one non-interleaved scan per component.
--sof N writes only SOI, DQT, SOF<N> and EOI (a header for the "unsupported
SOF type" error tests); N=0 with --sof writes nothing useful and is refused.
"""
import heapq
import math
import sys

ZIGZAG = [0] * 64  # zigzag index -> natural index, computed (not a copied table)


def _zigzag():
    k = 0
    for s in range(15):
        cells = [(y, s - y) for y in range(8) if 0 <= s - y < 8]
        if s % 2 == 0:
            cells.reverse()  # even diagonals run bottom-left to top-right
        for (y, x) in cells:
            ZIGZAG[k] = y * 8 + x
            k += 1


_zigzag()

STD_LUM = [16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55,
           14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62,
           18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92,
           49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99]
STD_CHR = [17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99,
           24, 26, 56, 99, 99, 99, 99, 99, 47, 66, 99, 99, 99, 99, 99, 99] + [99] * 32


def qtable(std, quality):
    if quality >= 100:
        return [1] * 64
    s = 5000 // quality if quality < 50 else 200 - 2 * quality
    return [max(1, min(255, (v * s + 50) // 100)) for v in std]


def pattern_rgb(pattern, w, h):
    """List of h rows of w (r, g, b) tuples."""
    parts = pattern.split(":")
    if parts[0] == "solid" and len(parts) == 2:
        c = _hex(parts[1])
        return [[c] * w for _ in range(h)]
    if parts[0] == "split" and len(parts) == 3:
        a, b = _hex(parts[1]), _hex(parts[2])
        return [[a] * (w // 2) + [b] * (w - w // 2) for _ in range(h)]
    if parts[0] == "grad" and len(parts) == 1:
        return [[(round(x * 255 / max(1, w - 1)), round(y * 255 / max(1, h - 1)), 96)
                 for x in range(w)] for y in range(h)]
    raise SystemExit("encode.py: bad pattern %r" % pattern)


def _hex(s):
    if len(s) != 6:
        raise SystemExit("encode.py: colour must be RRGGBB, got %r" % s)
    return (int(s[0:2], 16), int(s[2:4], 16), int(s[4:6], 16))


def to_ycc(r, g, b):
    return (0.299 * r + 0.587 * g + 0.114 * b,
            -0.168736 * r - 0.331264 * g + 0.5 * b + 128,
            0.5 * r - 0.418688 * g - 0.081312 * b + 128)


_C = [[(math.sqrt(0.5) if u == 0 else 1.0) * math.cos((2 * x + 1) * u * math.pi / 16)
       for x in range(8)] for u in range(8)]


def fdct_quant(block, q):
    """block: 64 samples (natural order, 0..255). Returns 64 quantised ints
    in zigzag order."""
    s = [v - 128.0 for v in block]
    tmp = [[sum(s[y * 8 + x] * _C[u][x] for x in range(8)) for u in range(8)]
           for y in range(8)]  # tmp[y][u]
    out = [0] * 64
    for k in range(64):
        n = ZIGZAG[k]
        v, u = divmod(n, 8)
        f = 0.25 * sum(tmp[y][u] * _C[v][y] for y in range(8))
        out[k] = int(round(f / q[n]))
    return out


def _category(v):
    v = abs(v)
    n = 0
    while v:
        n += 1
        v >>= 1
    return n


def _bits_of(v, n):
    return v if v >= 0 else v + (1 << n) - 1


def block_symbols(zz, pred):
    """Returns (dc_symbol, dc_bits, ac list of (symbol, bits, nbits)), new pred."""
    diff = zz[0] - pred
    n = _category(diff)
    dc = (n, _bits_of(diff, n), n)
    ac = []
    run = 0
    last = max([k for k in range(1, 64) if zz[k]] or [0])
    for k in range(1, last + 1):
        v = zz[k]
        if v == 0:
            run += 1
            continue
        while run > 15:
            ac.append((0xF0, 0, 0))
            run -= 16
        n = _category(v)
        ac.append(((run << 4) | n, _bits_of(v, n), n))
        run = 0
    if last < 63:
        ac.append((0x00, 0, 0))
    return dc, ac, zz[0]


def huff_lengths(freq):
    """freq: dict symbol -> count. Returns dict symbol -> code length, with a
    pseudo symbol (256) reserving the all-ones code; lengths <= 16."""
    freq = dict(freq)
    freq[256] = 0
    heap = [(f, i, [s]) for i, (s, f) in enumerate(sorted(freq.items()))]
    heapq.heapify(heap)
    length = {s: 0 for s in freq}
    if len(heap) == 1:
        length[heap[0][2][0]] = 1
    cnt = len(heap)
    while len(heap) > 1:
        f1, _, a = heapq.heappop(heap)
        f2, _, b = heapq.heappop(heap)
        for s in a + b:
            length[s] += 1
        cnt += 1
        heapq.heappush(heap, (f1 + f2, cnt, a + b))
    if max(length.values()) > 16:
        raise SystemExit("encode.py: Huffman code longer than 16 bits; use a smaller picture")
    return length


def huff_table(freq):
    """Returns (counts[16], symbols in canonical order, code dict)."""
    length = huff_lengths(freq)
    order = sorted(length, key=lambda s: (length[s], s == 256, s))
    codes, code, prev = {}, 0, 0
    for s in order:
        code <<= length[s] - prev
        prev = length[s]
        codes[s] = (code, length[s])
        code += 1
    order = [s for s in order if s != 256]
    del codes[256]
    counts = [0] * 16
    for s in order:
        counts[length[s] - 1] += 1
    return counts, order, codes


class BitWriter:
    def __init__(self):
        self.out = bytearray()
        self.acc = 0
        self.n = 0

    def put(self, v, n):
        self.acc = (self.acc << n) | v
        self.n += n
        while self.n >= 8:
            self.n -= 8
            byte = (self.acc >> self.n) & 0xFF
            self.out.append(byte)
            if byte == 0xFF:
                self.out.append(0)
        self.acc &= (1 << self.n) - 1

    def flush(self):
        if self.n:
            self.put((1 << (8 - self.n)) - 1, 8 - self.n)


def seg(marker, body):
    return bytes([0xFF, marker]) + (len(body) + 2).to_bytes(2, "big") + body


def encode(pattern, w, h, sub="444", quality=100, restart=0, scans="one", sof=None):
    pix = pattern_rgb(pattern, w, h)
    if sub == "gray":
        samp = [(1, 1)]
    else:
        samp = {"444": [(1, 1)] * 3, "422": [(2, 1), (1, 1), (1, 1)],
                "420": [(2, 2), (1, 1), (1, 1)]}[sub]
    nc = len(samp)
    hmax = max(s[0] for s in samp)
    vmax = max(s[1] for s in samp)
    mcux = (w + 8 * hmax - 1) // (8 * hmax)
    mcuy = (h + 8 * vmax - 1) // (8 * vmax)
    qts = [qtable(STD_LUM, quality), qtable(STD_CHR, quality)]
    qsel = [0] + [1] * (nc - 1)

    head = bytearray(b"\xff\xd8")
    head += seg(0xE0, b"JFIF\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00")
    for t in range(1 if nc == 1 else 2):
        head += seg(0xDB, bytes([t]) + bytes(qts[t][ZIGZAG[k]] for k in range(64)))
    sof_body = bytes([8]) + h.to_bytes(2, "big") + w.to_bytes(2, "big") + bytes([nc])
    for c in range(nc):
        sof_body += bytes([c + 1, (samp[c][0] << 4) | samp[c][1], qsel[c]])
    if sof is not None:
        return bytes(head + seg(0xC0 + sof, sof_body) + b"\xff\xd9")
    head += seg(0xC0, sof_body)

    # component planes, padded to whole MCUs by edge replication, downsampled
    pw, ph = mcux * 8 * hmax, mcuy * 8 * vmax
    full = [[None] * pw for _ in range(ph)]
    for y in range(ph):
        row = pix[min(y, h - 1)]
        for x in range(pw):
            full[y][x] = to_ycc(*row[min(x, w - 1)])
    planes = []
    for c in range(nc):
        fx, fy = hmax // samp[c][0], vmax // samp[c][1]
        cw, ch = pw // fx, ph // fy
        planes.append([[sum(full[y * fy + j][x * fx + i][c] for j in range(fy) for i in range(fx))
                        / (fx * fy) for x in range(cw)] for y in range(ch)])

    def block(c, bx, by):
        p = planes[c]
        return fdct_quant([p[by * 8 + y][bx * 8 + x] for y in range(8) for x in range(8)],
                          qts[qsel[c]])

    # scan layouts: list of scans, each a list of units (restart counts units),
    # each unit a list of (component, bx, by)
    scan_list = []
    if nc == 1 or scans == "separate":
        for c in range(nc):
            nbw = ((w * samp[c][0] + hmax - 1) // hmax + 7) // 8
            nbh = ((h * samp[c][1] + vmax - 1) // vmax + 7) // 8
            scan_list.append(([c], [[(c, bx, by)] for by in range(nbh) for bx in range(nbw)]))
    else:
        units = []
        for my in range(mcuy):
            for mx in range(mcux):
                units.append([(c, mx * samp[c][0] + i, my * samp[c][1] + j)
                              for c in range(nc) for j in range(samp[c][1])
                              for i in range(samp[c][0])])
        scan_list.append((list(range(nc)), units))

    # symbols per scan (DC predictors reset at each restart)
    coded = []
    freq = [[{}, {}], [{}, {}]]  # [table][dc/ac]
    for comps, units in scan_list:
        syms = []
        pred = [0] * nc
        for ui, unit in enumerate(units):
            if restart and ui and ui % restart == 0:
                pred = [0] * nc
                syms.append(None)  # restart marker
            for (c, bx, by) in unit:
                dc, ac, pred[c] = block_symbols(block(c, bx, by), pred[c])
                t = qsel[c]
                freq[t][0][dc[0]] = freq[t][0].get(dc[0], 0) + 1
                for s in ac:
                    freq[t][1][s[0]] = freq[t][1].get(s[0], 0) + 1
                syms.append((t, dc, ac))
        coded.append((comps, syms))

    tabs = {}
    dht = bytearray()
    for t in range(1 if nc == 1 else 2):
        for k in range(2):
            counts, order, codes = huff_table(freq[t][k] or {0: 1})
            tabs[(t, k)] = codes
            dht += bytes([(k << 4) | t]) + bytes(counts) + bytes(order)
    head += seg(0xC4, bytes(dht))
    if restart:
        head += seg(0xDD, restart.to_bytes(2, "big"))

    out = bytearray(head)
    for comps, syms in coded:
        body = bytes([len(comps)])
        for c in comps:
            body += bytes([c + 1, (qsel[c] << 4) | qsel[c]])
        out += seg(0xDA, body + b"\x00\x3f\x00")
        bw = BitWriter()
        rst = 0
        for item in syms:
            if item is None:
                bw.flush()
                out += bw.out + bytes([0xFF, 0xD0 + rst])
                rst = (rst + 1) % 8
                bw = BitWriter()
                continue
            t, dc, ac = item
            code, n = tabs[(t, 0)][dc[0]]
            bw.put(code, n)
            bw.put(dc[1], dc[2])
            for s, v, nb in ac:
                code, n = tabs[(t, 1)][s]
                bw.put(code, n)
                bw.put(v, nb)
        bw.flush()
        out += bw.out
    out += b"\xff\xd9"
    return bytes(out)


def main(argv):
    args = argv[1:]
    opts = {"--sub": "444", "--quality": "100", "--restart": "0", "--scans": "one", "--sof": None}
    pos = []
    while args:
        a = args.pop(0)
        if a in opts:
            if not args:
                raise SystemExit("encode.py: %s needs a value" % a)
            opts[a] = args.pop(0)
        else:
            pos.append(a)
    if len(pos) != 3:
        raise SystemExit(__doc__)
    out, pattern, size = pos
    w, h = (int(v) for v in size.split("x"))
    sof = None if opts["--sof"] is None else int(opts["--sof"])
    if sof == 0:
        raise SystemExit("encode.py: --sof 0 is the normal encoder; leave --sof out")
    if opts["--sub"] not in ("444", "422", "420", "gray") or opts["--scans"] not in ("one", "separate"):
        raise SystemExit("encode.py: bad --sub or --scans")
    data = encode(pattern, w, h, opts["--sub"], int(opts["--quality"]),
                  int(opts["--restart"]), opts["--scans"], sof)
    with open(out, "wb") as f:
        f.write(data)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
