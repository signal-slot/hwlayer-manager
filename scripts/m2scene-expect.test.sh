#!/bin/sh
# Test for scripts/m2scene-expect.py: exact text for two mode sizes and the
# --plane-alpha variant, then the output run through camera-check.py's own
# checker (run()) on a picture drawn from the same scene, offline.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tool="$here/m2scene-expect.py"
fail=0

compact() { tr -d ' \n'; }

check() { # name, got, want
    if [ "$2" = "$3" ]; then
        echo "ok   $1"
    else
        echo "FAIL $1"
        echo "  got:  $2"
        echo "  want: $3"
        fail=1
    fi
}

head='{"rotation":0,"panel":"full","tolerance":40,"regions":[{"name":"base_tl","rect":[0.02,0.02,0.2,0.2],"expect":[32,32,32]},{"name":"base_br","rect":[0.85,0.8,0.98,0.98],"expect":[32,32,32]},'

got=$(timeout 60 python3 "$tool" --width 1920 --height 1080 | compact)
check "1920x1080" "$got" "$head"'{"name":"top_over_base","rect":[0.473958,0.458333,0.640625,0.625],"expect":[16,112,144]}]}'

got=$(timeout 60 python3 "$tool" --width 800 --height 480 | compact)
check "800x480" "$got" "$head"'{"name":"top_over_base","rect":[0.473125,0.458333,0.639375,0.625],"expect":[16,112,144]}]}'

got=$(timeout 60 python3 "$tool" --width 1920 --height 1080 --plane-alpha 0xffff | compact)
check "alpha 0xffff" "$got" "$head"'{"name":"top_over_base","rect":[0.473958,0.458333,0.640625,0.625],"expect":[0,192,255]}]}'

a=$(timeout 60 python3 "$tool" --width 1920 --height 1080)
b=$(timeout 60 python3 "$tool" --width 1920 --height 1080 --plane-alpha 32768)
check "decimal alpha equals default 0x8000" "$a" "$b"

c=$(timeout 60 python3 "$tool" --width 1920 --height 1080 --top-format AR24)
check "--top-format AR24 equals the default" "$a" "$c"

# 800x480: top 266x160 is even already. 1000x600: 333x200 becomes 332x200.
for f in NV12 YUYV; do
    got=$(timeout 60 python3 "$tool" --width 1000 --height 600 --top-format $f | compact)
    check "1000x600 $f" "$got" "$head"'{"name":"top_over_base","rect":[0.473,0.458333,0.639,0.625],"expect":[16,112,144]}]}'
done
got=$(timeout 60 python3 "$tool" --width 1000 --height 600 | compact)
check "1000x600 AR24" "$got" "$head"'{"name":"top_over_base","rect":[0.47325,0.458333,0.63975,0.625],"expect":[16,112,144]}]}'
got=$(timeout 60 python3 "$tool" --width 3 --height 3 --top-format NV12 | compact)
check "minimum top size 2x2" "$got" "$head"'{"name":"top_over_base","rect":[0.5,0.5,0.833333,0.833333],"expect":[16,112,144]}]}'

if timeout 60 python3 "$tool" --width 1920 --height 1080 --top-format XR24 >/dev/null 2>&1; then
    echo "FAIL --top-format XR24 accepted"
    fail=1
else
    echo "ok   --top-format XR24 rejected"
fi

if timeout 60 python3 "$tool" --width 1920 >/dev/null 2>&1; then
    echo "FAIL missing --height accepted"
    fail=1
else
    echo "ok   missing --height rejected"
fi

# Accepted by camera-check.py: draw the scene on a W x H picture (the same
# geometry as m2scene.rs scene()) and require VERDICT PASS; a picture with the
# top layer missing must fail.
for spec in "1920 1080 0x8000" "800 480 0x8000" "800 480 0xffff"; do
    set -- $spec
    out=$(timeout 100 python3 - "$here" "$1" "$2" "$3" <<'PY'
import importlib.util, json, subprocess, sys
here, w, h, alpha = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
spec = importlib.util.spec_from_file_location("cc", here + "/camera-check.py")
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)
exp = json.loads(subprocess.check_output(
    [sys.executable, here + "/m2scene-expect.py", "--width", str(w), "--height", str(h),
     "--plane-alpha", alpha]))
a = int(alpha, 16) / 65535.0
base, top = (32, 32, 32), (0, 192, 255)
mix = tuple(int(round(t * a + b * (1 - a))) for t, b in zip(top, base))
x0, y0, tw, th = w * 500 // 1280, h * 300 // 800, max(w // 3, 1), max(h // 3, 1)
def pic(with_top):
    d = bytearray()
    for y in range(h):
        for x in range(w):
            inside = with_top and x0 <= x < x0 + tw and y0 <= y < y0 + th
            d += bytes(mix if inside else base)
    return cc.Img(w, h, d)
ok = cc.run(exp, pic(True))["pass"]
bad = cc.run(exp, pic(False))["pass"]
print("PASS" if ok and not bad else "FAIL ok=%s bad=%s" % (ok, bad))
PY
    )
    check "camera-check accepts $1x$2 alpha $3" "$out" "PASS"
done

[ "$fail" = 0 ] && echo "m2scene-expect: all tests passed"
exit "$fail"
