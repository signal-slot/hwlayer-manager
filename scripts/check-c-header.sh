#!/bin/sh
# Compile a C header as C99 and C++11 (syntax only), warnings as errors.
# Usage: check-c-header.sh [HEADER]
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
if [ $# -ge 1 ]; then
    hdr=$1
elif [ -f "$root/include/composition_engine.h" ]; then
    hdr=$root/include/composition_engine.h
else
    hdr=$root/crates/composition-ffi/include/composition_engine.h
fi
[ -f "$hdr" ] || { echo "FAIL: header not found: $hdr"; exit 2; }
hdir=$(cd "$(dirname "$hdr")" && pwd)
hname=$(basename "$hdr")

base=${TMPDIR:-}
if [ -z "$base" ] || [ ! -d "$base" ]; then
    echo "FAIL: TMPDIR must name an existing directory"
    exit 2
fi
tmp=$(mktemp -d "$base/check-c-header.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

printf '#include "%s"\nstatic void check_c_header_unused(void) {}\n' "$hname" >"$tmp/t.c"
printf '#include "%s"\nstatic void check_c_header_unused() {}\n' "$hname" >"$tmp/t.cc"

rc=0
# run LABEL COMPILER LANG SRC EXTRA-FLAGS...
run() {
    label=$1; comp=$2; lang=$3; src=$4; shift 4
    if ! command -v "$comp" >/dev/null 2>&1; then
        echo "SKIP $label: $comp not found"
        return
    fi
    if out=$("$comp" "$@" -Wall -Wextra -Werror -fsyntax-only -I"$hdir" -x "$lang" "$src" 2>&1); then
        echo "OK $label"
    else
        echo "FAIL $label ($comp):"
        echo "$out"
        rc=1
    fi
}
run c   "${CC:-cc}"   c   "$tmp/t.c"  -std=c99 -pedantic
run c++ "${CXX:-c++}" c++ "$tmp/t.cc" -std=c++11
exit $rc
