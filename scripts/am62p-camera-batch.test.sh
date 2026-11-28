#!/bin/sh
# Host test of scripts/am62p-camera-batch.sh with synthetic pictures made here
# (the scene drawing of am62p-scenes-camera.test.sh, written as PNG).
# Run: sh scripts/am62p-camera-batch.test.sh. Scratch under $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
batch=$here/am62p-camera-batch.sh
manifest=$here/am62p-photo-manifest.py
root=$(mktemp -d "${TMPDIR:-.}/am62p-camera-batch.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
W=1280
H=800
ck() {
    if [ "$2" = "$3" ]; then echo "ok: $1"; else echo "FAIL: $1 (got $2 want $3)"; fail=1; fi
}

cat > "$root/draw.py" <<'P'
import sys, zlib, struct
scene, w, h, mode, out = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4], sys.argv[5]
app = {2: (0, 0, 255), 3: (0, 255, 0), 4: (0, 255, 0)}.get(scene)
side = {1: "full", 2: "left", 3: "left"}.get(scene, "right")
red, bg = (255, 0, 0), app or (0, 0, 0)
if mode == "bad":
    if side == "full":
        red = (0, 255, 0)
    else:
        side = "right" if side == "left" else "left"
rw, rh, ry = w // 3, h // 2, h // 4
rx = w // 12 if side == "left" else w - w // 12 - rw
raw = b""
for y in range(h):
    if side == "full":
        row = bytes(red) * w
    elif ry <= y < ry + rh:
        row = bytes(bg) * rx + bytes(red) * rw + bytes(bg) * (w - rx - rw)
    else:
        row = bytes(bg) * w
    raw += b"\0" + row
def chunk(t, d):
    c = struct.pack(">I", len(d)) + t + d
    return c + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
png = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
       + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))
open(out, "wb").write(png)
P

mk() { # dir badscene (0 = none)
    mkdir -p "$1"
    for n in 1 2 3 4 5 6 7 8; do
        mode=good
        [ "$n" = "$2" ] && mode=bad
        python3 -I "$root/draw.py" "$n" "$W" "$H" "$mode" "$1/scene$n.png" || exit 2
    done
}
run() { # tag -> runs batch on $root/p$tag, out $root/o$tag
    sh "$batch" --photos "$root/p$1" --out "$root/o$1" --width $W --height $H --panel full --rotation 0 > "$root/l$1" 2>&1
}

# all pass
mk "$root/p1" 0
sum1=$(cat "$root"/p1/* | cksum)
run 1
ck "all pass exit" "$?" 0
ck "all pass lines" "$(grep -c '^CAMERA [1-8] PASS$' "$root/l1")" 8
ck "photos untouched" "$(cat "$root"/p1/* | cksum)" "$sum1"
ck "expect-1 written" "$([ -s "$root/o1/expect-1.json" ] && echo y)" y
python3 -I "$manifest" --photos "$root/p1" --verdicts "$root/o1/verdicts" \
    --link-prefix photos --require-pass > "$root/m1" 2>&1
ck "manifest accepts all pass" "$?" 0

# one wrong scene
mk "$root/p2" 5
run 2
ck "wrong scene exit" "$?" 1
ck "scene 5 FAIL" "$(grep -c '^CAMERA 5 FAIL$' "$root/l2")" 1
ck "others pass" "$(grep -c '^CAMERA [12346-8] PASS$' "$root/l2")" 7
python3 -I "$manifest" --photos "$root/p2" --verdicts "$root/o2/verdicts" \
    --link-prefix photos > "$root/m2" 2>&1
ck "manifest accepts verdicts" "$?" 0
ck "manifest records FAIL" "$(grep -c 'Scene 5: camera-check FAIL' "$root/m2")" 1

# missing photo
mk "$root/p3" 0
rm "$root/p3/scene3.png"
run 3
ck "missing exit" "$?" 1
ck "scene 3 MISSING" "$(grep -c '^CAMERA 3 MISSING$' "$root/l3")" 1
ck "no verdict for 3" "$([ -e "$root/o3/verdicts/scene3.txt" ] && echo y || echo n)" n

# usage error
sh "$batch" --photos "$root/p1" --out "$root/o4" > /dev/null 2>&1
ck "usage exit" "$?" 2

if [ "$fail" -eq 0 ]; then echo PASS; else echo FAIL; exit 1; fi
