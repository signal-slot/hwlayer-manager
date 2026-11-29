#!/usr/bin/env bash
# Offline test of ltdc-nv12-colour-expect.py on synthetic frames. No board.
set -u
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/ltdc-nv12-colour-expect.py
tmp=$(mktemp -d "${TMPDIR:-/tmp}/nv12expect.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

# Synthetic frames: a 640x480 plane at 100,50 in a 1000x600 frame, each
# quadrant painted with the expected colour of the NV12 quadrants for one
# combination (an independent copy of the model; PPM and PNG).
python3 - "$tmp" <<'PY'
import struct, sys, zlib
out = sys.argv[1]
C = {("bt601", "limited"): (0x02040199, 0x006400D0),
     ("bt601", "full"): (0x01C60167, 0x005800B7),
     ("bt709", "limited"): (0x021D01CB, 0x00370089),
     ("bt709", "full"): (0x01DB0193, 0x00300078)}
def yuv(r, g, b):
    return (((66*r + 129*g + 25*b + 128) >> 8) + 16,
            ((-38*r - 74*g + 112*b + 128) >> 8) + 128,
            ((112*r - 94*g - 18*b + 128) >> 8) + 128)
def rgb(y, cb, cr, k):
    w0, w1 = C[k]
    yy = (y - 16) * 255 / 219 if k[1] == "limited" else y
    v = [yy + (w0 & 0xffff) / 256 * (cr - 128),
         yy - ((w1 >> 16) / 256 * (cb - 128) + (w1 & 0xffff) / 256 * (cr - 128)),
         yy + (w0 >> 16) / 256 * (cb - 128)]
    return bytes(max(0, min(255, int(x + .5))) for x in v)
Q = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 255)]
W, H, PX, PY, PW, PH = 1000, 600, 100, 50, 640, 480
def png(path, rows):
    raw = b"".join(b"\x00" + r for r in rows)
    def ch(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + ch(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 2, 0, 0, 0))
                + ch(b"IDAT", zlib.compress(raw)) + ch(b"IEND", b""))
for k in C:
    cols = [rgb(*yuv(*q), k) for q in Q]
    rows = []
    for y in range(H):
        row = bytearray(b"\x10\x10\x10" * W)
        if PY <= y < PY + PH:
            for x in range(PX, PX + PW):
                qi = (1 if x >= PX + PW // 2 else 0) + (2 if y >= PY + PH // 2 else 0)
                row[x*3:x*3+3] = cols[qi]
        rows.append(bytes(row))
    n = "%s-%s" % k
    with open("%s/%s.ppm" % (out, n), "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (W, H) + b"".join(rows))
    png("%s/%s.png" % (out, n), rows)
    # flat frame for a discriminating colour (Y,Cb,Cr = 82,90,240)
    with open("%s/flat-%s.ppm" % (out, n), "wb") as f:
        f.write(b"P6\n40 40\n255\n" + rgb(82, 90, 240, k) * 1600)
PY
[ -f "$tmp/bt709-full.png" ] || { echo "FAIL frame generation"; exit 1; }

# table: the documented BT.601 limited red row of the csc note
t=$(python3 -I "$tool" table --pattern quadrants)
echo "$t" | grep -q "tl red .*82,90,240 .*255,1,0 " && ok "table matches documented 601-limited red" || bad "table red row"
echo "$t" | grep -q "bt709-limited" && ok "table lists four combos" || bad "table header"
python3 -I "$tool" table --yuv 144,54,34 | grep -q "0,254,0 " && ok "flat green" || bad "flat green"

for c in bt601-limited bt601-full bt709-limited bt709-full; do
  enc=${c%-*}
  rng=${c#*-}
  for ext in ppm png; do
    o=$(python3 -I "$tool" judge "$tmp/$c.$ext" --pattern quadrants --plane 100,50,640x480 2>&1)
    rc=$?
    if [ $rc -eq 0 ] && echo "$o" | grep -q "^VERDICT: best $enc $rng "; then
      ok "quadrants $c.$ext -> $enc $rng"
    else
      bad "quadrants $c.$ext"
      echo "$o"
    fi
  done
  o=$(python3 -I "$tool" judge "$tmp/flat-$c.ppm" --yuv 82,90,240 --region 5,5,30,30 2>&1)
  rc=$?
  if [ $rc -eq 0 ] && echo "$o" | grep -q "^VERDICT: best $enc $rng "; then
    ok "flat $c -> $enc $rng"
  else
    bad "flat $c"
    echo "$o"
  fi
done

# no match: a red frame judged as white
python3 -I "$tool" judge "$tmp/flat-bt601-full.ppm" --yuv 235,128,128 --region 0,0,10,10 --tolerance 3 >/dev/null 2>&1
[ $? -eq 1 ] && ok "no match -> exit 1" || bad "no-match exit"
# tie: white does not separate the encodings
o=$(python3 -I "$tool" judge "$tmp/bt601-limited.ppm" --yuv 235,128,128 --region 600,400,20,20 2>&1)
echo "$o" | grep -q "^TIE" && ok "white reports a tie" || bad "white tie"
# input errors
python3 -I "$tool" judge "$tmp/nope.ppm" --yuv 1,2,3 --region 0,0,1,1 >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing file -> exit 2" || bad "missing file exit"
python3 -I "$tool" judge "$tmp/bt601-full.ppm" --yuv 1,2,3 --region 990,590,50,50 >/dev/null 2>&1
[ $? -eq 2 ] && ok "region outside -> exit 2" || bad "region exit"

if [ $fail -eq 0 ]; then echo "ALL PASS"; else echo "FAILED"; exit 1; fi
