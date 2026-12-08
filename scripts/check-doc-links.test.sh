#!/bin/sh
# Self-test for check-doc-links.sh.
# Run: sh scripts/check-doc-links.test.sh
# Builds a throwaway git repository under $TMPDIR; never touches the real one.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-doc-links.sh
root=$(mktemp -d "${TMPDIR:-.}/dl-test.XXXXXX") || exit 2
case $root in /*) ;; *) root=$(cd "$root" && pwd) ;; esac
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
repo=$root/r

mkdir -p "$repo/docs" "$repo/sub dir"
cd "$repo" || exit 2
git init -q . || exit 2
echo x > code.rs
echo x > "sub dir/a b.md"
cat > docs/target.md <<'T'
# Title

## Hello, World! (v2)

## Repeat

## Repeat
T
cat > README.md <<'T'
# Readme
[ok](docs/target.md) [ok2](docs/target.md?x=1#hello-world-v2) [code](code.rs)
[ext](https://example.com/nope) [mail](mailto:a@b.c) [top](#readme)
[space](<sub dir/a b.md>) [pct](sub%20dir/a%20b.md "title")
[ref][r1]
[r1]: docs/target.md
`[inline code](nothere.md)`
``- [`double code`](nothere.md)``
```
[fenced](nothere.md)
```
T
cat > docs/bad.md <<'T'
line one
[gone](missing.md) and [dir ok](../docs)
[ref][r2]

[r2]: ../nowhere/x.md
[badanchor](target.md#nope) [dup](target.md#repeat-1) [self](#zzz)
T
git add . >/dev/null 2>&1

check() { # NAME WANT_RC PATTERN [ARGS]
    name=$1 want=$2 pat=$3
    shift 3
    got=$(sh "$script" "$@" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}
absent() { # NAME PATTERN [ARGS]
    name=$1 pat=$2
    shift 2
    if sh "$script" "$@" 2>&1 | grep -Fq -- "$pat"; then
        echo "FAIL $name: unexpected '$pat'"; fail=1
    else
        echo "ok   $name"
    fi
}

check missing-inline 1 'docs/bad.md:2: missing target missing.md'
check missing-ref 1 'docs/bad.md:5: missing target ../nowhere/x.md'
absent good-readme-clean 'README.md:'
absent code-and-fence-skipped 'nothere.md'
absent bad-anchor-ignored-by-default 'missing anchor'
check anchor-flag 1 'docs/bad.md:6: missing anchor target.md#nope' --anchors
check anchor-self 1 'docs/bad.md:6: missing anchor #zzz' --anchors
absent anchor-dup-ok 'repeat-1' --anchors
absent anchor-punct-ok 'hello-world-v2' --anchors
absent anchor-readme-ok 'README.md:' --anchors
check bad-option 2 'usage' --bogus

git rm -q -f docs/bad.md
check all-good 0 ''
check all-good-anchors 0 '' --anchors

# Fences indented by 0 to 3 spaces hide dead links (any awk); a dead link
# outside a fence still fails.
printf '# Ind\n```\n[a](dead0.md)\n```\n ~~~\n[b](dead1.md)\n ~~~\n  ```\n[c](dead2.md)\n  ```\n   ~~~\n[d](dead3.md)\n   ~~~\n' > docs/indent.md
git add . >/dev/null 2>&1
check indented-fences-ignored 0 ''
absent indented-fence-dead-unreported 'dead'
printf '[out](deadout.md)\n' >> docs/indent.md
git add . >/dev/null 2>&1
check unfenced-dead-after-fences 1 'docs/indent.md:14: missing target deadout.md'
git rm -q -f docs/indent.md

# A link to a new dated doc from another doc: it fails while the file is
# absent and passes once it exists.  The checker walks git-tracked *.md files
# in the repository it runs in, so the fixture repo stands in for docs/.
echo '[res](linux-board-scenarios-2026-11-28.md)' > docs/index.md
git add . >/dev/null 2>&1
check dated-doc-missing 1 'docs/index.md:1: missing target linux-board-scenarios-2026-11-28.md'
printf '# Results\n\n## Run A1\n' > docs/linux-board-scenarios-2026-11-28.md
git add . >/dev/null 2>&1
check dated-doc-ok 0 ''
echo '[res](linux-board-scenarios-2026-11-28.md#run-a1) [bad](linux-board-scenarios-2026-11-28.md#run-a9)' > docs/index.md
git add . >/dev/null 2>&1
check dated-doc-anchor-bad 1 'docs/index.md:1: missing anchor linux-board-scenarios-2026-11-28.md#run-a9' --anchors
git rm -q -f docs/index.md docs/linux-board-scenarios-2026-11-28.md

# Fixtures under testdata/ are skipped; a broken link in docs/ still fails.
mkdir -p scripts/testdata/x/tests testdata
echo '[gone](app_a/README.md)' > scripts/testdata/x/tests/README.md
echo '[gone](nope.md)' > testdata/t.md
git add . >/dev/null 2>&1
check testdata-ignored 0 ''
echo '[gone](nope.md)' > docs/real.md
git add . >/dev/null 2>&1
check docs-still-fails 1 'docs/real.md:1: missing target nope.md'
absent testdata-not-reported 'testdata/'
git rm -q -f docs/real.md

# Works from a subdirectory too.
echo '[x](nope.md)' > sub\ dir/c.md
git add . >/dev/null 2>&1
cd docs || exit 2
check subdir-cwd 1 'sub dir/c.md:1: missing target nope.md'

# Fixture Markdown under scripts/testdata/check-doc-links/.  The checker skips
# testdata/ in the real tree, so copy each fixture to a throwaway repo root.
fx=$here/testdata/check-doc-links
fxrun() { # NAME WANT_RC PATTERN FIXTURE [SHIMDIR]
    name=$1 want=$2 pat=$3 fix=$4 shim=${5:-}
    r=$root/fx-$name
    mkdir -p "$r/docs" && cp "$fx/$fix/index.md" "$r/docs/index.md" || { fail=1; return; }
    mkdir -p "$r/broken" && cp "$fx/broken/index.md" "$r/broken/index.md"
    got=$(cd "$r" && git init -q . && git add . && PATH=${shim:+$shim:}$PATH sh "$script" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif printf '%s\n' "$got" | grep -Fq REcompile; then
        echo "FAIL $name: awk regex error"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}
# broken/ alone fails; the fence fixture's only miss must be the one in broken/.
fxrun fixture-broken-fails 1 'broken/index.md:3: missing target docs/am62p-missing-draft.md' broken
fxrun fixture-fence-ignored 1 '' fence-ignored
r=$root/fx-fixture-fence-ignored
(cd "$r" && git rm -q -f broken/index.md && sh "$script" >/dev/null 2>&1) &&
    echo "ok   fixture-fence-link-ignored" || { echo "FAIL fixture-fence-link-ignored"; fail=1; }

# awk failure must fail the checker (a shim awk that always errors).
shim=$root/shim-bad
mkdir -p "$shim"
printf '#!/bin/sh\necho "awk: boom" >&2\nexit 2\n' > "$shim/awk"
chmod +x "$shim/awk"
fxrun awk-failure-propagates 2 'awk failed' broken "$shim"

# Under mawk too, when installed (PATH shim named awk).
if command -v mawk >/dev/null 2>&1; then
    shim=$root/shim-mawk
    mkdir -p "$shim"
    ln -s "$(command -v mawk)" "$shim/awk"
    fxrun mawk-broken-fails 1 'missing target docs/am62p-missing-draft.md' broken "$shim"
    fxrun mawk-fence-ignored 1 '' fence-ignored "$shim"
    r=$root/fx-mawk-fence-ignored
    (cd "$r" && git rm -q -f broken/index.md && PATH=$shim:$PATH sh "$script" >/dev/null 2>&1) &&
        echo "ok   mawk-fence-link-ignored" || { echo "FAIL mawk-fence-link-ignored"; fail=1; }
else
    echo "skip mawk tests: mawk not installed"
fi

# FILE mode: only the given files are checked, relative to the cwd.
cd "$repo" || exit 2
echo '[gone](nope.md)' > docs/other.md
printf 'x\n[gone](missing.md)\n[b](target.md#nope)\n' > docs/fbad.md
git add . >/dev/null 2>&1
check file-good 0 '' README.md
check file-broken 1 'docs/fbad.md:2: missing target missing.md' docs/fbad.md
got=$(sh "$script" docs/fbad.md 2>&1)
case $got in *docs/other.md*|*sub\ dir/c.md*) echo "FAIL file-only-given"; fail=1 ;; *) echo "ok   file-only-given" ;; esac
check file-two 1 'docs/other.md:1: missing target nope.md' README.md docs/other.md
check file-anchors 1 'missing anchor target.md#nope' --anchors docs/fbad.md
check file-missing-arg 2 'no such file' docs/absent.md
check file-bad-option 2 'usage' --bogus
check noarg-unchanged 1 'docs/other.md:1: missing target nope.md'
cd docs || exit 2
check file-from-subdir 1 'docs/fbad.md:2: missing target missing.md' fbad.md
check file-from-subdir-rel 0 '' ../README.md
cd "$repo" || exit 2

[ "$fail" = 0 ] && echo "all tests passed"
exit "$fail"
