#!/bin/bash
# Offline test: camera-check.py tolerance to JPEG-like artefacts on synthetic
# frames. Run: bash scripts/camera-check-jpeg.test.sh
# Exit non-zero only if the clean or the low frame fails; medium and high are
# recorded as JPEG-ARTEFACT lines (no thresholds are tuned). Temp files live
# under $TMPDIR and are removed. Synthetic frames say nothing about real
# NanoKVM frames.

here=$(cd "$(dirname "$0")" && pwd)
root=$(mktemp -d "${TMPDIR:-.}/ccj-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
py() { python3 -I "$@"; }
M=640x480
P=80,60,480x360
fail=0

if ! py "$here/camera-check-jpeg.py" "$root" --mode $M --plane $P; then
    echo "FAIL: generate frames"
    exit 1
fi
if ! py "$here/ltdc-picture-expect.py" --mode $M --plane $P --out "$root" --name jpeg >/dev/null 2>&1; then
    echo "FAIL: expect file"
    exit 1
fi

for s in clean low medium high; do
    py "$here/camera-check.py" "$root/$s.ppm" "$root/expect-jpeg.json" >"$root/$s.out" 2>&1
    rc=$?
    if [ $rc -eq 0 ]; then v=PASS; else v=FAIL; fi
    case $s in
        clean | low)
            if [ $rc -eq 0 ]; then
                echo "ok: $s frame: camera-check PASS"
            else
                echo "FAIL: $s frame: camera-check exit $rc"
                cat "$root/$s.out"
                fail=1
            fi
            [ $s = low ] && echo "JPEG-ARTEFACT low: $v"
            ;;
        *) echo "JPEG-ARTEFACT $s: $v" ;;
    esac
done
if [ $fail -eq 0 ]; then
    echo "camera-check-jpeg: clean and low passed"
else
    echo "camera-check-jpeg: FAILED"
fi
exit $fail
