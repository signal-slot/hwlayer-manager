#!/bin/sh
# Self-test for am62p-scenes.py expect --hold (the M3-03 HOLD states), with a
# camera-check.py round trip on synthetic pictures.
# Run: sh scripts/am62p-scenes-m3-03.test.sh
# Builds its pictures under a mktemp directory inside $TMPDIR.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-scenes.py
cam=$here/camera-check.py
holds=$here/testdata/am62p-scenes/m3-03-holds.log
root=$(mktemp -d "${TMPDIR:-.}/am62p-scenes-m3-03-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

# render.py APP_R APP_G APP_B SIDE W H OUT: the firmware's integer geometry,
# turned upside down like the board camera's picture, with a little colour error.
cat > "$root/render.py" <<'P'
import sys
r, g, b = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
side, w, h, out = sys.argv[4], int(sys.argv[5]), int(sys.argv[6]), sys.argv[7]
rw, rh, ry = w // 3, h // 2, h // 4
rx = w // 12 if side == "left" else w - w // 12 - rw
red = (250, 5, 5)
pix = []
for y in range(h):
    for x in range(w):
        inside = side == "full" or (rx <= x < rx + rw and ry <= y < ry + rh)
        pix.append(red if inside else (r, g, b))
pix.reverse()
with open(out, "wb") as f:
    f.write(b"P6\n%d %d\n255\n" % (w, h))
    f.write(bytes(c for p in pix for c in p))
P

W=240
H=150
# colour name -> picture colour (camera-like, a little below full)
rgb() {
    case $1 in
    blue) echo "0 0 248" ;; green) echo "0 252 0" ;; yellow) echo "252 250 0" ;;
    magenta) echo "250 0 250" ;; white) echo "250 250 250" ;;
    esac
}

# One real HOLD line (host run of check-am62p-m3-03-c.sh) per scene 9 to 12,
# and all of them: the picture of the line's own colour and side passes.
if [ "$(wc -l < "$holds")" -ge 9 ]; then ok "nine HOLD lines from the host run"; else bad "HOLD lines"; fi
for s in 9 10 11 12; do
    grep -q "^HOLD $s " "$holds" && ok "a HOLD line of scene $s in the data" || bad "no HOLD line of scene $s"
done
i=0
while IFS= read -r line; do
    i=$((i + 1))
    colour=$(echo "$line" | sed 's/.*expect app \([a-z]*\),.*/\1/')
    side=$(echo "$line" | sed 's/.*safety rect \([a-z]*\).*/\1/')
    py "$tool" expect --hold "$line" --width $W --height $H > "$root/e$i.json" || { bad "expect --hold: $line"; continue; }
    # shellcheck disable=SC2046
    py "$root/render.py" $(rgb "$colour") "$side" $W $H "$root/p$i.ppm"
    if py "$cam" "$root/p$i.ppm" "$root/e$i.json" > "$root/c$i.log"; then
        ok "picture passes: ${line%%:*} ($colour, $side)"
    else
        bad "picture against: $line"; cat "$root/c$i.log"
    fi
    # The same hold with the other safety side must fail.
    other=left; [ "$side" = left ] && other=right
    # shellcheck disable=SC2046
    py "$root/render.py" $(rgb "$colour") "$other" $W $H "$root/q$i.ppm"
    if py "$cam" "$root/q$i.ppm" "$root/e$i.json" > /dev/null; then bad "wrong side passes: $line"; else ok "wrong side fails: ${line%%:*}"; fi
    # A magenta application plane (the half-drawn frame) must fail.
    # shellcheck disable=SC2046
    py "$root/render.py" $(rgb magenta) "$side" $W $H "$root/m$i.ppm"
    if py "$cam" "$root/m$i.ppm" "$root/e$i.json" > /dev/null; then bad "magenta passes: $line"; else ok "magenta picture fails: ${line%%:*}"; fi
done < "$holds"

# Yellow, magenta and white: the JSON colours.
cat > "$root/chk.py" <<'P'
import json, sys
d = json.load(open(sys.argv[1]))
want = json.loads(sys.argv[2])
under = [r["expect"] for r in d["regions"] if r["expect"] != [255, 0, 0]]
assert under and all(c == want for c in under), (under, want)
P
py "$tool" expect --hold "HOLD 9 producer-stop-c: expect app yellow, safety rect left" --width $W --height $H > "$root/y.json"
py "$root/chk.py" "$root/y.json" "[255, 255, 0]" && ok "yellow expects 255,255,0" || bad "yellow colour"
py "$tool" expect --hold "HOLD 12 cache-white: expect app white, safety rect right" --width $W --height $H > "$root/w.json"
py "$root/chk.py" "$root/w.json" "[255, 255, 255]" && ok "white expects 255,255,255" || bad "white colour"
# shellcheck disable=SC2046
py "$root/render.py" $(rgb white) right $W $H "$root/pw.ppm"
py "$cam" "$root/pw.ppm" "$root/w.json" > /dev/null && ok "white picture passes" || bad "white picture"
# shellcheck disable=SC2046
py "$root/render.py" $(rgb yellow) right $W $H "$root/py.ppm"
py "$cam" "$root/py.ppm" "$root/w.json" > /dev/null && bad "yellow passes as white" || ok "yellow picture fails against white"
# Magenta is the constant (255,0,255), never expected on the panel: refused.
py -c "
import importlib.util as u
s = u.spec_from_file_location('s', '$tool'); m = u.module_from_spec(s); s.loader.exec_module(m)
assert m.MAGENTA == [255, 0, 255] and m.YELLOW == [255, 255, 0] and m.WHITE == [255, 255, 255]
" && ok "MAGENTA, YELLOW, WHITE constants" || bad "constants"
py "$tool" expect --hold "HOLD 9 producer-stop-a: expect app magenta, safety rect left" --width $W --height $H > /dev/null 2> "$root/mag.err"
if [ $? -eq 2 ] && grep -q magenta "$root/mag.err"; then ok "a HOLD expecting magenta is refused (exit 2)"; else bad "magenta hold accepted"; fi

# Trace-buffer prefix and CR LF around the line; full side; off.
py "$tool" expect --hold "$(printf '[trace] HOLD 10 flip-sweep: expect app blue, safety rect right\r')" --width $W --height $H > /dev/null \
    && ok "prefixed line with CR" || bad "prefixed line"
py "$tool" expect --hold "HOLD 11 x: expect app off, safety rect full" --width $W --height $H > /dev/null \
    && ok "off and full" || bad "off and full"

# Scenes 1..8 are unchanged: --scene still works, and --hold equals --scene's
# JSON for the same colour and side (scene 3: green, left).
py "$tool" expect --scene 3 --width $W --height $H > "$root/s3.json"
py "$tool" expect --hold "HOLD 9 x: expect app green, safety rect left" --width $W --height $H > "$root/h3.json"
cmp -s "$root/s3.json" "$root/h3.json" && ok "hold JSON equals the scene JSON" || bad "hold vs scene JSON"

# Scene 12 cache-flush: the previous frame's colour (the other of blue/green) must
# be absent in every region that expects the new colour; cache-no-flush gets no absent entry.
cat > "$root/band.py" <<'P'
import sys
# band.py IN OUT R G B: paints a band across the bottom 8% of the (upside-down)
# picture, the width from 5% to 95%, in the given colour.
src, out = sys.argv[1], sys.argv[2]
c = bytes(int(v) for v in sys.argv[3:6])
d = open(src, "rb").read()
hdr, body = d.split(b"255\n", 1)
hdr += b"255\n"
w, h = (int(v) for v in hdr.split()[1:3])
b = bytearray(body)
for y in range(h):
    if y < int(h * 0.08):  # top rows of the stored file = bottom of the panel
        for x in range(int(w * 0.05), int(w * 0.95)):
            b[(y * w + x) * 3:(y * w + x) * 3 + 3] = c
open(out, "wb").write(hdr + bytes(b))
P
cat > "$root/absent.py" <<'P'
import json, sys
d = json.load(open(sys.argv[1]))
a = d.get("absent")
if sys.argv[2] == "none":
    assert a is None, a
else:
    want = json.loads(sys.argv[2])
    under = {r["name"] for r in d["regions"] if r["expect"] == json.loads(sys.argv[3])}
    assert a and under and {e["region"] for e in a} == under, (a, under)
    assert all(e["colour"] == want for e in a), a
P
for pair in "green blue" "blue green"; do
    set -- $pair
    line="HOLD 12 cache-flush: expect app $1, safety rect left"
    py "$tool" expect --hold "$line" --width $W --height $H > "$root/f.json"
    exp=$(py -c "print({'blue':[0,0,255],'green':[0,255,0]}['$1'])" | tr -d ' ')
    old=$(py -c "print({'blue':[0,0,255],'green':[0,255,0]}['$2'])" | tr -d ' ')
    py "$root/absent.py" "$root/f.json" "$old" "$exp" && ok "12 cache-flush $1: absent $2 in the app regions" || bad "absent entry for $1"
    # shellcheck disable=SC2046
    py "$root/render.py" $(rgb "$1") left $W $H "$root/f1.ppm"
    py "$cam" "$root/f1.ppm" "$root/f.json" > /dev/null && ok "clean $1 picture passes with absent" || bad "clean $1 picture"
    # shellcheck disable=SC2046
    py "$root/band.py" "$root/f1.ppm" "$root/f2.ppm" $(rgb "$2")
    py "$cam" "$root/f2.ppm" "$root/f.json" > /dev/null && bad "old-frame $2 band passes" || ok "old-frame $2 band fails"
done
py "$tool" expect --hold "HOLD 12 cache-no-flush: expect app white, safety rect right; photograph decides" --width $W --height $H > "$root/nf.json"
py "$root/absent.py" "$root/nf.json" none && ok "12 cache-no-flush has no absent entry" || bad "cache-no-flush has absent"
py "$tool" expect --hold "HOLD 9 producer-stop-a: expect app blue, safety rect left" --width $W --height $H > "$root/o.json"
py "$root/absent.py" "$root/o.json" none && ok "other holds have no absent entry" || bad "other hold has absent"

# Colour matrix: an EXPECT for each application colour against a picture of
# each colour (blue, green, yellow, white, magenta): passes only on the diagonal,
# so a broken yellow, white or magenta classification fails here. Magenta has
# no EXPECT (refused above), only a picture: it must fail against every one.
for ec in blue green yellow white; do
    py "$tool" expect --hold "HOLD 10 matrix: expect app $ec, safety rect left" --width $W --height $H > "$root/mx.json"
    for pc in blue green yellow white magenta; do
        # shellcheck disable=SC2046
        py "$root/render.py" $(rgb "$pc") left $W $H "$root/mx.ppm"
        py "$cam" "$root/mx.ppm" "$root/mx.json" > /dev/null; rc=$?
        if [ "$ec" = "$pc" ]; then
            [ $rc -eq 0 ] && ok "matrix: $pc picture passes expect $ec" || bad "matrix: $pc picture fails expect $ec"
        else
            [ $rc -ne 0 ] && ok "matrix: $pc picture fails expect $ec" || bad "matrix: $pc picture passes expect $ec"
        fi
    done
done

# Rejected input: exit 2.
while IFS= read -r args; do
    eval "py \"\$tool\" expect --width $W --height $H $args" > /dev/null 2> "$root/rej.err"
    if [ $? -eq 2 ] && [ -s "$root/rej.err" ]; then ok "rejects: $args"; else bad "accepted: $args"; fi
done <<'A'
--hold garbage
--hold "HOLD 9 name: expect app blue"
--hold "HOLD 9 name: expect app other, safety rect left"
--hold "HOLD 9 name: expect app purple, safety rect left"
--hold "HOLD 9 name: expect app blue, safety rect middle"
--hold "HOLD 8 name: expect app blue, safety rect left"
--hold "HOLD 13 name: expect app blue, safety rect left"
--hold "HOLD x name: expect app blue, safety rect left"
--hold
--scene 3 --hold "HOLD 9 n: expect app blue, safety rect left"
A

if [ $fail -eq 0 ]; then echo "all passed"; else echo "FAILED"; fi
exit $fail
