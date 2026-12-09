#!/bin/sh
# Self-test for check-photo-metadata.py: builds tiny JPEGs in $TMPDIR.
d=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d "${TMPDIR:-/tmp}/photometa.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
python3 -I - "$t" <<'PY' || exit 1
import struct, sys
t = sys.argv[1]
def seg(m, p): return b"\xff" + bytes([m]) + struct.pack(">H", len(p) + 2) + p
def tiff(entries, gps=None):
    # entries: (tag, ascii) in IFD0; gps: bool adds a GPS IFD; BE byte order
    ents = []; data = b""; n = len(entries) + (1 if gps else 0)
    base = 8 + 2 + 12 * n + 4
    for tag, s in entries:
        v = s.encode() + b"\0"
        ents.append(struct.pack(">HHII", tag, 2, len(v), base + len(data))); data += v
    if gps:
        gp = base + len(data)
        ents.append(struct.pack(">HHII", 0x8825, 4, 1, gp))
        data += struct.pack(">H", 1) + struct.pack(">HHII", 1, 2, 2, 0x4E000000) + b"\0\0\0\0"
    ents.sort(key=lambda e: struct.unpack(">H", e[:2])[0])
    return b"MM\0*" + struct.pack(">I", 8) + struct.pack(">H", n) + b"".join(ents) + b"\0\0\0\0" + data
def exifseg(**k): return seg(0xE1, b"Exif\0\0" + tiff(**k))
sof = seg(0xC0, b"\x08\x00\x01\x00\x01\x01\x01\x11\x00")
sos = seg(0xDA, b"\x01\x01\x00\x00\x3f\x00") + b"\x12\x34\xff\xd9"
def jpg(name, *segs):
    open(t + "/" + name, "wb").write(b"\xff\xd8" + seg(0xE0, b"JFIF\0\1\1\0\0\1\0\1\0\0") + b"".join(segs) + sof + sos)
jpg("clean.jpg")
jpg("clean-exif.jpg", exifseg(entries=[(0x010F, "Maker")]))
jpg("artist.jpg", exifseg(entries=[(0x013B, "Someone")]))
jpg("host.jpg", exifseg(entries=[(0x013C, "box")]))
jpg("copyright.jpg", exifseg(entries=[(0x8298, "c")]))
jpg("serial.jpg", exifseg(entries=[(0xC62F, "123")]))
jpg("gps.jpg", exifseg(entries=[], gps=True))
jpg("xmp.jpg", seg(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta><rdf:Description><exif:BodySerialNumber>99</exif:BodySerialNumber></rdf:Description></x:xmpmeta>"))
jpg("com-ok.jpg", seg(0xFE, b"hello"))
jpg("com-bad.jpg", seg(0xFE, b"Serial number 1234"))
PY
chk() { # name expect(0/1) [grep pattern]
    out=$(python3 -I "$d/check-photo-metadata.py" "$t/$1" 2>&1); rc=$?
    if [ "$rc" -ne "$2" ]; then echo "FAIL $1: rc=$rc want $2: $out"; fail=1; return; fi
    if [ -n "$3" ] && ! echo "$out" | grep -q "$3"; then echo "FAIL $1: no '$3' in: $out"; fail=1; return; fi
    echo "ok $1"
}
chk clean.jpg 0
chk clean-exif.jpg 0
chk com-ok.jpg 0
chk artist.jpg 1 Artist
chk host.jpg 1 HostComputer
chk copyright.jpg 1 Copyright
chk serial.jpg 1 CameraSerialNumber
chk gps.jpg 1 GPS
chk xmp.jpg 1 BodySerialNumber
chk com-bad.jpg 1 comment
# directory form and strip
python3 -I "$d/check-photo-metadata.py" "$t" >/dev/null 2>&1 && { echo "FAIL dir should fail"; fail=1; }
for f in artist gps xmp com-bad; do
    python3 -I "$d/check-photo-metadata.py" --strip "$t/$f.jpg" "$t/s-$f.jpg" || fail=1
    chk "s-$f.jpg" 0
    cmp -s "$t/s-$f.jpg" "$t/clean.jpg" || { echo "FAIL strip $f differs from clean"; fail=1; }
done
python3 -I "$d/check-photo-metadata.py" --strip "$t/clean.jpg" "$t/clean.jpg" 2>/dev/null && { echo "FAIL same path"; fail=1; }
# the repository wrapper passes
sh "$d/check-photo-metadata.sh" >/dev/null || { echo "FAIL repo check"; fail=1; }
[ "$fail" -eq 0 ] && echo "check-photo-metadata.test: PASS"
exit "$fail"
