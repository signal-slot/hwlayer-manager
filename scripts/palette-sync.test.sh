#!/bin/sh
# Test that the scene palettes of tools/drm-harness/src/draw.rs (Rust,
# 0xAARRGGBB) and scripts/scenario-expect.py (PALETTES, R,G,B) agree, with a
# mutated-copy self-check. RED_HALF_PREMULTIPLIED compares its RGB only.
# Run: sh scripts/palette-sync.test.sh
# Env: DRAW_RS, SCENARIO_EXPECT override the two files (used by the self-check).
# Scratch files go under $TMPDIR.

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)
root=$(mktemp -d "${TMPDIR:-.}/palette-sync.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

cat > "$root/cmp.py" <<'P'
import importlib.util, os, re, sys
draw, exp = sys.argv[1], sys.argv[2]
src = open(draw).read()

def rgb(v):
    return ((v >> 16) & 255, (v >> 8) & 255, v & 255)

def num(s):
    return int(s.replace("_", ""), 16)

# Rust field -> Python key
FIELDS = {"blue": "BLUE", "red": "RED", "green": "GREEN", "white": "WHITE",
          "black": "BLACK", "grey": "GREY", "yellow": "YELLOW",
          "red_half_premultiplied": "RED_HALF"}
rust = {}
# harness: `pub const HARNESS: Palette = Palette { blue: colour::BLUE, ...}`
consts = dict((m.group(1), num(m.group(2))) for m in re.finditer(
    r"pub const (\w+): u32 = 0x([0-9A-Fa-f_]+);", src))
for name, fields in (("HARNESS", None), ("CAMERA", None)):
    m = re.search(r"pub const %s: Palette = Palette \{(.*?)\};" % name, src, re.S)
    if not m:
        print("FAIL: cannot find Palette::%s in %s" % (name, draw)); sys.exit(1)
    pal = {}
    for f, v in re.findall(r"(\w+):\s*([^,\n]+),", m.group(1)):
        v = v.strip()
        if v.startswith("0x"):
            pal[f] = num(v[2:])
        elif v.startswith("colour::"):
            pal[f] = consts.get(v[8:], None)
        else:
            pal[f] = None
    rust[name.lower()] = pal

spec = importlib.util.spec_from_file_location("scenario_expect", exp)
mod = importlib.util.module_from_spec(spec)
sys.modules["scenario_expect"] = mod
spec.loader.exec_module(mod)
py = mod.PALETTES

bad = 0
if sorted(rust) != sorted(py):
    print("FAIL: palette names differ: rust %s python %s" % (sorted(rust), sorted(py)))
    bad = 1
for pname in sorted(set(rust) & set(py)):
    for f, key in FIELDS.items():
        rv = rust[pname].get(f)
        if rv is None:
            print("FAIL: palette %s: field %s missing or unparsed in %s" % (pname, f, draw))
            bad = 1
            continue
        if key not in py[pname]:
            print("FAIL: palette %s: %s missing in PALETTES" % (pname, key))
            bad = 1
            continue
        a, b = rgb(rv), tuple(py[pname][key])
        if a != b:
            print("FAIL: palette %s %s: draw.rs %02X,%02X,%02X != scenario-expect.py %02X,%02X,%02X"
                  % ((pname, key) + a + b))
            bad = 1
    extra = set(py[pname]) - set(FIELDS.values())
    if extra:
        print("FAIL: palette %s: extra Python keys %s" % (pname, sorted(extra)))
        bad = 1
if not bad:
    print("palettes agree: %s, %d colours each" % (", ".join(sorted(py)), len(FIELDS)))
sys.exit(bad)
P

draw=${DRAW_RS:-$repo/tools/drm-harness/src/draw.rs}
exp=${SCENARIO_EXPECT:-$here/scenario-expect.py}

if python3 -I "$root/cmp.py" "$draw" "$exp"; then ok "Rust and Python palettes agree"
else bad "Rust and Python palettes differ"; fi

# Self-check: one value changed in a copy of each side must fail.
sed 's/yellow: 0xFFA0_9000/yellow: 0xFFA0_9001/' "$draw" > "$root/draw-mut.rs"
if cmp -s "$draw" "$root/draw-mut.rs"; then bad "self-check: Rust mutation did not apply"
elif python3 -I "$root/cmp.py" "$root/draw-mut.rs" "$exp" >"$root/out1" 2>&1; then
    bad "self-check: mutated draw.rs was accepted"
else ok "self-check: mutated draw.rs rejected ($(head -n1 "$root/out1"))"; fi

sed 's/"RED_HALF": (0x50, 0x04, 0x04)/"RED_HALF": (0x50, 0x04, 0x05)/' "$exp" > "$root/exp-mut.py"
if cmp -s "$exp" "$root/exp-mut.py"; then bad "self-check: Python mutation did not apply"
elif python3 -I "$root/cmp.py" "$draw" "$root/exp-mut.py" >"$root/out2" 2>&1; then
    bad "self-check: mutated scenario-expect.py was accepted"
else ok "self-check: mutated scenario-expect.py rejected ($(head -n1 "$root/out2"))"; fi

exit "$fail"
