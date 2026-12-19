#!/bin/bash
# Host test for trial-scene-annotate.py: agreeing and disagreeing dumps,
# plane and renderer annotation, token/comment/line preservation, both
# ambiguous kinds with exit 3, the CRTC selection, and error exits.
# The body is POSIX sh: run it as `sh scripts/trial-scene-annotate.test.sh`
# or `bash scripts/trial-scene-annotate.test.sh`.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/trial-scene-annotate.py
data=$here/trial-scene-annotate-fixtures
root=$(mktemp -d "${TMPDIR:-.}/tsa-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }
# strip compositor= tokens so the rest of the lines can be compared
strip() { sed -E 's/(^|[[:space:]])compositor=[^[:space:]]+//g'; }

# --- agreeing dumps: annotation, renderer view, unmatched plane -----------
out=$root/views.out
err=$root/views.err
py "$data/views.scene" "$data/views-a.state" "$data/views-b.state" \
    > "$out" 2> "$err"; rc=$?
[ $rc -eq 0 ] && ok "agreeing dumps exit 0" || bad "agreeing dumps exit $rc"
grep -qF 'compositor=plane:42' "$out" \
    && ok "video annotated plane:42" || bad "video annotated plane:42"
grep -qF 'layer panel' "$out" && grep -qF 'compositor=renderer' "$out" \
    && ok "panel annotated renderer" || bad "panel annotated renderer"
grep -qF 'compositor=plane:51  # hand-typed, must be replaced' "$out" \
    && ok "cursor plane:51 replaces typed value" || bad "cursor replace"
grep -qF 'compositor=plane:1' "$out" \
    && bad "stale compositor=plane:1 kept" || ok "stale value gone"
grep -qF 'unmatched plane 31 (renderer output?)' "$err" \
    && ok "unmatched plane 31 on stderr" || bad "unmatched plane 31"
grep -qF 'unmatched plane 42' "$err" \
    && bad "matched plane listed as unmatched" || ok "matched planes not unmatched"
strip < "$data/views.scene" > "$root/want"
strip < "$out" > "$root/got"
diff "$root/want" "$root/got" > "$root/preserve.diff" \
    && ok "all other tokens, comments and lines kept" \
    || { bad "token/comment/line preservation"; cat "$root/preserve.diff"; }

# --- --crtc: same id as the scene output, and a CRTC without planes -------
py --crtc 39 "$data/views.scene" "$data/views-a.state" "$data/views-b.state" \
    > "$root/c39.out" 2> /dev/null; rc=$?
[ $rc -eq 0 ] && diff -q "$root/c39.out" "$out" > /dev/null \
    && ok "--crtc 39 matches the scene output" || bad "--crtc 39"
py "$data/views.scene" "$data/views-a.state" "$data/views-b.state" --crtc 50 \
    > "$root/c50.out" 2> "$root/c50.err"; rc=$?
[ $rc -eq 0 ] && grep -qF 'layer video  size=640x360  format=NV12 modifier=0x0 dst=100,100,960,540 z=0 compositor=renderer' "$root/c50.out" \
    && ! grep -qF 'unmatched plane 31' "$root/c50.err" \
    && ok "--crtc 50: planes filtered, all renderer" || bad "--crtc 50: rc=$rc"

# --- disagreeing dumps: refuse, exit 1, nothing on stdout ------------------
out=$root/dis.out
err=$root/dis.err
py "$data/views.scene" "$data/views-a.state" "$data/views-c.state" \
    > "$out" 2> "$err"; rc=$?
[ $rc -eq 1 ] && ok "disagreeing dumps exit 1" || bad "disagreeing dumps exit $rc"
[ -s "$out" ] && bad "disagreeing dumps printed a scene" \
    || ok "disagreeing dumps print no scene"
grep -qiF 'do not agree' "$err" \
    && ok "disagree message on stderr" || bad "disagree message"
grep -qF 'plane 42: dst 960x540+100+100 -> 960x540+120+100' "$err" \
    && ok "difference listed" || bad "difference listed"

# --- ambiguous matches: both kinds, exit 3, clean views still annotated ----
out=$root/amb.out
err=$root/amb.err
py "$data/ambig.scene" "$data/ambig-a.state" "$data/ambig-b.state" \
    > "$out" 2> "$err"; rc=$?
[ $rc -eq 3 ] && ok "ambiguous exit 3" || bad "ambiguous exit $rc"
grep -qF 'ambiguous: layer video matches planes 42, 43' "$err" \
    && ok "one layer, two planes reported" || bad "one layer, two planes"
grep -qF 'ambiguous: plane 52 matches layers dup1 dup2' "$err" \
    && ok "two layers, one plane reported" || bad "two layers, one plane"
grep -q 'layer video' "$out" && grep -qF 'compositor=' "$out" \
    && ! grep 'layer video' "$out" | grep -qF 'compositor=' \
    && ok "ambiguous video line left unannotated" || bad "ambiguous video line"
grep -q 'layer dup1.*compositor=' "$out" \
    && bad "ambiguous dup1 line annotated" || ok "dup1 left unannotated"
grep -qF 'layer extra size=64x64   format=AR24 modifier=0x0 dst=900,400,64,64    z=3 compositor=plane:51' "$out" \
    && ok "clean extra line annotated anyway" || bad "extra annotation"

# --- errors ----------------------------------------------------------------
py > /dev/null 2>&1; [ $? -eq 2 ] && ok "no arguments exit 2" || bad "no arguments"
py "$data/views.scene" "$root/missing.state" "$data/views-b.state" \
    > /dev/null 2>&1
[ $? -eq 2 ] && ok "missing dump exit 2" || bad "missing dump"
printf 'scene empty\n' > "$root/empty.scene"
py "$root/empty.scene" "$data/views-a.state" "$data/views-b.state" \
    > /dev/null 2>&1
[ $? -eq 2 ] && ok "scene without layers exit 2" || bad "scene without layers"
printf 'layer bad size=not-a-size format=XR24 dst=0,0,1,1\n' > "$root/bad.scene"
py "$root/bad.scene" "$data/views-a.state" "$data/views-b.state" \
    > /dev/null 2>&1
[ $? -eq 2 ] && ok "unreadable layer line exit 2" || bad "unreadable layer line"

exit $fail
