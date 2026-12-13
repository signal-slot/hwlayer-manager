#!/bin/sh
# Host test for fence-frame-colour.py. Run: sh scripts/fence-frame-colour.test.sh
# Pictures are generated into a mktemp directory by testdata/fence-snap/gen.py.
# Skips with exit 0 if python3 is missing.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/fence-frame-colour.py
gen=$here/testdata/fence-snap/gen.py
command -v python3 >/dev/null 2>&1 || { echo "SKIP: python3 not found"; exit 0; }
root=$(mktemp -d "${TMPDIR:-/tmp}/fence-frame-colour-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
g() { python3 -I "$gen" "$@" || { echo "FAIL: gen $*"; exit 2; }; }
run() { python3 -I "$tool" "$@"; }

for k in A B black green grey mix; do
    g "$root/$k.jpg" $k
    g "$root/$k.ppm" $k
done
g "$root/big.jpg" A 320x180

want() { # NAME FILE FRAME [options...]
    name=$1 file=$2 frame=$3; shift 3
    out=$(run "$@" "$file") && rc=0 || rc=$?
    case "$out" in
    "SCREEN-FRAME file=$(basename "$file") frame=$frame bottom="*" top="*) [ "$rc" = 0 ] && ok "$name" || bad "$name: exit $rc" ;;
    *) bad "$name: got '$out' rc=$rc" ;;
    esac
}
want "jpeg frame A" "$root/A.jpg" A
want "jpeg frame B" "$root/B.jpg" B
want "ppm frame A" "$root/A.ppm" A
want "ppm frame B" "$root/B.ppm" B
want "larger jpeg frame A" "$root/big.jpg" A
want "black is none" "$root/black.jpg" none
want "uniform green is none" "$root/green.ppm" none
want "grey is none" "$root/grey.ppm" none
want "green over blue is unknown" "$root/mix.ppm" unknown
want "rotation 180 of symmetric frame" "$root/A.ppm" A --rotation 180
want "region override" "$root/B.ppm" B --bottom-region 0.01,0.01,0.1,0.1 --top-region 0.45,0.45,0.55,0.55

# bottom patch colours are printed
out=$(run "$root/A.ppm")
case $out in *"bottom=16,192,16 top=224,16,16") ok "reports patch colours" ;; *) bad "patch colours: $out" ;; esac

# one line per picture, in order
out=$(run "$root/A.jpg" "$root/B.jpg" "$root/black.jpg")
[ "$(echo "$out" | wc -l)" -eq 3 ] && echo "$out" | sed -n 2p | grep -q 'file=B.jpg frame=B' &&
    ok "one line per picture" || bad "multi picture: $out"

# region that picks the top plane for the bottom patch: A looks mixed -> not A
out=$(run --bottom-region 0.45,0.45,0.55,0.55 "$root/A.ppm")
case $out in *frame=A*) bad "wrong region still A: $out" ;; *) ok "wrong region is not A" ;; esac

# errors
run >/dev/null 2>&1; [ $? -eq 2 ] && ok "no args exit 2" || bad "no args"
run --rotation 90 "$root/A.ppm" >/dev/null 2>&1; [ $? -eq 2 ] && ok "bad rotation exit 2" || bad "bad rotation"
run --bogus "$root/A.ppm" >/dev/null 2>&1; [ $? -eq 2 ] && ok "unknown option exit 2" || bad "unknown option"
run "$root/missing.jpg" >/dev/null 2>&1; [ $? -eq 2 ] && ok "missing file exit 2" || bad "missing file"
printf 'not a picture' >"$root/junk.jpg"
run "$root/junk.jpg" >/dev/null 2>&1; [ $? -eq 2 ] && ok "unreadable picture exit 2" || bad "junk picture"
head -c 300 "$root/A.jpg" >"$root/trunc.jpg"
run "$root/trunc.jpg" >/dev/null 2>&1; [ $? -eq 2 ] && ok "truncated jpeg exit 2" || bad "truncated jpeg"

[ $fail -eq 0 ] && echo "all fence-frame-colour tests passed"
exit $fail
