#!/bin/sh
# Self-test of presented-stills-compare.py on synthetic PNG stills.
set -u
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/presented-stills-compare.py
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT

python3 -B - "$tmp" <<'PY' || exit 1
import struct, sys, zlib
W, H = 480, 270
BLUE, RED, WHITE = (19, 41, 126), (196, 8, 29), (235, 235, 235)
HALF, THROUGH = (112, 24, 72), (239, 135, 135)
CBLUE, CRED, CGREY = (0, 24, 96), (160, 8, 8), (128, 128, 128)

def scene(name, base_bar, over_bar, base=BLUE, over=RED, bar=WHITE, through=None,
          dx=0, patch=None, stripe=None):
    x0, y0, x1, y1 = W // 4 + dx, H // 4, W * 3 // 4 + dx, H * 3 // 4
    rows = []
    for y in range(H):
        row = [base] * W
        row[base_bar:base_bar + 8] = [bar] * 8
        if y0 <= y < y1:
            under = row[x0:x1]
            row[x0:x1] = [through if through and p == bar else over for p in under]
            row[x0 + over_bar:x0 + over_bar + 8] = [bar] * 8
        if patch and 110 <= y < 130:
            row[200:230] = [patch] * 30
        if stripe:
            row[stripe:stripe + 4] = [(0, 0, 0)] * 4
        rows.append(bytes(v for p in row for v in p))
    write(name, rows)

def write(name, rows):
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    raw = b"".join(b"\0" + r for r in rows)
    with open("%s/%s.png" % (sys.argv[1], name), "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n"
                + chunk(b"IHDR", struct.pack(">IIBBBBB", len(rows[0]) // 3, len(rows), 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))

scene("a", 300, 50)
scene("b", 40, 180)
scene("edge-left", 40, 0)        # overlay bar at its left edge
scene("edge-right", 40, 232)     # and at its right edge
scene("straddle-left", 116, 50)  # base bar across the overlay's left edge
scene("straddle-right", 356, 50)
scene("both-left", 116, 0)       # both bars at one edge: cannot be told apart
scene("colour", 40, 180, over=(190, 8, 29))
scene("shifted", 40, 180, dx=6)
scene("patch", 40, 180, patch=(196, 60, 29))
scene("stripe", 40, 180, stripe=200)
scene("pm-a", 200, 30, over=HALF, through=THROUGH)
scene("pm-b", 116, 100, over=HALF, through=THROUGH)
scene("cam-a", 300, 50, base=CBLUE, over=CRED, bar=CGREY)
scene("cam-b", 40, 180, base=CBLUE, over=CRED, bar=CGREY)
write("black", [bytes(W * 3)] * H)
write("stripes", [bytes((0, 160, 0, 120, 120, 120)) * (W // 2)] * H)
write("small", [bytes(64 * 3)] * 36)
write("other-size", [bytes(320 * 3)] * 180)
PY

fails=0
# check NAME STATUS PATTERN ARGS...: the exit status, and a line matching PATTERN
check() {
    name=$1 want=$2 pattern=$3
    shift 3
    out=$(python3 -B "$tool" "$@" 2>&1)
    got=$?
    if [ "$got" = "$want" ] && printf '%s\n' "$out" | grep -q -- "$pattern"; then
        echo "ok: $name"
    else
        echo "FAIL: $name: exit $got (want $want), want line: $pattern"
        printf '%s\n' "$out"
        fails=$((fails + 1))
    fi
}

cd "$tmp" || exit 1
check "bars moved" 0 '^VERDICT: PASS$' a.png b.png
check "three stills, three lines per pair" 0 '^PASS region=edges pair=b.png:edge-left.png' a.png b.png edge-left.png
check "overlay bar at an edge" 0 '^VERDICT: PASS$' a.png edge-left.png edge-right.png
check "base bar across an edge" 0 '^VERDICT: PASS$' a.png straddle-left.png straddle-right.png
check "both bars at one edge (README limit)" 1 '^FAIL region=edges' a.png both-left.png
check "premultiplied, base bar seen through" 0 '^VERDICT: PASS$' pm-a.png pm-b.png
check "camera palette" 0 '^VERDICT: PASS$' cam-a.png cam-b.png
check "wrong overlay colour" 1 '^FAIL region=overlay' a.png colour.png
check "wrong colour within a wider tolerance" 0 '^VERDICT: PASS$' --tol-mean 10 a.png colour.png
check "opaque against premultiplied" 1 '^FAIL region=overlay' a.png pm-a.png
check "shifted overlay" 1 '^FAIL region=edges .*diff=6 ' a.png shifted.png
check "shift within a wider tolerance" 0 '^VERDICT: PASS$' --tol-edge 6 a.png shifted.png
check "patch in the overlay" 1 '^FAIL region=overlay' a.png patch.png
check "dark stripe is not a bar" 1 'scene is not visible: .*stripe' a.png stripe.png
check "black picture" 1 'scene is not visible' a.png black.png
check "striped capture" 1 'scene is not visible' a.png stripes.png
check "no scene in either" 1 '^VERDICT: FAIL$' black.png stripes.png
check "one still" 2 'two or more' a.png
check "missing file" 2 'absent.png' a.png absent.png
echo junk > junk.jpg
check "not a picture" 2 'junk.jpg' a.png junk.jpg
printf '\377\330junk' > cut.jpg
check "damaged JPEG" 2 'cut.jpg' a.png cut.jpg
# Damaged PNGs that the decoder does not reject with a ValueError.
python3 -B - <<'PY' || exit 1
import struct, zlib
def png(name, *chunks):
    with open(name, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + b"".join(
            struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
            for t, d in chunks))
def ihdr(w, h, ctype):
    return b"IHDR", struct.pack(">IIBBBBB", w, h, 8, ctype, 0, 0, 0)
png("short-ihdr.png", (b"IHDR", b"\0\0\0\1"), (b"IDAT", b""))
# palette indexes past the one-entry PLTE: rows come out short
png("palette.png", ihdr(200, 100, 3), (b"PLTE", b"\0\0\0"),
    (b"IDAT", zlib.compress((b"\0" + b"\5" * 200) * 100)), (b"IEND", b""))
png("no-rows.png", ihdr(200, 0, 2), (b"IDAT", zlib.compress(b"")), (b"IEND", b""))
PY
check "short IHDR" 2 'short-ihdr.png' a.png short-ihdr.png
check "palette index past PLTE" 2 'palette.png: damaged' palette.png palette.png
check "zero height" 2 'no-rows.png: damaged' a.png no-rows.png
check "sizes differ" 2 'differ in size' a.png other-size.png
check "too small" 1 'too small' small.png small.png
check "bad tolerance" 2 'not a tolerance' --tol-mean -1 a.png b.png

[ "$fails" = 0 ] && echo "PASS" || { echo "$fails test(s) failed"; exit 1; }
