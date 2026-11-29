#!/bin/bash
# Offline test: ltdc-scale-expect.py on synthetic frames, one per verdict
# (UPSCALED, UNSCALED incl. cropped, ABSENT) plus INCONCLUSIVE and usage
# errors. Frames are drawn by an independent generator below, with a
# horizontal blur standing in for KVM softness.
# Run: bash scripts/ltdc-scale-expect.test.sh
# No hardware is touched; temp files live under $TMPDIR. Synthetic frames
# check the tool, they are never a board result.

here=$(cd "$(dirname "$0")" && pwd)
[ -n "${TMPDIR:-}" ] || { echo "FAIL: TMPDIR is not set"; exit 2; }
root=$(mktemp -d "$TMPDIR/lse-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
J="python3 -I $here/ltdc-scale-expect.py"

cat > "$root/gen.py" <<'PY'
import sys
out, mode, pattern, src, dst, how = sys.argv[1:7]
fw, fh = (int(v) for v in mode.split("x"))
sw, sh = (int(v) for v in src.split("x"))
xy, size = dst.rsplit(",", 1)
dx, dy = (int(v) for v in xy.split(","))
dw, dh = (int(v) for v in size.split("x"))
R, G, B, W = (255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 255)
def srcpix(x, y):
    if pattern == "quadrants":
        return [[R, G], [B, W]][y * 2 // sh][x * 2 // sw]
    return [W, R][(x // 60 + y // 60) & 1]
rows = []
for y in range(fh):
    row = []
    for x in range(fw):
        c = (0, 0, 0)
        inside = dx <= x < dx + dw and dy <= y < dy + dh
        if how == "scaled" and inside:
            c = srcpix((x - dx) * sw // dw, (y - dy) * sh // dh)
        elif how == "unscaled" and inside and x - dx < sw and y - dy < sh:
            c = srcpix(x - dx, y - dy)
        row.append(c)
    if how != "absent":  # blur: 3-tap horizontal box
        row = [tuple(sum(row[min(max(i + k, 0), fw - 1)][ch]
                         for k in (-1, 0, 1)) // 3 for ch in range(3))
               for i in range(fw)]
    rows.append(b"".join(bytes(p) for p in row))
open(out, "wb").write(b"P6\n%d %d\n255\n" % (fw, fh) + b"".join(rows))
PY

# check NAME WORD RC GEN-ARGS... -- JUDGE-ARGS...
check() {
  local name=$1 word=$2 rc=$3; shift 3
  local gen=() judge=() seen=0 a
  for a in "$@"; do
    if [ "$a" = "--" ]; then seen=1
    elif [ $seen = 0 ]; then gen+=("$a")
    else judge+=("$a"); fi
  done
  python3 -I "$root/gen.py" "$root/f.ppm" "${gen[@]}" \
    || { echo "FAIL $name: generator"; fail=1; return; }
  got=$($J "$root/f.ppm" "${judge[@]}" 2>&1); grc=$?
  if [ "$(echo "$got" | head -1)" = "$word" ] && [ "$grc" = "$rc" ]; then
    echo "ok   $name -> $word"
  else
    echo "FAIL $name: wanted $word/$rc, got rc=$grc"; echo "$got"; fail=1
  fi
}

M=640x480
D=80,60,480x360
Q="--dst $D --src 240x180"
CK="--dst $D --src 240x180 --pattern checker --cell 60"
check up-quad   UPSCALED 0 $M quadrants 240x180 $D scaled -- $Q
check up-check  UPSCALED 0 $M checker   240x180 $D scaled -- $CK
check un-quad   UNSCALED 1 $M quadrants 240x180 $D unscaled -- $Q
check un-check  UNSCALED 1 $M checker   240x180 $D unscaled -- $CK
check cropped   UNSCALED 1 $M checker   900x700 $D unscaled -- --dst $D --src 900x700 --pattern checker --cell 60
check absent    ABSENT 2 $M quadrants 240x180 $D absent -- $Q
check wrongrect INCONCLUSIVE 3 $M quadrants 240x180 $D scaled -- --dst 120,100,480x360 --src 240x180

python3 -I "$root/gen.py" "$root/f.ppm" $M quadrants 240x180 $D scaled
$J "$root/f.ppm" --dst $D --src 480x360 >/dev/null 2>&1; rc=$?
[ $rc = 64 ] && echo "ok   src==dst size refused" || { echo "FAIL src==dst rc=$rc"; fail=1; }
$J "$root/nonexistent.ppm" --dst $D --src 240x180 >/dev/null 2>&1; rc=$?
[ $rc = 64 ] && echo "ok   missing file refused" || { echo "FAIL missing rc=$rc"; fail=1; }

[ $fail = 0 ] && echo "PASS" || { echo "FAILED"; exit 1; }
