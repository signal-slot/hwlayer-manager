#!/usr/bin/env bash
# Offline test: drm-crc-parse.py on hand-made LTDC-shaped crc/data captures
# (frame counter, then one CRC word per line). Fixtures only; no hardware.
set -u
here=$(cd "$(dirname "$0")" && pwd)
parse="$here/drm-crc-parse.py"
[ -f "$parse" ] || { echo "missing $parse" >&2; exit 1; }
work=$(mktemp -d "${TMPDIR:-/var/tmp}/crc-ltdc.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT
fail=0
check() { # name want_status want_text cmd...
    local name=$1 want=$2 text=$3
    shift 3
    local out rc
    out=$(python3 -I "$parse" "$@" 2>&1)
    rc=$?
    if [ "$rc" -ne "$want" ] || ! grep -qF -- "$text" <<<"$out"; then
        echo "FAIL $name: rc=$rc (want $want), want text '$text', got:"
        echo "$out"
        fail=1
    else
        echo "ok   $name"
    fi
}

# Stable: five frames, same word.
printf '%s\n' "00000010 0xdeadbeef" "00000011 0xdeadbeef" "00000012 0xdeadbeef" \
    "00000013 0xdeadbeef" "00000014 0xdeadbeef" >"$work/stable"
# Early frames differ, then it settles (default --settle 2).
printf '%s\n' "00000010 0x11111111" "00000011 0x22222222" "00000012 0xcafef00d" \
    "00000013 0xcafef00d" "00000014 0xcafef00d" "00000015 0xcafef00d" >"$work/settled"
# Changes between frames.
printf '%s\n' "00000010 0x00001010" "00000011 0x00001011" "00000012 0x00001012" \
    "00000013 0x00001013" "00000014 0x00001014" >"$work/changing"
# Malformed lines, one unknown-counter line, rest valid.
printf '%s\n' "00000010 0xaaaaaaaa" "00000011 0xaaaaaaaa" "00000012 0xaaaaaaaa" \
    "00000013 zzzz" "garbage" "00000014" "XXXXXXXX 0x1" "00000015 0xaaaaaaaa" >"$work/malformed"
echo '["0xdeadbeef"]' >"$work/expect-hit"
echo '["0x12345678"]' >"$work/expect-miss"

check stable-show 0 "TUPLE: 0xdeadbeef" show "$work/stable"
check stable-counts 0 "frames=5 unknown=0 malformed=0" show "$work/stable"
check settle-drops-early 0 "TUPLE: 0xcafef00d" show "$work/settled"
check changing-unstable 3 "TUPLE: UNSTABLE" show "$work/changing"
check changing-compare 3 "CRC: UNSTABLE" compare "$work/changing" "$work/stable"
check malformed-skipped 0 "frames=4 unknown=1 malformed=3" show "$work/malformed"
check malformed-tuple 0 "TUPLE: 0xaaaaaaaa" show "$work/malformed"
check expect-match 0 "CRC: MATCH" compare "$work/stable" --expect "$work/expect-hit"
check expect-differ 1 "CRC: DIFFER" compare "$work/stable" --expect "$work/expect-miss"
check json-stable 0 '"verdict": "STABLE"' show "$work/stable" --json
check too-few-frames 2 "no frames left" show "$work/stable" --settle 9

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
