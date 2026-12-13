#!/usr/bin/env python3
"""Read and check the .m3_shared section and m3_shared symbol of an R5F ELF.

Usage: python3 -I am62p-m3-shared-addr.py ELF [--carveout BASE:SIZE]
Prints: M3_SHARED addr 0x... size N section-align N
Exit: 0 ok, 1 check failed (message on stderr), 2 usage error.
See am62p-m3-shared-addr-README.md.
"""
import struct
import sys

ALIGN = 64 * 1024
SECTION = ".m3_shared"
SYMBOL = "m3_shared"
SHT_SYMTAB = 2


class Fail(Exception):
    pass


def usage(msg=None):
    if msg:
        sys.stderr.write("%s\n" % msg)
    sys.stderr.write("usage: %s ELF [--carveout BASE:SIZE]\n" % sys.argv[0])
    sys.exit(2)


def num(text):
    try:
        return int(text, 0)
    except ValueError:
        usage("bad number '%s'" % text)


def parse_args(argv):
    elf = None
    carve = None
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--carveout" or a.startswith("--carveout="):
            if a == "--carveout":
                i += 1
                if i >= len(argv):
                    usage("--carveout needs BASE:SIZE")
                val = argv[i]
            else:
                val = a.split("=", 1)[1]
            if val.count(":") != 1:
                usage("bad --carveout '%s' (want BASE:SIZE)" % val)
            b, s = val.split(":")
            carve = (num(b), num(s))
            if carve[1] <= 0 or carve[0] < 0:
                usage("--carveout size must be positive")
        elif a.startswith("-"):
            usage("unknown option '%s'" % a)
        elif elf is None:
            elf = a
        else:
            usage("more than one ELF")
        i += 1
    if elf is None:
        usage()
    return elf, carve


def cstr(blob, off):
    if off < 0 or off >= len(blob):
        raise Fail("string offset outside string table")
    end = blob.find(b"\0", off)
    if end < 0:
        raise Fail("unterminated string in string table")
    return blob[off:end].decode("latin-1")


def read_elf(data):
    """Return (sections, symbols); sections: list of dicts, symbols: (name, value, size, shndx)."""
    if len(data) < 52 or data[:4] != b"\x7fELF":
        raise Fail("not an ELF file")
    if data[4] != 1:
        raise Fail("not ELF32")
    if data[5] != 1:
        raise Fail("not little-endian")
    shoff, = struct.unpack_from("<I", data, 32)
    shentsize, shnum, shstrndx = struct.unpack_from("<HHH", data, 46)
    if shoff == 0 or shnum == 0:
        raise Fail("no section header table")
    if shentsize < 40:
        raise Fail("bad section header size")
    if shoff + shentsize * shnum > len(data):
        raise Fail("section header table outside file")
    secs = []
    for n in range(shnum):
        f = struct.unpack_from("<IIIIIIIIII", data, shoff + n * shentsize)
        secs.append(dict(name_off=f[0], type=f[1], flags=f[2], addr=f[3], off=f[4],
                         size=f[5], link=f[6], info=f[7], align=f[8], entsize=f[9]))
    if shstrndx >= shnum:
        raise Fail("bad section name table index")

    def body(s):
        if s["type"] == 8:  # NOBITS
            return b""
        if s["off"] + s["size"] > len(data):
            raise Fail("section data outside file")
        return data[s["off"]:s["off"] + s["size"]]

    shstr = body(secs[shstrndx])
    for s in secs:
        s["name"] = cstr(shstr, s["name_off"])
    syms = []
    for s in secs:
        if s["type"] != SHT_SYMTAB:
            continue
        if s["link"] >= shnum:
            raise Fail("symbol table has bad string table link")
        strs = body(secs[s["link"]])
        blob = body(s)
        ent = s["entsize"] or 16
        if ent < 16:
            raise Fail("bad symbol entry size")
        for o in range(0, len(blob) - ent + 1, ent):
            name, value, size, _info, _other, shndx = struct.unpack_from("<IIIBBH", blob, o)
            syms.append((cstr(strs, name), value, size, shndx))
    return secs, syms


def check(path, carve):
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except OSError as e:
        raise Fail("cannot read %s: %s" % (path, e.strerror))
    secs, syms = read_elf(data)
    found = [s for s in secs if s["name"] == SECTION]
    if not found:
        raise Fail("section %s missing" % SECTION)
    if len(found) > 1:
        raise Fail("section %s appears more than once" % SECTION)
    sec = found[0]
    if sec["size"] == 0:
        raise Fail("section %s is empty" % SECTION)
    cand = [x for x in syms if x[0] == SYMBOL]
    if not cand:
        raise Fail("symbol %s missing" % SYMBOL)
    if len(cand) > 1:
        raise Fail("symbol %s defined more than once" % SYMBOL)
    _n, value, _size, shndx = cand[0]
    if shndx >= len(secs) or secs[shndx]["name"] != SECTION:
        raise Fail("symbol %s is not in section %s" % (SYMBOL, SECTION))
    if not (sec["addr"] <= value < sec["addr"] + sec["size"]):
        raise Fail("symbol %s lies outside section %s" % (SYMBOL, SECTION))
    if value % ALIGN:
        raise Fail("symbol %s address 0x%x is not 64 KiB aligned" % (SYMBOL, value))
    if sec["addr"] % ALIGN:
        raise Fail("section %s address 0x%x is not 64 KiB aligned" % (SECTION, sec["addr"]))
    if sec["align"] == 0 or sec["align"] % ALIGN:
        raise Fail("section %s alignment %d is below 64 KiB" % (SECTION, sec["align"]))
    if carve is not None:
        base, size = carve
        if sec["addr"] < base or sec["addr"] + sec["size"] > base + size:
            raise Fail("section %s is outside the given carve-out" % SECTION)
    return value, sec["size"], sec["align"]


def main():
    path, carve = parse_args(sys.argv[1:])
    try:
        addr, size, align = check(path, carve)
    except Fail as e:
        sys.stderr.write("FAIL: %s\n" % e)
        return 1
    print("M3_SHARED addr 0x%x size %d section-align %d" % (addr, size, align))
    return 0


if __name__ == "__main__":
    sys.exit(main())
