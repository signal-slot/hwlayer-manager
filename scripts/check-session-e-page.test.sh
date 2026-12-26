#!/bin/sh
# Self-test of check-session-e-page.sh. Run: sh scripts/check-session-e-page.test.sh
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-session-e-page.sh
data=$here/testdata/check-session-e-page
work=$(mktemp -d "${TMPDIR:-.}/csep-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0

# mkstills DIR LISTFILE: create the stills named in LISTFILE inside DIR.
# *.png / *.jpg are metadata-free; a name containing .meta. carries metadata.
mkstills() {
    python3 -I - "$1" "$2" <<'PY'
import os, struct, sys, zlib
d, lst = sys.argv[1:3]
def chunk(t, b):
    return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b) & 0xffffffff)
def png(meta):
    ih = struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0)
    o = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ih)
    if meta:
        o += chunk(b"tEXt", b"Comment\0x")
    return o + chunk(b"IDAT", zlib.compress(b"\0\0\0\0")) + chunk(b"IEND", b"")
def jpg(meta):
    o = b"\xff\xd8"
    if meta:
        o += b"\xff\xe1" + struct.pack(">H", 8) + b"Exif\0\0"
    return o + b"\xff\xd9"
os.makedirs(d, exist_ok=True)
for n in open(lst).read().split():
    meta = ".meta." in n
    data = png(meta) if n.endswith(".png") else jpg(meta) if n.endswith(".jpg") else b"dmesg line\n"
    os.makedirs(os.path.dirname(os.path.join(d, n)), exist_ok=True)
    open(os.path.join(d, n), "wb").write(data)
PY
}
# case NAME EXPECT-RC PATTERN
case_() {
    src=$data/$1
    page=$(cd "$src" && ls *.md)
    dir=$work/$1
    mkdir -p "$dir"
    cp "$src/$page" "$dir/$page"
    mkstills "$dir/${page%.md}" "$src/stills.txt"
    out=$(sh "$chk" "$dir/$page" 2>&1); rc=$?
    last=$(printf '%s\n' "$out" | tail -n 1)
    want=$([ "$2" -eq 0 ] && echo 'PAGE OK' || echo 'PAGE FAIL')
    if [ "$rc" -ne "$2" ] || [ "$last" != "$want" ] ||
        { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"; fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}

case_ good-q01-q02 0 ''
case_ good-q03-q05 0 ''
case_ good-scenarios 0 ''
case_ good-realformat 0 ''
case_ bad-no-commit 1 'no commit hash'
case_ bad-one-time 1 'fewer than two host UTC times'
case_ bad-no-camera 1 'Q-03: no camera-check verdict'
case_ bad-no-observed 1 'no observed YYYY-MM-DD tag'
case_ bad-no-encoding 1 'COLOR_ENCODING value not recorded'
case_ bad-weston-inactive 1 'weston active'
case_ bad-no-dmesg-after 1 'A5: no dmesg after'
case_ bad-no-still-link 1 'Q-03: no linked still'
case_ bad-missing-still 1 'q02-gone.jpg does not exist'
case_ bad-secret 1 'check-no-board-secrets'
case_ bad-missing-case 1 'case Q-02 has no heading'
case_ bad-meta-still 1 'strip-photo-meta --check: HAS-META'

# usage errors
out=$(sh "$chk" 2>&1); rc=$?
if [ "$rc" -eq 2 ]; then echo "ok   usage"; else echo "FAIL usage (rc=$rc)"; fails=$((fails + 1)); fi
out=$(sh "$chk" "$work/nonexistent.md" 2>&1); rc=$?
if [ "$rc" -eq 2 ]; then echo "ok   missing page"; else echo "FAIL missing page (rc=$rc)"; fails=$((fails + 1)); fi

if [ "$fails" -ne 0 ]; then echo "$fails failure(s)"; exit 1; fi
echo "all ok"
