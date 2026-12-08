#!/bin/sh
# Host test for scripts/jpeg_decode.py (standard-library baseline JPEG decoder).
# Run: sh scripts/jpeg_decode.test.sh
# Pictures are written at test time by testdata/jpeg-decode/encode.py (a tiny
# standard-library baseline encoder) into a mktemp directory and checked with
# testdata/jpeg-decode/check.py against the pattern they were made from.
# Needs no Pillow. Skips with exit 0 if python3 is missing.

here=$(cd "$(dirname "$0")" && pwd)
fx=$here/testdata/jpeg-decode
if ! command -v python3 >/dev/null 2>&1; then
    echo "SKIP: python3 not found"; exit 0
fi
root=$(mktemp -d "${TMPDIR:-/tmp}/jpeg-decode-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
enc() { python3 -I "$fx/encode.py" "$@" || { echo "FAIL: encode $*"; exit 2; }; }

# good NAME TOL PATTERN WxH [encode options...]: encode, decode, compare
good() {
    name=$1 tol=$2 pat=$3 size=$4; shift 4
    gray=
    case " $* " in *" gray "*) gray=--gray ;; esac
    enc "$root/$name.jpg" "$pat" "$size" "$@"
    if python3 -I "$fx/check.py" "$root/$name.jpg" "$pat" "$size" "$tol" $gray >"$root/out" 2>&1; then
        ok "$name: $(cat "$root/out")"
    else
        bad "$name: $(cat "$root/out")"
    fi
}

# reject NAME FILE PATTERN: decoder must exit 1 with PATTERN (grep -E) in stderr
reject() {
    python3 -I "$here/jpeg_decode.py" "$2" >"$root/out" 2>"$root/err"
    rc=$?
    if [ $rc -eq 1 ] && grep -Eq "$3" "$root/err"; then
        ok "$1: exit 1, $(cat "$root/err")"
    else
        bad "$1: exit $rc, want 1 and /$3/"; cat "$root/out" "$root/err"
    fi
}

# module imports without Pillow, under -I
if python3 -I -c 'import sys; sys.path.insert(0, sys.argv[1]); import jpeg_decode' "$here" 2>"$root/err"; then
    ok "import jpeg_decode under python3 -I"
else
    bad "import jpeg_decode"; cat "$root/err"
fi
if python3 -I -c 'import PIL' >/dev/null 2>&1; then
    echo "note: Pillow is installed here; jpeg_decode does not use it"
fi

# solid colours, 4:4:4 and 4:2:0, odd sizes (partial MCUs at the edges)
good solid-red-444    2 solid:ff0000 40x24 --sub 444
good solid-green-420  2 solid:00ff00 37x29 --sub 420
good solid-blue-420   2 solid:0000ff 33x17 --sub 420
good solid-white-422  2 solid:ffffff 24x8  --sub 422
good solid-black-444  2 solid:000000 9x9   --sub 444
good solid-1x1-420    2 solid:20c040 1x1   --sub 420
# two-colour split (boundary at x = 32, on a chroma block edge)
good split-444        2 split:ff0000:0000ff 64x32 --sub 444
good split-420        2 split:ff0000:0000ff 64x32 --sub 420
good split-422        2 split:00ff00:ff00ff 64x32 --sub 422
good split-420-q50    2 split:ffffff:000000 64x16 --sub 420 --quality 50
# non-flat picture: catches zigzag, IDCT and Huffman slow-path mistakes
good grad-444         2 grad 37x29 --sub 444
good grad-444-sep     2 grad 37x29 --sub 444 --scans separate
# grayscale (one component, non-interleaved)
good gray-solid       0 solid:808080 33x17 --sub gray
good gray-grad        2 grad 33x17 --sub gray
# restart intervals (DRI / RSTn), interleaved and per-component scans
good restart1-420     2 split:ff0000:0000ff 64x48 --sub 420 --restart 1
good restart3-444     2 grad 37x29 --sub 444 --restart 3
good restart9-420     2 split:ffff00:0000ff 64x48 --sub 420 --restart 9
good restart2-420-sep 2 split:ff0000:00ffff 48x40 --sub 420 --restart 2 --scans separate
good restart2-gray    2 grad 33x17 --sub gray --restart 2
# the restart fixtures really carry DRI and RSTn markers (RST0..RST7 wrap)
if python3 -I -c '
import sys
d = open(sys.argv[1], "rb").read()
n = sum(d.count(bytes([0xFF, 0xD0 + k])) for k in range(8))
sys.exit(0 if b"\xff\xdd" in d and n >= 8 and d.count(b"\xff\xd7") >= 1 else 1)' "$root/restart1-420.jpg"; then
    ok "restart1-420.jpg holds DRI and RST0..RST7"
else
    bad "restart1-420.jpg has no DRI/RSTn markers"
fi

# CLI: writes a P6 PPM of the right size, prints WxH
if python3 -I "$here/jpeg_decode.py" "$root/split-420.jpg" "$root/split.ppm" >"$root/out" 2>"$root/err" &&
    [ "$(cat "$root/out")" = 64x32 ] &&
    [ "$(dd if="$root/split.ppm" bs=1 count=13 2>/dev/null | tr '\n' ' ')" = "P6 64 32 255 " ] &&
    [ "$(wc -c <"$root/split.ppm" | tr -d ' ')" = $((13 + 64 * 32 * 3)) ]; then
    ok "CLI writes a 64x32 P6 PPM"
else
    bad "CLI PPM output"; cat "$root/out" "$root/err"
fi
python3 -I "$here/jpeg_decode.py" >/dev/null 2>&1
rc=$?
if [ $rc -eq 2 ]; then ok "CLI without arguments: exit 2"; else bad "CLI without arguments: exit $rc, want 2"; fi
python3 -I "$here/jpeg_decode.py" "$root/no-such.jpg" >/dev/null 2>&1
rc=$?
if [ $rc -eq 2 ]; then ok "CLI missing file: exit 2"; else bad "CLI missing file: exit $rc, want 2"; fi

# errors
size=$(wc -c <"$root/grad-444.jpg" | tr -d ' ')
dd if="$root/grad-444.jpg" of="$root/trunc-scan.jpg" bs=1 count=$((size / 2)) 2>/dev/null
reject "truncated in the scan" "$root/trunc-scan.jpg" "truncated"
dd if="$root/grad-444.jpg" of="$root/trunc-eoi.jpg" bs=1 count=$((size - 2)) 2>/dev/null
{ dd if="$root/grad-444.jpg" bs=1 count=$((size / 2)) 2>/dev/null; printf '\377\331'; } >"$root/trunc-eoi-added.jpg"
reject "scan cut short, EOI appended" "$root/trunc-eoi-added.jpg" "truncated"
reject "truncated before EOI" "$root/trunc-eoi.jpg" "truncated"
dd if="$root/grad-444.jpg" of="$root/trunc-head.jpg" bs=1 count=100 2>/dev/null
reject "truncated in the headers" "$root/trunc-head.jpg" "truncated"
enc "$root/prog.jpg" solid:ff0000 16x16 --sof 2
reject "progressive header" "$root/prog.jpg" "SOF2 \(progressive"
enc "$root/arith.jpg" solid:ff0000 16x16 --sof 9
reject "arithmetic header" "$root/arith.jpg" "SOF9 .*arithmetic"
enc "$root/lossless.jpg" solid:ff0000 16x16 --sof 3
reject "lossless header" "$root/lossless.jpg" "SOF3 \(lossless"
printf 'P6\n1 1\n255\nabc' >"$root/not.jpg"
reject "not a JPEG" "$root/not.jpg" "not a JPEG"

if [ $fail -eq 0 ]; then echo "jpeg_decode: all tests passed"; else echo "jpeg_decode: FAILED"; fi
exit $fail
