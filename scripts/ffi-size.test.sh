#!/bin/sh
# Static self-test of scripts/ffi-size.sh: argument handling and the output
# format it promises. Does not build anything.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
s=$here/ffi-size.sh
fail() {
	echo "FAIL: $*" >&2
	exit 1
}

sh -n "$s" || fail "syntax"
rc=0
sh "$s" extra >/dev/null 2>&1 || rc=$?
[ "$rc" = 2 ] || fail "bad usage exit is $rc, want 2"
rc=0
sh "$s" --bogus >/dev/null 2>&1 || rc=$?
[ "$rc" = 2 ] || fail "option accepted, exit $rc"

grep -q -- '--no-default-features' "$s" || fail "build flag"
grep -q -- '--features panic-handler' "$s" || fail "feature"
grep -q -- 'thumbv7em-none-eabihf' "$s" || fail "target"
grep -q -- '--release' "$s" || fail "release"
grep -q 'host build measurement' "$s" || fail "host label"
grep -qF '| .text | .rodata | .data | .bss |' "$s" || fail "table header"
grep -q 'archive byte size only' "$s" || fail "fallback wording"
grep -q '^echo "- date: ' "$s" || fail "date line"
grep -q '^echo "- rustc: ' "$s" || fail "rustc line"
echo "PASS"
