#!/bin/sh
# Offline test: picture-hook.sh on STM32MP257F-DK sized synthetic frames,
# a stand-in for the KVM capture (X-05 host baseline). No KVM, no board.
# Run: sh scripts/picture-hook-stm32.test.sh
#
# Frame size 1920x1080: the active HDMI mode in docs/platform-capabilities.md (STM32MP257 section)
# The hook takes a frame only through PICTURE_CAPTURE ("$PICTURE_CAPTURE OUT"),
# so the capture command here copies a prepared file to OUT.
# Frames are binary PPM (camera-check.py reads P6 by content, whatever the
# name). PASS frame: plane_commit's quadrants (tl red, tr green, bl blue,
# br white). FAIL frame: all black. The EXPECT file is the four quadrants with
# --panel full. Synthetic frames check the tools, never the board.
# Skips with exit 0 if python3 is missing.

here=$(cd "$(dirname "$0")" && pwd)
hook=$here/picture-hook.sh
if ! command -v python3 >/dev/null 2>&1; then
	echo "SKIP: python3 not found"; exit 0
fi
root=$(mktemp -d "${TMPDIR:-/tmp}/pichook-stm32.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

cat >"$root/gen.py" <<'PY'
import json, os, sys
root = sys.argv[1]
W, H = 1920, 1080
Q = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 255)]

def write(name, rowfn):
    with open("%s/%s.ppm" % (root, name), "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (W, H))
        for y in range(H):
            f.write(rowfn(y))

def quad_row(y):
    a, b = (Q[0], Q[1]) if y * 2 < H else (Q[2], Q[3])
    return bytes(a) * (W // 2) + bytes(b) * (W - W // 2)

write("good", quad_row)
write("blank", lambda y: bytes(3) * W)
names = ["tl", "tr", "bl", "br"]
rects = [[0.1, 0.1, 0.4, 0.4], [0.6, 0.1, 0.9, 0.4],
         [0.1, 0.6, 0.4, 0.9], [0.6, 0.6, 0.9, 0.9]]
exp = {"rotation": 0, "panel": "full", "tolerance": 30,
       "regions": [{"name": n, "rect": r, "expect": list(c)}
                   for n, r, c in zip(names, rects, Q)]}
os.mkdir(root + "/exp")
for row in ("GOODROW", "BLANKROW"):
    with open("%s/exp/%s.json" % (root, row), "w") as f:
        json.dump(exp, f)
PY
python3 -I "$root/gen.py" "$root" || { echo "FAIL: frame generation"; exit 2; }
printf '#!/bin/sh\ncp "%s" "$1"\n' "$root/good.ppm" > "$root/cap-good.sh"
printf '#!/bin/sh\ncp "%s" "$1"\n' "$root/blank.ppm" > "$root/cap-blank.sh"

export PICTURE_EXPECT_DIR=$root/exp PICTURE_DELAY=0.2 PICTURE_SHOTS=1
# run_hold NAME ROW CAPTURE_SCRIPT: hold-start, hold, hold-end; status of end.
run_hold() {
	export PICTURE_DIR=$root/$1 PICTURE_CAPTURE="sh $3"
	sh "$hook" "$2" hold-start || echo "hold-start status $?"
	sleep 2
	sh "$hook" "$2" hold-end
}
last() { tail -n 1 "$root/$1/pictures.log"; }

run_hold pass GOODROW "$root/cap-good.sh"; rc=$?
[ "$rc" -eq 0 ] && ok "quadrants frame: hook exit 0" || bad "quadrants frame: exit $rc"
case $(last pass) in *" PASS") ok "quadrants frame logged PASS" ;; *) bad "pass line: $(last pass)" ;; esac

run_hold fail BLANKROW "$root/cap-blank.sh"; rc=$?
[ "$rc" -eq 1 ] && ok "blank frame: hook exit 1" || bad "blank frame: exit $rc"
case $(last fail) in *" FAIL") ok "blank frame logged FAIL" ;; *) bad "fail line: $(last fail)" ;; esac

[ "$fail" -eq 0 ] && echo "ALL OK" || echo "FAILURES"
exit "$fail"
