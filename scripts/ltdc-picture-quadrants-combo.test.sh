#!/bin/bash
# Offline test: ltdc-picture-quadrants.py names combined transforms.
# Each combination is drawn at 640x480 with a plane at 80,60,480x360; the
# script must print its equivalence class (the plain transform with the same
# picture on four quadrants, or "none" for diagonal reflections). The picture
# must pass camera-check against the EXPECT of the class and fail against
# every other plain one. Run: bash scripts/ltdc-picture-quadrants-combo.test.sh
# No hardware is touched; temp files live under $TMPDIR. Synthetic only.

here=$(cd "$(dirname "$0")" && pwd)
[ -n "${TMPDIR:-}" ] || { echo "FAIL: TMPDIR is not set"; exit 2; }
root=$(mktemp -d "$TMPDIR/lpqc-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
py() { python3 -I "$@"; }
M=640x480
P=80,60,480x360
PLAIN="0 90 180 270 reflect-x reflect-y"
for t in $PLAIN; do
    py "$here/ltdc-picture-expect.py" --mode $M --plane $P --transform "$t" \
        --out "$root" --name "e-$t" >/dev/null 2>&1 \
        || { echo "FAIL: expect tool $t"; fail=1; }
done
# combination:expected class (hand-derived: rotate, then reflect)
CASES="180+reflect-x:reflect-y 180+reflect-y:reflect-x
reflect-x+reflect-y:180 reflect-y+reflect-x:180
90+reflect-x+reflect-y:270 270+reflect-x+reflect-y:90
upright+reflect-x:reflect-x 180+reflect-x+reflect-y:0
reflect-x+reflect-x:0 90+reflect-x:none 270+reflect-y:none"
for c in $CASES; do
    d=${c%%:*}
    cls=${c##*:}
    f="$root/d.ppm"
    out=$(py "$here/ltdc-picture-quadrants.py" "$f" $M $P "$d") \
        || { echo "FAIL: draw $d"; fail=1; continue; }
    want=$cls
    [ "$cls" = 0 ] && want=upright
    if [ "$out" != "$d = $want" ]; then
        echo "FAIL: $d: printed '$out', want '$d = $want'"; fail=1; continue
    fi
    bad=0; n=0
    for t in $PLAIN; do
        py "$here/camera-check.py" "$f" "$root/expect-e-$t.json" >"$root/o.txt" 2>&1
        rc=$?
        if [ "$t" = "$cls" ]; then
            [ $rc -eq 0 ] || { echo "FAIL: $d vs class $t: exit $rc"; bad=1; }
        elif [ $rc -eq 1 ]; then
            n=$((n + 1))
        else
            echo "FAIL: $d vs $t not rejected, exit $rc"; bad=1
        fi
    done
    if [ "$cls" = none ] && [ $n -ne 6 ]; then
        echo "FAIL: $d matched a plain transform"; bad=1
    fi
    if [ $bad -eq 0 ]; then
        echo "ok: $d = $want ($n other plain transforms rejected)"
    else
        fail=1
    fi
done
# Bad names are refused.
if py "$here/ltdc-picture-quadrants.py" "$root/x.ppm" $M $P 90+180 >/dev/null 2>&1; then
    echo "FAIL: two rotations accepted"; fail=1
else
    echo "ok: two rotations refused"
fi
if py "$here/ltdc-picture-quadrants.py" "$root/x.ppm" $M $P 45 >/dev/null 2>&1; then
    echo "FAIL: bad name accepted"; fail=1
else
    echo "ok: bad name refused"
fi
if [ $fail -eq 0 ]; then echo "ltdc-picture-quadrants-combo: all passed"; else echo "ltdc-picture-quadrants-combo: FAILED"; fi
exit $fail
