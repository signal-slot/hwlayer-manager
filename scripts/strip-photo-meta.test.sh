#!/bin/sh
# Test for strip-photo-meta.py. Needs only python3 and sh.
set -u
here=$(cd "$(dirname "$0")" && pwd)
S="$here/strip-photo-meta.py"
T=$(mktemp -d "${TMPDIR:-.}/stripmeta.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

python3 -I -c '
import struct, zlib, sys
t = sys.argv[1]
def seg(m, p): return b"\xff" + bytes([m]) + struct.pack(">H", len(p) + 2) + p
tail = b"\xff\xda\x00\x04\x01\x02\x11\x22\x33\xff\xd9"
j = (b"\xff\xd8" + seg(0xE0, b"JFIF\0\1\1\0\0\1\0\1\0\0")
     + seg(0xE1, b"Exif\0\0FAKESERIAL") + seg(0xFE, b"FAKESERIAL comment")
     + seg(0xDB, b"\0" + bytes(64)) + tail)
open(t + "/a.jpg", "wb").write(j)
open(t + "/jtail.bin", "wb").write(tail)
def ch(ty, d): return struct.pack(">I", len(d)) + ty + d + struct.pack(">I", zlib.crc32(ty + d))
idat = ch(b"IDAT", zlib.compress(b"\0\xff\x00\x00"))
p = (b"\x89PNG\r\n\x1a\n" + ch(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0))
     + ch(b"tEXt", b"Serial\0FAKESERIAL") + ch(b"tIME", bytes(7)) + idat + ch(b"IEND", b""))
open(t + "/a.png", "wb").write(p)
open(t + "/idat.bin", "wb").write(idat)
' "$T" || fail "fixtures"
echo "not an image" > "$T/a.txt"

run() { python3 -I "$S" "$@"; }

for f in a.jpg a.png; do
  run --check "$T/$f" >/dev/null; [ $? -eq 1 ] || fail "--check $f should exit 1"
  out=$(run "$T/$f") || fail "strip $f"
  case $out in STRIPPED*removed) ;; *) fail "output: $out" ;; esac
  grep -q FAKESERIAL "$T/$f" && fail "serial left in $f"
  run --check "$T/$f" >/dev/null || fail "second --check $f"
done

python3 -I -c '
import sys
t = sys.argv[1]
j = open(t + "/a.jpg", "rb").read(); tail = open(t + "/jtail.bin", "rb").read()
assert j.endswith(tail) and b"JFIF" in j and b"\xff\xe1" not in j
p = open(t + "/a.png", "rb").read(); idat = open(t + "/idat.bin", "rb").read()
assert idat in p and b"tEXt" not in p and b"tIME" not in p
' "$T" || fail "image data changed"

run "$T/a.txt" >/dev/null 2>&1; [ $? -eq 2 ] || fail "non-image should exit 2"
run >/dev/null 2>&1; [ $? -eq 2 ] || fail "no args should exit 2"
echo "PASS strip-photo-meta"
