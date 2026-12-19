#!/bin/sh
# Test for wp5-trial-page-skeleton.py. Usage: sh scripts/wp5-trial-page-skeleton.test.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
gen="$here/wp5-trial-page-skeleton.py"
tmp=$(mktemp -d "${TMPDIR:-$here}/wp5ps.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }

hdr='| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |'

chk() { # name file
    if (cd "$here/.." && sh scripts/check-doc-tags.sh "$2") >"$tmp/o" 2>&1; then :; else bad "$1: check-doc-tags"; cat "$tmp/o"; return; fi
    if (cd "$here/.." && sh scripts/check-no-farm-ids.sh "$2") >"$tmp/o" 2>&1; then ok "$1: checks"; else bad "$1: check-no-farm-ids"; cat "$tmp/o"; fi
}

python3 -I "$gen" --board nanopc-t6 --date 2026-12-19 --scene two-planes --scene video-overlay >"$tmp/full.md" || bad "full: generator"
chk full "$tmp/full.md"
n=$(grep -cxF "$hdr" "$tmp/full.md")
[ "$n" = 2 ] && ok "one table header per scene" || bad "table header count $n"
grep -q '^### Scene two-planes' "$tmp/full.md" && grep -q '^### Scene video-overlay' "$tmp/full.md" && ok "scene sections" || bad "scene sections"
for s in Provenance 'Capability data used' Commands 'Unit states before and after' 'Display capture' 'Not measured'; do
    grep -q "^## $s" "$tmp/full.md" || bad "section $s"
done
grep -q '^not captured' "$tmp/full.md" && ok "not captured default" || bad "not captured"
grep -q 'ssh <board>' "$tmp/full.md" && ok "board placeholder" || bad "board placeholder"

python3 -I "$gen" --board nanopc-t6 --date 2026-12-19 >"$tmp/def.md" || bad "default: generator"
chk default "$tmp/def.md"

python3 -I "$gen" --board rpi5 --date 2026-12-19 --blocked-by-image >"$tmp/blk.md" || bad "blocked: generator"
chk blocked "$tmp/blk.md"
grep -q 'blocked by image' "$tmp/blk.md" && ! grep -qxF "$hdr" "$tmp/blk.md" && ok "blocked short form" || bad "blocked short form"

python3 -I "$gen" --board rpi5 --date 2026-02-30 >/dev/null 2>&1 && bad "bad date accepted" || ok "bad date rejected"
python3 -I "$gen" --board 'Bad Board' --date 2026-12-19 >/dev/null 2>&1 && bad "bad board accepted" || ok "bad board rejected"
python3 -I "$gen" --board rpi5 --date 2026-12-19 --scene x --blocked-by-image >/dev/null 2>&1 && bad "scene+blocked accepted" || ok "scene+blocked rejected"

[ "$fail" = 0 ] && echo "all passed"
exit "$fail"
