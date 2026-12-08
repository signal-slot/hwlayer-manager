#!/bin/sh
# Self-test for check-doc-tags.sh.
# Run: sh scripts/check-doc-tags.test.sh
# Builds fixture files under a mktemp directory inside $TMPDIR.
# Limits: the checker has no "unknown or malformed tag" rule (a misspelt tag
# is simply no tag), so that case is covered only as "no evidence tag".
# The default docs/imx95-*.md set is run, but its findings are not asserted.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-doc-tags.sh
root=$(mktemp -d "${TMPDIR:-.}/dt-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
sha=0123456789abcdef0123456789abcdef01234567

cat > "$root/good.md" <<T
# Good
Board state (observed, 2026-11-28): remoteproc0 offline.
Read from source: <https://github.com/o/r/blob/$sha/a.c>.
Inferred: the M7 owns nothing.
T
cat > "$root/section.md" <<'T'
## Run 2026-11-28
First line.
- [observed] clk is on
- **observed** pd is on
T
printf '%s\n' '# No tags' 'plain text only' > "$root/notag.md"
cat > "$root/nodate.md" <<'T'
# Undated
Intro.
- [observed] clk is on
- unrelated: the word observed in prose is fine
T
cat > "$root/url.md" <<T
# Urls
inferred things.

see https://github.com/o/r/blob/main/a.c

far away filler
filler
filler
https://git.toradex.com/cgit/linux.git/tree/x?h=toradex-6.6 and v6.6.52
raw: https://raw.githubusercontent.com/o/r/$sha/f
tag: https://github.com/o/r/releases/tag/v1.2.3
T

printf '%s\n' '# T' 'observed on 2026-11-28: clk on' > "$root/tag-observed.md"
printf '%s\n' '# T' 'Read from source: a.c' > "$root/tag-source.md"
printf '%s\n' '# T' 'Inferred: nothing else' > "$root/tag-inferred.md"
printf '%s\n' '# T' 'OBSERVED 2026-11-28 and INFERRED' > "$root/tag-upper.md"
printf '%s\n' '# T' 'Observed: clk on' > "$root/colon-undated.md"
printf '%s\n' '# T 2026-11-28' 'Observed: clk on' > "$root/colon-heading-date.md"
printf '%s\n' '# T' 'we obsrved and infered things' > "$root/tag-typo.md"

check() { # NAME WANT_RC PATTERN ARGS...
    name=$1 want=$2 pat=$3
    shift 3
    got=$(sh "$script" "$@" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}
absent() { # NAME PATTERN ARGS...
    name=$1 pat=$2
    shift 2
    if sh "$script" "$@" 2>&1 | grep -Fq -- "$pat"; then
        echo "FAIL $name: unexpected '$pat'"; fail=1
    else
        echo "ok   $name"
    fi
}

check good-clean 0 '' "$root/good.md"
check section-date 0 '' "$root/section.md"
check no-tag 1 "notag.md:1: no evidence tag" "$root/notag.md"
check undated 1 "nodate.md:3: observed tag without" "$root/nodate.md"
absent prose-observed-ignored "nodate.md:4" "$root/nodate.md"
check url-unpinned 1 "url.md:4: git-host URL" "$root/url.md"
absent url-sha-ok "url.md:10" "$root/url.md"
absent url-tag-ok "url.md:11" "$root/url.md"
absent url-near-tag-ok "url.md:9" "$root/url.md"
check multi-file-rc 1 "notag.md:1" "$root/good.md" "$root/notag.md"
check tag-observed-only 0 '' "$root/tag-observed.md"
check tag-source-only 0 '' "$root/tag-source.md"
check tag-inferred-only 0 '' "$root/tag-inferred.md"
check tag-case-insensitive 0 '' "$root/tag-upper.md"
check colon-undated 1 "colon-undated.md:2: observed tag without" "$root/colon-undated.md"
check colon-heading-date 0 '' "$root/colon-heading-date.md"
check tag-misspelt 1 "no evidence tag" "$root/tag-typo.md"
check bad-option 2 usage --bogus
check missing-file 2 'not a file' "$root/absent.md"
# Tagged vs untagged claim in one fixture.
printf '%s\n' '# C' 'Clock is on (observed, 2026-11-28).' '# D' 'Pd is on (observed).' > "$root/claims.md"
check claim-untagged-date 1 "claims.md:4: observed tag without" "$root/claims.md"
absent claim-tagged-ok "claims.md:2" "$root/claims.md"
# An awk that fails must make the checker exit non-zero, not pass.
mkdir "$root/badawk"
printf '#!/bin/sh\necho "awk: syntax error" >&2\nexit 2\n' > "$root/badawk/awk"
chmod +x "$root/badawk/awk"
got=$(PATH="$root/badawk:$PATH" sh "$script" "$root/good.md" 2>&1); rc=$?
if [ "$rc" = 2 ] && printf '%s' "$got" | grep -q 'awk failed'; then
    echo "ok   awk-error-nonzero"
else
    echo "FAIL awk-error-nonzero: exit $rc"; fail=1
fi
# Default file set: findings are allowed, a usage error is not.
sh "$script" >/dev/null 2>&1
rc=$?
if [ "$rc" = 0 ] || [ "$rc" = 1 ]; then
    echo "ok   default-set-runs"
else
    echo "FAIL default-set-runs: exit $rc"; fail=1
fi

[ "$fail" = 0 ] && echo "all tests passed"
exit "$fail"
