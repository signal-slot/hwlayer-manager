#!/bin/sh
# Test for check-no-showcase-files.sh on a fake showcase and a fake repository.
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-no-showcase-files.sh
tmp=$(mktemp -d "$TMPDIR/showcase-test.XXXXXX" 2>/dev/null || mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0
ok()  { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

sc=$tmp/sc
repo=$tmp/repo
mkdir -p "$sc/.git" "$sc/src" "$repo/docs"
big() { yes "$1" | head -c 200; }
big alpha > "$sc/src/a.txt"
big beta > "$sc/src/b.txt"
echo tiny > "$sc/src/small.txt"
: > "$sc/src/empty"
big gitonly > "$sc/.git/obj"
big lic > "$sc/LICENSE"

git init -q "$repo"
big unique > "$repo/docs/own.txt"
echo tiny > "$repo/small.txt"
: > "$repo/empty"
big lic > "$repo/LICENSE"
big gitonly > "$repo/gitobj.txt"
git -C "$repo" add -A

out=$(cd "$repo" && env -u MCUI_SHOWCASE_DIR sh "$script"); rc=$?
[ "$rc" = 0 ] && [ "$out" = "SKIP: MCUI_SHOWCASE_DIR not set" ] && ok skip-unset || bad skip-unset

out=$(cd "$repo" && MCUI_SHOWCASE_DIR=$tmp/none sh "$script"); rc=$?
[ "$rc" = 0 ] && [ "$out" = "SKIP: MCUI_SHOWCASE_DIR not set" ] && ok skip-missing-dir || bad skip-missing-dir

out=$(cd "$repo" && env -u MCUI_SHOWCASE_DIR sh "$script" --showcase "$sc"); rc=$?
if [ "$rc" = 0 ] && [ "$out" = PASS ]; then ok pass-small-allowlisted-git-ignored; else bad pass; echo "$out"; fi

big alpha > "$repo/docs/copied.txt"
git -C "$repo" add -A
out=$(cd "$repo" && MCUI_SHOWCASE_DIR=$sc sh "$script"); rc=$?
exp=$(printf 'docs/copied.txt\nFAIL: tracked files identical to showcase files')
if [ "$rc" = 1 ] && [ "$out" = "$exp" ]; then ok fail-copied-repo-path-only; else bad fail-copied; echo "$out"; fi
case $out in *"$sc"*|*src/a.txt*) bad leaks-showcase-path ;; *) ok no-showcase-path ;; esac

if [ -n "$MCUI_SHOWCASE_DIR" ] && [ -d "$MCUI_SHOWCASE_DIR" ]; then
    echo "real repository: $(cd "$here/.." && sh "$script" | tail -n 1)"
fi
exit $fail
