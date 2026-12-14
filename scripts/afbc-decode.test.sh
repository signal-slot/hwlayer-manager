#!/bin/sh
# Host test for afbc-decode.py: builds small AFBC buffers by hand (16x16 and
# 32x8; solid, uncompressed, sparse and packed) and checks decoded pixels,
# header dumps, PPM output and the exit-2 refusals.
# Run: sh scripts/afbc-decode.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/afbc-decode.py
root=$(mktemp -d "${TMPDIR:-.}/afbcdec-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

# Buffer builder written from the documented layout, not from the tool:
# header = u32 body offset + sixteen 6-bit subblock sizes (bit 32 upward); a
# solid block has size[0] == 0 and r,g,b,a at bytes 8..11; an uncompressed
# subblock has size 1 and holds 16 raw pixels.
cat > "$root/mk.py" <<'P'
import struct, sys

ORD = {  # superblock -> grid[row][col] = payload index
    "16x16": [[0, 1, 4, 5], [3, 2, 7, 6], [12, 13, 8, 9], [15, 14, 11, 10]],
    "32x8": [[0, 1, 6, 7, 8, 9, 14, 15], [3, 2, 5, 4, 11, 10, 13, 12]],
}
DIM = {"16x16": (16, 16), "32x8": (32, 8)}

def pixel(x, y):  # test pattern, logical (r, g, b)
    return ((x * 7 + 3) & 255, (y * 11 + 5) & 255, (x * 3 + y * 5 + 9) & 255)

def xr24(p):  # XRGB8888: memory bytes B, G, R, X
    return bytes((p[2], p[1], p[0], 0xff))

def header(off, sizes):
    v = 0
    for i, s in enumerate(sizes):
        v |= s << (6 * i)
    return struct.pack("<I", off) + v.to_bytes(12, "little")

def build(sb, nx, ny, sparse, solid_every):
    sw, sh = DIM[sb]
    nblk = nx * ny
    body0 = (nblk * 16 + 127) // 128 * 128
    hdrs, body, off = [], b"", body0
    for i in range(nblk):
        bx, by = (i % nx) * sw, (i // nx) * sh
        if solid_every and i % solid_every == 0:
            h = bytearray(16)
            h[8:12] = bytes((10 + i, 20 + i, 30 + i, 255))
            hdrs.append(bytes(h))
            if sparse:  # every superblock keeps its 1024-byte slot
                body += bytes(1024)
                off += 1024
            continue
        pl = bytearray(1024)
        for r, row in enumerate(ORD[sb]):
            for c, idx in enumerate(row):
                for py in range(4):
                    for px in range(4):
                        o = idx * 64 + (py * 4 + px) * 4
                        pl[o:o + 4] = xr24(pixel(bx + c * 4 + px, by + r * 4 + py))
        hdrs.append(header(off, [1] * 16))
        body += bytes(pl)
        off += 1024
    return b"".join(hdrs).ljust(body0, b"\0") + body

def expect(sb, nx, ny, solid_every):
    sw, sh = DIM[sb]
    out = {}
    for y in range(ny * sh):
        for x in range(nx * sw):
            i = (y // sh) * nx + x // sw
            out[x, y] = ((10 + i, 20 + i, 30 + i)
                         if solid_every and i % solid_every == 0 else pixel(x, y))
    return out

if __name__ == "__main__":
    cmd, sb, nx, ny, sparse, solid_every, path = sys.argv[1:8]
    nx, ny, solid_every = int(nx), int(ny), int(solid_every)
    sparse = sparse == "1"
    if cmd == "build":
        open(path, "wb").write(build(sb, nx, ny, sparse, solid_every))
    elif cmd == "ppm":  # expected image
        e = expect(sb, nx, ny, solid_every)
        w, h = nx * DIM[sb][0], ny * DIM[sb][1]
        open(path, "wb").write(b"P6\n%d %d\n255\n" % (w, h) + b"".join(
            bytes(e[x, y]) for y in range(h) for x in range(w)))
P

# case NAME SB NX NY SPARSE SOLID_EVERY MODIFIER
run_case() {
    name=$1 sb=$2 nx=$3 ny=$4 sp=$5 sol=$6 mod=$7
    case $sb in 16x16) w=$((nx * 16)); h=$((ny * 16)) ;; *) w=$((nx * 32)); h=$((ny * 8)) ;; esac
    py "$root/mk.py" build $sb $nx $ny $sp $sol "$root/$name.afbc" || { bad "$name build"; return; }
    py "$root/mk.py" ppm $sb $nx $ny $sp $sol "$root/$name.want" || { bad "$name want"; return; }
    py "$tool" "$root/$name.afbc" --width $w --height $h --format XR24 \
        --modifier "$mod" -o "$root/$name.got" > "$root/$name.log" 2>&1
    rc=$?
    [ $rc -eq 0 ] || { bad "$name decode exit $rc"; cat "$root/$name.log"; return; }
    cmp -s "$root/$name.got" "$root/$name.want" && ok "$name pixels" || bad "$name pixels differ"
}

run_case u16 16x16 3 2 0 0 afbc-16x16
run_case u16-sparse 16x16 3 2 1 0 afbc-16x16-sparse
run_case u32 32x8 2 3 0 0 afbc-32x8
run_case u32-sparse-ytr 32x8 2 3 1 0 afbc-32x8-sparse-ytr
run_case s16 16x16 3 2 0 2 afbc-16x16-sc
run_case s16-sparse 16x16 3 2 1 2 afbc-16x16-sparse-sc
run_case s32 32x8 2 3 0 2 afbc-32x8-sc-usm
run_case s32-sparse 32x8 2 3 1 3 afbc-32x8-sparse-sc

# hex modifier == name: AFBC 16x16 | SPARSE = 0x0800000000000041
py "$tool" "$root/u16-sparse.afbc" --width 48 --height 32 --format XR24 \
    --modifier 0x0800000000000041 -o "$root/hex.ppm" 2>/dev/null
cmp -s "$root/hex.ppm" "$root/u16-sparse.want" && ok "hex modifier" || bad "hex modifier"

# --sample, with a format whose byte order differs (ABGR8888 swaps R and B)
py "$tool" "$root/u16.afbc" --width 48 --height 32 --format XR24 \
    --modifier afbc-16x16 --sample 5,6 --sample 47,31 > "$root/s.txt" 2>&1
want1="5,6: $(( (5*7+3)&255 )) $(( (6*11+5)&255 )) $(( (5*3+6*5+9)&255 ))"
grep -qx "$want1" "$root/s.txt" && ok "--sample" || { bad "--sample"; cat "$root/s.txt"; }
py "$tool" "$root/u16.afbc" --width 48 --height 32 --format ABGR8888 \
    --modifier afbc-16x16 --sample 5,6 > "$root/s2.txt" 2>&1
want2="5,6: $(( (5*3+6*5+9)&255 )) $(( (6*11+5)&255 )) $(( (5*7+3)&255 ))"
grep -qx "$want2" "$root/s2.txt" && ok "format channel order" || { bad "format channel order"; cat "$root/s2.txt"; }

# --dump-headers: one line per superblock, solid and uncompressed
py "$tool" "$root/s16.afbc" --width 48 --height 32 --format XR24 \
    --modifier afbc-16x16-sc --dump-headers > "$root/d.txt" 2>&1
[ "$(wc -l < "$root/d.txt")" -eq 6 ] && ok "dump has 6 lines" || { bad "dump line count"; cat "$root/d.txt"; }
grep -q '^sb=0 x=0 y=0 body_offset=- kind=solid sizes=0,.* color=0a141eff(rgba)$' "$root/d.txt" && ok "dump solid line" || { bad "dump solid line"; cat "$root/d.txt"; }
grep -q '^sb=1 x=16 y=0 body_offset=128 kind=uncompressed sizes=1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1$' "$root/d.txt" && ok "dump uncompressed line" || { bad "dump uncompressed line"; cat "$root/d.txt"; }

# refusals: exit 2 and a message on stderr
refuse() { # NAME EXPECTED-TEXT args...
    name=$1 text=$2; shift 2
    py "$tool" "$@" > "$root/r.out" 2> "$root/r.err"
    rc=$?
    if [ $rc -eq 2 ] && grep -q "$text" "$root/r.err"; then ok "refuse $name"; else bad "refuse $name (rc=$rc)"; cat "$root/r.err"; fi
}
common="--width 48 --height 32 --format XR24 -o $root/x.ppm"
# compressed subblock: patch superblock 0's first subblock size to 5
py - "$root/u16.afbc" "$root/comp.afbc" <<'P'
import sys
b = bytearray(open(sys.argv[1], "rb").read())
b[4] = (b[4] & ~0x3f) | 5
open(sys.argv[2], "wb").write(bytes(b))
P
refuse compressed "compressed subblocks" "$root/comp.afbc" $common --modifier afbc-16x16
refuse split "unsupported modifier flag SPLIT" "$root/u16.afbc" $common --modifier afbc-16x16-split
refuse tiled "unsupported modifier flag TILED" "$root/u16.afbc" $common --modifier afbc-16x16-tiled
refuse size64 "64x4" "$root/u16.afbc" $common --modifier afbc-64x4
refuse vendor "not an Arm modifier" "$root/u16.afbc" $common --modifier 0x0100000000000001
refuse format "unsupported format" "$root/u16.afbc" --width 48 --height 32 --format NV12 --modifier afbc-16x16 -o "$root/x.ppm"
# SPARSE violated: decode the packed-with-gaps buffer (u16 is packed, 1024-step
# offsets, so bump one offset) as sparse
py - "$root/u16-sparse.afbc" "$root/gap.afbc" <<'P'
import struct, sys
b = bytearray(open(sys.argv[1], "rb").read())
struct.pack_into("<I", b, 16 * 2, struct.unpack_from("<I", b, 16 * 2)[0] + 128)
open(sys.argv[2], "wb").write(bytes(b))
P
refuse sparse-gap "SPARSE placement violated" "$root/gap.afbc" $common --modifier afbc-16x16-sparse
head -c 40 "$root/u16.afbc" > "$root/short.afbc"
refuse short "smaller than" "$root/short.afbc" $common --modifier afbc-16x16
py "$tool" "$root/u16.afbc" --width 48 --height 32 --format XR24 --modifier afbc-16x16 > /dev/null 2>&1
[ $? -eq 2 ] && ok "no action is exit 2" || bad "no action"
py "$tool" "$root/nonexistent" --width 48 --height 32 --format XR24 --modifier afbc-16x16 --dump-headers > /dev/null 2>&1
[ $? -eq 1 ] && ok "missing file is exit 1" || bad "missing file"
# --dump-headers still works on a compressed buffer (no decode)
py "$tool" "$root/comp.afbc" --width 48 --height 32 --format XR24 --modifier afbc-16x16 --dump-headers 2>&1 | grep -q 'kind=compressed' && ok "dump shows compressed" || bad "dump compressed"

exit $fail
