#!/bin/sh
# Self-test for scenario-expect.py, with a camera-check.py round trip.
# Run: sh scripts/scenario-expect.test.sh
# Builds fixtures under a mktemp directory inside $TMPDIR.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/scenario-expect.py
cam=$here/camera-check.py
root=$(mktemp -d "${TMPDIR:-.}/se-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

# Painter: a 400x225 picture (panel = the whole picture, rotation 0) in which
# every region of the EXPECT file is filled with its expected colour, on black.
# mode: good | wrong (first coloured region painted magenta) | blank (all black)
# | grey (all mid grey).
cat > "$root/mk.py" <<'P'
import json, sys
exp = json.load(open(sys.argv[1]))
out, mode = sys.argv[2], sys.argv[3]
w, h = 400, 225
px = [[(96, 96, 96) if mode == "grey" else (0, 0, 0)] * w for _ in range(h)]
if mode in ("good", "wrong"):
    wrong = mode == "wrong"
    for r in exp["regions"]:
        c = tuple(r.get("expect", (30, 30, 30)))
        if wrong and "expect" in r:
            c = (255, 0, 255)
            wrong = False
        u0, v0, u1, v1 = r["rect"]
        for y in range(int(v0 * h), int(v1 * h) + 1):
            for x in range(int(u0 * w), int(u1 * w) + 1):
                px[y][x] = c
with open(out, "wb") as f:
    f.write(b"P6\n%d %d\n255\n" % (w, h))
    for row in px:
        for p in row:
            f.write(bytes(p))
P
cat > "$root/chk.py" <<'P'
import json, sys
d = json.load(open(sys.argv[1]))
assert d["rotation"] == int(sys.argv[2]) and d["panel"]["unit"] == "frac"
assert d["regions"]
for r in d["regions"]:
    u0, v0, u1, v1 = r["rect"]
    assert 0 <= u0 < u1 <= 1 and 0 <= v0 < v1 <= 1, r
    if sys.argv[3] == "colours":
        assert len(r["expect"]) == 3 and all(0 <= c <= 255 for c in r["expect"]), r
if sys.argv[3] == "compare":
    assert d["compare"] and all(c["expect"] == sys.argv[4] for c in d["compare"])
    names = {r["name"] for r in d["regions"]}
    assert all(c["region"] in names for c in d["compare"])
else:
    assert "compare" not in d
P

steps="a-over-b b-over-a plane-alpha-50 pixel-alpha-premultiplied"
for s in two-planes zorder-alpha move rotate revoke; do
    py "$tool" --scenario "$s" > "$root/$s.json" || bad "$s exit"
    if python3 -c 'import json,sys; json.load(open(sys.argv[1]))' "$root/$s.json" \
        && py "$root/chk.py" "$root/$s.json" 0 colours; then ok "$s json"; else bad "$s json"; fi
done
for st in $steps; do
    py "$tool" --scenario zorder-alpha --step "$st" > "$root/z-$st.json" || bad "step $st exit"
    if py "$root/chk.py" "$root/z-$st.json" 0 colours; then ok "zorder-alpha $st json"; else bad "zorder-alpha $st json"; fi
done
py "$tool" --scenario combos > "$root/combos.json" || bad "combos exit"
if py "$root/chk.py" "$root/combos.json" 0 compare same; then ok "combos json (compare same)"; else bad "combos json"; fi
for s in stop modeset; do
    py "$tool" --scenario "$s" > "$root/$s.json" || bad "$s exit"
    if py "$root/chk.py" "$root/$s.json" 0 compare changed; then ok "$s json (compare changed)"; else bad "$s json"; fi
done
py "$tool" --scenario stop --after rotate > "$root/stop-rotate.json" && py "$root/chk.py" "$root/stop-rotate.json" 0 compare changed \
    && grep -q 'red top plane' "$root/stop-rotate.json" && ok "stop --after rotate" || bad "stop --after rotate"

# recovery: colour EXPECTs, before the loss (two-planes) and after it (RECOVERED:
# green and yellow), no compare.
py "$tool" --scenario recovery > "$root/recovery.json" || bad "recovery exit"
py "$tool" --scenario recovery --phase after > "$root/recovery-after.json" || bad "recovery after exit"
py "$tool" --scenario recovery --phase before > "$root/recovery-before.json" || bad "recovery before exit"
for f in recovery recovery-after recovery-before; do
    if py "$root/chk.py" "$root/$f.json" 0 colours; then ok "$f json (colours)"; else bad "$f json"; fi
done
cmp -s "$root/recovery.json" "$root/recovery-after.json" && ok "recovery defaults to --phase after" || bad "recovery default phase"
cmp -s "$root/recovery-before.json" "$root/two-planes.json" && ok "recovery --phase before is two-planes" || bad "recovery before = two-planes"
if python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))
c = {r["name"]: r["expect"] for r in d["regions"]}
assert c == {"green bottom plane": [16, 192, 16], "yellow top plane": [240, 224, 0]}, c' "$root/recovery-after.json"; then ok "recovery after colours (green, yellow)"; else bad "recovery after colours"; fi

# pending-loss: grey regions only (the pending frame of revoke --provoke pending-loss).
py "$tool" --scenario pending-loss > "$root/pending-loss.json" || bad "pending-loss exit"
if py "$root/chk.py" "$root/pending-loss.json" 0 colours && python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert "compare" not in d and d["rotation"] == 0, d
assert all(r["expect"] == [96, 96, 96] for r in d["regions"]) and len(d["regions"]) == 5, d["regions"]
' "$root/pending-loss.json"; then ok "pending-loss json (five grey regions, no compare)"; else bad "pending-loss json"; fi
py "$tool" pending-loss > "$root/pl2.json" && cmp -s "$root/pending-loss.json" "$root/pl2.json" && ok "bare pending-loss name" || bad "bare pending-loss"
py "$tool" --list | grep -qx pending-loss && ok "--list names pending-loss" || bad "--list pending-loss"
py "$tool" --scenario pending-loss --panel full --tolerance 25 > "$root/pl3.json" \
    && grep -q '"tolerance": 25' "$root/pl3.json" && ok "pending-loss honours --tolerance" || bad "pending-loss options"
py "$tool" --scenario pending-lost > /dev/null 2>&1
[ $? -eq 2 ] && ok "near-miss scenario name is exit 2" || bad "near-miss scenario name"

# modeset: --modeset-compare changed (default) or drawing.
py "$tool" --scenario modeset --modeset-compare changed > "$root/modeset-changed.json" || bad "modeset changed exit"
py "$tool" --scenario modeset --modeset-compare drawing > "$root/modeset-drawing.json" || bad "modeset drawing exit"
cmp -s "$root/modeset.json" "$root/modeset-changed.json" && ok "modeset default is --modeset-compare changed" || bad "modeset default compare"
if py "$root/chk.py" "$root/modeset-drawing.json" 0 colours; then ok "modeset drawing json (colours, no compare)"; else bad "modeset drawing json"; fi
cmp -s "$root/modeset-drawing.json" "$root/two-planes.json" && ok "modeset drawing is the two-planes drawing" || bad "modeset drawing = two-planes"
# --modeset-compare only changes modeset.
py "$tool" --scenario two-planes --modeset-compare drawing > "$root/tp-drawing.json"
cmp -s "$root/tp-drawing.json" "$root/two-planes.json" && ok "--modeset-compare leaves other scenarios alone" || bad "--modeset-compare other"

# --modeset-compare, exact content. The option takes changed|drawing (there is
# no before/after mode pair argument: the modes are the harness's business).
if python3 -c '
import json, sys
c = json.load(open(sys.argv[1]))
d = json.load(open(sys.argv[2]))
names = ["blue bottom plane", "red top plane"]
assert [r["name"] for r in c["regions"]] == names, c["regions"]
assert all("expect" not in r for r in c["regions"])
assert c["compare"] == [{"region": n, "expect": "changed", "threshold": 60} for n in names], c["compare"]
assert "compare" not in d and "tolerance" in d
assert len(d["regions"]) == 2 and all("expect" in r for r in d["regions"]), d["regions"]
' "$root/modeset-changed.json" "$root/modeset-drawing.json"; then ok "modeset compare values (changed: two plane regions, threshold 60; drawing: colours)"; else bad "modeset compare values"; fi
py "$tool" --scenario modeset --modeset-compare changed --threshold 25 > "$root/modeset-thr.json" \
    && grep -q '"threshold": 25' "$root/modeset-thr.json" && ok "modeset changed honours --threshold" || bad "modeset --threshold"
# Without the flag every scenario's output is the same as with the default.
for s in combos two-planes zorder-alpha move rotate revoke stop recovery; do
    py "$tool" --scenario "$s" > "$root/nf-$s.json"
    py "$tool" --scenario "$s" --modeset-compare changed > "$root/wf-$s.json"
    cmp -s "$root/nf-$s.json" "$root/wf-$s.json" && ok "$s: --modeset-compare changed is the default" || bad "$s: default compare"
done
# Bad or missing argument: exit 2 and a message on stderr, nothing on stdout.
py "$tool" --scenario modeset --modeset-compare same > "$root/o.out" 2> "$root/o.err"
rc=$?
if [ $rc -eq 2 ] && grep -q -- '--modeset-compare must be changed or drawing' "$root/o.err" && [ ! -s "$root/o.out" ]; then ok "bad --modeset-compare value: message, exit 2"; else bad "bad --modeset-compare value"; fi
py "$tool" --scenario modeset --modeset-compare > "$root/o.out" 2> "$root/o.err"
rc=$?
if [ $rc -eq 2 ] && [ -s "$root/o.err" ] && [ ! -s "$root/o.out" ]; then ok "missing --modeset-compare value: message, exit 2"; else bad "missing --modeset-compare value"; fi
py "$tool" --scenario modeset --modeset-compare "" > /dev/null 2>&1
[ $? -eq 2 ] && ok "empty --modeset-compare value is exit 2" || bad "empty --modeset-compare value"

# Options.
py "$tool" --scenario two-planes --rotation 180 --width 1280 --height 720 > "$root/r180.json" \
    && py "$root/chk.py" "$root/r180.json" 180 colours && ok "--rotation 180, --width/--height" || bad "--rotation"
py "$tool" --scenario rotate --width 1280 > "$root/r1280.json"
py "$tool" --scenario rotate --width 3840 > "$root/r3840.json"
if python3 -c '
import json, sys
a = json.load(open(sys.argv[1]))["tolerance"]
b = json.load(open(sys.argv[2]))["tolerance"]
assert a > b >= 40, (a, b)' "$root/r1280.json" "$root/r3840.json"; then ok "bar tolerance depends on width"; else bad "bar tolerance"; fi
py "$tool" --list | grep -qx revoke && ok "--list" || bad "--list"
py "$tool" --scenario nope > /dev/null 2>&1
[ $? -eq 2 ] && ok "unknown scenario is exit 2" || bad "unknown scenario"
py "$tool" > /dev/null 2>&1
[ $? -eq 2 ] && ok "no scenario is exit 2" || bad "no scenario"
py "$tool" --scenario two-planes --rotation 45 > /dev/null 2>&1
[ $? -eq 2 ] && ok "bad rotation is exit 2" || bad "bad rotation"
py "$tool" --scenario zorder-alpha --step c-over-d > /dev/null 2>&1
[ $? -eq 2 ] && ok "bad step is exit 2" || bad "bad step"
py "$tool" --scenario two-planes --panel corners > /dev/null 2>&1
[ $? -eq 2 ] && ok "corners without --corners is exit 2" || bad "corners"

for o in "--phase middle" "--phase" "--modeset-compare same" "--modeset-compare"; do
    py "$tool" --scenario recovery $o > /dev/null 2>&1
    [ $? -eq 2 ] && ok "bad option '$o' is exit 2" || bad "bad option '$o'"
done

# revoke vs two-planes: synthetic 400x225 frames with the same BLUE / RED fills.
# A revoke-like frame (no frames, one 32 px white bar in each plane) PASSes the
# revoke EXPECT; a two-planes-like frame (WHITE frame on the bottom plane, YELLOW
# frame on the top plane, no bar) FAILs it.
cat > "$root/mk2.py" <<'P'
import sys
kind, out = sys.argv[1], sys.argv[2]
w, h = 400, 225
BLUE, RED, WHITE, YELLOW = (0, 32, 128), (224, 16, 16), (255, 255, 255), (240, 224, 0)
px = [[BLUE] * w for _ in range(h)]
x0, y0, x1, y1 = w // 4, h // 4, w // 4 + w // 2, h // 4 + h // 2
for y in range(y0, y1):
    for x in range(x0, x1):
        px[y][x] = RED
def frame(ax, ay, bx, by, t, c):
    for y in range(ay, by):
        for x in range(ax, bx):
            if x < ax + t or x >= bx - t or y < ay + t or y >= by - t:
                px[y][x] = c
if kind == "revoke":
    for y in range(h):          # bottom plane bar, then top plane bar
        for x in range(300, 306):
            px[y][x] = WHITE
    for y in range(y0, y1):
        for x in range(x0 + 20, x0 + 26):
            px[y][x] = WHITE
else:
    frame(0, 0, w, h, 3, WHITE)
    frame(x0, y0, x1, y1, 3, YELLOW)
with open(out, "wb") as f:
    f.write(b"P6\n%d %d\n255\n" % (w, h))
    for row in px:
        for p in row:
            f.write(bytes(p))
P
py "$root/mk2.py" revoke "$root/rv-like.ppm"
py "$root/mk2.py" two-planes "$root/tp-like.ppm"
py "$cam" "$root/rv-like.ppm" "$root/revoke.json" > "$root/g.log" 2>&1
if grep -q 'VERDICT: PASS' "$root/g.log"; then ok "revoke EXPECT: revoke-like frame PASSes"; else bad "revoke EXPECT: revoke-like frame"; cat "$root/g.log"; fi
py "$cam" "$root/tp-like.ppm" "$root/revoke.json" > "$root/w.log" 2>&1
if grep -q 'VERDICT: FAIL' "$root/w.log"; then ok "revoke EXPECT: two-planes-like frame FAILs"; else bad "revoke EXPECT: two-planes-like frame"; cat "$root/w.log"; fi
# rotate keeps colours only: its EXPECT has no edge regions and the two-planes-like frame is not judged by them.
grep -q 'frame' "$root/rotate.json" && bad "rotate has edge regions" || ok "rotate EXPECT unchanged (no edge regions)"

# Round trip: camera-check accepts every coloured scenario's file, passes a
# matching picture and fails one with a wrong colour.
for s in two-planes zorder-alpha move rotate revoke recovery recovery-before modeset-drawing pending-loss $(for st in $steps; do echo "z-$st"; done); do
    py "$root/mk.py" "$root/$s.json" "$root/$s-good.ppm" good
    py "$root/mk.py" "$root/$s.json" "$root/$s-wrong.ppm" wrong
    py "$cam" "$root/$s-good.ppm" "$root/$s.json" > "$root/g.log" 2>&1
    if grep -q 'VERDICT: PASS' "$root/g.log"; then ok "camera-check PASS: $s"; else bad "camera-check PASS: $s"; cat "$root/g.log"; fi
    py "$cam" "$root/$s-wrong.ppm" "$root/$s.json" > "$root/w.log" 2>&1
    if grep -q 'VERDICT: FAIL' "$root/w.log"; then ok "camera-check FAIL on wrong colour: $s"; else bad "camera-check FAIL: $s"; fi
done

# WP0 Later scenarios: colours, tolerance, camera-check round trip.
for s in video-ui priority-hold producer-crash; do
    py "$tool" --scenario "$s" > "$root/$s.json" || bad "$s exit"
    if py "$root/chk.py" "$root/$s.json" 0 colours; then ok "$s json (colours)"; else bad "$s json"; fi
    py "$root/mk.py" "$root/$s.json" "$root/$s-good.ppm" good
    py "$root/mk.py" "$root/$s.json" "$root/$s-wrong.ppm" wrong
    py "$cam" "$root/$s-good.ppm" "$root/$s.json" > "$root/g.log" 2>&1
    if grep -q 'VERDICT: PASS' "$root/g.log"; then ok "camera-check PASS: $s"; else bad "camera-check PASS: $s"; cat "$root/g.log"; fi
    py "$cam" "$root/$s-wrong.ppm" "$root/$s.json" > "$root/w.log" 2>&1
    if grep -q 'VERDICT: FAIL' "$root/w.log"; then ok "camera-check FAIL on wrong colour: $s"; else bad "camera-check FAIL: $s"; fi
done
if python3 -c '
import json, sys
def load(n):
    d = json.load(open(sys.argv[1] + "/" + n + ".json"))
    return d["tolerance"], {r["name"]: r["expect"] for r in d["regions"]}
t, c = load("video-ui")
assert t > 40 and sorted(c.values()) == [[0, 32, 128], [32, 32, 32], [240, 224, 0], [255, 0, 0], [255, 255, 255]], c
t, c = load("priority-hold")
assert t == 40 and sorted(c.values()) == [[96, 96, 96], [96, 96, 96], [224, 16, 16], [240, 224, 0]], c
t, c = load("producer-crash")
assert t == 40 and sorted(c.values()) == [[0, 32, 128], [240, 224, 0]], c
' "$root"; then ok "WP0 colours and tolerances"; else bad "WP0 colours and tolerances"; fi
# Geometry at 1920x1080 against wp0_later.rs: every region lies inside the
# rectangle it names (video 480,270 960x536 after the 7-row cut; box 480x270 at
# the right edge, centred; tell-tale 384x180 at 1476,33), and --frames picks
# the priority-hold background.
py "$tool" --scenario video-ui --width 1920 --height 1080 > "$root/v.json"
py "$tool" --scenario priority-hold --width 1920 --height 1080 > "$root/p.json"
py "$tool" --scenario priority-hold --frames 90 > "$root/p60.json"
if python3 -c '
import json, sys
d = sys.argv[1]
def reg(n):
    return {r["name"]: (r["rect"], r["expect"]) for r in json.load(open(d + "/" + n + ".json"))["regions"]}
def inside(r, box):
    u0, v0, u1, v1 = r
    return all(abs(x) >= 0 for x in r) and u0 >= box[0] and v0 >= box[1] and u1 <= box[2] and v1 <= box[3]
v = reg("v")
vid = (480 / 1920, 270 / 1080, 1440 / 1920, 806 / 1080)
assert inside(v["red video plane"][0], vid), v
p = reg("p")
assert inside(p["yellow application box"][0], (1440 / 1920, 405 / 1080, 1, 675 / 1080))
assert inside(p["red priority tell-tale"][0], (1476 / 1920, 33 / 1080, 1860 / 1920, 213 / 1080))
assert p["background"][1] == [96, 96, 96]
assert reg("p60")["background"][1] == [0, 32, 128]
' "$root"; then ok "WP0 geometry at 1920x1080"; else bad "WP0 geometry at 1920x1080"; fi
py "$tool" --list | grep -qx producer-crash && ok "--list has the WP0 scenarios" || bad "--list WP0"

# Compare entries: hold picture against a blank (stopped) picture is "changed",
# against itself is not; combos wants "same".
py "$root/mk.py" "$root/stop.json" "$root/hold.ppm" good
py "$root/mk.py" "$root/two-planes.json" "$root/hold.ppm" good
py "$root/mk.py" "$root/stop.json" "$root/blank.ppm" blank
for s in stop modeset; do
    py "$cam" "$root/hold.ppm" "$root/$s.json" --compare "$root/blank.ppm" > "$root/g.log" 2>&1
    if grep -q 'VERDICT: PASS' "$root/g.log"; then ok "$s: changed picture passes"; else bad "$s: changed picture"; cat "$root/g.log"; fi
    py "$cam" "$root/hold.ppm" "$root/$s.json" --compare "$root/hold.ppm" > "$root/w.log" 2>&1
    if grep -q 'VERDICT: FAIL' "$root/w.log"; then ok "$s: unchanged picture fails"; else bad "$s: unchanged picture"; fi
done
# modeset --modeset-compare drawing: the same drawing passes in both modes
# (identical pictures), a blank picture fails.
py "$cam" "$root/hold.ppm" "$root/modeset-drawing.json" > "$root/g.log" 2>&1
if grep -q 'VERDICT: PASS' "$root/g.log"; then ok "modeset drawing: drawn picture passes"; else bad "modeset drawing: drawn picture"; fi
py "$cam" "$root/blank.ppm" "$root/modeset-drawing.json" > "$root/w.log" 2>&1
if grep -q 'VERDICT: FAIL' "$root/w.log"; then ok "modeset drawing: blank picture fails"; else bad "modeset drawing: blank picture"; fi
py "$cam" "$root/hold.ppm" "$root/combos.json" --compare "$root/hold.ppm" > "$root/g.log" 2>&1
if grep -q 'VERDICT: PASS' "$root/g.log"; then ok "combos: same picture passes"; else bad "combos: same picture"; fi
py "$cam" "$root/hold.ppm" "$root/combos.json" --compare "$root/blank.ppm" > "$root/w.log" 2>&1
if grep -q 'VERDICT: FAIL' "$root/w.log"; then ok "combos: changed picture fails"; else bad "combos: changed picture"; fi

# --palette: harness is the default (same bytes), camera has the camera colours,
# an unknown name exits 2.
for sc in two-planes rotate revoke recovery; do
	py "$tool" --scenario $sc > "$root/pd-$sc.json"
	py "$tool" --scenario $sc --palette harness > "$root/ph-$sc.json"
	py "$tool" --scenario $sc --palette camera > "$root/pc-$sc.json"
	if cmp -s "$root/pd-$sc.json" "$root/ph-$sc.json" && ! cmp -s "$root/pd-$sc.json" "$root/pc-$sc.json"; then
		ok "$sc: --palette harness is the default, camera differs"
	else bad "$sc: palette default"; fi
done
if python3 -c '
import json, sys
d = sys.argv[1]
def cols(n):
    return sorted(tuple(r["expect"]) for r in json.load(open(d + "/pc-" + n + ".json"))["regions"])
assert (0, 24, 96) in cols("two-planes") and (160, 8, 8) in cols("two-planes")
assert (0, 24, 96) in cols("rotate") and (160, 8, 8) in cols("rotate")
assert (0, 24, 96) in cols("revoke") and (160, 8, 8) in cols("revoke")
assert (8, 144, 8) in cols("recovery") and (160, 144, 0) in cols("recovery")
for n in ("two-planes", "rotate", "revoke", "recovery"):
    assert not {(0, 32, 128), (224, 16, 16), (240, 224, 0), (255, 255, 255)} & set(cols(n)), n
' "$root"; then ok "camera palette colours in two-planes, rotate, revoke, recovery"
else bad "camera palette colours"; fi
python3 -I "$tool" --scenario move --palette camera | python3 -c '
import json, sys
c = [r["expect"] for r in json.load(sys.stdin)["regions"]]
assert c == [[28, 28, 28]] * 2, c' && ok "move: camera checker mean" || bad "move camera"
py "$tool" --scenario zorder-alpha --step plane-alpha-50 --palette camera | python3 -c '
import json, sys
c = [r["expect"] for r in json.load(sys.stdin)["regions"]]
assert [80, 4, 4] in c and [84, 76, 8] in c, c' && ok "zorder-alpha: camera mixes" || bad "zorder-alpha camera"
py "$tool" --scenario two-planes --palette neon > /dev/null 2>&1
[ $? -eq 2 ] && ok "unknown palette exits 2" || bad "unknown palette"
py "$tool" --scenario two-planes --palette > /dev/null 2>&1
[ $? -eq 2 ] && ok "--palette without a value exits 2" || bad "palette without value"

# --match nearest (and --judge). Painter: a 400x225 picture, each named
# region filled with a given colour; with 'glare' the outer ring of that
# region (15 % of its width and height each side, about half its area) is
# near white, the inside keeps the colour. Unnamed regions keep their
# expected colour, the rest of the picture is black.
cat > "$root/mkc.py" <<'P'
import json, sys
exp = json.load(open(sys.argv[1]))
out = sys.argv[2]
paint = {}
for a in sys.argv[3:]:
    name, rgb = a.rsplit("=", 1)
    glare = name.endswith("+glare")
    paint[name[:-6] if glare else name] = (tuple(int(x) for x in rgb.split(",")), glare)
w, h = 400, 225
px = [[(0, 0, 0)] * w for _ in range(h)]
for r in exp["regions"]:
    c, glare = paint.get(r["name"], (tuple(r.get("expect", (30, 30, 30))), False))
    u0, v0, u1, v1 = r["rect"]
    x0, x1, y0, y1 = int(u0 * w), int(u1 * w) + 1, int(v0 * h), int(v1 * h) + 1
    gx, gy = 0.15 * (x1 - x0), 0.15 * (y1 - y0)
    for y in range(y0, y1):
        for x in range(x0, x1):
            ring = glare and not (x0 + gx <= x < x1 - gx and y0 + gy <= y < y1 - gy)
            px[y][x] = (250, 250, 250) if ring else c
with open(out, "wb") as f:
    f.write(b"P6\n%d %d\n255\n" % (w, h))
    for row in px:
        for p in row:
            f.write(bytes(p))
P
sej() { py "$tool" --judge "$@"; }
B="blue bottom plane" R="red top plane"
py "$tool" --scenario two-planes --palette camera --match nearest > "$root/n.json" || bad "nearest exit"
py "$tool" --scenario two-planes --palette camera --match distance > "$root/nd.json"
cmp -s "$root/nd.json" "$root/pc-two-planes.json" && ok "--match distance: same JSON as no --match" || bad "--match distance JSON"
if python3 -c '
import json, sys
m = json.load(open(sys.argv[1]))["match"]
assert m["rule"] == "nearest" and m["palette"] == "camera", m
assert m["inset"] == 0.2 and m["ratio"] == 0.75, m
names = [c["name"] for c in m["candidates"]]
assert names[:8] == ["BLUE", "RED", "GREEN", "YELLOW", "WHITE", "BLACK", "GREY", "RED_HALF"], names
assert {"name": "WHITE", "colour": [128, 128, 128]} in m["candidates"]
' "$root/n.json"; then ok "nearest: match block with the camera palette"; else bad "nearest match block"; fi
py "$tool" --scenario video-ui --palette camera --match nearest | python3 -c '
import json, sys
c = {x["name"]: x["colour"] for x in json.load(sys.stdin)["match"]["candidates"]}
assert c["expect of red video plane"] == [255, 0, 0] and c["expect of dark grey ui bar"] == [32, 32, 32], c
' && ok "nearest: non-palette expected colours become candidates" || bad "nearest extra candidates"
# Exact colours pass both rules.
py "$root/mkc.py" "$root/n.json" "$root/n-exact.ppm"
sej "$root/n-exact.ppm" "$root/n.json" > "$root/j.log" 2>&1 && grep -q 'VERDICT: PASS' "$root/j.log" \
    && ok "nearest: exact colours pass" || { bad "nearest exact"; cat "$root/j.log"; }
# About 100 off the palette value, still clearly nearest to it: blue
# (0,24,96) shown as (0,24,196), red (160,8,8) as (255,0,0); the distance
# rule fails the picture, the nearest rule passes it.
py "$root/mkc.py" "$root/n.json" "$root/n-far.ppm" "$B=0,24,196" "$R=255,0,0"
sej "$root/n-far.ppm" "$root/n.json" > "$root/j.log" 2>&1; rc=$?
if [ $rc -eq 0 ] && grep -q '^PASS  blue bottom plane median (  0.0, 24.0,196.0) nearest BLUE' "$root/j.log" \
    && grep -q 'distance  100.0' "$root/j.log"; then ok "nearest: 100 off but nearest passes"
else bad "nearest: 100 off"; cat "$root/j.log"; fi
py "$cam" "$root/n-far.ppm" "$root/n.json" > "$root/j.log" 2>&1
[ $? -eq 1 ] && ok "camera-check (distance rule) fails the same picture" || bad "distance rule on far picture"
# Glare: about half of the red region (its outer ring) near white. The
# median over the whole region (--inset 0) is the glare and fails; the
# default inset leaves the ring out and passes.
py "$root/mkc.py" "$root/n.json" "$root/n-glare.ppm" "$R+glare=255,0,0"
sej "$root/n-glare.ppm" "$root/n.json" > "$root/j.log" 2>&1
[ $? -eq 0 ] && ok "nearest: glare at the region edge passes with the inset median" || { bad "nearest glare inset"; cat "$root/j.log"; }
py "$tool" --scenario two-planes --palette camera --match nearest --inset 0 > "$root/n0.json"
sej "$root/n-glare.ppm" "$root/n0.json" > "$root/j.log" 2>&1
[ $? -eq 1 ] && grep -q '^FAIL  red top plane .* nearest WHITE' "$root/j.log" \
    && ok "nearest: same glare fails without the inset" || { bad "nearest glare no inset"; cat "$root/j.log"; }
# Ambiguous: red shown half way between camera RED (160,8,8) and WHITE
# (128,128,128): ratio about 1, above 0.75, fails whichever is nearest.
py "$root/mkc.py" "$root/n.json" "$root/n-amb.ppm" "$R=144,68,68"
sej "$root/n-amb.ppm" "$root/n.json" > "$root/j.log" 2>&1
[ $? -eq 1 ] && grep -q '^FAIL  red top plane .* ratio 1.00 max 0.75' "$root/j.log" \
    && ok "nearest: ambiguous region (ratio above the threshold) fails" || { bad "nearest ambiguous"; cat "$root/j.log"; }
# Clearly nearest to the wrong entry: red shown as camera yellow fails.
py "$root/mkc.py" "$root/n.json" "$root/n-wrong.ppm" "$R=160,144,0"
sej "$root/n-wrong.ppm" "$root/n.json" > "$root/j.log" 2>&1
[ $? -eq 1 ] && grep -q '^FAIL  red top plane .* nearest YELLOW' "$root/j.log" \
    && ok "nearest: wrong colour fails" || { bad "nearest wrong"; cat "$root/j.log"; }
# --ratio is honoured: the 100-off picture (ratios 0.65 and 0.55) fails with --ratio 0.4.
py "$tool" --scenario two-planes --palette camera --match nearest --ratio 0.4 > "$root/n4.json"
sej "$root/n-far.ppm" "$root/n4.json" > /dev/null 2>&1
[ $? -eq 1 ] && ok "nearest: --ratio 0.4 is stricter" || bad "nearest --ratio"
# The default rule is unchanged: --judge on an EXPECT without a match block
# prints what camera-check.py prints, with its exit status.
for pic in n-exact n-far n-glare; do
    py "$cam" "$root/$pic.ppm" "$root/pc-two-planes.json" > "$root/c.log" 2>&1; c1=$?
    sej "$root/$pic.ppm" "$root/pc-two-planes.json" > "$root/s.log" 2>&1; c2=$?
    if [ $c1 -eq $c2 ] && cmp -s "$root/c.log" "$root/s.log"; then ok "default rule: --judge equals camera-check ($pic)"
    else bad "default rule differs ($pic)"; fi
done
py "$cam" "$root/hold.ppm" "$root/stop.json" --compare "$root/blank.ppm" > "$root/c.log" 2>&1; c1=$?
sej "$root/hold.ppm" "$root/stop.json" --compare "$root/blank.ppm" > "$root/s.log" 2>&1; c2=$?
[ $c1 -eq $c2 ] && cmp -s "$root/c.log" "$root/s.log" && ok "default rule: --judge --compare equals camera-check" || bad "default compare"
for s in combos stop video-ui; do
    py "$tool" --scenario $s > "$root/d1.json"; py "$tool" --scenario $s --match distance > "$root/d2.json"
    cmp -s "$root/d1.json" "$root/d2.json" || bad "$s --match distance JSON"
done
ok "--match distance JSON equals the default for combos, stop, video-ui"
# Input errors exit 2.
for a in "--match closest" "--match" "--inset 0.1" "--match nearest --inset 0.5" "--match nearest --ratio 0" "--match nearest --ratio 1.5"; do
    # shellcheck disable=SC2086
    py "$tool" --scenario two-planes $a > /dev/null 2>&1
    [ $? -eq 2 ] || bad "exit 2 for $a"
done
ok "bad --match / --inset / --ratio exit 2"
sej "$root/n-exact.ppm" > /dev/null 2>&1; [ $? -eq 2 ] && ok "--judge without EXPECT exits 2" || bad "--judge usage"
python3 -c '
import json, sys
d = json.load(open(sys.argv[1])); d["match"]["candidates"] = d["match"]["candidates"][2:]
json.dump(d, open(sys.argv[2], "w"))' "$root/n.json" "$root/nbad.json"
sej "$root/n-exact.ppm" "$root/nbad.json" > /dev/null 2>&1
[ $? -eq 2 ] && ok "--judge: expected colour not a candidate exits 2" || bad "--judge missing candidate"

[ $fail -eq 0 ] && echo "all ok"
exit $fail
