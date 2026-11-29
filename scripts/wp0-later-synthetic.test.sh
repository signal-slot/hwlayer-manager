#!/bin/bash
# Offline test: wp0-later-synthetic.py + camera-check.py on synthetic frames.
# Run: bash scripts/wp0-later-synthetic.test.sh
# No hardware is touched; temp files live under $TMPDIR and are removed.
# A synthetic picture checks the tools, it is never a board result.

here=$(cd "$(dirname "$0")" && pwd)
data=$here/testdata/wp0-later-synthetic
root=$(mktemp -d "${TMPDIR:-.}/wls-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
py() { python3 -I "$@"; }

# draw NAME SCENE VARIANT STEP
draw() {
    py "$here/wp0-later-synthetic.py" "$root/$1.ppm" --scene "$2" --variant "$3" --step "$4" \
        || { echo "FAIL: draw $1"; fail=1; }
}

# check_ NAME WANT EXPECT PICTURE [PICTURE2]
check_() {
    local name=$1 want=$2 exp=$3 pic=$4 rc
    if [ $# -ge 5 ]; then
        py "$here/camera-check.py" "$root/$pic.ppm" "$data/$exp.json" --compare "$root/$5.ppm" \
            >"$root/$name.out" 2>&1
    else
        py "$here/camera-check.py" "$root/$pic.ppm" "$data/$exp.json" >"$root/$name.out" 2>&1
    fi
    rc=$?
    if { [ "$want" = pass ] && [ $rc -eq 0 ]; } || { [ "$want" = fail ] && [ $rc -eq 1 ]; }; then
        echo "ok: $name: camera-check $want as wanted"
    else
        echo "FAIL: $name: want $want, camera-check exit $rc"
        cat "$root/$name.out"
        fail=1
    fi
}

draw vu-good video-ui good before
draw vu-wrong video-ui ui-under-video before
draw ph-before priority-hold good before
draw ph-after priority-hold good after
draw ph-miss-before priority-hold priority-missing before
draw ph-miss-after priority-hold priority-missing after
draw pc-stale producer-crash good stale
draw pc-fallback producer-crash good fallback
draw pc-recovered producer-crash good recovered
draw pc-gone producer-crash plane-gone stale

check_ video-ui-good pass video-ui vu-good
check_ video-ui-under-video fail video-ui vu-wrong
check_ priority-hold-good pass priority-hold ph-before ph-after
check_ priority-missing fail priority-hold ph-miss-before ph-miss-after
check_ priority-missing-after-only fail priority-hold ph-before ph-miss-after
check_ producer-crash-stale-good pass producer-crash-stale pc-stale pc-recovered
check_ producer-crash-fallback-good pass producer-crash-fallback pc-fallback pc-recovered
check_ producer-crash-not-recovered-stale fail producer-crash-stale pc-stale pc-stale
check_ producer-crash-not-recovered-fallback fail producer-crash-fallback pc-fallback pc-fallback
check_ producer-crash-plane-gone fail producer-crash-fallback pc-gone pc-recovered
check_ producer-crash-fallback-as-stale fail producer-crash-stale pc-fallback pc-recovered

[ $fail -eq 0 ] && echo "wp0-later-synthetic: all cases passed"
exit $fail
