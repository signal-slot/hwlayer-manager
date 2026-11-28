#!/bin/sh
# Host check: each copy of the C API header compiles standalone (a translation
# unit holding only `#include "composition_engine.h"`) as C11 and C++17 with
# warnings as errors.
# Prints `PASS <header> <lang>` or `FAIL <header> <lang>` (then compiler output).
# Exit: 0 all pass, 1 any failure, 2 no compiler (prints `SKIP no compiler`).
# Test hook: HEADERS="path/a.h path/b.h" replaces the default header list.

here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")

if [ -z "${HEADERS:-}" ]; then
	HEADERS=
	for h in include/composition_engine.h \
		crates/composition-ffi/include/composition_engine.h; do
		[ -f "$root/$h" ] && HEADERS="$HEADERS $root/$h"
	done
fi

have_cc=0
have_cxx=0
command -v cc >/dev/null 2>&1 && have_cc=1
command -v c++ >/dev/null 2>&1 && have_cxx=1
if [ "$have_cc" -eq 0 ] && [ "$have_cxx" -eq 0 ]; then
	echo "SKIP no compiler"
	exit 2
fi

base=${TMPDIR:-$root/target}
mkdir -p "$base" 2>/dev/null || base=$root/target
mkdir -p "$base" || exit 2
T=$(mktemp -d "$base/header-standalone.XXXXXX") || exit 2
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

printf '#include "composition_engine.h"\n' > "$T/tu.c"
cp "$T/tu.c" "$T/tu.cpp"

W="-Wall -Wextra -Wpedantic -Werror -fsyntax-only"
fail=0
for h in $HEADERS; do
	dir=$(dirname "$h")
	if [ "$have_cc" -eq 1 ]; then
		if cc -std=c11 $W -I"$dir" "$T/tu.c" > "$T/out" 2>&1; then
			echo "PASS $h C11"
		else
			echo "FAIL $h C11"
			cat "$T/out"
			fail=1
		fi
	fi
	if [ "$have_cxx" -eq 1 ]; then
		if c++ -std=c++17 $W -I"$dir" "$T/tu.cpp" > "$T/out" 2>&1; then
			echo "PASS $h C++17"
		else
			echo "FAIL $h C++17"
			cat "$T/out"
			fail=1
		fi
	fi
done
exit $fail
