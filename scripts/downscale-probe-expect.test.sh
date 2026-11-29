#!/bin/bash
# Self-test for downscale-probe-expect.py with synthetic downscale_probe logs.
# Run: bash scripts/downscale-probe-expect.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/downscale-probe-expect.py
root=$(mktemp -d "${TMPDIR:-.}/dpe-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# expect NAME WANT_EXIT : run the tool on $root/NAME.log
expect() {
    python3 -I "$tool" "$root/$1.log" > "$root/$1.out" 2>&1
    rc=$?
    if [ "$rc" -eq "$2" ]; then ok "$1 exit $2"; else bad "$1 exit $rc (want $2)"; cat "$root/$1.out"; fi
}
has() {
    if grep -qx "$2" "$root/$1.out"; then ok "$1: $2"; else bad "$1 lacks: $2"; cat "$root/$1.out"; fi
}

verdict='VERDICT downscale_probe: OK 1 plane(s) probed at src 1920x1080, resolution 256/65536'

# clean ladder: every axis accepts up to 8 and refuses 12
{
    echo 'DATE 2026-11-28T00:00:00Z'
    echo 'MODE 1920x1080@60Hz connector 1 crtc 2'
    for a in h v both; do
        echo "SHRINK plane=7 axis=$a src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0"
        echo "SHRINK plane=7 axis=$a src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0"
        echo "SHRINK plane=7 axis=$a src=1920x1080 dst=160x90 ratio=12.0000 test_only=rejected errno=22"
    done
    echo 'RESULT plane=7 kind=Overlay format=XR24 max_ratio_h=8.0000 max_ratio_v=8.0000 max_ratio_both=8.0000'
    echo "$verdict"
} > "$root/clean.log"
expect clean 0
has clean 'PLANE 7 h pass=1.0000..8.0000 first_refused=12.0000; v pass=1.0000..8.0000 first_refused=12.0000; both pass=1.0000..8.0000 first_refused=12.0000'
has clean 'DOWNSCALE PASS'

# non-monotonic: ratio 16 accepted although 12 was refused
{
    echo 'MODE 1920x1080@60Hz connector 1 crtc 2'
    for a in h v both; do
        echo "SHRINK plane=7 axis=$a src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0"
        echo "SHRINK plane=7 axis=$a src=1920x1080 dst=160x90 ratio=12.0000 test_only=rejected errno=22"
    done
    echo 'SHRINK plane=7 axis=h src=1920x1080 dst=120x1080 ratio=16.0000 test_only=accepted errno=0'
    echo 'RESULT plane=7 kind=Overlay format=XR24 max_ratio_h=16.0000 max_ratio_v=1.0000 max_ratio_both=1.0000'
    echo "$verdict"
} > "$root/nonmono.log"
expect nonmono 1
has nonmono 'DOWNSCALE FAIL'

# malformed: truncated log without VERDICT, and a garbled SHRINK line
{
    echo 'MODE 1920x1080@60Hz connector 1 crtc 2'
    echo 'SHRINK plane=7 axis=h src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0'
} > "$root/trunc.log"
expect trunc 1
has trunc 'DOWNSCALE FAIL'
echo 'SHRINK plane=7 axis=h ratio=oops' > "$root/garbled.log"
expect garbled 1

# unreadable file exits 2
python3 -I "$tool" "$root/missing.log" > /dev/null 2>&1
if [ $? -eq 2 ]; then ok "missing file exits 2"; else bad "missing file exit"; fi

exit $fail
