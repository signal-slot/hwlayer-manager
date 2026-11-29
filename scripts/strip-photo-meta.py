#!/usr/bin/env python3
"""Strip EXIF/XMP/text metadata from JPEG and PNG files (standard library only).

Usage: python3 -I scripts/strip-photo-meta.py [--check] FILE...
Exit: 0 ok, 1 --check found metadata, 2 usage error / unknown format / truncated.
"""
import os
import struct
import sys
import tempfile

PNG_MAGIC = b"\x89PNG\r\n\x1a\n"
PNG_DROP = {b"tEXt", b"zTXt", b"iTXt", b"eXIf", b"tIME"}
JPEG_KEEP_APP = {0xE0, 0xEE}  # APP0 (JFIF), APP14 (Adobe)


class Bad(Exception):
    pass


def strip_jpeg(d):
    out = bytearray(d[:2])
    removed = 0
    i = 2
    n = len(d)
    while True:
        if i >= n:
            raise Bad("truncated JPEG (no SOS/EOI)")
        if d[i] != 0xFF:
            raise Bad("bad JPEG marker at offset %d" % i)
        j = i
        while j < n and d[j] == 0xFF:
            j += 1
        if j >= n:
            raise Bad("truncated JPEG")
        m = d[j]
        if m == 0xDA or m == 0xD9:  # SOS / EOI: copy the rest unchanged
            out += d[i:]
            return bytes(out), removed
        if m == 0x01 or 0xD0 <= m <= 0xD8:  # standalone markers
            out += d[i:j + 1]
            i = j + 1
            continue
        if j + 3 > n:
            raise Bad("truncated JPEG segment header")
        (ln,) = struct.unpack(">H", d[j + 1:j + 3])
        end = j + 1 + ln
        if ln < 2 or end > n:
            raise Bad("truncated JPEG segment")
        drop = m == 0xFE or (0xE1 <= m <= 0xEF and m not in JPEG_KEEP_APP)
        if drop:
            removed += 1
        else:
            out += d[i:end]
        i = end


def strip_png(d):
    out = bytearray(d[:8])
    removed = 0
    i = 8
    n = len(d)
    seen_iend = False
    while i < n:
        if i + 12 > n:
            raise Bad("truncated PNG chunk")
        (ln,) = struct.unpack(">I", d[i:i + 4])
        end = i + 12 + ln
        if end > n:
            raise Bad("truncated PNG chunk")
        typ = d[i + 4:i + 8]
        if typ in PNG_DROP:
            removed += 1
        else:
            out += d[i:end]
        if typ == b"IEND":
            seen_iend = True
        i = end
    if not seen_iend:
        raise Bad("truncated PNG (no IEND)")
    return bytes(out), removed


def process(d):
    if d[:2] == b"\xff\xd8":
        return strip_jpeg(d)
    if d[:8] == PNG_MAGIC:
        return strip_png(d)
    raise Bad("unknown format")


def main(argv):
    check = False
    files = []
    for a in argv:
        if a == "--check":
            check = True
        elif a.startswith("--"):
            sys.stderr.write("unknown option %s\n" % a)
            return 2
        else:
            files.append(a)
    if not files:
        sys.stderr.write("usage: strip-photo-meta.py [--check] FILE...\n")
        return 2
    rc = 0
    for f in files:
        try:
            with open(f, "rb") as fh:
                d = fh.read()
            new, n = process(d)
        except (Bad, OSError) as e:
            sys.stderr.write("ERROR %s: %s\n" % (f, e))
            return 2
        if n == 0:
            print("CLEAN %s" % f)
        elif check:
            print("HAS-META %s %d" % (f, n))
            rc = max(rc, 1)
        else:
            dirn = os.path.dirname(os.path.abspath(f))
            fd, tmp = tempfile.mkstemp(dir=dirn, prefix=".strip-")
            try:
                with os.fdopen(fd, "wb") as th:
                    th.write(new)
                os.chmod(tmp, os.stat(f).st_mode & 0o7777)
                os.replace(tmp, f)
            except BaseException:
                if os.path.exists(tmp):
                    os.unlink(tmp)
                raise
            print("STRIPPED %s %d removed" % (f, n))
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
