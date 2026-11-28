#!/bin/sh
# Test for check-header-standalone.sh: real headers pass (exit 0), a fixture
# header with a missing semicolon fails (exit 1).

here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
chk=$here/check-header-standalone.sh
base=${TMPDIR:-$root/target}
mkdir -p "$base"
T=$(mktemp -d "$base/header-standalone-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

if ! command -v cc >/dev/null 2>&1 && ! command -v c++ >/dev/null 2>&1; then
	echo "SKIP no compiler"
	exit 0
fi

rc=0
out=$(sh "$chk" 2>&1)
r=$?
if [ "$r" -ne 0 ]; then
	echo "real headers: expected exit 0, got $r"
	echo "$out"
	rc=1
fi
if ! printf '%s\n' "$out" | grep -q '^PASS .*composition_engine.h C11$'; then
	echo "real headers: no PASS line for C11"
	rc=1
fi

printf 'int broken_fixture(void)\n' > "$T/composition_engine.h"
out=$(HEADERS="$T/composition_engine.h" sh "$chk" 2>&1)
r=$?
if [ "$r" -ne 1 ]; then
	echo "fixture: expected exit 1, got $r"
	echo "$out"
	rc=1
fi
if ! printf '%s\n' "$out" | grep -q '^FAIL '; then
	echo "fixture: no FAIL line"
	rc=1
fi

[ "$rc" -eq 0 ] && echo "check-header-standalone.test: ok"
exit $rc
