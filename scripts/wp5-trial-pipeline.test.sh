#!/bin/sh
# End-to-end fixture test of the WP5 trial scripts: annotate a scene from two
# DRM state dumps, fill the TEST_ONLY column from verdicts, generate a record
# skeleton, fill it in and validate it. Fixture data only; no board access.
# Run: sh scripts/wp5-trial-pipeline.test.sh

here=$(cd "$(dirname "$0")" && pwd)
root=$(mktemp -d "${TMPDIR:-.}/wp5-pipeline.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
sa=$here/trial-scene-annotate-fixtures
tf=$here/trial-table-fill-fixtures

# stage 1: annotate
python3 -I "$here/trial-scene-annotate.py" "$sa/views.scene" \
    "$sa/views-a.state" "$sa/views-b.state" > "$root/scene" 2> "$root/scene.err"
rc=$?
[ $rc -eq 0 ] && ok "annotate exit 0" || bad "annotate exit $rc"
grep -qF 'compositor=plane:42' "$root/scene" \
    && ok "annotate: video on plane:42" || bad "annotate: video on plane:42"

# stage 2: fill the TEST_ONLY column
python3 -I "$here/trial-table-fill.py" "$tf/ui-video-mix.table" \
    "$tf/accepted.verdicts" > "$root/filled" 2> "$root/fill.err"
rc=$?
[ $rc -eq 0 ] && ok "table-fill exit 0" || bad "table-fill exit $rc"
grep -qF '| video | plane 51 | plane 51 (zpos 1) | yes | yes (observed) |' "$root/filled" \
    && ok "table-fill: video row yes (observed)" || bad "table-fill: video row"
grep -q 'not measured |$' "$root/filled" \
    && bad "table-fill: unfilled row left" || ok "table-fill: no unfilled row"

# stage 3: skeleton
rec=$root/wp5-trial-nanopc-t6-2026-12-19.md
python3 -I "$here/wp5-trial-page-skeleton.py" --board nanopc-t6 \
    --date 2026-12-19 --scene ui-video-mix > "$root/skel.md" 2> "$root/skel.err"
rc=$?
[ $rc -eq 0 ] && ok "skeleton exit 0" || bad "skeleton exit $rc"
grep -qF '### Scene ui-video-mix' "$root/skel.md" \
    && ok "skeleton: scene section" || bad "skeleton: scene section"

# stage 4: fill the skeleton in (fixture text), then validate
rows=$root/rows
grep '^| ' "$root/filled" | grep -v '^| view \|^|---' > "$rows"
awk -v rows="$rows" '
    /^\| <view> \|/ { while ((getline l < rows) > 0) print l; next }
    { print }
' "$root/skel.md" |
sed -e 's/<version, not measured>/Weston 13.0.1/' \
    -e 's/<yes or no, not measured>\. If no, the scene/dumps agree. If no, the scene/' \
    -e 's/Units back exactly as found: <SAME or the diff, not measured>/Units back exactly as found: SAME/' \
    > "$rec"
grep -q 'dumps agree' "$rec" && grep -q 'Weston 13.0.1' "$rec" \
    || bad "record fill-in"
sh "$here/check-wp5-trial-record.sh" "$rec" > "$root/check.out" 2>&1
rc=$?
[ $rc -eq 0 ] && ok "record check exit 0" || { bad "record check exit $rc"; cat "$root/check.out"; }
grep -qF "ok $rec" "$root/check.out" \
    && ok "record check: ok line" || bad "record check: ok line"

# negative: the unfilled skeleton must not pass (no Weston version line)
mkdir "$root/raw" && cp "$root/skel.md" "$root/raw/wp5-trial-nanopc-t6-2026-12-19.md"
sh "$here/check-wp5-trial-record.sh" "$root/raw/wp5-trial-nanopc-t6-2026-12-19.md" >/dev/null 2>&1
[ $? -eq 1 ] && ok "unfilled skeleton rejected" || bad "unfilled skeleton accepted"

exit $fail
