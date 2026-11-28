#!/bin/bash
# Offline test: ltdc-picture-expect.py as the Q6 judge on synthetic
# `quadrants` frames: upright and rotate 90/180/270, reflect-x, reflect-y.
# For each transform: the frame drawn with it must pass camera-check against
# the EXPECT file for it, and fail against the EXPECT of every other one.
# Run: bash scripts/ltdc-picture-quadrants.test.sh
# No hardware is touched; temp files live under $TMPDIR and are removed.
# A synthetic picture checks the tools, it is never a board result.

here=$(cd "$(dirname "$0")" && pwd)
[ -n "${TMPDIR:-}" ] || { echo "FAIL: TMPDIR is not set"; exit 2; }
root=$(mktemp -d "$TMPDIR/lpq-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
py() { python3 -I "$@"; }
M=640x480
P=80,60,480x360
# drawn-name:expect-transform (plane_commit rotation=/reflect names)
CASES="upright:0 90:90 180:180 270:270 reflect-x:reflect-x reflect-y:reflect-y"

for c in $CASES; do
    d=${c%%:*}
    t=${c##*:}
    py "$here/ltdc-picture-quadrants.py" "$root/d-$d.ppm" $M $P "$d" \
        || { echo "FAIL: draw $d"; fail=1; continue; }
    py "$here/ltdc-picture-expect.py" --mode $M --plane $P --transform "$t" \
        --out "$root" --name "e-$d" >/dev/null 2>&1 \
        || { echo "FAIL: expect tool $t"; fail=1; }
done

for c in $CASES; do
    d=${c%%:*}
    bad=0
    py "$here/camera-check.py" "$root/d-$d.ppm" "$root/expect-e-$d.json" >"$root/o.txt" 2>&1
    rc=$?
    if [ $rc -ne 0 ]; then
        echo "FAIL: $d: right expectation judged exit $rc"; cat "$root/o.txt"; bad=1
    fi
    n=0
    for o in $CASES; do
        oo=${o%%:*}
        [ "$oo" = "$d" ] && continue
        py "$here/camera-check.py" "$root/d-$d.ppm" "$root/expect-e-$oo.json" >"$root/o.txt" 2>&1
        rc=$?
        if [ $rc -eq 1 ]; then
            n=$((n + 1))
        else
            echo "FAIL: $d: wrong expectation ($oo) not rejected, exit $rc"; bad=1
        fi
    done
    if [ $bad -eq 0 ]; then
        echo "ok: transform $d: judged right; $n wrong transforms rejected"
    else
        fail=1
    fi
done

# Pin: 90/270 expectations carry a stderr note (not offered on overlays).
err=$(py "$here/ltdc-picture-expect.py" --mode $M --plane $P --transform 90 2>&1 >/dev/null)
case $err in
    *"not offered on overlay"*) echo "ok: pinned: transform 90 prints the overlay note" ;;
    *) echo "FAIL: transform 90 note missing"; fail=1 ;;
esac

if [ $fail -eq 0 ]; then echo "ltdc-picture-quadrants: all passed"; else echo "ltdc-picture-quadrants: FAILED"; fi
exit $fail
