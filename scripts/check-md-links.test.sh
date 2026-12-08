#!/bin/sh
# Self-test for check-md-links.sh.
# Run: sh scripts/check-md-links.test.sh
# Runs the script on the fixtures under scripts/testdata/check-md-links/.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-md-links.sh
data=$here/testdata/check-md-links
fail=0
cd "$data" || exit 2

check() { # NAME WANT_RC PATTERN [ARGS]  (PATTERN: exact output line, or empty = no output)
    name=$1 want=$2 pat=$3
    shift 3
    got=$(sh "$script" "$@" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fxq -- "$pat"; then
        echo "FAIL $name: output lacks line '$pat'"; printf '%s\n' "$got"; fail=1
    elif [ -z "$pat" ] && [ "$want" != 2 ] && [ -n "$got" ]; then
        echo "FAIL $name: unexpected output"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}

check good-tree 0 '' good
check missing-file 1 'missing-file/a.md:3: missing target nothere.md' missing-file
check bad-anchor 1 'bad-anchor/a.md:4: missing anchor b.md#nope' bad-anchor
check bad-anchor-self 1 'bad-anchor/a.md:5: missing anchor #zzz' bad-anchor
check code-fence-ignored 0 '' code-fence
check external-ignored 0 '' external
check indented-fence-and-headings 0 "" indent-fence
check dup-heading 1 'dup-heading/a.md:3: missing anchor #rep-2' dup-heading
check unknown-option 2 "usage: $script [PATH...]" --bogus
check missing-path 2 '' no-such-dir
check multi-path 1 'missing-file/a.md:3: missing target nothere.md' good missing-file

[ "$fail" = 0 ] && echo "all tests passed"
exit "$fail"
