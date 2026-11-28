#!/bin/sh
# Test check-am62p-trace-size.sh on fake inputs; needs no cargo.
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d "$TMPDIR/tracesize.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
check() { # name expected-exit expected-regex actual-exit actual-text
    if [ "$4" = "$2" ] && printf '%s' "$5" | grep -q "$3"; then echo "ok $1"
    else echo "not ok $1: exit=$4 out=$5"; fail=1; fi
}
printf 'noise\nSCENE 1 a\nRESULT 1 ok\nSCENE 2 b\n' >"$t/con"
want=$(grep -E '^(SCENE|RESULT)' "$t/con" | wc -c | tr -d ' ')
mkdir "$t/big" "$t/small" "$t/none"
echo "CONFIG_TRACE_BUFFER_SIZE=4096" >"$t/big/prj.conf"
printf '#define TRACE_LEN 0x10\n' >"$t/small/rt.c"
echo "int x;" >"$t/none/a.c"

out=$(sh "$here/check-am62p-trace-size.sh" -c "$t/con" -s "$t/big"); rc=$?
check pass 0 "^TRACE-SIZE PASS used=$want size=4096$" $rc "$out"
out=$(sh "$here/check-am62p-trace-size.sh" -c "$t/con" -s "$t/small"); rc=$?
check fail 1 "^TRACE-SIZE FAIL used=$want size=16$" $rc "$out"
out=$(sh "$here/check-am62p-trace-size.sh" -c "$t/con" -s "$t/none"); rc=$?
check skip 0 "^TRACE-SIZE SKIP: size not found$" $rc "$out"
out=$(TRACE_CONSOLE="$t/con" TRACE_SRC_DIR="$t/big" sh "$here/check-am62p-trace-size.sh"); rc=$?
check env 0 "TRACE-SIZE PASS" $rc "$out"
exit $fail
