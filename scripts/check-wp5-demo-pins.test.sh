#!/bin/sh
# Self-test for check-wp5-demo-pins.sh. Run: sh scripts/check-wp5-demo-pins.test.sh
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-wp5-demo-pins.sh
root=$(mktemp -d "${TMPDIR:-.}/cwp-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

git -C "$root" init -q . || exit 2
git -C "$root" -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m one || exit 2
sha=$(git -C "$root" rev-parse HEAD)
none=0123456789abcdef0123456789abcdef01234567

run() { DEMO_ROOT=$root sh "$script" "$1" 2>&1; }

printf 'Pinned: %s (this repository)\n' "$sha" > "$root/a.md"
out=$(run "$root/a.md"); rc=$?
[ $rc -eq 0 ] && [ "$out" = "ok $sha" ] && ok present || bad "present rc=$rc: $out"

printf 'Other project pin %s\n' "$none" > "$root/b.md"
out=$(run "$root/b.md"); rc=$?
case $out in "warn not in this repository: $none"*) [ $rc -eq 0 ] && ok foreign-warns || bad "foreign rc=$rc";; *) bad "foreign: $out";; esac

printf 'Built at %s in this repository\n' "$none" > "$root/c.md"
out=$(run "$root/c.md"); rc=$?
case $out in "missing this-repository commit: $none"*) [ $rc -eq 1 ] && ok missing-this-repo || bad "missing rc=$rc";; *) bad "missing: $out";; esac

printf 'This page was made at %s\n' "$none" > "$root/d.md"
run "$root/d.md" >/dev/null; [ $? -eq 1 ] && ok this-page || bad this-page

printf 'short abc1234 and long %s0 ignored\nno shas\n' "$sha" > "$root/e.md"
out=$(run "$root/e.md"); rc=$?
[ $rc -eq 0 ] && [ -z "$out" ] && ok ignores-non-40 || bad "non-40 rc=$rc: $out"

run "$root/nope.md" >/dev/null; [ $? -eq 2 ] && ok usage-error || bad usage-error
[ $fail -eq 0 ] && echo "all passed"
exit $fail
