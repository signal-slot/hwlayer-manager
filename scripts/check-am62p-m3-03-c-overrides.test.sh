#!/bin/sh
# Test the -D override option of check-am62p-m3-03-c.sh with a fake cargo and
# a fake C compiler: no real build, no board. Four cases: no override, a
# valid override (reaches the compiler command line), a bad name, a bad value.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
t=${TMPDIR:-/tmp}/m3-03-ovr.$$
mkdir -p "$t/bin"
trap 'rm -rf "$t"' EXIT
n=0
fail() { echo "FAIL: $1" >&2; exit 1; }

: >"$t/libcomposition_engine.a"
cat >"$t/bin/cargo" <<EOS
#!/bin/sh
echo '{"reason":"compiler-artifact","filenames":["$t/libcomposition_engine.a"]}'
EOS
cat >"$t/bin/fakecc" <<'EOS'
#!/bin/sh
echo "$@" >>"$FAKE_CC_LOG"
while [ $# -gt 0 ]; do
	[ "$1" = -o ] && { out=$2; break; }
	shift
done
printf '#!/bin/sh\necho "RESULT PASS"\n' >"$out"
chmod +x "$out"
EOS
chmod +x "$t/bin/cargo" "$t/bin/fakecc"
export PATH="$t/bin:$PATH" CC=fakecc FAKE_CC_LOG="$t/cc.log"

run() { : >"$t/cc.log"; rc=0; sh "$here/check-am62p-m3-03-c.sh" "$@" >"$t/o" 2>"$t/e" || rc=$?; }

# 1 no override
run "$t/out1"
[ "$rc" -eq 0 ] || fail "case 1: exit $rc"
grep -q '^ok: scenes 9-12 compile for the host (fakecc)$' "$t/o" || fail "case 1: compile line"
grep -q '^RESULT PASS' "$t/o" || fail "case 1: RESULT PASS"
grep -q '^ok: RESULT PASS on the host (not a board result)$' "$t/o" || fail "case 1: final line"
grep -q -- '-DM3_' "$t/cc.log" && fail "case 1: unexpected -D"
echo "ok 1: no override"

# 2 valid overrides (arguments and environment)
M3_03_HOST_DEFINES="M3_ENV_X=0x10" run -D M3_BURST_FLIP_AT=0 -DM3_NEG=-5 "$t/out2"
[ "$rc" -eq 0 ] || fail "case 2: exit $rc"
for d in -DM3_BURST_FLIP_AT=0 -DM3_NEG=-5 -DM3_ENV_X=0x10; do
	grep -q -- "$d" "$t/cc.log" || fail "case 2: $d did not reach the compiler"
done
echo "ok 2: valid override reaches the build"

# 3 invalid name
run -D FOO=1 "$t/out3"
[ "$rc" -ne 0 ] || fail "case 3: accepted"
grep -q 'M3_' "$t/e" || fail "case 3: no clear error"
[ ! -s "$t/cc.log" ] || fail "case 3: compiler ran"
echo "ok 3: invalid name rejected"

# 4 invalid value
run -D M3_X=1.5 "$t/out4"
[ "$rc" -ne 0 ] || fail "case 4: accepted"
grep -q 'not an integer' "$t/e" || fail "case 4: no clear error"
[ ! -s "$t/cc.log" ] || fail "case 4: compiler ran"
run -D 'M3_X=1;rm' "$t/out4"
[ "$rc" -ne 0 ] || fail "case 4b: accepted"
echo "ok 4: invalid value rejected"
echo "RESULT PASS"
