#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Host test for check-signoff.sh.  Builds a throwaway git repository under
# ${TMPDIR:-.} with good, missing and mismatched sign-off commits; it never
# touches the real repository.  Run: sh scripts/check-signoff.test.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-signoff.sh
work=$(mktemp -d "${TMPDIR:-.}/signoff-test.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM

# Isolate from the caller's git setup (global/system config, hooks, an outer
# repository's GIT_DIR when run from a hook).
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL \
    GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL 2>/dev/null || true
GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM

dom=example.org
cd "$work"
git init -q .
git config user.name "Alice Author"
git config user.email "alice@$dom"
git config commit.gpgsign false

n=0
mk() { # message [--author=...]
    n=$((n + 1))
    echo "$n" >>f
    git add f
    if [ "$#" -gt 1 ]; then git commit -q "$2" -m "$1"; else git commit -q -m "$1"; fi
    git rev-parse HEAD
}
fail() { echo "FAIL: $*" >&2; cat out err >&2 2>/dev/null || true; exit 1; }
# expect <range> <exit> <label>
expect() {
    rc=0
    sh "$script" "$1" >out 2>err || rc=$?
    [ "$rc" -eq "$2" ] || fail "$3: expected exit $2, got $rc"
    echo "ok   $3"
}

r0=$(mk "base")
r1=$(mk "good commit

Signed-off-by: Alice Author <alice@$dom>")
r2=$(mk "good, email case differs, other trailers around it

Co-authored-by: Bob <bob@$dom>
Signed-off-by: Alice Author <ALICE@$dom>
Reviewed-by: Carol <carol@$dom>")
r3=$(mk "missing sign-off")
r4=$(mk "mismatched name

Signed-off-by: Mallory <alice@$dom>")
r5=$(mk "mismatched email

Signed-off-by: Alice Author <other@$dom>")
r6=$(mk "sign-off not in the trailer block

Signed-off-by: Alice Author <alice@$dom>

final paragraph is prose, so the line above is not a trailer")
r7=$(mk "sign-off by the committer only, author is Bob

Signed-off-by: Alice Author <alice@$dom>" "--author=Bob Builder <bob@$dom>")
r8=$(mk "author signs off, committer is Alice

Signed-off-by: Bob Builder <bob@$dom>" "--author=Bob Builder <bob@$dom>")
r9=$(mk "sign-off without an email

Signed-off-by: Alice Author")

expect "$r0..$r1" 0 "good"
expect "$r1..$r2" 0 "good-email-case-other-trailers"
expect "$r2..$r3" 1 "missing"
grep -q "no Signed-off-by trailer" out || fail "missing: reason not reported"
expect "$r3..$r4" 1 "mismatched-name"
grep -q "matches the author" out || fail "mismatched-name: reason not reported"
expect "$r4..$r5" 1 "mismatched-email"
expect "$r5..$r6" 1 "outside-trailer-block"
expect "$r6..$r7" 1 "committer-not-author"
grep -q "author Bob Builder" out || fail "committer-not-author: author not reported"
expect "$r7..$r8" 0 "author-signs-off"
expect "$r8..$r9" 1 "no-email"
expect "$r0..$r2" 0 "two-good"

expect "$r0..$r9" 1 "full-range"
[ "$(wc -l <out)" -eq 6 ] || fail "full-range: want 6 reported commits, got $(wc -l <out)"
grep -q "missing sign-off" out || fail "full-range: missing commit not listed"
if grep -q "good commit" out; then fail "full-range: a good commit was listed"; fi
grep -q "9 commit(s) checked, 6 without" err || fail "full-range: summary line wrong"

expect "$r9..$r9" 0 "empty-range"
expect "nosuchrev..HEAD" 2 "bad-range"
expect "--all" 2 "option-as-range"
rc=0
sh "$script" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || fail "no-args: expected exit 2, got $rc"
echo "ok   no-args"

echo "check-signoff.test.sh: ok"
