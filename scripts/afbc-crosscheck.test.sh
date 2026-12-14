#!/bin/sh
# Cross-check of the two AFBC implementations: the Rust encoder
# (afbc_probe --dump-buffer) against the Python reference decoder
# (scripts/afbc-decode.py). Every case is decoded and compared pixel by pixel
# with the documented quadrant pattern (top left red, top right green, bottom
# left blue, bottom right white; solid = magenta). One CROSSCHECK line per
# case, then a final verdict. Skips (exit 0, SKIP line) without cargo or
# python3. Run: sh scripts/afbc-crosscheck.test.sh
# See scripts/afbc-crosscheck-README.md.

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)
command -v python3 >/dev/null 2>&1 || { echo "SKIP: python3 missing"; exit 0; }
command -v cargo >/dev/null 2>&1 || { echo "SKIP: cargo missing"; exit 0; }
root=$(mktemp -d "${TMPDIR:-.}/afbc-crosscheck.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM

# Expected picture, written from the afbc_probe documentation (quadrant
# split rounded down to superblock boundaries, at least one superblock in),
# not from the encoder. Reads the case's JSON and the decoder's PPM.
cat > "$root/cmp.py" <<'P'
import json, sys
meta = json.load(open(sys.argv[1]))
raw = open(sys.argv[2], "rb").read()
w, h = meta["width"], meta["height"]
hdr = b"P6\n%d %d\n255\n" % (w, h)
if not raw.startswith(hdr) or len(raw) != len(hdr) + w * h * 3:
    print("bad PPM"); sys.exit(1)
pix = raw[len(hdr):]
bw, bh = {1: (16, 16), 2: (32, 8)}[int(meta["modifier"], 16) & 0xf]
sx = max(w // 2 // bw * bw, min(bw, w))
sy = max(h // 2 // bh * bh, min(bh, h))
quad = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 255)]
bad = 0
first = None
for y in range(h):
    for x in range(w):
        want = (255, 0, 255) if meta["pattern"] == "solid" else quad[(y >= sy) * 2 + (x >= sx)]
        o = (y * w + x) * 3
        if tuple(pix[o:o + 3]) != want:
            bad += 1
            if first is None:
                first = (x, y, tuple(pix[o:o + 3]), want)
if bad:
    print("%d of %d pixels differ, first at %d,%d got %s want %s" % ((bad, w * h) + first))
    sys.exit(1)
print("%dx%d %s %s split=%d,%d" % (w, h, meta["format"], meta["pattern"], sx, sy))
P

out=$root/dump
if ! cargo run -q --manifest-path "$repo/Cargo.toml" -p composition-drm --example afbc_probe -- --dump-buffer "$out" >"$root/dump.log" 2>"$root/build.log"; then
    cat "$root/build.log" "$root/dump.log"
    echo "CROSSCHECK-VERDICT FAIL: afbc_probe --dump-buffer failed"
    exit 1
fi
fail=0
n=0
for j in "$out"/*.json; do
    [ -e "$j" ] || break
    name=$(basename "$j" .json)
    n=$((n + 1))
    eval "$(python3 -I - "$j" <<'P'
import json, sys
m = json.load(open(sys.argv[1]))
print("w=%d h=%d fmt=%s mod=%s" % (m["width"], m["height"], m["format"], m["modifier"]))
P
)"
    if python3 -I "$here/afbc-decode.py" "$out/$name.afbc" --width "$w" --height "$h" \
        --format "$fmt" --modifier "$mod" -o "$root/$name.ppm" >"$root/$name.dec" 2>&1; then
        if info=$(python3 -I "$root/cmp.py" "$j" "$root/$name.ppm"); then
            echo "CROSSCHECK ok $name $info modifier=$mod"
        else
            echo "CROSSCHECK FAIL $name $info"
            fail=1
        fi
    else
        echo "CROSSCHECK FAIL $name decoder: $(cat "$root/$name.dec")"
        fail=1
    fi
done
[ "$n" -gt 0 ] || { echo "CROSSCHECK-VERDICT FAIL: no cases"; exit 1; }
if [ "$fail" -eq 0 ]; then
    echo "CROSSCHECK-VERDICT PASS: $n cases"
    exit 0
fi
echo "CROSSCHECK-VERDICT FAIL"
exit 1
