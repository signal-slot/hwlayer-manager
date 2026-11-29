#!/bin/sh
# Self-test for check-board-scripts-posix.sh. Fixtures go to a temp directory.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-board-scripts-posix.sh
d=$(mktemp -d "${TMPDIR:-/tmp}/bsposix-test.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT HUP INT TERM
fails=0

mk() { # name body
    printf '#!/bin/sh\n%s\n' "$2" >"$d/$1.sh"
}
expect_fail() { # name reason-substring
    out=$(sh "$chk" "$d/$1.sh")
    rc=$?
    case $out in
        *"fail $d/$1.sh:"*"$2"*)
            if [ "$rc" -eq 1 ]; then echo "pass $1"; return; fi ;;
    esac
    echo "FAIL $1: rc=$rc out=$out"
    fails=$((fails + 1))
}

mk clean 'x=1
if [ "$x" = 1 ]; then printf "%s\n" "[[:space:]]"; fi
# [[ comment, function foo, echo -e
f() { v=1; echo "$v"; }
f'
out=$(sh "$chk" "$d/clean.sh")
rc=$?
if [ "$rc" -eq 0 ] && [ "$out" = "ok $d/clean.sh" ]; then echo "pass clean"
else echo "FAIL clean: rc=$rc out=$out"; fails=$((fails + 1)); fi

mk dbl '[[ -n "$1" ]] && echo hi'
expect_fail dbl '[['
mk eq '[ "$1" == a ] && echo hi'
expect_fail eq '=='
mk func 'function foo { echo hi; }'
expect_fail func 'function'
mk loc 'f() { local -a x; }'
expect_fail loc 'local -'
mk dq "x=\$'a\\nb'"
expect_fail dq 'dollar-quote'
mk arr 'a=(1 2 3)'
expect_fail arr 'array assignment'
mk arr2 'echo ${a[1]}'
expect_fail arr2 'array expansion'
mk here 'cat <<< hi'
expect_fail here '<<<'
mk src 'source ./x.sh'
expect_fail src 'source'
mk echoe 'echo -e "a\tb"'
expect_fail echoe 'echo -e'
mk syn 'if then fi'
expect_fail syn 'syntax'

# a missing script is a skip, not a failure
out=$(sh "$chk" "$d/nope.sh")
rc=$?
if [ "$rc" -eq 0 ] && [ "$out" = "skip $d/nope.sh: not present" ]; then echo "pass skip"
else echo "FAIL skip: rc=$rc out=$out"; fails=$((fails + 1)); fi

# a mixed list exits 1
sh "$chk" "$d/clean.sh" "$d/dbl.sh" >/dev/null
rc=$?
if [ "$rc" -eq 1 ]; then echo "pass mixed"; else echo "FAIL mixed rc=$rc"; fails=$((fails + 1)); fi

if [ "$fails" -eq 0 ]; then echo "all passed"; exit 0; fi
exit 1
