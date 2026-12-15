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

# 3. refusals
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
refuses "unknown option" --foo "$work/in.xcheck" "$work/x.xcheck"
refuses "edge without profile" --edge clip "$work/noorigin.xcheck" "$work/x.xcheck"
[ ! -e "$work/x.xcheck" ] && ok "no output after refusals" || bad "output left after refusal"

# 4. Reader check: liftoff-crosscheck has no parse-only subcommand for frame files
# (convert reads probe dumps; run/sweep/real need a driver or a device), so it is skipped.
echo "skip reader checks: no parse-only subcommand in liftoff-crosscheck (convert takes probe files)"

[ "$fail" = 0 ] && echo "all passed" || echo "FAILED"
exit "$fail"
