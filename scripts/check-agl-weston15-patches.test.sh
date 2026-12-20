#!/bin/sh
# Offline test for scripts/check-agl-weston15-patches.sh: local git fixtures
# in $TMPDIR, no network.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
script=$here/check-agl-weston15-patches.sh
base=${TMPDIR:-$root/target}
mkdir -p "$base"
tmp=$(mktemp -d "$base/agl15-test.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fails=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }
git_() { git -c user.name=t -c user.email=t@example.invalid "$@"; }

# --- fixtures ---
L=meta-agl-drm-lease/recipes-graphics/weston
m=$tmp/meta; mkdir -p "$m/$L/weston"
cat >"$m/$L/weston_agl-drm-lease.inc" <<'INC'
SRC_URI:append = " \
            file://0002-second.patch \
            file://0001-first.patch \
            "
INC
w=$tmp/w; mkdir -p "$w"
printf 'one\ntwo\nthree\n' >"$w/a.txt"
git init -q "$w"; git_ -C "$w" add .; git_ -C "$w" commit -q -m w
printf 'one\nTWO\nthree\n' >"$w/b.txt"; cp "$w/a.txt" "$tmp/orig"
# good patch: change line 'one' in a.txt
cp "$w/a.txt" "$tmp/a.new"; sed 's/one/uno/' "$tmp/orig" >"$tmp/a.new"
( cd "$tmp" && mkdir -p x/a && cp orig x/a/a.txt && mkdir -p y/a && cp a.new y/a/a.txt &&
  diff -u x/a/a.txt y/a/a.txt | sed 's#x/a/a.txt#a/a.txt#; s#y/a/a.txt#b/a.txt#' ) >"$m/$L/weston/0001-first.patch" || true
# bad patch: wrong context
sed 's/three/XXXX/; s/two/YYYY/' "$m/$L/weston/0001-first.patch" >"$m/$L/weston/0002-second.patch"
rm -f "$w/b.txt"
git init -q "$m"; git_ -C "$m" add .; git_ -C "$m" commit -q -m m
mc=$(git -C "$m" rev-parse HEAD); wc=$(git -C "$w" rev-parse HEAD)
# a good second patch variant for the all-pass case
cp "$m/$L/weston/0001-first.patch" "$tmp/good.patch"

run() { rc=0; out=$(env META_AGL_URL="$m" META_AGL_COMMIT=$mc WESTON_URL="$w" WESTON_COMMIT=$wc WESTON_NATIVE=0 "$@" 2>&1) || rc=$?; }

# --- argument errors ---
rc=0; out=$(sh "$script" 2>&1) || rc=$?
[ "$rc" = 2 ] && ok "no argument -> 2" || bad "no argument rc=$rc"
rc=0; out=$(sh "$script" a b 2>&1) || rc=$?
[ "$rc" = 2 ] && ok "two arguments -> 2" || bad "two arguments rc=$rc"
rc=0; out=$(sh "$script" /tmp/agl15-x 2>&1) || rc=$?
{ [ "$rc" = 2 ] && echo "$out" | grep -q '/tmp'; } && ok "/tmp refused" || bad "/tmp rc=$rc"
rc=0; out=$(WESTON_COMMIT=15.0.2 sh "$script" "$tmp/d0" 2>&1) || rc=$?
{ [ "$rc" = 2 ] && echo "$out" | grep -q '40-hex'; } && ok "tag name as pin refused" || bad "pin rc=$rc"

# --- output format: first patch fails (second applies after... order is SRC_URI) ---
run sh "$script" "$tmp/d1"
echo "$out" | grep -q '^PATCH 0002-second.patch FAILS$' && ok "bad patch FAILS" || bad "bad patch: $out"
echo "$out" | grep -q '^PATCH 0001-first.patch APPLIES$' && ok "good patch APPLIES" || bad "good patch: $out"
[ "$(echo "$out" | grep '^PATCH' | head -1 | cut -d' ' -f2)" = 0002-second.patch ] && ok "SRC_URI order" || bad "order"
echo "$out" | grep -q '^NATIVE-CONFIGURE SKIPPED WESTON_NATIVE=0$' && ok "SKIPPED with reason" || bad "native line"
{ [ "$rc" = 1 ] && echo "$out" | grep -q '^OVERALL FAIL$'; } && ok "OVERALL FAIL, rc 1" || bad "overall rc=$rc"

# --- all pass ---
cp "$tmp/good.patch" "$m/$L/weston/0002-second.patch"
git_ -C "$m" add .; git_ -C "$m" commit -q -m m2; mc=$(git -C "$m" rev-parse HEAD)
git -C "$tmp/d1/weston" status --porcelain | grep -q . && bad "weston left dirty" || ok "weston left clean"
# 0002 and 0001 are now the same patch: the second must fail on the changed tree,
# so use a distinct one-line patch for 0001 instead
cat >"$m/$L/weston/0001-first.patch" <<'P'
--- a/a.txt
+++ b/a.txt
@@ -1,3 +1,3 @@
 uno
 two
-three
+tres
P
git_ -C "$m" add .; git_ -C "$m" commit -q -m m3; mc=$(git -C "$m" rev-parse HEAD)
run sh "$script" "$tmp/d2"
{ [ "$rc" = 0 ] && echo "$out" | grep -q '^OVERALL PASS$' &&
  [ "$(echo "$out" | grep -c '^PATCH .* APPLIES$')" = 2 ]; } && ok "all APPLIES, OVERALL PASS, rc 0" || bad "pass: rc=$rc $out"
echo "$out" | grep -q "^META_AGL $mc$" && ok "full commit echoed" || bad "commit echo"

[ "$fails" = 0 ] && { echo "all passed"; exit 0; }
echo "$fails failed"; exit 1
