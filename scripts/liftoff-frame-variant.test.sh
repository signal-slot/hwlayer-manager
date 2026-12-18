#!/bin/bash
# Host test for liftoff-frame-variant.sh. Fixture-based; works in $TMPDIR.
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
tool=$here/liftoff-frame-variant.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/frame-variant-test.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }
refuses() { # name, then args
    local n=$1; shift
    "$tool" "$@" >"$work/o" 2>&1; local rc=$?
    if [ "$rc" = 2 ] && [ -s "$work/o" ]; then ok "refuses: $n"; else bad "refuses: $n (rc=$rc)"; fi
}
nocomment() { grep -v '^#' "$1"; }

bash -n "$tool" && ok "bash -n" || bad "bash -n"

# 1. --comp on the NanoPC-T6 frames equals the committed hand-made copy, comments aside.
src=$root/tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
hand=$root/docs/liftoff-board-nanopc-t6-2026-12-14-b/nanopc-t6-rk3588-comp.xcheck
"$tool" --comp "$src" "$work/comp.xcheck" || bad "--comp run"
if diff <(nocomment "$work/comp.xcheck") <(nocomment "$hand") >"$work/d"; then
    ok "--comp matches hand-made copy"
else
    bad "--comp differs from hand-made copy"; head "$work/d"
fi
[ "$(grep -c '^# Variant copy' "$work/comp.xcheck")" = 1 ] && ok "one variant comment" || bad "variant comment count"

# 2. fixture variants
cat >"$work/in.xcheck" <<'X'
xcheck 1
origin test fixture
profile generic
output 1 1920 1080 60000
X
"$tool" --comp --modeset --edge accept "$work/in.xcheck" "$work/all.xcheck" || bad "all variants run"
exp=$(printf 'xcheck 1\norigin\nliftoff-composition-layer on\nliftoff-modeset on\nprofile generic edge=accept\noutput 1 1920 1080 60000')
got=$(nocomment "$work/all.xcheck" | sed 's/^origin .*/origin/')
[ "$got" = "$exp" ] && ok "all directives, once, after origin" || { bad "all directives"; echo "$got"; }
[ "$(sed -n 2p "$work/all.xcheck" | cut -c1-6)" = origin ] && ok "origin stays line 2" || bad "origin position"
"$tool" --modeset "$work/in.xcheck" "$work/m.xcheck"
grep -q '^liftoff-modeset on$' "$work/m.xcheck" && ! grep -q composition "$work/m.xcheck" && ok "--modeset alone" || bad "--modeset alone"
printf 'xcheck 1\norigin x\nprofile generic edge=clip\n' >"$work/e.xcheck"
"$tool" --edge strict "$work/e.xcheck" "$work/e2.xcheck"
grep -qx 'profile generic edge=strict' "$work/e2.xcheck" && ok "edge rewritten" || bad "edge rewrite"

# 2b. --blend premul: every layer's blend becomes premul (also on non-alpha formats), nothing else changes.
dk=$root/tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck
"$tool" --blend premul "$dk" "$work/pm.xcheck" || bad "--blend run"
nl=$(grep -c '^[[:space:]]*layer .*blend=' "$dk")
[ "$(grep -c '^[[:space:]]*layer .*blend=premul ' "$work/pm.xcheck")" = "$nl" ] && ! grep -q '^[[:space:]]*layer .*blend=\(opaque\|coverage\)' "$work/pm.xcheck" && ok "--blend premul on all $nl layers" || bad "--blend premul layers"
if diff <(sed -E '/^[[:space:]]*layer /s/blend=[a-z]+/blend=X/' "$dk") <(grep -v '^# Variant copy' "$work/pm.xcheck" | sed -E '/^[[:space:]]*layer /s/blend=[a-z]+/blend=X/') >/dev/null; then
    ok "--blend changes only blend words"
else
    bad "--blend changed more than blend words"
fi
grep -A1 '^origin' "$work/pm.xcheck" | tail -1 | grep -q '^# Variant copy (liftoff-frame-variant.sh): layer blend=premul' && ok "--blend variant comment after origin" || bad "--blend comment"
"$tool" --modeset --blend premul "$dk" "$work/pmm.xcheck" || bad "--modeset --blend run"
grep -qx 'liftoff-modeset on' "$work/pmm.xcheck" && [ "$(grep -c 'blend=premul ' "$work/pmm.xcheck")" -ge "$nl" ] && [ "$(grep -c '^# Variant copy' "$work/pmm.xcheck")" = 1 ] && grep -q '^# Variant copy.*liftoff-modeset on; layer blend=premul' "$work/pmm.xcheck" && ok "--modeset + --blend combined" || bad "combined case"
printf 'xcheck 1\norigin x\nframe f\n  layer buffer=1 src=0,0,1,1 dst=0,0,1,1 z=0 alpha=65535 blend=coverage transform=normal\n' >"$work/b.xcheck"
"$tool" --blend premul "$work/b.xcheck" "$work/b2.xcheck"; grep -q 'blend=premul transform=normal' "$work/b2.xcheck" && ok "coverage -> premul" || bad "coverage rewrite"

# 2c. --comp --comp-modifier writes both directives, composition layer first, then the modifier.
"$tool" --comp --comp-modifier 0x0800000000000041 "$work/in.xcheck" "$work/cm.xcheck" || bad "--comp-modifier run"
got=$(nocomment "$work/cm.xcheck" | sed 's/^origin .*/origin/')
exp=$(printf 'xcheck 1\norigin\nliftoff-composition-layer on\nliftoff-composition-modifier 0x0800000000000041\nprofile generic\noutput 1 1920 1080 60000')
[ "$got" = "$exp" ] && ok "--comp-modifier: both directives after origin" || { bad "--comp-modifier directives"; echo "$got"; }
"$tool" --comp --modeset --comp-modifier 0x0 "$work/in.xcheck" "$work/cm2.xcheck" && grep -qx 'liftoff-composition-modifier 0x0' "$work/cm2.xcheck" && grep -qx 'liftoff-modeset on' "$work/cm2.xcheck" && ok "--comp-modifier with --modeset" || bad "--comp-modifier with --modeset"
"$tool" --comp "$work/in.xcheck" "$work/c0.xcheck" && ! grep -q composition-modifier "$work/c0.xcheck" && ok "--comp alone has no modifier line" || bad "--comp alone"

# 2d. --crtc ID: scaled-range.xcheck (CRTC 1) becomes CRTC 81; only output ids change.
sr=$root/tools/liftoff-crosscheck/calibration/scaled-range.xcheck
"$tool" --crtc 81 "$sr" "$work/sr81.xcheck" || bad "--crtc run"
nf=$(grep -c '^frame ' "$sr")
[ "$(grep -c '^frame .* output=81$' "$work/sr81.xcheck")" = "$nf" ] && ! grep -Eq '^frame .* output=1( |$)|^output 1 ' "$work/sr81.xcheck" && grep -qx 'output 81 640 480 60000' "$work/sr81.xcheck" && ok "--crtc 81: no frame or output names CRTC 1 ($nf frames)" || bad "--crtc 81 rewrite"
if diff <(sed -E 's/^(output) [0-9]+/\1 N/; s/^(frame .* output)=[0-9]+/\1=N/' "$sr") <(grep -v '^# Variant copy' "$work/sr81.xcheck" | sed -E 's/^(output) [0-9]+/\1 N/; s/^(frame .* output)=[0-9]+/\1=N/') >/dev/null; then
    ok "--crtc changes only output ids"
else
    bad "--crtc changed more than output ids"
fi
"$tool" --comp --modeset --edge accept --crtc 82 "$work/in.xcheck" "$work/cc.xcheck" && grep -qx 'output 82 1920 1080 60000' "$work/cc.xcheck" && grep -qx 'liftoff-composition-layer on' "$work/cc.xcheck" && grep -qx 'profile generic edge=accept' "$work/cc.xcheck" && ok "--crtc combined with --comp --modeset --edge" || bad "--crtc combined"
"$tool" --blend premul --crtc 81 "$dk" "$work/dk81.xcheck" 2>/dev/null; [ -s "$work/dk81.xcheck" ] && ! grep -q 'blend=opaque' "$work/dk81.xcheck" && grep -q '^frame .* output=81$' "$work/dk81.xcheck" && ok "--crtc combined with --blend" || bad "--crtc with --blend"

# 2e. --apply-repeat N: line after origin, after the other directives, once.
"$tool" --apply-repeat 20 "$work/in.xcheck" "$work/ar.xcheck" || bad "--apply-repeat run"
got=$(nocomment "$work/ar.xcheck" | sed 's/^origin .*/origin/')
exp=$(printf 'xcheck 1\norigin\nliftoff-apply-repeat 20\nprofile generic\noutput 1 1920 1080 60000')
[ "$got" = "$exp" ] && ok "--apply-repeat alone" || { bad "--apply-repeat alone"; echo "$got"; }
"$tool" --comp --modeset --apply-repeat 1000 "$work/in.xcheck" "$work/ar2.xcheck" || bad "--apply-repeat combined run"
got=$(nocomment "$work/ar2.xcheck" | sed 's/^origin .*/origin/')
exp=$(printf 'xcheck 1\norigin\nliftoff-composition-layer on\nliftoff-modeset on\nliftoff-apply-repeat 1000\nprofile generic\noutput 1 1920 1080 60000')
[ "$got" = "$exp" ] && ok "--apply-repeat combined, once, after origin" || { bad "--apply-repeat combined"; echo "$got"; }
grep -q '^# Variant copy.*liftoff-apply-repeat 1000' "$work/ar2.xcheck" && ok "--apply-repeat named in variant comment" || bad "--apply-repeat comment"
refuses "already apply-repeat" --apply-repeat 5 "$work/ar.xcheck" "$work/x.xcheck"
refuses "apply-repeat zero" --apply-repeat 0 "$work/in.xcheck" "$work/x.xcheck"
refuses "apply-repeat 1001" --apply-repeat 1001 "$work/in.xcheck" "$work/x.xcheck"
refuses "apply-repeat non-numeric" --apply-repeat abc "$work/in.xcheck" "$work/x.xcheck"
refuses "apply-repeat leading zero" --apply-repeat 05 "$work/in.xcheck" "$work/x.xcheck"
refuses "apply-repeat negative" --apply-repeat -3 "$work/in.xcheck" "$work/x.xcheck"
refuses "apply-repeat missing value" --apply-repeat

# 3. refusals
refuses "crtc non-numeric" --crtc abc "$sr" "$work/x.xcheck"
refuses "crtc empty" --crtc "" "$sr" "$work/x.xcheck"
refuses "crtc negative" --crtc -1 "$sr" "$work/x.xcheck"
refuses "crtc zero" --crtc 0 "$sr" "$work/x.xcheck"
refuses "crtc too large" --crtc 4294967296 "$sr" "$work/x.xcheck"
refuses "crtc missing value" --crtc
printf 'xcheck 1\norigin x\nprofile generic\n' >"$work/noout.xcheck"
refuses "crtc without output line" --crtc 81 "$work/noout.xcheck" "$work/x.xcheck"
refuses "comp-modifier without --comp" --modeset --comp-modifier 0x41 "$work/in.xcheck" "$work/x.xcheck"
refuses "comp-modifier alone" --comp-modifier 0x41 "$work/in.xcheck" "$work/x.xcheck"
refuses "comp-modifier no 0x" --comp --comp-modifier 41 "$work/in.xcheck" "$work/x.xcheck"
refuses "comp-modifier non-hex" --comp --comp-modifier 0x1zz "$work/in.xcheck" "$work/x.xcheck"
refuses "comp-modifier too long" --comp --comp-modifier 0x08000000000000041 "$work/in.xcheck" "$work/x.xcheck"
refuses "comp-modifier missing value" --comp --comp-modifier
refuses "already comp-modifier" --comp --comp-modifier 0x41 "$work/cm.xcheck" "$work/x.xcheck"
printf 'xcheck 1\nprofile generic\n' >"$work/noorigin.xcheck"
refuses "missing origin" --comp "$work/noorigin.xcheck" "$work/x.xcheck"
refuses "already comp" --comp "$work/all.xcheck" "$work/x.xcheck"
refuses "already modeset" --modeset "$work/all.xcheck" "$work/x.xcheck"
cp "$work/in.xcheck" "$work/same.xcheck"
refuses "OUT equals IN" --comp "$work/same.xcheck" "$work/same.xcheck"
ln -s same.xcheck "$work/link.xcheck"
refuses "OUT is IN via link" --comp "$work/same.xcheck" "$work/link.xcheck"
refuses "non-xcheck input" --comp "$work/in.txt" "$work/x.xcheck"
refuses "non-xcheck output" --comp "$work/in.xcheck" "$work/x.txt"
refuses "bad edge" --edge wide "$work/in.xcheck" "$work/x.xcheck"
refuses "no variant" "$work/in.xcheck" "$work/x.xcheck"
refuses "bad blend" --blend opaque "$work/in.xcheck" "$work/x.xcheck"
refuses "blend without layers" --blend premul "$work/in.xcheck" "$work/x.xcheck"
refuses "unknown option" --foo "$work/in.xcheck" "$work/x.xcheck"
refuses "edge without profile" --edge clip "$work/noorigin.xcheck" "$work/x.xcheck"
[ ! -e "$work/x.xcheck" ] && ok "no output after refusals" || bad "output left after refusal"

# 4. Reader check: liftoff-crosscheck has no parse-only subcommand for frame files
# (convert reads probe dumps; run/sweep/real need a driver or a device), so it is skipped.
echo "skip reader checks: no parse-only subcommand in liftoff-crosscheck (convert takes probe files)"

[ "$fail" = 0 ] && echo "all passed" || echo "FAILED"
exit "$fail"
