#!/bin/sh
# Test for check-signoff.sh: builds a throwaway git repository under $TMPDIR
# with good, missing and mismatched sign-off commits and checks the report.
# Run: sh scripts/check-signoff.test.sh
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-signoff.sh
base=${TMPDIR:-}
if [ -z "$base" ]; then
    echo "check-signoff.test: TMPDIR is not set" >&2
    exit 2
fi
mkdir -p "$base" || exit 2
repo=$(mktemp -d "$base/check-signoff.XXXXXX") || exit 2
trap 'rm -rf "$repo"' EXIT HUP INT TERM
fail=0

# Isolate from the user's git configuration.
GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM
A_NAME='Alice Example' A_MAIL='alice@example.com'
GIT_AUTHOR_NAME=$A_NAME GIT_AUTHOR_EMAIL=$A_MAIL
GIT_COMMITTER_NAME=$A_NAME GIT_COMMITTER_EMAIL=$A_MAIL
export GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL

cd "$repo" || exit 2
git init -q . || exit 2
n=0
mk() { # subject body
    n=$((n + 1))
    echo "$n" > f
    git add f
    git commit -q -m "$1" -m "$2" || exit 2
}
mk base "Initial commit, outside the checked range."
git tag start
mk good "Body.

Signed-off-by: $A_NAME <$A_MAIL>"
mk good-case-email "Email case differs.

Signed-off-by: $A_NAME <ALICE@Example.com>"
mk good-second "Two trailers, the author's is second.

Signed-off-by: Bob Other <bob@example.com>
Signed-off-by: $A_NAME <$A_MAIL>"
git tag goodend
mk missing "No trailer at all."
mk mismatched "Trailer names someone else.

Signed-off-by: Bob Other <bob@example.com>"
mk wrong-email "Right name, other email.

Signed-off-by: $A_NAME <alice.other@example.com>"
mk not-trailer "Signed-off-by: $A_NAME <$A_MAIL> appears mid-paragraph,
so it is not a trailer.

Last paragraph without trailers."
mk no-brackets "Trailer without an email.

Signed-off-by: $A_NAME"

chk() { # name want-rc want-output -- args
    name=$1 rc=$2 want=$3
    shift 3
    out=$(sh "$s" "$@" 2>/dev/null)
    got=$?
    if [ "$got" != "$rc" ] || [ "$out" != "$want" ]; then
        echo "FAIL: $name (rc $got, output:"
        echo "$out"
        echo ")"
        fail=1
    else
        echo "ok: $name"
    fi
}
sh7() { git log -1 --format='%h %s' "$1"; }
au="(author $A_NAME <$A_MAIL>)"

chk all-good 0 "" start..goodend
chk findings 1 "no matching sign-off: $(sh7 HEAD) $au
missing sign-off: $(sh7 HEAD~1) $au
no matching sign-off: $(sh7 HEAD~2) $au
no matching sign-off: $(sh7 HEAD~3) $au
missing sign-off: $(sh7 HEAD~4) $au" goodend..HEAD
chk single-missing 1 "missing sign-off: $(sh7 HEAD~4) $au" HEAD~5..HEAD~4
chk empty-range 0 "" HEAD..HEAD
chk bad-range 2 "" no-such-rev..HEAD
chk no-args 2 ""
exit $fail
