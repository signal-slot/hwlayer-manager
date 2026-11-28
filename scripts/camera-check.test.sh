#!/bin/sh
# Tests for scripts/camera-check.py with synthetic pictures generated here
# (binary PPM, written by python's standard library; nothing is committed).
# Prints SKIP and exits 0 if python3 is missing. Exit 1 on a failed check.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
cc="$here/camera-check.py"
py=$(command -v python3) || { echo "SKIP: python3 not found"; exit 0; }
[ -f "$cc" ] || { echo "SKIP: camera-check.py not found"; exit 0; }
tmp=$(mktemp -d "${TMPDIR:-/tmp}/camera-check-test.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT
fails=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fails=$((fails + 1)); }
want() { # NAME EXPECTED_EXIT args...
    name=$1; code=$2; shift 2
    "$py" -I "$cc" "$@" 2>"$tmp/err" >"$tmp/out"; got=$?
    if [ "$got" = "$code" ]; then ok "$name"; else bad "$name (exit $got, want $code)"; fi
}

# Full-frame pictures, 64x32: left half red, right half blue, no surround.
cat >"$tmp/gen.py" <<'PY'
import json, sys
d = sys.argv[1]
w, h = 64, 32
def ppm(path, left, right):
    px = b"".join(bytes(left if x < w // 2 else right) for _ in range(h) for x in range(w))
    with open(path, "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (w, h) + px)
R, B = (220, 20, 20), (20, 20, 220)
ppm(d + "/pic.ppm", R, B)
ppm(d + "/other.ppm", B, R)
def regs(l, r):
    return [dict(name="left", rect=[0.1, 0.2, 0.4, 0.8], expect=l),
            dict(name="right", rect=[0.6, 0.2, 0.9, 0.8], expect=r)]
def put(n, o):
    with open(d + "/" + n, "w") as f:
        json.dump(o, f)
put("good.json", dict(rotation=0, panel="full", tolerance=30, regions=regs(R, B)))
put("bad.json", dict(rotation=0, panel="full", tolerance=30, regions=regs(B, R)))
# Explicit corners over the right half only: the left region sees blue, so
# FAIL unless --panel full replaces the file's panel.
put("corners.json", dict(rotation=0, panel=dict(corners=[[34, 0], [63, 0], [63, 31], [34, 31]]),
                         tolerance=30, regions=regs(R, B)))
put("rot180.json", dict(rotation=180, panel="full", tolerance=30, regions=regs(R, B)))
put("noname.json", dict(regions=[dict(rect=[0, 0, 1, 1])]))
with open(d + "/malformed.json", "w") as f:
    f.write("not json")
PY
"$py" -I "$tmp/gen.py" "$tmp" || { echo "SKIP: cannot generate pictures"; exit 0; }

want "full-frame picture matching EXPECT passes" 0 "$tmp/pic.ppm" "$tmp/good.json"
grep -q "VERDICT: PASS" "$tmp/out" && ok "PASS verdict printed" || bad "PASS verdict printed"
want "picture not matching EXPECT fails" 1 "$tmp/pic.ppm" "$tmp/bad.json"
grep -q "VERDICT: FAIL" "$tmp/out" && ok "FAIL verdict printed" || bad "FAIL verdict printed"
want "swapped picture fails against good EXPECT" 1 "$tmp/other.ppm" "$tmp/good.json"
want "file panel corners alone fail" 1 "$tmp/pic.ppm" "$tmp/corners.json"
want "--panel full overrides the file's panel" 0 "$tmp/pic.ppm" "$tmp/corners.json" --panel full
want "file rotation 180 fails" 1 "$tmp/pic.ppm" "$tmp/rot180.json"
want "--rotation 0 overrides the file's rotation" 0 "$tmp/pic.ppm" "$tmp/rot180.json" --rotation 0
want "--json output is accepted" 0 "$tmp/pic.ppm" "$tmp/good.json" --json
want "malformed EXPECT is a usage error" 2 "$tmp/pic.ppm" "$tmp/malformed.json"
grep -q "^error:" "$tmp/err" && ok "error message on stderr" || bad "error message on stderr"
want "region without name is a usage error" 2 "$tmp/pic.ppm" "$tmp/noname.json"
want "missing EXPECT file is a usage error" 2 "$tmp/pic.ppm" "$tmp/nonexistent.json"
want "bad --panel value is a usage error" 2 "$tmp/pic.ppm" "$tmp/good.json" --panel diagonal
want "missing arguments is a usage error" 2 "$tmp/pic.ppm"
want "self-test passes" 0 --self-test

if [ "$fails" = 0 ]; then echo "all camera-check tests passed"; exit 0; fi
echo "$fails check(s) failed"; exit 1
