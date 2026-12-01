#!/bin/sh
# Host test for x2-scenarios-expect.py: the phase table, the files written, and
# a camera-check.py round trip on synthetic frames. No board.
# Run: sh scripts/x2-scenarios-expect.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/x2-scenarios-expect.py
cam=$here/camera-check.py
root=$(mktemp -d "${TMPDIR:-.}/x2se-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

# Frame painter: every region of an EXPECT file in its colour on black.
cat > "$root/mk.py" <<'P'
import json, sys
exp = json.load(open(sys.argv[1]))
w, h = 400, 225
px = [[(0, 0, 0)] * w for _ in range(h)]
for r in exp["regions"]:
    u0, v0, u1, v1 = r["rect"]
    for y in range(int(v0 * h), int(v1 * h) + 1):
        for x in range(int(u0 * w), int(u1 * w) + 1):
            px[y][x] = tuple(r["expect"])
with open(sys.argv[2], "wb") as f:
    f.write(b"P6\n%d %d\n255\n" % (w, h))
    for row in px:
        for p in row:
            f.write(bytes(p))
P

py "$tool" --list > "$root/list.txt" || bad "list exit"
[ "$(wc -l < "$root/list.txt")" -ge 11 ] && ok "list has every phase" || bad "list"
for r in A1 A2 A3 A4 A5 A6; do
    grep -q "^$r " "$root/list.txt" && ok "row $r listed" || bad "row $r listed"
done

py "$tool" --out "$root/out" > "$root/table.txt" || bad "table exit"
grep -q '^A4 revoke  *not-expressible' "$root/table.txt" && ok "A4 not expressible" || bad "A4 not expressible"
grep -q '^A3 post-stop  *unknown' "$root/table.txt" && ok "A3 post-stop unknown" || bad "A3 post-stop unknown"
grep -q '^A5 after  *unknown' "$root/table.txt" && ok "A5 after unknown" || bad "A5 after unknown"
for f in A1-master A1-kernel-lease A2-hold A3-hold A3-restart A5-before A6-before A6-after; do
    [ -f "$root/out/expect-$f.json" ] && ok "expect-$f.json written" || bad "expect-$f.json written"
done
for f in A4-revoke A3-post-stop A5-after; do
    [ ! -e "$root/out/expect-$f.json" ] && ok "no file for $f" || bad "file for $f"
done

# every EXPECT file round-trips through camera-check on a frame painted from it
for f in "$root"/out/expect-*.json; do
    n=$(basename "$f" .json)
    py "$root/mk.py" "$f" "$root/$n.ppm"
    py "$cam" "$root/$n.ppm" "$f" --panel full --rotation 0 > "$root/$n.log" 2>&1
    if [ $? -eq 0 ]; then ok "camera-check accepts $n"; else bad "camera-check $n"; cat "$root/$n.log"; fi
done

# a black frame fails
printf 'P6\n4 4\n255\n' > "$root/black.ppm"
head -c 48 /dev/zero >> "$root/black.ppm"
py "$cam" "$root/black.ppm" "$root/out/expect-A1-master.json" --panel full --rotation 0 > /dev/null 2>&1
[ $? -eq 1 ] && ok "black frame fails" || bad "black frame fails"
# the picture after the A6 recovery is not the one before the loss
py "$cam" "$root/expect-A6-after.ppm" "$root/out/expect-A6-before.json" --panel full --rotation 0 > /dev/null 2>&1
[ $? -eq 1 ] && ok "A6 after frame fails the before expectation" || bad "A6 before/after differ"

py "$tool" --row A2,a1 --json > "$root/j.json" || bad "json exit"
py -c 'import json,sys; d=json.load(open(sys.argv[1])); assert [e["row"] for e in d]==["A1","A1","A2"], d; assert all("expect" in e for e in d)' "$root/j.json" \
    && ok "--row --json" || bad "--row --json"

py "$tool" --row A7 > /dev/null 2>&1
[ $? -eq 2 ] && ok "bad row exit 2" || bad "bad row"
py "$tool" --rotation 45 > /dev/null 2>&1
[ $? -eq 2 ] && ok "bad rotation exit 2" || bad "bad rotation"
py "$tool" --bogus > /dev/null 2>&1
[ $? -eq 2 ] && ok "unknown option exit 2" || bad "unknown option"

# the README names the board results the expectations were checked against
readme=$here/x2-scenarios-expect-README.md
grep -q 'Checked against the 2026-11-30 X2 results' "$readme" && grep -q 'ALLOW_MODESET' "$readme" \
    && ok "README names the 2026-11-30 results" || bad "README names the 2026-11-30 results"
# no A1-A6 phase depends on pixel alpha: the expected colours are opaque RGB
py "$tool" --json > "$root/all.json"
py -c 'import json,sys; d=json.load(open(sys.argv[1])); assert all(len(r["expect"])==3 for e in d if "expect" in e for r in e["expect"]["regions"])' "$root/all.json" \
    && ok "expected colours are opaque RGB (alpha ignored by the X2 scanout)" || bad "opaque RGB colours"

exit $fail
