#!/usr/bin/env python3
"""jpeg_decode: baseline JPEG decoder, Python 3 standard library only.

Decodes baseline (SOF0) Huffman-coded, 8-bit JPEG: grayscale or 3-component
(YCbCr, or RGB when an Adobe APP14 marker says transform 0), any sampling
factors from 1 to 2 (4:4:4, 4:2:2, 4:2:0, 4:4:0), interleaved or
non-interleaved scans, and restart intervals (DRI / RSTn). Progressive,
lossless, hierarchical and arithmetic-coded JPEG are rejected with a
ValueError that names the SOF type. Damaged or truncated files raise
ValueError too; nothing is guessed or padded.

Accuracy: float separable IDCT, rounded and clamped, then JFIF YCbCr->RGB;
chroma is upsampled by pixel replication. Good for colour-region checks,
not bit-exact with libjpeg.

API (matches the image structure of camera-check.py's decode_png, whose Img
takes (w, h, data)):

    decode_jpeg(raw: bytes) -> (width, height, data)
        data: bytes, 8-bit RGB, rows top to bottom, r,g,b,r,g,b,...
        so camera-check can do Img(*decode_jpeg(raw)).
    rows(width, height, data) -> list of rows of (r, g, b) tuples
    is_jpeg(raw) -> bool (starts with SOI)

CLI:

    jpeg_decode.py IN.jpg [OUT.ppm]
        prints "WIDTHxHEIGHT" and, with OUT, writes a binary PPM (P6).
        Exit 0 on success, 1 on a decode error, 2 on usage or I/O error.
"""
import math
import sys

# Natural-order index of the k-th coefficient in zigzag order.
ZIGZAG = (
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5,
    12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
)

SOF_NAMES = {
    0xC0: "SOF0 (baseline DCT, Huffman)",
    0xC1: "SOF1 (extended sequential DCT, Huffman)",
    0xC2: "SOF2 (progressive DCT, Huffman)",
    0xC3: "SOF3 (lossless, Huffman)",
    0xC5: "SOF5 (differential sequential DCT, Huffman)",
    0xC6: "SOF6 (differential progressive DCT, Huffman)",
    0xC7: "SOF7 (differential lossless, Huffman)",
    0xC9: "SOF9 (extended sequential DCT, arithmetic)",
    0xCA: "SOF10 (progressive DCT, arithmetic)",
    0xCB: "SOF11 (lossless, arithmetic)",
    0xCD: "SOF13 (differential sequential DCT, arithmetic)",
    0xCE: "SOF14 (differential progressive DCT, arithmetic)",
    0xCF: "SOF15 (differential lossless, arithmetic)",
}

# IDCT basis: _COS[x][u] = C(u)/2 * cos((2x+1) u pi / 16)
_COS = [[(math.sqrt(0.5) if u == 0 else 1.0) * 0.5 *
         math.cos((2 * x + 1) * u * math.pi / 16) for u in range(8)]
        for x in range(8)]
# per u: the 8 output weights, for the row/column passes
_COS_U = [[_COS[x][u] for x in range(8)] for u in range(8)]

_LUT_BITS = 9


def _clamp(v):
    return 0 if v < 0 else (255 if v > 255 else v)


class _Huff:
    """Canonical Huffman table with a 9-bit lookup and a slow path."""

    def __init__(self, counts, symbols):
        self.lut = [None] * (1 << _LUT_BITS)
        self.maxcode = [-1] * 18
        self.valptr = [0] * 17
        self.mincode = [0] * 17
        code = 0
        k = 0
        for length in range(1, 17):
            n = counts[length - 1]
            self.valptr[length] = k
            self.mincode[length] = code
            for _ in range(n):
                if code >= (1 << length):
                    raise ValueError("bad Huffman table (code overflow)")
                if length <= _LUT_BITS:
                    shift = _LUT_BITS - length
                    entry = (length, symbols[k])
                    base = code << shift
                    for j in range(1 << shift):
                        self.lut[base + j] = entry
                code += 1
                k += 1
            self.maxcode[length] = code - 1 if n else -1
            code <<= 1
        self.symbols = symbols


class _Bits:
    """MSB-first bit reader over one unstuffed entropy-coded segment."""

    __slots__ = ("data", "pos", "acc", "nbits", "total", "used")

    def __init__(self, data):
        self.data = data
        self.pos = 0
        self.acc = 0
        self.nbits = 0
        self.total = len(data) * 8
        self.used = 0

    def _fill(self, need):
        data, pos = self.data, self.pos
        acc, nbits = self.acc, self.nbits
        n = len(data)
        while nbits < need:
            # past the end: pad with 1-bits (as an encoder would); using them
            # is caught by the 'used' check
            acc = (acc << 8) | (data[pos] if pos < n else 0xFF)
            pos += 1
            nbits += 8
        self.pos, self.acc, self.nbits = pos, acc, nbits

    def get(self, n):
        if n == 0:
            return 0
        if self.nbits < n:
            self._fill(n)
        self.nbits -= n
        v = (self.acc >> self.nbits) & ((1 << n) - 1)
        self.acc &= (1 << self.nbits) - 1
        self.used += n
        if self.used > self.total:
            raise ValueError("truncated JPEG: entropy-coded data ended early")
        return v

    def huff(self, t):
        if self.nbits < 16:
            self._fill(16)
        peek = (self.acc >> (self.nbits - _LUT_BITS)) & ((1 << _LUT_BITS) - 1)
        e = t.lut[peek]
        if e is not None:
            length, sym = e
        else:
            code = peek
            length = _LUT_BITS
            while True:
                length += 1
                if length > 16:
                    raise ValueError("bad Huffman code in JPEG data")
                code = (self.acc >> (self.nbits - length)) & ((1 << length) - 1)
                if t.maxcode[length] >= code and t.maxcode[length] != -1:
                    sym = t.symbols[t.valptr[length] + code - t.mincode[length]]
                    break
        self.nbits -= length
        self.acc &= (1 << self.nbits) - 1
        self.used += length
        if self.used > self.total:
            raise ValueError("truncated JPEG: entropy-coded data ended early")
        return sym


def _extend(v, n):
    return v - (1 << n) + 1 if n and v < (1 << (n - 1)) else v


def _idct_block(coef, out, off, stride):
    """coef: 64 dequantised coefficients, natural order. Writes 8x8 clamped
    samples (level-shifted by +128) into list out at off with stride."""
    # DC-only fast path (flat block)
    if not any(coef[1:]):
        v = _clamp(int(round(coef[0] / 8.0 + 128)))
        row = [v] * 8
        for y in range(8):
            o = off + y * stride
            out[o:o + 8] = row
        return
    # columns: tmp[v_row][x] after transforming along u (horizontal)
    tmp = [None] * 8
    for v in range(8):
        base = v * 8
        r = [0.0] * 8
        for u in range(8):
            c = coef[base + u]
            if c:
                w = _COS_U[u]
                r = [r[x] + c * w[x] for x in range(8)]
        tmp[v] = r
    # rows: out[y][x] = sum_v COS[y][v] * tmp[v][x]
    for y in range(8):
        cy = _COS[y]
        o = off + y * stride
        acc = [128.0] * 8
        for v in range(8):
            k = cy[v]
            t = tmp[v]
            acc = [acc[x] + k * t[x] for x in range(8)]
        out[o:o + 8] = [_clamp(int(round(a))) for a in acc]


def _segments(raw, pos):
    """Split the entropy-coded data starting at pos into unstuffed segments
    at RSTn markers. Returns (segments, pos of the marker that ends the scan,
    list of RST numbers seen in order)."""
    segs, rsts = [], []
    cur = bytearray()
    n = len(raw)
    start = pos
    while True:
        i = raw.find(b"\xff", start)
        if i < 0:
            raise ValueError("truncated JPEG: scan data without an end marker")
        cur += raw[start:i]
        j = i + 1
        while j < n and raw[j] == 0xFF:  # fill bytes
            j += 1
        if j >= n:
            raise ValueError("truncated JPEG: scan data without an end marker")
        m = raw[j]
        if m == 0x00:
            cur.append(0xFF)
            start = j + 1
        elif 0xD0 <= m <= 0xD7:
            segs.append(bytes(cur))
            rsts.append(m - 0xD0)
            cur = bytearray()
            start = j + 1
        else:
            segs.append(bytes(cur))
            return segs, i, rsts


def is_jpeg(raw):
    return raw[:2] == b"\xff\xd8"


def decode_jpeg(raw):
    """Decode a baseline JPEG. Returns (width, height, RGB bytes)."""
    raw = bytes(raw)
    if not is_jpeg(raw):
        raise ValueError("not a JPEG (no SOI marker)")
    pos = 2
    n = len(raw)
    qt = [None] * 4
    dc_tabs = [None] * 4
    ac_tabs = [None] * 4
    frame = None
    restart = 0
    adobe_transform = None
    planes = None
    eoi = False

    def need(k):
        if pos + k > n:
            raise ValueError("truncated JPEG: marker segment runs past the end")

    while pos < n:
        if raw[pos] != 0xFF:
            raise ValueError("bad JPEG: expected a marker at byte %d" % pos)
        while pos < n and raw[pos] == 0xFF:
            pos += 1
        if pos >= n:
            break
        m = raw[pos]
        pos += 1
        if m == 0xD9:
            eoi = True
            break
        if m == 0xD8 or 0xD0 <= m <= 0xD7 or m == 0x01:
            continue  # standalone markers
        need(2)
        seglen = (raw[pos] << 8) | raw[pos + 1]
        if seglen < 2:
            raise ValueError("bad JPEG: marker 0x%02X with length %d" % (m, seglen))
        need(seglen)
        seg = raw[pos + 2:pos + seglen]
        pos += seglen

        if m == 0xDB:  # DQT
            i = 0
            while i < len(seg):
                pq, tq = seg[i] >> 4, seg[i] & 15
                if tq > 3:
                    raise ValueError("bad DQT table id %d" % tq)
                i += 1
                if pq == 0:
                    vals = list(seg[i:i + 64])
                    i += 64
                elif pq == 1:
                    vals = [(seg[i + 2 * k] << 8) | seg[i + 2 * k + 1]
                            for k in range(64) if i + 2 * k + 1 < len(seg)]
                    i += 128
                else:
                    raise ValueError("bad DQT precision %d" % pq)
                if len(vals) != 64:
                    raise ValueError("truncated DQT")
                q = [0] * 64
                for k in range(64):
                    q[ZIGZAG[k]] = vals[k]
                qt[tq] = q
        elif m == 0xC4:  # DHT
            i = 0
            while i < len(seg):
                if i + 17 > len(seg):
                    raise ValueError("truncated DHT")
                tc, th = seg[i] >> 4, seg[i] & 15
                counts = list(seg[i + 1:i + 17])
                total = sum(counts)
                i += 17
                syms = list(seg[i:i + total])
                if len(syms) != total:
                    raise ValueError("truncated DHT")
                i += total
                if tc > 1 or th > 3:
                    raise ValueError("bad DHT class/id %d/%d" % (tc, th))
                (dc_tabs if tc == 0 else ac_tabs)[th] = _Huff(counts, syms)
        elif m == 0xDD:  # DRI
            if len(seg) < 2:
                raise ValueError("truncated DRI")
            restart = (seg[0] << 8) | seg[1]
        elif m == 0xEE:  # APP14
            if seg[:5] == b"Adobe" and len(seg) >= 12:
                adobe_transform = seg[11]
        elif m in SOF_NAMES:
            if m != 0xC0:
                raise ValueError("unsupported JPEG type %s: only SOF0 (baseline "
                                 "Huffman) is decoded" % SOF_NAMES[m])
            if frame is not None:
                raise ValueError("bad JPEG: more than one SOF")
            if len(seg) < 6:
                raise ValueError("truncated SOF0")
            prec = seg[0]
            h = (seg[1] << 8) | seg[2]
            w = (seg[3] << 8) | seg[4]
            nc = seg[5]
            if prec != 8:
                raise ValueError("unsupported JPEG sample precision %d" % prec)
            if w == 0 or h == 0:
                raise ValueError("unsupported JPEG size %dx%d (DNL not handled)" % (w, h))
            if nc not in (1, 3):
                raise ValueError("unsupported JPEG with %d components" % nc)
            if len(seg) < 6 + 3 * nc:
                raise ValueError("truncated SOF0")
            comps = []
            for c in range(nc):
                cid, hv, tq = seg[6 + 3 * c:9 + 3 * c]
                hs, vs = hv >> 4, hv & 15
                if hs not in (1, 2) or vs not in (1, 2):
                    raise ValueError("unsupported JPEG sampling %dx%d" % (hs, vs))
                if tq > 3:
                    raise ValueError("bad JPEG quantisation table id %d" % tq)
                comps.append({"id": cid, "h": hs, "v": vs, "tq": tq})
            hmax = max(c["h"] for c in comps)
            vmax = max(c["v"] for c in comps)
            mcux = (w + 8 * hmax - 1) // (8 * hmax)
            mcuy = (h + 8 * vmax - 1) // (8 * vmax)
            for c in comps:
                c["bw"] = mcux * c["h"]  # blocks across, padded to MCUs
                c["bh"] = mcuy * c["v"]
                c["stride"] = c["bw"] * 8
                # blocks that hold image data (non-interleaved scan extent)
                c["nbw"] = ((w * c["h"] + hmax - 1) // hmax + 7) // 8
                c["nbh"] = ((h * c["v"] + vmax - 1) // vmax + 7) // 8
                c["done"] = False
            planes = [[0] * (c["stride"] * c["bh"] * 8) for c in comps]
            frame = (w, h, comps, hmax, vmax, mcux, mcuy)
        elif m == 0xDA:  # SOS
            if frame is None:
                raise ValueError("bad JPEG: SOS before SOF")
            w, h, comps, hmax, vmax, mcux, mcuy = frame
            ns = seg[0] if seg else 0
            if ns < 1 or len(seg) < 1 + 2 * ns + 3:
                raise ValueError("truncated SOS")
            sc = []
            for k in range(ns):
                cid, t = seg[1 + 2 * k], seg[2 + 2 * k]
                idx = [i for i, c in enumerate(comps) if c["id"] == cid]
                if not idx:
                    raise ValueError("SOS names unknown component %d" % cid)
                ci = idx[0]
                c = comps[ci]
                td, ta = t >> 4, t & 15
                if td > 3 or ta > 3 or dc_tabs[td] is None or ac_tabs[ta] is None:
                    raise ValueError("SOS uses an undefined Huffman table")
                if qt[c["tq"]] is None:
                    raise ValueError("JPEG uses an undefined quantisation table")
                sc.append((ci, dc_tabs[td], ac_tabs[ta], qt[c["tq"]]))
            ss, se, ahal = seg[1 + 2 * ns:4 + 2 * ns]
            if ss != 0 or se != 63 or ahal != 0:
                raise ValueError("bad baseline SOS spectral selection")
            segs, pos, rsts = _segments(raw, pos)
            _decode_scan(segs, rsts, sc, comps, planes, mcux, mcuy, restart)
            for ci, _, _, _ in sc:
                comps[ci]["done"] = True
        # every other marker (APPn, COM, DNL, ...) is skipped

    if frame is None:
        raise ValueError("truncated JPEG: no SOF0 frame header")
    w, h, comps, hmax, vmax, mcux, mcuy = frame
    if not all(c["done"] for c in comps):
        raise ValueError("truncated JPEG: missing scan data")
    if not eoi:
        raise ValueError("truncated JPEG: no EOI marker")
    return w, h, _to_rgb(w, h, comps, planes, hmax, vmax, adobe_transform)


def _decode_scan(segs, rsts, sc, comps, planes, mcux, mcuy, restart):
    if len(sc) == 1:
        ci = sc[0][0]
        c = comps[ci]
        units = [[(0, bx, by)] for by in range(c["nbh"]) for bx in range(c["nbw"])]
    else:
        units = []
        for my in range(mcuy):
            for mx in range(mcux):
                u = []
                for k, (ci, _, _, _) in enumerate(sc):
                    c = comps[ci]
                    for by in range(c["v"]):
                        for bx in range(c["h"]):
                            u.append((k, mx * c["h"] + bx, my * c["v"] + by))
                units.append(u)
    total = len(units)
    per = restart if restart else total
    nseg_need = (total + per - 1) // per
    if len(segs) < nseg_need:
        raise ValueError("truncated JPEG: %d restart intervals, %d expected"
                         % (len(segs), nseg_need))
    for k, r in enumerate(rsts[:nseg_need - 1]):
        if r != k % 8:
            raise ValueError("bad JPEG: RST%d where RST%d was expected" % (r, k % 8))
    coef = [0] * 64
    u_i = 0
    for s in range(nseg_need):
        bits = _Bits(segs[s])
        pred = [0] * len(sc)
        for _ in range(min(per, total - u_i)):
            for (k, bx, by) in units[u_i]:
                ci, dct, act, q = sc[k]
                # DC
                t = bits.huff(dct)
                if t > 11:
                    raise ValueError("bad JPEG DC magnitude %d" % t)
                diff = _extend(bits.get(t), t)
                pred[k] += diff
                for i in range(64):
                    coef[i] = 0
                coef[0] = pred[k] * q[0]
                # AC
                i = 1
                while i < 64:
                    rs = bits.huff(act)
                    r, sz = rs >> 4, rs & 15
                    if sz == 0:
                        if r == 15:
                            i += 16
                            continue
                        break  # EOB
                    i += r
                    if i > 63:
                        raise ValueError("bad JPEG AC run past the block end")
                    z = ZIGZAG[i]
                    coef[z] = _extend(bits.get(sz), sz) * q[z]
                    i += 1
                c = comps[ci]
                _idct_block(coef, planes[ci], by * 8 * c["stride"] + bx * 8, c["stride"])
            u_i += 1


def _to_rgb(w, h, comps, planes, hmax, vmax, adobe_transform):
    out = bytearray(w * h * 3)
    if len(comps) == 1:
        p, stride = planes[0], comps[0]["stride"]
        for y in range(h):
            row = p[y * stride:y * stride + w]
            o = y * w * 3
            out[o:o + 3 * w:3] = bytes(row)
            out[o + 1:o + 3 * w:3] = bytes(row)
            out[o + 2:o + 3 * w:3] = bytes(row)
        return bytes(out)
    xs = [[x * c["h"] // hmax for x in range(w)] for c in comps]
    rgb_direct = adobe_transform == 0 or [c["id"] for c in comps] == [82, 71, 66]
    if not rgb_direct:
        cr_r = [1.402 * (i - 128) for i in range(256)]
        cb_g = [-0.344136 * (i - 128) for i in range(256)]
        cr_g = [-0.714136 * (i - 128) for i in range(256)]
        cb_b = [1.772 * (i - 128) for i in range(256)]
        # clamp table for round(v) in [-512, 767]
        clamp = bytes(_clamp(i - 512) for i in range(1280))
    for y in range(h):
        srows = []
        for k, c in enumerate(comps):
            sy = y * c["v"] // vmax
            base = sy * c["stride"]
            p = planes[k]
            srows.append([p[base + sx] for sx in xs[k]])
        o = y * w * 3
        if rgb_direct:
            for k in range(3):
                out[o + k:o + 3 * w:3] = bytes(srows[k])
            continue
        Y, Cb, Cr = srows
        r = bytes(clamp[int(Y[x] + cr_r[Cr[x]] + 512.5)] for x in range(w))
        g = bytes(clamp[int(Y[x] + cb_g[Cb[x]] + cr_g[Cr[x]] + 512.5)] for x in range(w))
        b = bytes(clamp[int(Y[x] + cb_b[Cb[x]] + 512.5)] for x in range(w))
        out[o:o + 3 * w:3] = r
        out[o + 1:o + 3 * w:3] = g
        out[o + 2:o + 3 * w:3] = b
    return bytes(out)


def rows(w, h, data):
    """(w, h, data) -> list of h rows, each a list of w (r, g, b) tuples."""
    return [[tuple(data[(y * w + x) * 3:(y * w + x) * 3 + 3]) for x in range(w)]
            for y in range(h)]


def main(argv):
    if len(argv) not in (2, 3) or argv[1] in ("-h", "--help"):
        sys.stderr.write("usage: jpeg_decode.py IN.jpg [OUT.ppm]\n")
        return 2
    try:
        with open(argv[1], "rb") as f:
            raw = f.read()
    except OSError as e:
        sys.stderr.write("jpeg_decode: cannot read %s: %s\n" % (argv[1], e))
        return 2
    try:
        w, h, data = decode_jpeg(raw)
    except ValueError as e:
        sys.stderr.write("jpeg_decode: %s: %s\n" % (argv[1], e))
        return 1
    if len(argv) == 3:
        try:
            with open(argv[2], "wb") as f:
                f.write(b"P6\n%d %d\n255\n" % (w, h) + data)
        except OSError as e:
            sys.stderr.write("jpeg_decode: cannot write %s: %s\n" % (argv[2], e))
            return 2
    print("%dx%d" % (w, h))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
