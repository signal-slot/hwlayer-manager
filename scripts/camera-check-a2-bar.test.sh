#!/bin/sh
# Host test: the A2 (rotate) picture leg is judged by the per-channel median
# ("stat": "median", written by scenario-expect.py for rotate), so the moving
# 32 px white bar of scenarios.rs rotate() cannot flip the verdict; the old
# judge (the mean, an EXPECT without the stat key) can.
#
#   (a) synthetic sweep: the rotate frame (BLUE bottom plane, RED top plane of
#       (w/2, h/2) at (w/4, h/4), a BAND px WHITE bar on both planes at
#       x = (n * 8) % (width - BAND + 1)) drawn at every bar position the scene
#       draws, for 1920x1080, 1280x720, 1024x600, 800x480 and 720x1280; once
#       in the harness palette, once through the Pi 5 KVM's measured colours,
#       once with that and a mild horizontal blur plus noise. The new judge
#       must PASS at every position; the old one must change verdict somewhere
#       under the camera-like colours. A frame without the top plane must FAIL
#       at every position under the new judge.
#   (b) the three committed Pi 5 A2 pictures (run of record and rerun-A2/),
#       judged with the EXPECT board-regression.sh writes for that run
#       (expect DIR --capture kvm, 1920x1080, harness palette): the old judge
#       must give the committed .check.txt byte for byte (blue distances 58.1,
#       58.6, 39.3: FAIL, FAIL, PASS) and the new judge one verdict for all.
#
# POSIX sh, python3 -I, scratch under $TMPDIR. Run: sh scripts/camera-check-a2-bar.test.sh

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)
cc=$here/camera-check.py
se=$here/scenario-expect.py
if ! command -v python3 >/dev/null 2>&1; then
    echo "FAIL: python3 not found"; exit 1
fi
root=$(mktemp -d "${TMPDIR:-.}/cc-a2-bar.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# JPEG decoding goes the way camera-check.py goes: Pillow when present, else
# scripts/jpeg_decode.py (the decoder of camera-check-jpeg.py).
if python3 -I -c 'import PIL' >/dev/null 2>&1; then
    echo "note: JPEG decoder: Pillow"
else
    echo "note: JPEG decoder: scripts/jpeg_decode.py (no Pillow)"
fi

# ---------------------------------------------------------------- (a) sweep
if python3 -I - "$cc" "$se" <<'PYEOF'
import importlib.util
import math
import random
import sys


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


cc = load("camera_check", sys.argv[1])
se = load("scenario_expect", sys.argv[2])
PAL = se.PALETTES["harness"]
BAND = se.BAND
# Camera-like response: what the Pi 5's KVM capture shows for the harness
# palette (docs/board-regression/rpi5-2026-12-21, A2 pictures, sampled off
# the bar). The clean blue alone is 21.1 off the expected colour, so a bar
# on one or two sample columns pushes the mean across the tolerance.
PI5 = {PAL["BLUE"]: (19, 41, 126), PAL["RED"]: (196, 7, 29),
       PAL["WHITE"]: (236, 238, 240)}
MODES = ((1920, 1080), (1280, 720), (1024, 600), (800, 480), (720, 1280))
BLUR = 2        # mild blur: horizontal box of 2 * BLUR + 1 px
NOISE = 6       # mild noise: uniform -NOISE..NOISE per channel
K = 8           # noise row patterns, cycled down the picture


def expect(w, h, stat):
    exp = se.build(se.parse(["--scenario", "rotate", "--width", str(w),
                             "--height", str(h)]))
    for r in exp["regions"]:
        if stat:
            assert r.get("stat") == "median", "scenario-expect.py rotate has no stat median"
        else:
            r.pop("stat", None)
    return exp


def positions(width):
    """Every bar x the scene draws on a buffer of this width, per frame n."""
    band = min(BAND, width)
    m = width - band + 1
    return m // math.gcd(8, m), (lambda n: (n * 8) % m), band


def clean_rows(w, h, xb, xt, top_on, colour):
    """Index rows of the frame: (bottom-only row, row through the top plane)."""
    tw, tx = w // 2, w // 4
    _, _, bb = positions(w)
    _, _, bt = positions(tw)
    a = [PAL["BLUE"]] * w
    if xb is not None:
        a[xb:xb + bb] = [PAL["WHITE"]] * bb
    b = list(a)
    if top_on:
        b[tx:tx + tw] = [PAL["RED"]] * tw
        if xt is not None:
            b[tx + xt:tx + xt + bt] = [PAL["WHITE"]] * bt
    return [[colour(c) for c in a], [colour(c) for c in b]]


def post(row, lo, hi, blur, noise):
    """Bytes of row[lo:hi] after the blur and the noise pattern."""
    out = bytearray()
    w = len(row)
    for x in range(lo, hi):
        if blur:
            xs = [min(w - 1, max(0, x + d)) for d in range(-blur, blur + 1)]
            px = [sum(row[i][k] for i in xs) / len(xs) for k in range(3)]
        else:
            px = row[x]
        for k in range(3):
            v = px[k] + (noise[3 * x + k] if noise else 0)
            out.append(min(255, max(0, int(round(v)))))
    return out


def sweep(w, h, label, colour, blur=0, noisy=False, top_on=True):
    """Judge every bar position; returns the set of old and new verdicts."""
    rnd = random.Random(w * 7919 + h)
    pats = [[rnd.randint(-NOISE, NOISE) for _ in range(3 * w)] for _ in range(K)] \
        if noisy else [None]
    nb, fb, bb = positions(w)
    nt, ft, bt = positions(w // 2)
    tx, ty, th = w // 4, h // 4, h // 2
    # The frame without a bar, post-processed once; each position patches the
    # columns a bar (and the blur around it) touches.
    base_clean = clean_rows(w, h, None, None, top_on, colour)
    base = [[post(r, 0, w, blur, p) for p in pats] for r in base_clean]
    old_e, new_e = expect(w, h, False), expect(w, h, True)
    old_v, new_v = {}, {}
    worst = 0.0
    for n in range(max(nb, nt)):
        xb, xt = fb(n), ft(n)
        rows = clean_rows(w, h, xb, xt, top_on, colour)
        wins = [(xb, xb + bb)]
        if top_on:
            wins.append((tx + xt, tx + xt + bt))
        lines = []
        for t, row in enumerate(rows):
            per = []
            for k, p in enumerate(pats):
                line = bytearray(base[t][k])
                for lo, hi in wins:
                    lo, hi = max(0, lo - blur), min(w, hi + blur)
                    line[3 * lo:3 * hi] = post(row, lo, hi, blur, p)
                per.append(bytes(line))
            lines.append(per)
        out = [lines[1 if (top_on and ty <= y < ty + th) else 0][y % len(pats)]
               for y in range(h)]
        img = cc.Img(w, h, b"".join(out))
        ro, rn = cc.run(old_e, img), cc.run(new_e, img)
        old_v.setdefault(ro["pass"], []).append(xb)
        new_v.setdefault(rn["pass"], []).append(xb)
        worst = max([worst] + [r["distance"] for r in rn["regions"]])
    print("  %-9s %-22s positions %4d  old PASS %4d FAIL %4d  new PASS %4d FAIL %4d"
          "  new worst distance %5.1f tol %5.1f" % (
              "%dx%d" % (w, h), label, max(nb, nt), len(old_v.get(True, [])),
              len(old_v.get(False, [])), len(new_v.get(True, [])),
              len(new_v.get(False, [])), worst, new_e["tolerance"]))
    return old_v, new_v


fail = 0


def check(cond, what):
    global fail
    print(("ok: " if cond else "FAIL: ") + what)
    fail |= not cond


ident = lambda c: c
cam = lambda c: PI5[c]
old_flips = []
for w, h in MODES:
    for label, colour, blur, noisy in (("harness palette", ident, 0, False),
                                       ("Pi 5 KVM colours", cam, 0, False),
                                       ("Pi 5 + blur + noise", cam, BLUR, True)):
        old_v, new_v = sweep(w, h, label, colour, blur, noisy)
        check(list(new_v) == [True], "%dx%d %s: new judge PASS at every bar position"
              % (w, h, label))
        if colour is cam and len(old_v) == 2:
            old_flips.append("%dx%d %s (FAIL at bar x %d, PASS at bar x %d)" % (
                w, h, label, old_v[False][0], old_v[True][0]))
    # negative control: no top plane, the red region shows blue and the bar
    _, new_v = sweep(w, h, "no top plane", cam, top_on=False)
    check(list(new_v) == [False], "%dx%d no top plane: new judge FAIL at every bar position"
          % (w, h))
check(len(old_flips) > 0, "old (mean) judge changes verdict with the bar position: "
      + "; ".join(old_flips[:3]))
sys.exit(1 if fail else 0)
PYEOF
then ok "synthetic bar sweep"; else bad "synthetic bar sweep"; fi

# ---------------------------------------------------------------- (b) Pi 5
run=$repo/docs/board-regression/rpi5-2026-12-21
if ! sh "$here/board-regression.sh" expect "$root/exp" --capture kvm --width 1920 --height 1080 \
        >"$root/expect.log" 2>&1; then
    bad "board-regression.sh expect"; cat "$root/expect.log"
fi
new=$root/exp/A2.json
old=$root/A2-old.json
python3 -I -c '
import json, sys
e = json.load(open(sys.argv[1]))
assert all(r.get("stat") == "median" for r in e["regions"]), "no stat median in A2.json"
for r in e["regions"]:
    r.pop("stat")
e.pop("stat", None)
json.dump(e, open(sys.argv[2], "w"), indent=1)
' "$new" "$old" || bad "old EXPECT (stat key removed)"

blue() { sed -n 's/^[A-Z]*  *blue bottom plane .* distance *\([0-9.]*\) .*/\1/p' "$1"; }
near() { python3 -I -c 'import sys; sys.exit(abs(float(sys.argv[1]) - float(sys.argv[2])) > 0.2)' "$1" "$2"; }
newverdicts=
for spec in "pictures/A2-hold-start-1.jpg 58.1 FAIL" \
        "rerun-A2/pictures/A2-hold-start-1.jpg 58.6 FAIL" \
        "rerun-A2/pictures/A2-hold-start-2.jpg 39.3 PASS"; do
    set -- $spec
    pic=$run/$1 want=$2 wantv=$3
    python3 -I "$cc" "$pic" "$old" >"$root/old.txt" 2>&1
    case $? in 0) ov=PASS ;; 1) ov=FAIL ;; *) ov=ERROR ;; esac
    od=$(blue "$root/old.txt")
    if [ "$ov" = "$wantv" ] && [ -n "$od" ] && near "$od" "$want"; then
        ok "old judge $1: blue distance $od $ov (record $want $wantv)"
    else
        bad "old judge $1: blue distance ${od:-none} $ov, want $want $wantv"; cat "$root/old.txt"
    fi
    if cmp -s "$root/old.txt" "${pic%.jpg}.check.txt"; then
        ok "old judge $1: output byte-identical to the committed $(basename "${pic%.jpg}").check.txt"
    else
        bad "old judge $1: output differs from the committed check.txt"
        diff "${pic%.jpg}.check.txt" "$root/old.txt"
    fi
    python3 -I "$cc" "$pic" "$new" >"$root/new.txt" 2>&1
    case $? in 0) nv=PASS ;; 1) nv=FAIL ;; *) nv=ERROR ;; esac
    nd=$(blue "$root/new.txt")
    echo "new judge $1: blue distance ${nd:-none} $nv"
    sed 's/^/  /' "$root/new.txt"
    grep -q ' stat median$' "$root/new.txt" || bad "new judge $1: report does not name stat median"
    newverdicts="$newverdicts $nv"
done
set -- $newverdicts
if [ $# -eq 3 ] && [ "$1" = "$2" ] && [ "$2" = "$3" ] && [ "$1" != ERROR ]; then
    ok "new judge: one verdict for the three Pi 5 pictures ($1)"
else
    bad "new judge verdicts differ:$newverdicts"
fi

if [ "$fail" -ne 0 ]; then echo "camera-check-a2-bar: FAIL"; exit 1; fi
echo "camera-check-a2-bar: PASS"
exit 0
