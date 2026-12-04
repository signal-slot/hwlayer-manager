#!/bin/sh
# Offline test (X-05 host baseline): scripts/camera-check.py on synthetic
# STM32MP257F-DK sized frames, since the KVM capture has never delivered one.
# Run: sh scripts/camera-check-stm32.test.sh
#
# Frames are 1920x1080 (the active mode in docs/platform-capabilities.md (STM32MP257 section)),
# binary PPM (P6), which camera-check.py reads without Pillow:
#   quadrants  plane_commit's pattern=quadrants: tl red, tr green, bl blue, br white
#   solid      one solid colour
#   black      all zero
# The expectation is the four quadrant colours, read with --panel full and
# rotation 0 (a KVM picture, edge to edge).
# Finding: camera-check.py reads these frames fine. A black frame fails the
# quadrant check with --panel full (exit 1), but with --panel auto it is an
# input error (exit 2): auto detection finds no bright area.
# Standard library and POSIX shell only; camera-check.py is not modified.
# Skips with exit 0 if python3 is missing.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/camera-check.py
if ! command -v python3 >/dev/null 2>&1; then
    echo "SKIP: python3 not found"; exit 0
fi
root=$(mktemp -d "${TMPDIR:-/tmp}/cc-stm32.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0

cat >"$root/gen.py" <<'PY'
import json, sys
root = sys.argv[1]
W, H = 1920, 1080
Q = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 255)]  # tl tr bl br

def write(name, rowfn):
    with open("%s/%s.ppm" % (root, name), "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (W, H))
        for y in range(H):
            f.write(rowfn(y))

def quad_row(y):
    a, b = (Q[0], Q[1]) if y * 2 < H else (Q[2], Q[3])
    return bytes(a) * (W // 2) + bytes(b) * (W - W // 2)

write("quadrants", quad_row)
write("solid", lambda y: bytes((40, 160, 90)) * W)
write("black", lambda y: bytes(3) * W)
names = ["tl", "tr", "bl", "br"]
rects = [[0.1, 0.1, 0.4, 0.4], [0.6, 0.1, 0.9, 0.4],
         [0.1, 0.6, 0.4, 0.9], [0.6, 0.6, 0.9, 0.9]]
exp = {"rotation": 0, "panel": "full", "tolerance": 30,
       "regions": [{"name": n, "rect": r, "expect": list(c)}
                   for n, r, c in zip(names, rects, Q)]}
with open(root + "/expect.json", "w") as f:
    json.dump(exp, f)
PY
python3 -I "$root/gen.py" "$root" || { echo "FAIL: frame generation"; exit 2; }

# expect NAME WANT_CODE ARGS...
expect() {
    name=$1; want=$2; shift 2
    python3 -I "$tool" "$@" >"$root/out" 2>"$root/err"
    got=$?
    if [ "$got" = "$want" ]; then
        echo "ok: $name (exit $want)"
    else
        echo "FAIL: $name: exit $got, want $want"; cat "$root/out" "$root/err"; fail=1
    fi
}
# has NAME PATTERN: the last run's output contains PATTERN
has() {
    if cat "$root/out" "$root/err" | grep -q "$2"; then echo "ok: $1"
    else echo "FAIL: $1: no '$2'"; cat "$root/out" "$root/err"; fail=1; fi
}

e=$root/expect.json
expect "quadrants frame passes" 0 "$root/quadrants.ppm" "$e"
has "quadrants verdict" "VERDICT: PASS"
expect "solid frame fails" 1 "$root/solid.ppm" "$e"
has "solid verdict" "VERDICT: FAIL"
expect "black frame fails (panel full)" 1 "$root/black.ppm" "$e"
has "black verdict" "VERDICT: FAIL"
expect "black frame with panel auto is an input error" 2 "$root/black.ppm" "$e" --panel auto
has "black auto message" "no bright area"
expect "quadrants rotated 180 fails" 1 "$root/quadrants.ppm" "$e" --rotation 180

if [ "$fail" = 0 ]; then echo "PASS"; else echo "FAILED"; exit 1; fi
