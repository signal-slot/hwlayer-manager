#!/bin/sh
# Self-test for still-pattern-check.py; synthetic PNGs only.
set -u
here=$(cd "$(dirname "$0")" && pwd)
T=${TMPDIR:-/tmp}/spc.$$
mkdir -p "$T" && trap 'rm -rf "$T"' EXIT
P="python3 -I $here/still-pattern-check.py"
python3 -I - "$T" <<'PY'
import sys, zlib, struct, random, json
d = sys.argv[1]
def chunk(t, b): return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b))
def paeth(a, b, c):
    p = a + b - c; pa, pb, pc = abs(p-a), abs(p-b), abs(p-c)
    return a if pa <= pb and pa <= pc else (b if pb <= pc else c)
def png(path, w, h, px, bpp=3):
    ct = 2 if bpp == 3 else 6
    raw = bytearray(); prev = bytearray(w*bpp)
    for y in range(h):
        cur = bytearray()
        for x in range(w): cur += bytes(px(x, y))[:bpp].ljust(bpp, b"\xff")
        f = y % 5
        out = bytearray()
        for i in range(len(cur)):
            a = cur[i-bpp] if i >= bpp else 0
            b = prev[i]; c = prev[i-bpp] if i >= bpp else 0
            pr = [0, a, b, (a+b)//2, paeth(a, b, c)][f]
            out.append((cur[i]-pr) & 255)
        raw += bytes([f]) + out; prev = cur
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, ct, 0, 0, 0))
                           + chunk(b"IDAT", zlib.compress(bytes(raw))) + chunk(b"IEND", b""))
R, G, B, W = (255,0,0), (0,255,0), (0,0,255), (255,255,255)
def blocks(x, y): return [[R, G], [B, W]][y*2//80][x*2//160]
png(d+"/ok.png", 160, 80, blocks)
png(d+"/black.png", 160, 80, lambda x, y: (0,0,0))
rnd = random.Random(1)
png(d+"/garbage.png", 160, 80, lambda x, y: (rnd.randrange(256), rnd.randrange(256), rnd.randrange(256)))
png(d+"/big.png", 320, 160, lambda x, y: blocks(x//2, y//2), 4)   # RGBA, 2x size
# cursor: 20x30 magenta box at (50,12) on 160x80 dark grey
png(d+"/cur.png", 160, 80, lambda x, y: (255,0,255) if 50 <= x < 70 and 12 <= y < 42 else (30,30,30))
png(d+"/cur2x.png", 320, 160, lambda x, y: (255,0,255) if 100 <= x < 140 and 24 <= y < 84 else (30,30,30))
reg = lambda u: {"unit": u, "regions": [
 {"name": "tl", "rect": [0,0,.5,.5] if u == "frac" else [0,0,80,40], "expect": [255,0,0]},
 {"name": "tr", "rect": [.5,0,.5,.5] if u == "frac" else [80,0,80,40], "expect": [0,255,0]},
 {"name": "bl", "rect": [0,.5,.5,.5] if u == "frac" else [0,40,80,40], "expect": [0,0,255]},
 {"name": "br", "rect": [.5,.5,.5,.5] if u == "frac" else [80,40,80,40], "expect": [255,255,255]}]}
json.dump(reg("frac"), open(d+"/frac.json", "w")); json.dump(reg("px"), open(d+"/px.json", "w"))
PY
fail=0
t() { # name expected-exit grep-pattern cmd...
  n=$1; e=$2; g=$3; shift 3
  out=$("$@" 2>&1); rc=$?
  if [ "$rc" != "$e" ] || ! printf '%s\n' "$out" | grep -q -- "$g"; then
    echo "FAIL $n (rc=$rc)"; printf '%s\n' "$out"; fail=1; else echo "ok   $n"; fi
}
t pass        0 'VERDICT: PASS'            $P regions $T/ok.png $T/frac.json
t pass-lines  0 'PATTERN: PASS region=br'  $P regions $T/ok.png $T/frac.json
t black       1 'PATTERN: FAIL region=tl'  $P regions $T/black.png $T/frac.json
t garbage     1 'VERDICT: FAIL'            $P regions $T/garbage.png $T/frac.json
t garbage-sd  1 'PATTERN: FAIL'            $P regions $T/garbage.png $T/frac.json
t rgba-2x     0 'VERDICT: PASS'            $P regions $T/big.png $T/frac.json
t px-mode     0 'VERDICT: PASS'            $P regions $T/big.png $T/px.json --mode 160x80
t locate      0 'bbox=50,12,20,30 centroid=59.5,26.5 count=600' $P locate $T/cur.png --color 255,0,255
t box-pass    0 'LOCATE: PASS'             $P locate $T/cur.png --color '#ff00ff' --expect-box 52,12,20,30±3
t box-fail    1 'LOCATE: FAIL'             $P locate $T/cur.png --color 255,0,255 --expect-box 80,12,20,30±3
t box-mode    0 'bbox=50,12,20,30'         $P locate $T/cur2x.png --color 255,0,255 --mode 160x80 --expect-box 50,12,20,30±1
t no-match    1 'LOCATE: none'             $P locate $T/ok.png --color 255,0,255
t bad-file    2 'ERROR'                    $P regions $T/nope.png $T/frac.json
t bad-mode    2 'ERROR'                    $P locate $T/cur.png --color 1,2,3 --mode abc
[ $fail = 0 ] && echo "PASS" || { echo "FAILED"; exit 1; }
