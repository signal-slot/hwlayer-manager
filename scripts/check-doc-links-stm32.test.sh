#!/bin/bash
# Fixture test: check-doc-links.sh on STM32MP257-shaped docs.
# Run: bash scripts/check-doc-links-stm32.test.sh
# Builds a throwaway git repository holding docs/observed/*.md linking up to
# docs/*.md, dated file names and a heading with a date in parentheses.
# check-doc-links.sh has no tree argument; it reads the tree through git
# (git rev-parse, git ls-files), so the throwaway tree is a throwaway
# repository. The tree is built under $TMPDIR; when TMPDIR is unset or empty
# it falls back to the current directory; a tree resolving under /tmp or
# /var/tmp is refused before anything is created. The checker itself runs
# with TMPDIR set to the tree, so its own temp file never lands in /tmp
# either. A trap removes the tree on exit. Expects a pass for good links, a
# fail for a broken file link and a fail for a broken anchor. The real repo
# and scripts/check-doc-links.sh are untouched.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-doc-links.sh
fail=0

make_root() { # Print the path of a new throwaway tree directory. Return 2
              # when the tree would land under /tmp (decided before creating
              # it) or when mktemp fails.
    base=${TMPDIR:-.}
    base=$(cd "$base" 2>/dev/null && pwd) ||
        { echo "bad TMPDIR: $TMPDIR" >&2; return 2; }
    case $base in
        /tmp | /tmp/* | /var/tmp | /var/tmp/*)
            echo "refusing to build a test tree under /tmp: $base" >&2
            return 2 ;;
    esac
    dir=$(mktemp -d "$base/dl-stm32.XXXXXX") || return 2
    case $dir in
        /*) ;;
        *) dir=$(cd "$dir" && pwd) ;;
    esac
    printf '%s\n' "$dir"
}

root=$(make_root) || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM

mkdir -p "$root/docs/observed" || exit 2
cd "$root" || exit 2
git init -q . || exit 2

cat > docs/stm32mp257-ltdc-session-c-2026-11-28.md <<'T'
# STM32MP257 LTDC session C (2026-11-28)

## Session C additions (2026-11-28)

Q8 and Q4 answered.

## Not run, no picture
T
cat > docs/stm32mp257-ltdc-session-c-outputs-2026-11-28.md <<'T'
# Session C outputs (2026-11-28)
T
cat > docs/observed/stm32mp257-kvm.md <<'T'
# STM32MP257 KVM

See [session C](../stm32mp257-ltdc-session-c-2026-11-28.md) and
[outputs](../stm32mp257-ltdc-session-c-outputs-2026-11-28.md).
Anchor: [additions](../stm32mp257-ltdc-session-c-2026-11-28.md#session-c-additions-2026-11-28).
Case-insensitive: [a](../stm32mp257-ltdc-session-c-2026-11-28.md#Session-C-additions-2026-11-28).
Same file: [top](#stm32mp257-kvm)
T
git add . >/dev/null 2>&1

check() { # NAME WANT_RC PATTERN [ARGS]
    name=$1 want=$2 pat=$3
    shift 3
    # TMPDIR=$root keeps check-doc-links.sh's own mktemp out of /tmp as well.
    got=$(TMPDIR=$root sh "$script" "$@" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}

check good-links 0 ''
check good-links-anchors 0 '' --anchors

# Broken file link: dated name with the wrong date.
echo '[bad](../stm32mp257-ltdc-session-c-2026-11-27.md)' > docs/observed/broken-file.md
git add . >/dev/null 2>&1
check broken-file 1 'docs/observed/broken-file.md:1: missing target ../stm32mp257-ltdc-session-c-2026-11-27.md'
git rm -q -f docs/observed/broken-file.md

# Broken anchor: the date is dropped from the heading slug.
echo '[bad](../stm32mp257-ltdc-session-c-2026-11-28.md#session-c-additions)' > docs/observed/broken-anchor.md
git add . >/dev/null 2>&1
check broken-anchor-flagged 1 'docs/observed/broken-anchor.md:1: missing anchor ../stm32mp257-ltdc-session-c-2026-11-28.md#session-c-additions' --anchors
check broken-anchor-default-ignored 0 ''

# TMPDIR handling of this test itself, checked from inside the main tree:
# /tmp is refused before anything is created, and an unset or empty TMPDIR
# falls back to the current directory as an absolute path.
rc=0
( TMPDIR=/tmp make_root ) >/dev/null 2>&1 || rc=$?
if [ "$rc" = 2 ]; then
    echo "ok   refuses-tmp"
else
    echo "FAIL refuses-tmp: exit $rc, want 2"; fail=1
fi

tree=$(TMPDIR= make_root)
rc=$?
if [ "$rc" = 0 ] && [ -d "$tree" ]; then
    case $tree in
        /*) rm -rf "$tree"; echo "ok   fallback-tree" ;;
        *) echo "FAIL fallback-tree: not absolute: $tree"; rm -rf "$tree"; fail=1 ;;
    esac
else
    echo "FAIL fallback-tree: exit $rc"; fail=1
fi

[ "$fail" = 0 ] && echo "all tests passed"
exit "$fail"
