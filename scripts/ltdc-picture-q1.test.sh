#!/bin/bash
# Offline test: the session C Q1 picture judges on synthetic frames.
# Run: bash scripts/ltdc-picture-q1.test.sh
# Cases (3ec4792b:docs/stm32mp257-session-c-runbook.md part 1): twoplane default,
# --swap-z phase 1 (normal) and phase 2 (swapped), --plane-alpha 32768.
# Each case: PASS needs camera-check PASS on the matching frame and FAIL on a
# deliberately wrong one. ltdc-picture-expect.py models quadrants, NV12 and flat
# colours only, not twoplane's two-plane blend, so Q1 is judged with
# twoplane-expect.py (the runbook's own Q1 tool) + camera-check.py, and the
# ltdc-picture-expect.py gap is a documented SKIP.
# No hardware, no network. Temp files under $TMPDIR, removed on exit.
# A synthetic picture checks the tools; it is never a board result.

here=$(cd "$(dirname "$0")" && pwd)
root=$(mktemp -d "${TMPDIR:-.}/ltdc-q1-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
py() { python3 -I "$@"; }

cat > "$root/gen.py" <<'PY'
import sys

BG, RED, BLUE, GREEN = "202020", "ff0000", "0000ff", "00ff00"
NAMES = [("background", .05, .70), ("red block", .20, .375),
         ("blue block", .80, .375), ("green block uncovered", .45, .375),
         ("overlay opaque over green", .55, .375),
         ("overlay opaque over background", .55, .70),
         ("overlay translucent over green", .65, .375),
         ("overlay translucent over background", .65, .70)]
BASE = [BG, RED, BLUE, GREEN]
# Colours of the 8 regions per scenario. Translucent values are the
# premultiplied lines of alpha-mode-expect.py (plane alpha 65535 / 32768).
SC = {
    "normal": BASE + ["ffff00", "ffff00", "807f80", "901090"],
    "swapped": BASE + [GREEN, BG, GREEN, BG],  # overlay hidden under background
    "alpha": BASE + ["80ff00", "909010", "40bf40", "581858"],
}


def write_log(path, phase, s):
    with open(path, "w") as f:
        f.write("GEOMETRY output 400x200\n")
        for (n, fx, fy), c in zip(NAMES, SC[s]):
            f.write('EXPECT phase=%s "%s" x=%d y=%d fx=%.4f fy=%.4f rgb=#%s\n'
                    % (phase, n, fx * 400, fy * 200, fx, fy, c))


def write_ppm(path, s):
    w, h = 400, 200
    px = bytearray(bytes.fromhex(BG) * (w * h))
    for (n, fx, fy), c in zip(NAMES, SC[s]):
        cx, cy = int(fx * w), int(fy * h)
        for y in range(cy - 12, cy + 12):
            for x in range(cx - 12, cx + 12):
                px[(y * w + x) * 3:(y * w + x) * 3 + 3] = bytes.fromhex(c)
    with open(path, "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (w, h) + bytes(px))


if sys.argv[1] == "log":
    write_log(sys.argv[2], sys.argv[3], sys.argv[4])
else:
    write_ppm(sys.argv[2], sys.argv[3])
PY

# judge NAME LOGPHASE EXPECT-SCENARIO GOOD-FRAME-SCENARIO WRONG-FRAME-SCENARIO
judge() {
    local name=$1 phase=$2 exp=$3 good=$4 wrong=$5 rg rw
    py "$root/gen.py" log "$root/$name.log" "$phase" "$exp" &&
        py "$here/twoplane-expect.py" "$root/$name.log" --out "$root" --phase "$phase" >/dev/null ||
        { echo "FAIL $name: expect step"; fail=1; return; }
    py "$root/gen.py" ppm "$root/$name-good.ppm" "$good"
    py "$root/gen.py" ppm "$root/$name-wrong.ppm" "$wrong"
    py "$here/camera-check.py" "$root/$name-good.ppm" "$root/expect-$phase.json" >"$root/$name-good.out" 2>&1
    rg=$?
    py "$here/camera-check.py" "$root/$name-wrong.ppm" "$root/expect-$phase.json" >"$root/$name-wrong.out" 2>&1
    rw=$?
    if [ $rg -eq 0 ] && [ $rw -eq 1 ]; then
        echo "PASS $name: matching frame PASS, wrong frame FAIL"
    else
        echo "FAIL $name: matching frame exit $rg (want 0), wrong frame exit $rw (want 1)"
        cat "$root/$name-good.out" "$root/$name-wrong.out"
        fail=1
    fi
}

# Q1 default: normal phase; wrong = z order swapped (overlay hidden).
judge q1-default normal normal normal swapped
# Q1a --swap-z phase 1 is the normal phase again.
judge q1a-swapz-phase1 normal normal normal swapped
# Q1a --swap-z phase 2: swapped phase; wrong = still in normal z order.
judge q1a-swapz-phase2 swapped swapped swapped normal
# Q1b --plane-alpha 32768: 50% blend; wrong = plane alpha ignored.
judge q1b-plane-alpha-32768 normal alpha alpha normal

# ltdc-picture-expect.py predicts quadrant/NV12/flat pictures. Check that it
# really has no plane-alpha input, then record the documented skip.
if py "$here/ltdc-picture-expect.py" --mode 400x200 --plane 0,0,400x200 --plane-alpha 32768 >/dev/null 2>&1; then
    echo "FAIL ltdc-picture-expect.py accepts --plane-alpha now; add real cases"
    fail=1
else
    echo "SKIP ltdc-picture-expect.py on Q1: no z-order or plane-alpha model (quadrants, NV12, flat colour only); Q1 judged by twoplane-expect.py + camera-check.py above"
fi

if [ $fail -eq 0 ]; then echo "ltdc-picture-q1: all passed"; else echo "ltdc-picture-q1: FAILED"; fi
exit $fail
