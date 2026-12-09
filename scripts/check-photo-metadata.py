#!/usr/bin/env python3
"""check-photo-metadata.py - fail if a photo under docs/ carries identifying metadata.

Usage: python3 -I scripts/check-photo-metadata.py [PATH...]
       python3 -I scripts/check-photo-metadata.py --strip IN OUT
See scripts/check-photo-metadata-README.md.  Stdlib only.
"""
import os
import re
import struct
import sys

# (ifd, tag) -> name.  ifd: 'ifd0', 'exif', 'gps', 'any'
BAD_TAGS = {
    0x013B: "Artist",
    0x013C: "HostComputer",
    0x8298: "Copyright",
    0xA430: "CameraOwnerName",
    0xA431: "BodySerialNumber",
    0xA435: "LensSerialNumber",
    0xC62F: "CameraSerialNumber",
}
SUB_IFDS = {0x8769: "exif", 0x8825: "gps", 0xA005: "interop"}
# Maker-note serials: only found as text "Serial..." inside the maker note.
MAKER_RE = re.compile(rb"(?i)serial[ a-z]*[:=]?\s*[0-9a-z]{4,}")
XMP_RE = re.compile(
    r"(?is)<(?P<n>(?:[\w-]+:)?(?:BodySerialNumber|LensSerialNumber|SerialNumber|"
    r"CameraSerialNumber|CameraOwnerName|HostComputer|creator|rights|Artist|Copyright|"
    r"GPS\w+|Owner\w*))\b[^>]*>(?P<v>.*?)</")
XMP_ATTR_RE = re.compile(
    r"(?i)\b((?:[\w-]+:)?(?:BodySerialNumber|LensSerialNumber|SerialNumber|"
    r"CameraSerialNumber|CameraOwnerName|HostComputer|Artist|Copyright|GPS\w+))\s*=\s*\"([^\"]+)\"")
COM_RE = re.compile(r"(?i)serial|s/n\b|hostname|host name|gps|\b\d{1,3}(\.\d{1,3}){3}\b|/dev/|artist|copyright|owner")
PNG_BAD_KEYS = re.compile(r"(?i)^(author|copyright|serial.*|host.*|owner.*|gps.*|artist)$")


def parse_tiff(b, found, where):
    if len(b) < 8 or b[:2] not in (b"II", b"MM"):
        return
    e = "<" if b[:2] == b"II" else ">"
    if struct.unpack(e + "H", b[2:4])[0] != 42:
        return
    seen = set()

    def ifd(off, kind):
        if off in seen or off + 2 > len(b):
            return
        seen.add(off)
        n = struct.unpack(e + "H", b[off:off + 2])[0]
        for i in range(n):
            p = off + 2 + 12 * i
            if p + 12 > len(b):
                return
            tag, typ, cnt, val = struct.unpack(e + "HHII", b[p:p + 12])
            if tag in SUB_IFDS:
                ifd(val, SUB_IFDS[tag])
                continue
            if kind == "gps":
                found.append((where, "GPS tag 0x%04X" % tag))
            elif tag in BAD_TAGS:
                found.append((where, BAD_TAGS[tag]))
            elif tag == 0x927C and kind == "exif":
                size = {1: 1, 2: 1, 7: 1}.get(typ, 1) * cnt
                o = val if size > 4 else p + 8
                mn = b[o:o + size]
                m = MAKER_RE.search(mn)
                if m:
                    found.append((where, "MakerNote serial"))
        # next-IFD pointer not followed (thumbnail IFD1 holds no identity tags)

    ifd(struct.unpack(e + "I", b[4:8])[0], "ifd0")


def parse_xmp(b, found, where):
    t = b.decode("utf-8", "replace")
    for m in XMP_RE.finditer(t):
        name = m.group("n")
        if m.group("v").strip() or name.lower().split(":")[-1].startswith("gps"):
            found.append((where, "XMP " + name))
    for m in XMP_ATTR_RE.finditer(t):
        found.append((where, "XMP " + m.group(1)))


def jpeg_segments(data):
    """Yield (marker, start, end, payload_start) for segments before SOS."""
    if data[:2] != b"\xff\xd8":
        raise ValueError("not a JPEG")
    i = 2
    while i + 4 <= len(data):
        if data[i] != 0xFF:
            raise ValueError("bad marker at %d" % i)
        m = data[i + 1]
        if m == 0xFF:
            i += 1
            continue
        if m in (0x01,) or 0xD0 <= m <= 0xD8:
            i += 2
            continue
        if m == 0xD9:
            return
        ln = struct.unpack(">H", data[i + 2:i + 4])[0]
        yield m, i, i + 2 + ln, i + 4
        if m == 0xDA:
            return
        i += 2 + ln


def scan_jpeg(data, found):
    for m, s, e, ps in jpeg_segments(data):
        pl = data[ps:e]
        if m == 0xE1 and pl.startswith(b"Exif\0\0"):
            parse_tiff(pl[6:], found, "EXIF")
        elif m == 0xE1 and pl.startswith(b"http://ns.adobe.com/xap/1.0/\0"):
            parse_xmp(pl[29:], found, "XMP")
        elif m == 0xFE:
            t = pl.decode("latin-1")
            if COM_RE.search(t):
                found.append(("COM", "comment: " + t.strip()[:40]))


def png_chunks(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    i = 8
    while i + 12 <= len(data):
        ln, typ = struct.unpack(">I4s", data[i:i + 8])
        yield typ, i, i + 12 + ln, data[i + 8:i + 8 + ln]
        i += 12 + ln


def scan_png(data, found):
    for typ, s, e, pl in png_chunks(data):
        if typ == b"eXIf":
            parse_tiff(pl, found, "EXIF")
        elif typ in (b"tEXt", b"iTXt", b"zTXt"):
            key = pl.split(b"\0", 1)[0].decode("latin-1")
            if key == "XML:com.adobe.xmp" and typ == b"iTXt":
                parse_xmp(pl, found, "XMP")
            elif PNG_BAD_KEYS.match(key):
                found.append((typ.decode(), "text key " + key))


def scan_file(path):
    with open(path, "rb") as f:
        data = f.read()
    found = []
    try:
        if data[:2] == b"\xff\xd8":
            scan_jpeg(data, found)
        else:
            scan_png(data, found)
    except (ValueError, struct.error) as ex:
        found.append(("FORMAT", "unparsable: %s" % ex))
    return found


def strip_bytes(data):
    if data[:2] == b"\xff\xd8":
        out = [data[:2]]
        last = 2
        for m, s, e, ps in jpeg_segments(data):
            if m == 0xDA:
                break
            keep = not (0xE1 <= m <= 0xEF or m == 0xFE)
            # keep APP0 (JFIF) and APP14 (Adobe colour transform): not identifying
            if m in (0xE0, 0xEE):
                keep = True
            if keep:
                out.append(data[s:e])
            last = e
        out.append(data[last:])
        return b"".join(out)
    out = [data[:8]]
    for typ, s, e, pl in png_chunks(data):
        if typ in (b"eXIf", b"tEXt", b"iTXt", b"zTXt"):
            continue
        out.append(data[s:e])
    return b"".join(out)


def collect(paths):
    files = []
    for p in paths:
        if os.path.isdir(p):
            for r, ds, fs in os.walk(p):
                ds.sort()
                for f in sorted(fs):
                    if f.lower().endswith((".jpg", ".jpeg", ".png")):
                        files.append(os.path.join(r, f))
        elif os.path.isfile(p):
            files.append(p)
        else:
            print("check-photo-metadata: no such path: %s" % p, file=sys.stderr)
            sys.exit(2)
    return files


def main(argv):
    if argv and argv[0] == "--strip":
        if len(argv) != 3:
            print("usage: --strip IN OUT", file=sys.stderr)
            return 2
        if os.path.abspath(argv[1]) == os.path.abspath(argv[2]):
            print("--strip: IN and OUT must differ", file=sys.stderr)
            return 2
        with open(argv[1], "rb") as f:
            data = f.read()
        try:
            res = strip_bytes(data)
        except (ValueError, struct.error) as ex:
            print("--strip: %s: %s" % (argv[1], ex), file=sys.stderr)
            return 2
        with open(argv[2], "wb") as f:
            f.write(res)
        return 0
    paths = argv or ["docs"]
    files = collect(paths)
    bad = 0
    for f in files:
        for where, what in scan_file(f):
            print("%s: %s: %s" % (f, where, what))
            bad += 1
    if bad:
        print("check-photo-metadata: FAIL (%d finding(s)); clean with --strip" % bad)
        return 1
    print("check-photo-metadata: OK (%d image(s))" % len(files))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
