#!/bin/sh
# Test for check-forbid-unsafe-min.sh: three tiny fake workspaces.
# Expected exit codes: all forbid -> 0, one crate missing -> 1, exempt crate -> 0.

here=$(cd "$(dirname "$0")" && pwd -P)
check="$here/check-forbid-unsafe-min.sh"
tmp=$(mktemp -d "${TMPDIR:-.}/forbid-min.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT

# mkcrate <workspace> <crate> <lib.rs body>
mkcrate() {
    mkdir -p "$1/$2/src"
    printf '[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2021"\n' "$2" >"$1/$2/Cargo.toml"
    printf '%s\n' "$3" >"$1/$2/src/lib.rs"
}

# mkws <workspace> <member>...
mkws() {
    ws=$1
    shift
    printf '[workspace]\nresolver = "2"\nmembers = [' >"$ws/Cargo.toml"
    for m in "$@"; do printf '"%s",' "$m" >>"$ws/Cargo.toml"; done
    printf ']\n' >>"$ws/Cargo.toml"
}

FORBID='#![forbid(unsafe_code)]'
fail=0

expect() { # <name> <expected rc> <workspace>
    out=$(sh "$check" "$3" 2>&1)
    rc=$?
    if [ "$rc" -eq "$2" ]; then
        echo "ok   $1 (exit $rc)"
    else
        echo "FAIL $1: expected exit $2, got $rc"
        echo "$out"
        fail=1
    fi
}

a="$tmp/all-forbid"
mkdir -p "$a"
mkcrate "$a" one "$FORBID"
mkcrate "$a" two "$FORBID"
mkws "$a" one two
expect "all forbid" 0 "$a"

b="$tmp/one-missing"
mkdir -p "$b"
mkcrate "$b" one "$FORBID"
mkcrate "$b" two "pub fn f() {}"
mkws "$b" one two
expect "one crate missing the attribute" 1 "$b"
sh "$check" "$b" 2>&1 | grep -q '^MISSING two ' || {
    echo "FAIL missing line not printed"
    fail=1
}

# composition-ffi is on the script's hard-coded exempt list.
c="$tmp/exempt"
mkdir -p "$c"
mkcrate "$c" one "$FORBID"
mkcrate "$c" composition-ffi "pub fn f() {}"
mkws "$c" one composition-ffi
expect "exempt crate" 0 "$c"
sh "$check" "$c" 2>&1 | grep -q '^EXEMPT composition-ffi ' || {
    echo "FAIL exempt line not printed"
    fail=1
}

exit $fail
