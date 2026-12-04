#!/bin/bash
# Test for modetest-planes-parse.py on a hand-written STM32MP257-shaped dump
# (planes 34, 42, 49; from docs/platform-capabilities.md (STM32MP257 section); no addresses).
set -u
here=$(cd "$(dirname "$0")" && pwd)
py="$here/modetest-planes-parse.py"
tmp=$(mktemp -d "${TMPDIR:-/var/tmp}/mpp.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
ck() { if eval "$2"; then echo "ok: $1"; else echo "FAIL: $1"; fail=1; fi; }

F21="AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 BG16 RG24 BG24 AR15 XR15 AR12 XR12 C8 YUYV YVYU UYVY VYUY"

# plane ID CRTC FB TYPE ZPOS ALPHA ROTVALUES ROTENUMS EXTRA_FORMATS
plane() {
  cat <<P
$1	$2	$3	0,0		0,0	0       	0x00000001
  formats: $F21 ${9:-}
  props:
	8 type:
		flags: immutable enum
		enums: Overlay=0 Primary=1 Cursor=2
		value: $4
	20 zpos:
		flags: range
		values: 0 2
		value: $5
	21 alpha:
		flags: range
		values: 0 65535
		value: $6
	22 rotation:
		flags: bitmask
		values: $7
		value: 1
	23 COLOR_ENCODING:
		flags: enum
		enums: ITU-R_BT.601_YCbCr=0 ITU-R_BT.709_YCbCr=1
		value: 1
	24 COLOR_RANGE:
		flags: enum
		enums: YCbCr_limited_range=0 YCbCr_full_range=1
		value: 0
	25 IN_FORMATS:
		flags: immutable blob
		blobs:

		value:
			01000000
		in_formats blob decoded:
			 AR24:  LINEAR(0x0)
			 XR24:  LINEAR(0x0)
P
}

# mk ALPHA_OF_42
mk() {
  echo "Planes:"
  printf 'id\tcrtc\tfb\tCRTC x,y\tx,y\tgamma size\tpossible crtcs\n'
  plane 34 41 100 1 0 65535 "rotate-0 rotate-90 rotate-180 rotate-270 reflect-x reflect-y" x
  plane 42 0 0 0 1 "$1" "rotate-0 reflect-x reflect-y" x "NV12 NV21 YU12 YV12"
  plane 49 0 0 0 2 65535 "rotate-0 reflect-x reflect-y" x
}

mk 65535 > "$tmp/a.txt"
mk 32768 > "$tmp/b.txt"

j=$(python3 -I "$py" "$tmp/a.txt"); rc=$?
ck "json exit 0" "[ $rc -eq 0 ]"
q() { printf '%s' "$j" | python3 -I -c "import json,sys; d=json.load(sys.stdin); print($1)"; }
ck "three planes" "[ \"\$(q 'sorted(d)')\" = \"['34', '42', '49']\" ]"
ck "plane 34 type Primary" "[ \"\$(q 'd[\"34\"][\"type\"]')\" = Primary ]"
ck "plane 42 type Overlay" "[ \"\$(q 'd[\"42\"][\"type\"]')\" = Overlay ]"
ck "plane 42 has 25 formats" "[ \"\$(q 'len(d[\"42\"][\"formats\"])')\" = 25 ]"
ck "plane 34 has 21 formats" "[ \"\$(q 'len(d[\"34\"][\"formats\"])')\" = 21 ]"
ck "NV12 only on 42" "[ \"\$(q '[k for k in d if \"NV12\" in d[k][\"formats\"]]')\" = \"['42']\" ]"
ck "zpos range 0 2" "[ \"\$(q 'd[\"49\"][\"zpos\"][\"range\"]')\" = '0 2' ]"
ck "zpos value 42 = 1" "[ \"\$(q 'd[\"42\"][\"zpos\"][\"value\"]')\" = 1 ]"
ck "alpha range" "[ \"\$(q 'd[\"34\"][\"alpha\"][\"range\"]')\" = '0 65535' ]"
ck "34 has rotate-90" "q 'd[\"34\"][\"rotation\"][\"value\"]' >/dev/null && python3 -I '$py' --full '$tmp/a.txt' | grep -q rotate-90"
ck "COLOR_ENCODING enums" "q 'd[\"42\"][\"COLOR_ENCODING\"][\"enums\"]' | grep -q BT.709"
ck "COLOR_RANGE value" "[ \"\$(q 'd[\"42\"][\"COLOR_RANGE\"][\"value\"]')\" = 0 ]"
ck "IN_FORMATS linear" "[ \"\$(q 'd[\"34\"][\"IN_FORMATS\"][\"XR24\"]')\" = \"['LINEAR(0x0)']\" ]"
ck "crtcs mask" "[ \"\$(q 'd[\"49\"][\"crtcs\"]')\" = 0x00000001 ]"

md=$(python3 -I "$py" --format markdown "$tmp/a.txt")
ck "markdown 5 lines" "[ \$(printf '%s\n' \"\$md\" | wc -l) -eq 5 ]"
ck "markdown plane 42 row" "printf '%s' \"\$md\" | grep -q '^| 42 | Overlay'"

python3 -I "$py" --diff "$tmp/a.txt" "$tmp/a.txt" >/dev/null; rc=$?
ck "diff same exits 0" "[ $rc -eq 0 ]"
d=$(python3 -I "$py" --diff "$tmp/a.txt" "$tmp/b.txt"); rc=$?
ck "diff changed exits 1" "[ $rc -eq 1 ]"
ck "diff names alpha on 42" "printf '%s' \"\$d\" | grep -q 'plane 42: alpha'"
ck "diff is one line" "[ \$(printf '%s\n' \"\$d\" | wc -l) -eq 1 ]"

echo "garbage" > "$tmp/g.txt"
python3 -I "$py" "$tmp/g.txt" >/dev/null 2>&1; rc=$?
ck "no planes exits 2" "[ $rc -eq 2 ]"
python3 -I "$py" "$tmp/missing" >/dev/null 2>&1; rc=$?
ck "missing file exits 2" "[ $rc -eq 2 ]"

if [ $fail -eq 0 ]; then echo PASS; else echo FAILED; fi
exit $fail
