#!/usr/bin/env python3
"""Independent reference decoder for Arm AFBC buffers (32 bpp, host only).

  afbc-decode.py FILE --width W --height H --format FMT --modifier MOD
                 [-o OUT.ppm] [--sample X,Y]... [--dump-headers]
                 [--subblock-order afbc|raster]

FMT is a DRM fourcc ("XR24") or a name ("XRGB8888"); MOD is hex ("0x...") or a
name such as afbc-16x16-sparse, afbc-32x8-ytr, afbc-16x16-sparse-usm.
Decodes headers (16 bytes), solid-colour and uncompressed subblocks, sparse and
non-sparse body placement.  Compressed (bit-packed) subblocks and unsupported
flags are refused: message on stderr, exit status 2.  Exit 0 = decoded,
1 = file or I/O error, 2 = refusal or usage error.  See afbc-decode-README.md.
Python 3 standard library only.
"""
import argparse
import struct
import sys

ARM_VENDOR = 0x08
BLOCK = {1: (16, 16), 2: (32, 8)}  # drm_fourcc.h AFBC_FORMAT_MOD_BLOCK_SIZE_*
BLOCK_NAMES = {1: "16x16", 2: "32x8", 3: "64x4", 4: "32x8_64x4"}
FLAGS = {  # name -> bit, drm_fourcc.h
    "ytr": 4, "split": 5, "sparse": 6, "cbr": 7, "tiled": 8,
    "sc": 9, "db": 10, "bch": 11, "usm": 12,
}
UNSUPPORTED = ("split", "tiled", "db", "bch")
SUB_PX = 4  # subblocks are 4x4 pixels (Mesa pan_afbc_subblock_size)
UNCOMP_SUB_BYTES = SUB_PX * SUB_PX * 4
# Subblock scan order inside a superblock: grid[row][col] = payload index.
# INFERRED (Arm AFBC specification as recalled, not in the fetched sources).
ORDER = {
    (16, 16): [[0, 1, 4, 5], [3, 2, 7, 6], [12, 13, 8, 9], [15, 14, 11, 10]],
    (32, 8): [[0, 1, 6, 7, 8, 9, 14, 15], [3, 2, 5, 4, 11, 10, 13, 12]],
}


class Refusal(Exception):
    pass


def fourcc(s):
    return struct.unpack("<I", s.encode("ascii"))[0]


# name -> (fourcc, letters MSB first); DRM names list the MSB component first
# of the little-endian 32-bit word.
FORMATS = {}
for _n, _c in (("XRGB8888", "XR24"), ("ARGB8888", "AR24"), ("XBGR8888", "XB24"),
               ("ABGR8888", "AB24"), ("BGRX8888", "BX24"), ("RGBX8888", "RX24"),
               ("BGRA8888", "BA24"), ("RGBA8888", "RA24")):
    FORMATS[_n] = (_c, _n[:4].lower())
    FORMATS[_c] = (_c, _n[:4].lower())


def parse_format(s):
    key = s if s in FORMATS else s.upper()
    if key not in FORMATS:
        raise Refusal("unsupported format %r (32 bpp only: %s)"
                      % (s, ", ".join(sorted(k for k in FORMATS if len(k) > 4))))
    return FORMATS[key][1]


def parse_modifier(s):
    t = s.strip().lower()
    if t.startswith("0x"):
        try:
            mod = int(t, 16)
        except ValueError:
            raise Refusal("bad hex modifier %r" % s)
    else:
        parts = t.split("-")
        if parts[0] != "afbc" or len(parts) < 2:
            raise Refusal("bad modifier name %r (want afbc-<size>[-flag]...)" % s)
        sizes = {v.lower(): k for k, v in BLOCK_NAMES.items()}
        sz = sizes.get(parts[1])
        if sz is None:
            raise Refusal("unknown superblock size %r in %r" % (parts[1], s))
        mod = (ARM_VENDOR << 56) | sz
        for f in parts[2:]:
            if f not in FLAGS:
                raise Refusal("unknown AFBC flag %r in %r" % (f, s))
            mod |= 1 << FLAGS[f]
    return mod


def check_modifier(mod):
    """Return (sbw, sbh, flags set); raise Refusal for anything unsupported."""
    if mod >> 56 != ARM_VENDOR:
        raise Refusal("modifier 0x%x is not an Arm modifier" % mod)
    if (mod >> 52) & 0xf != 0:
        raise Refusal("modifier 0x%x is not an AFBC modifier (type %d)"
                      % (mod, (mod >> 52) & 0xf))
    known = 0xf | sum(1 << b for b in FLAGS.values())
    if mod & 0x000fffffffffffff & ~known:
        raise Refusal("modifier 0x%x has unknown bits 0x%x"
                      % (mod, mod & 0x000fffffffffffff & ~known))
    size = mod & 0xf
    if size not in BLOCK:
        raise Refusal("superblock size %s is not supported (16x16 and 32x8 only)"
                      % BLOCK_NAMES.get(size, "code %d" % size))
    flags = {n for n, b in FLAGS.items() if mod >> b & 1}
    for f in UNSUPPORTED:
        if f in flags:
            raise Refusal("unsupported modifier flag %s" % f.upper())
    return BLOCK[size][0], BLOCK[size][1], flags


def subblock_sizes(hdr):
    """16 six-bit subblock sizes from header bytes 4..15 (Mesa
    pan_afbc_header_subblock_size: bit 32 of the first 64 bits onward)."""
    v = int.from_bytes(hdr[4:16], "little")
    return [(v >> (6 * i)) & 0x3f for i in range(16)]


def read_headers(data, w, h, sbw, sbh):
    nx, ny = -(-w // sbw), -(-h // sbh)
    if len(data) < nx * ny * 16:
        raise Refusal("buffer of %d bytes is smaller than the %d-byte header "
                      "area (%dx%d superblocks)" % (len(data), nx * ny * 16, nx, ny))
    out = []
    for i in range(nx * ny):
        hdr = data[i * 16:i * 16 + 16]
        sizes = subblock_sizes(hdr)
        if sizes[0] == 0:
            out.append({"i": i, "kind": "solid", "sizes": sizes, "hdr": hdr,
                        "color": tuple(hdr[8:12]), "offset": None})
        else:
            kind = "uncompressed" if all(s == 1 for s in sizes) else "compressed"
            out.append({"i": i, "kind": kind, "sizes": sizes, "hdr": hdr,
                        "offset": struct.unpack("<I", hdr[:4])[0]})
    return nx, ny, out


def check_placement(blocks, nx, sparse, data_len, hdr_bytes):
    payload = [b for b in blocks if b["offset"] is not None]
    for b in payload:
        if b["offset"] < hdr_bytes:
            raise Refusal("superblock %d: body offset %d points into the header "
                          "area (%d bytes)" % (b["i"], b["offset"], hdr_bytes))
    if sparse and payload:
        base = payload[0]["offset"] - payload[0]["i"] * 1024
        for b in payload:
            want = base + b["i"] * 1024
            if b["offset"] != want:
                raise Refusal("SPARSE placement violated: superblock %d offset "
                              "%d, expected %d (1024 bytes per superblock, in "
                              "header order)" % (b["i"], b["offset"], want))


def decode(data, w, h, letters, mod, order="afbc"):
    sbw, sbh, flags = check_modifier(mod)
    nx, ny, blocks = read_headers(data, w, h, sbw, sbh)
    check_placement(blocks, nx, "sparse" in flags, len(data), nx * ny * 16)
    grid = ORDER[(sbw, sbh)]
    if order == "raster":
        cols = sbw // SUB_PX
        grid = [[r * cols + c for c in range(cols)] for r in range(sbh // SUB_PX)]
    pos = {}
    for r, row in enumerate(grid):
        for c, idx in enumerate(row):
            pos[idx] = (c, r)
    # memory byte k holds letters[3-k]; collect channel byte positions
    mem = [letters[3 - k] for k in range(4)]
    ridx, gidx, bidx = mem.index("r"), mem.index("g"), mem.index("b")
    stride = nx * sbw
    pix = bytearray(stride * ny * sbh * 3)
    for b in blocks:
        if b["kind"] == "compressed":
            raise Refusal("superblock %d has compressed subblocks (sizes %s); "
                          "bit-packed decoding is not implemented"
                          % (b["i"], ",".join(map(str, b["sizes"]))))
        x0, y0 = (b["i"] % nx) * sbw, (b["i"] // nx) * sbh
        if b["kind"] == "solid":
            r, g, bl = b["color"][:3]  # logical r,g,b of the RGBA8888 field
            for y in range(sbh):
                o = ((y0 + y) * stride + x0) * 3
                pix[o:o + sbw * 3] = bytes((r, g, bl)) * sbw
            continue
        end = b["offset"] + 16 * UNCOMP_SUB_BYTES
        if end > len(data):
            raise Refusal("superblock %d payload [%d,%d) is past the end of the "
                          "%d-byte buffer" % (b["i"], b["offset"], end, len(data)))
        for s in range(16):
            sc, sr = pos[s]
            base = b["offset"] + s * UNCOMP_SUB_BYTES
            for py in range(SUB_PX):
                for px in range(SUB_PX):
                    p = data[base + (py * SUB_PX + px) * 4:][:4]
                    o = ((y0 + sr * SUB_PX + py) * stride + x0 + sc * SUB_PX + px) * 3
                    pix[o] = p[ridx]
                    pix[o + 1] = p[gidx]
                    pix[o + 2] = p[bidx]
    return stride, pix, blocks, nx, ny, sbw, sbh


def main(argv=None):
    ap = argparse.ArgumentParser(
        description="Decode an AFBC buffer (solid/uncompressed superblocks) on the host.")
    ap.add_argument("file")
    ap.add_argument("--width", type=int, required=True)
    ap.add_argument("--height", type=int, required=True)
    ap.add_argument("--format", required=True)
    ap.add_argument("--modifier", required=True)
    ap.add_argument("-o", "--output", help="write the pixels as a binary PPM")
    ap.add_argument("--sample", action="append", default=[], metavar="X,Y",
                    help="print the RGB at X,Y (repeatable)")
    ap.add_argument("--dump-headers", action="store_true")
    ap.add_argument("--subblock-order", choices=("afbc", "raster"), default="afbc")
    a = ap.parse_args(argv)
    if a.width <= 0 or a.height <= 0:
        ap.error("width and height must be positive")
    if not (a.output or a.sample or a.dump_headers):
        ap.error("nothing to do: give -o, --sample or --dump-headers")
    samples = []
    for s in a.sample:
        try:
            x, y = (int(v) for v in s.split(","))
        except ValueError:
            ap.error("bad --sample %r (want X,Y)" % s)
        if not (0 <= x < a.width and 0 <= y < a.height):
            ap.error("--sample %s is outside %dx%d" % (s, a.width, a.height))
        samples.append((x, y))
    try:
        with open(a.file, "rb") as f:
            data = f.read()
    except OSError as e:
        print("afbc-decode: %s" % e, file=sys.stderr)
        return 1
    try:
        letters = parse_format(a.format)
        mod = parse_modifier(a.modifier)
        sbw, sbh, flags = check_modifier(mod)
        if a.dump_headers:
            nx, ny, blocks = read_headers(data, a.width, a.height, sbw, sbh)
            for b in blocks:
                off = "-" if b["offset"] is None else str(b["offset"])
                extra = ("color=%02x%02x%02x%02x(rgba)" % b["color"]
                         if b["kind"] == "solid" else "")
                line = ("sb=%d x=%d y=%d body_offset=%s kind=%s sizes=%s %s"
                        % (b["i"], (b["i"] % nx) * sbw, (b["i"] // nx) * sbh, off,
                           b["kind"], ",".join(map(str, b["sizes"])), extra))
                print(line.rstrip())
        if a.output or samples:
            stride, pix = decode(data, a.width, a.height, letters, mod,
                                 a.subblock_order)[:2]
            for x, y in samples:
                o = (y * stride + x) * 3
                print("%d,%d: %d %d %d" % (x, y, pix[o], pix[o + 1], pix[o + 2]))
            if a.output:
                rows = b"".join(bytes(pix[y * stride * 3:(y * stride + a.width) * 3])
                                for y in range(a.height))
                with open(a.output, "wb") as f:
                    f.write(b"P6\n%d %d\n255\n" % (a.width, a.height) + rows)
    except Refusal as e:
        print("afbc-decode: refused: %s" % e, file=sys.stderr)
        return 2
    except OSError as e:
        print("afbc-decode: %s" % e, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
