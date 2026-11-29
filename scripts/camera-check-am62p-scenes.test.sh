#!/bin/sh
# Host test: scripts/camera-check.py on synthetic PPM images of the eight
# AM62P board-scene colours.
# Run: sh scripts/camera-check-am62p-scenes.test.sh
#
# Expected colours come from the host "PANEL n: corner C, left L, right R"
# lines printed by `cargo test -p composition-twoplane board_scenes
# -- --nocapture` (the same source as scripts/am62p-host-reference.sh uses;
# that script keeps only SCENE/RESULT lines, so this test reads the PANEL
# lines directly). Set PANEL_LOG=file to read a saved log instead of running
# cargo.
#
# camera-check.py takes expected colours only as [r,g,b] triples in an EXPECT
# JSON, not as names, so this test maps the names red/green/blue/black/white
# to triples (the 255/0 values are this test's own choice) and writes one
# EXPECT file per scene with three regions: corner, left, right.
#
# Checks: each scene's own image -> VERDICT: PASS; for every scene a wrong
# image (channels rotated, so red -> green -> blue) -> FAIL; an all-black image
# -> FAIL for every scene that expects any non-black colour.
#
# This tests the tool on pictures drawn by this script only. It says nothing
# about a camera, a panel or a board. Scratch files are under $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
cam=$here/camera-check.py
work=$(mktemp -d "${TMPDIR:-.}/camera-check-scenes.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

if [ -n "${PANEL_LOG:-}" ]; then
    cp "$PANEL_LOG" "$work/host.log" || exit 2
else
    (cd "$root" && cargo test -p composition-twoplane board_scenes -- --nocapture) \
        >"$work/host.log" 2>&1 || { tail -n 20 "$work/host.log"; echo "FAIL: host test"; exit 1; }
fi
grep '^PANEL ' "$work/host.log" >"$work/panel.txt"
n=$(wc -l <"$work/panel.txt")
[ "$n" -eq 8 ] || { echo "FAIL: $n PANEL lines (need 8)"; exit 1; }

cat >"$work/gen.py" <<'P'
import json, sys
panel, outdir = sys.argv[1], sys.argv[2]
RGB = dict(red=(255, 0, 0), green=(0, 255, 0), blue=(0, 0, 255),
           black=(0, 0, 0), white=(255, 255, 255))
RECT = dict(corner=(0.02, 0.02, 0.08, 0.08), left=(0.15, 0.35, 0.30, 0.65),
            right=(0.70, 0.35, 0.85, 0.65))
W, H = 200, 120
def write(path, cols):
    # corner colour is the background; left and right fill their rectangles.
    rows = []
    for y in range(H):
        row = bytearray()
        for x in range(W):
            c = cols["corner"]
            for k in ("left", "right"):
                u0, v0, u1, v1 = RECT[k]
                if u0 * W <= x < u1 * W and v0 * H <= y < v1 * H:
                    c = cols[k]
            row += bytes(c)
        rows.append(bytes(row))
    with open(path, "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (W, H) + b"".join(rows))
for line in open(panel):
    head, rest = line.split(":", 1)
    n = int(head.split()[1])
    cols = {}
    for part in rest.split(","):
        k, v = part.split()
        cols[k] = RGB[v]
    regions = [dict(name=k, rect=list(RECT[k]), expect=list(cols[k]))
               for k in ("corner", "left", "right")]
    with open("%s/e%d.json" % (outdir, n), "w") as f:
        json.dump(dict(rotation=0, panel="full", tolerance=40, regions=regions), f)
    write("%s/good%d.ppm" % (outdir, n), cols)
    write("%s/bad%d.ppm" % (outdir, n), dict((k, (v[1], v[2], v[0])) for k, v in cols.items()))
    write("%s/black%d.ppm" % (outdir, n), dict((k, (0, 0, 0)) for k in cols))
    print(n, "black" if all(v == (0, 0, 0) for v in cols.values()) else "colour")
P
python3 -I "$work/gen.py" "$work/panel.txt" "$work" >"$work/kinds.txt" || { echo "FAIL: generate"; exit 1; }

fail=0
expect() { # label picture expect want
    python3 -I "$cam" "$2" "$3" >"$work/out.log" 2>&1
    if grep -q "VERDICT: $4" "$work/out.log"; then echo "ok: $1 -> $4"
    else echo "FAIL: $1 expected $4"; cat "$work/out.log"; fail=1; fi
}
while read -r s kind; do
    expect "scene $s own image" "$work/good$s.ppm" "$work/e$s.json" PASS
    expect "scene $s wrong-colour image" "$work/bad$s.ppm" "$work/e$s.json" FAIL
    if [ "$kind" = colour ]; then
        expect "scene $s all-black image" "$work/black$s.ppm" "$work/e$s.json" FAIL
    fi
done <"$work/kinds.txt"
[ "$(wc -l <"$work/kinds.txt")" -eq 8 ] || { echo "FAIL: scene count"; fail=1; }

if [ "$fail" -eq 0 ]; then echo PASS; else echo FAIL; exit 1; fi
