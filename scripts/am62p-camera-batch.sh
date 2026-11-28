#!/bin/sh
# Run camera-check.py on the eight AM62P scene photographs.
# See scripts/am62p-camera-batch-README.md. Never modifies or copies photos.
here=$(cd "$(dirname "$0")" && pwd)
usage() {
    echo "usage: am62p-camera-batch.sh --photos DIR --out DIR --width W --height H [expect options...]" >&2
    exit 2
}
photos= out= width= height=
while [ $# -gt 0 ]; do
    case $1 in
    --photos) [ $# -ge 2 ] || usage; photos=$2; shift 2 ;;
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2 ;;
    --width) [ $# -ge 2 ] || usage; width=$2; shift 2 ;;
    --height) [ $# -ge 2 ] || usage; height=$2; shift 2 ;;
    --scene) echo "am62p-camera-batch.sh: --scene is set per scene" >&2; exit 2 ;;
    -h|--help) usage ;;
    *) break ;;
    esac
done
[ -n "$photos" ] && [ -n "$out" ] && [ -n "$width" ] && [ -n "$height" ] || usage
[ -d "$photos" ] || { echo "am62p-camera-batch.sh: no photo directory" >&2; exit 2; }
mkdir -p "$out/verdicts" || exit 2

pass=0 fail=0 missing=0
for n in 1 2 3 4 5 6 7 8; do
    rm -f "$out/verdicts/scene$n.txt" "$out/verdicts/scene$n.err" "$out/expect-$n.json"
    photo=
    for ext in jpg jpeg png; do
        if [ -f "$photos/scene$n.$ext" ]; then photo=$photos/scene$n.$ext; break; fi
    done
    if [ -z "$photo" ]; then
        echo "CAMERA $n MISSING"
        missing=$((missing + 1))
        continue
    fi
    if ! python3 -I "$here/am62p-scenes.py" expect --scene "$n" --width "$width" \
        --height "$height" "$@" > "$out/expect-$n.json"; then
        echo "am62p-camera-batch.sh: expect failed for scene $n" >&2
        exit 2
    fi
    python3 -I "$here/camera-check.py" "$photo" "$out/expect-$n.json" \
        > "$out/verdicts/scene$n.txt" 2> "$out/verdicts/scene$n.err"
    rc=$?
    if [ $rc -eq 0 ] && grep -q '^VERDICT: PASS' "$out/verdicts/scene$n.txt"; then
        echo "CAMERA $n PASS"
        pass=$((pass + 1))
    else
        # an input error prints no VERDICT line: the manifest then sees it as missing
        echo "CAMERA $n FAIL"
        fail=$((fail + 1))
    fi
done
echo "CAMERA SUMMARY pass=$pass fail=$fail missing=$missing of 8"
[ "$pass" -eq 8 ]
