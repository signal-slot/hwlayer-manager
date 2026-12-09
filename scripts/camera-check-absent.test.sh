#!/bin/sh
# Host test: "absent" colour expectations of camera-check.py on synthetic PPM
# pictures drawn by this script (no camera, no board). Scratch under $TMPDIR.
# Run: sh scripts/camera-check-absent.test.sh
here=$(cd "$(dirname "$0")" && pwd)
cam=$here/camera-check.py
work=$(mktemp -d "${TMPDIR:-.}/camera-check-absent.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
python3 -I - "$work" <<'P' || { echo "FAIL: generate"; exit 1; }
import json, sys
d = sys.argv[1]
W, H = 200, 120
def pic(name, cols, spot=None):
    # cols: background colour; spot: (u0,v0,u1,v1,colour) painted on top
    rows = []
    for y in range(H):
        row = bytearray()
        for x in range(W):
            c = cols
            if spot and spot[0]*W <= x < spot[2]*W and spot[1]*H <= y < spot[3]*H:
                c = spot[4]
            row += bytes(c)
        rows.append(bytes(row))
    open("%s/%s.ppm" % (d, name), "wb").write(b"P6\n%d %d\n255\n" % (W, H) + b"".join(rows))
G, M, Y = (0, 255, 0), (255, 0, 255), (255, 255, 0)
R = [0.2, 0.2, 0.8, 0.8]
pic("green", G)
pic("magenta", M)
pic("yellow", Y)
pic("spot", G, (0.4, 0.4, 0.6, 0.6, M))      # 4% of the panel, 11% of the region
pic("tiny", G, (0.49, 0.49, 0.51, 0.51, M))  # ~0.1% of the region
def exp(name, **kw):
    e = dict(rotation=0, panel="full", tolerance=40)
    e.update(kw)
    json.dump(e, open("%s/%s.json" % (d, name), "w"))
reg = [dict(name="r", rect=R, expect=list(G))]
mag = dict(colour=list(M), region="r")
reg0 = [dict(name="r", rect=R)]  # measured only, no expect
exp("old", regions=reg)
exp("abs", regions=reg, absent=[mag])
exp("only", absent=[dict(colour=list(M), rect=R)])
exp("rect", absent=[dict(colour=list(M), rect=R, name="rr")])
exp("thr", regions=reg0, absent=[dict(mag, threshold=0.5)])
exp("tight", regions=reg, absent=[dict(mag, threshold=0.0005)])
exp("two", regions=reg, absent=[mag, dict(colour=list(Y), region="r")])
exp("yel", regions=reg0, absent=[dict(colour=list(Y), region="r")])
exp("badreg", regions=reg, absent=[dict(colour=list(M), region="nope")])
exp("both", regions=reg, absent=[dict(colour=list(M), region="r", rect=R)])
exp("nocol", regions=reg, absent=[dict(region="r")])
exp("pb", regions=reg, absent=[dict(mag, picture="b")])
exp("pbc", regions=reg, absent=[dict(mag, picture="b")], compare=[dict(region="r", expect="changed")])
P
t() { # name want args...
    n=$1 want=$2; shift 2
    python3 -I "$cam" "$@" >"$work/out" 2>"$work/err"; got=$?
    if [ "$got" = "$want" ]; then echo "ok: $n"; else echo "FAIL: $n: exit $got want $want"; cat "$work/out" "$work/err"; fail=1; fi
}
w=$work
t "old file, no key, passes" 0 $w/green.ppm $w/old.json
t "old file, magenta region still judged positively" 1 $w/magenta.ppm $w/old.json
t "absent magenta on green: pass" 0 $w/green.ppm $w/abs.json
t "absent magenta on magenta: fail" 1 $w/magenta.ppm $w/abs.json
t "absent only file valid" 0 $w/green.ppm $w/only.json
t "absent only file fails when present" 1 $w/magenta.ppm $w/only.json
t "absent by rect" 0 $w/green.ppm $w/rect.json
t "absent by rect fails when present" 1 $w/magenta.ppm $w/rect.json
t "spot above default threshold fails" 1 $w/spot.ppm $w/only.json
t "tiny spot below default threshold passes" 0 $w/tiny.ppm $w/only.json
t "tiny spot above tight threshold fails" 1 $w/tiny.ppm $w/tight.json
t "spot below raised threshold passes" 0 $w/spot.ppm $w/thr.json
t "second colour absent too" 0 $w/green.ppm $w/two.json
t "yellow absent on magenta: pass" 0 $w/magenta.ppm $w/yel.json
t "unknown region is an input error" 2 $w/green.ppm $w/badreg.json
t "region and rect together is an input error" 2 $w/green.ppm $w/both.json
t "missing colour is an input error" 2 $w/green.ppm $w/nocol.json
t "picture b without --compare is an input error" 2 $w/green.ppm $w/pb.json
t "picture b checked on second picture (pass)" 0 $w/green.ppm $w/pbc.json --compare $w/yellow.ppm
t "picture b: magenta in b fails" 1 $w/green.ppm $w/pbc.json --compare $w/magenta.ppm
python3 -I "$cam" $w/magenta.ppm $w/abs.json --json >"$w/out" 2>&1
grep -q '"absent"' "$w/out" && grep -q '"fraction"' "$w/out" && echo "ok: json has absent rows" || { echo "FAIL: json"; fail=1; }
python3 -I "$cam" $w/magenta.ppm $w/abs.json >"$w/out" 2>&1
grep -q 'FAIL  absent r ' "$w/out" && echo "ok: report line" || { echo "FAIL: report line"; cat "$w/out"; fail=1; }
[ $fail = 0 ] && echo PASS || { echo FAILED; exit 1; }
