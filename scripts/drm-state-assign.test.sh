#!/bin/bash
# Host test for drm-state-assign.py: table, --json, agreeing and disagreeing
# --diff, the compact (cm4) dump form, and error exits.
# Run: bash scripts/drm-state-assign.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/drm-state-assign.py
data=$here/testdata/drm-state-assign
root=$(mktemp -d "${TMPDIR:-.}/dsa-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }

# table
py "$data/two-planes-a.state" > "$root/t.md"; [ $? -eq 0 ] && ok "table exit" || bad "table exit"
grep -qF '| plane | name | crtc | fb size | format | src | dst | zpos |' "$root/t.md" \
    && ok "table header" || bad "table header"
grep -qF '| 31 | plane-0 | 39 (crtc-0) | 1920x1080 | XR24 | 1920x1080+0+0 | 1920x1080+0+0 | 0 |' "$root/t.md" \
    && ok "row plane 31" || bad "row plane 31"
grep -qF '| 51 | plane-2 | 39 (crtc-0) | 256x128 | AR24 | 256x128+0+0 | 256x128+100+50 | 1 |' "$root/t.md" \
    && ok "row plane 51" || bad "row plane 51"
grep -q '| 42 |' "$root/t.md" && bad "idle plane 42 must be absent" || ok "idle plane absent"

# compact form from docs/platform-capabilities.md (BCM2711 section)
py "$data/cm4-excerpt.state" > "$root/cm4.md"
grep -qF '| 79 | plane-2 | 90 (pixelvalve-1) | 720x1280 | RG16 | 720x1280+0+0 | 720x1280+0+0 | 0 |' "$root/cm4.md" \
    && ok "compact form" || bad "compact form"

# full kernel format (observed CM4 dump): fb size must stay the framebuffer
# WxH, not the GEM object byte size printed under obj[0]:
py "$data/cm4-full-run.state" > "$root/full.md"
grep -qF '| 79 | plane-2 | 90 (pixelvalve-1) | 720x1280 | RG16 | 720x1280+0+0 | 720x1280+0+0 | 0 |' "$root/full.md" \
    && ok "full format plane 79 fb size" || bad "full format plane 79 fb size"
grep -qF '| 127 | plane-6 | 102 (pixelvalve-2) | 213x160 | AR24 | 213x160+0+0 | 213x160+250+180 | 1 |' "$root/full.md" \
    && ok "full format plane 127" || bad "full format plane 127"
grep -q '139264\|1843200' "$root/full.md" && bad "GEM byte size leaked into table" || ok "no GEM size in table"
py --json "$data/cm4-full-run.state" > "$root/full.json"
python3 -I - "$root/full.json" <<'EOF2' && ok "full format json" || bad "full format json"
import json, sys
d = json.load(open(sys.argv[1]))
p = {x["plane"]: x for x in d["planes"]}
assert p[79]["fb_size"] == "720x1280", p[79]
assert p[91]["fb_size"] == "640x480" and p[127]["fb_size"] == "213x160"
assert p[79]["allocated_by"] == "[fbcon]", p[79]
EOF2
out=$(py --diff "$data/cm4-full-run.state" "$data/cm4-full-restored.state"); rc=$?
[ $rc -eq 1 ] && printf '%s\n' "$out" | grep -qF 'plane 127: active only in A' \
    && ok "full format diff run vs restored" || bad "full format diff: $out"

# json
py --json "$data/two-planes-a.state" > "$root/a.json"
python3 -I - "$root/a.json" <<'EOF' && ok "json content" || bad "json content"
import json, sys
d = json.load(open(sys.argv[1]))
p = d["planes"]
assert [x["plane"] for x in p] == [31, 51], p
assert p[0]["crtc"] == 39 and p[0]["format"] == "XR24" and p[0]["fb_size"] == "1920x1080"
assert p[1]["dst"] == "256x128+100+50" and p[1]["zpos"] == 1
assert p[1]["allocated_by"] == "weston"
assert [c["id"] for c in d["crtcs"]] == [39, 50]
assert d["connectors"][0]["crtc"] == "crtc-0"
EOF

# diff: agreeing (only fb ids / refcounts differ)
out=$(py --diff "$data/two-planes-a.state" "$data/two-planes-b.state"); rc=$?
[ $rc -eq 0 ] && ok "agreeing diff exit 0" || bad "agreeing diff exit $rc"
case $out in AGREE:*) ok "agreeing diff text";; *) bad "agreeing diff text: $out";; esac

# diff: disagreeing (zpos swapped, plane 51 moved)
out=$(py --diff "$data/two-planes-a.state" "$data/two-planes-c.state"); rc=$?
[ $rc -eq 1 ] && ok "disagreeing diff exit 1" || bad "disagreeing diff exit $rc"
case $out in DISAGREE:*) ok "disagreeing diff text";; *) bad "disagreeing diff text: $out";; esac
for want in 'plane 31: zpos 0 -> 1' 'plane 51: zpos 1 -> 0' 'plane 51: dst 256x128+100+50 -> 256x128+120+50'; do
    printf '%s\n' "$out" | grep -qF -- "$want" && ok "diff lists '$want'" || bad "diff lists '$want'"
done

# diff: different active plane sets
out=$(py --diff "$data/two-planes-a.state" "$data/cm4-excerpt.state"); rc=$?
[ $rc -eq 1 ] && printf '%s\n' "$out" | grep -qF 'plane 79: active only in B' \
    && ok "diff plane only in B" || bad "diff plane only in B"

# errors
py --diff "$data/two-planes-a.state" > /dev/null 2>&1; [ $? -eq 2 ] && ok "diff needs two files" || bad "diff needs two files"
py "$root/missing" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing file exit 2" || bad "missing file"
echo "nothing here" > "$root/empty"
py "$root/empty" > /dev/null 2>&1; [ $? -eq 2 ] && ok "no plane block exit 2" || bad "no plane block"

exit $fail
