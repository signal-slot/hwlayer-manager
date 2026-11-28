#!/bin/sh
# Test of check-am62p-c-warnings-min.sh on fake trees.
here=$(cd "$(dirname "$0")" && pwd)
S=$here/check-am62p-c-warnings-min.sh
cc=${CC:-cc}
if ! command -v "$cc" >/dev/null 2>&1; then
    echo "SKIP: no C compiler"
    exit 0
fi
tmpbase=${TMPDIR:-/tmp}
t=$(mktemp -d "$tmpbase/c-warn-test.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT HUP INT TERM
fails=0
D=$t/r/tests/board/am62p_r5f/src
mk() { rm -rf "$t/r"; mkdir -p "$D"; }
expect() { # name want-last-line-prefix want-rc
    out=$(sh "$S" --root "$t/r")
    rc=$?
    l=$(printf '%s\n' "$out" | tail -n 1)
    case $l in
        "$2"*) ;;
        *) echo "not ok $1: last line '$l'"; fails=1; return ;;
    esac
    if [ "$rc" -ne "$3" ]; then
        echo "not ok $1: rc $rc"
        fails=1
        return
    fi
    echo "ok $1"
}
mk
printf 'int f(int a) { return a + 1; }\n' > "$D/a.c"
expect clean PASS 0
mk
printf 'int f(void) { int unused; return 0; }\n' > "$D/a.c"
expect unused FAIL 1
mk
printf '#include <zephyr/kernel.h>\nint f(void) { int unused; return 0; }\n' > "$D/z.c"
out=$(sh "$S" --root "$t/r")
case $out in
    *"SKIP tests/board/am62p_r5f/src/z.c: needs Zephyr"*) echo "ok zephyr-skip" ;;
    *) echo "not ok zephyr-skip"; fails=1 ;;
esac
expect zephyr-only "SKIP: no host-compilable C" 0
mk
expect empty "SKIP: no host-compilable C" 0
exit $fails
