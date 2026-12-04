#!/usr/bin/env bash
# Self-test for check-ffi-header.sh.
# Run: bash scripts/check-ffi-header.test.sh
# Each case builds a throwaway git repository under $TMPDIR.

if [ -z "${BASH_VERSION:-}" ]; then exec bash "$0" "$@"; fi

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-ffi-header.sh
mkdir -p "${TMPDIR:-$PWD/.tmp}"
root=$(mktemp -d "${TMPDIR:-$PWD/.tmp}/ffih-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
repo=$root/r
fail=0
LIB=crates/composition-ffi/src/lib.rs
HDR=crates/composition-ffi/include/composition_engine.h

g() { git -C "$repo" -c user.name=t -c user.email=t@example.invalid "$@"; }

# mkrepo: one base commit with lib.rs and header
mkrepo() {
    rm -rf "$repo"
    mkdir -p "$repo/$(dirname "$LIB")" "$repo/$(dirname "$HDR")"
    git init -q -b main "$repo"
    printf '#[no_mangle]\npub extern "C" fn a() {\n}\n' >"$repo/$LIB"
    printf 'void a(void);\n' >"$repo/$HDR"
    g add . && g commit -q -m base
}
addfn() { printf '#[no_mangle]\npub extern "C" fn b() {\n}\n' >>"$repo/$LIB"; }
addhdr() { printf 'void b(void);\n' >>"$repo/$HDR"; }

# check NAME WANT [ARGS...]: run the script directly in $repo
check() {
    local name=$1 want=$2 got
    shift 2
    (cd "$repo" && "$script" "$@" >"$root/out" 2>"$root/err")
    got=$?
    if [ "$got" -eq "$want" ]; then
        echo "ok   $name"
    else
        echo "FAIL $name: want $want got $got"
        cat "$root/out" "$root/err"
        fail=1
    fi
}
errhas() {
    if grep -q -- "$2" "$root/err"; then echo "ok   $1 (note)"; else
        echo "FAIL $1: stderr lacks '$2'"; cat "$root/err"; fail=1; fi
}

[ -x "$script" ] || { echo "FAIL script not executable"; fail=1; }

# fallback to main, consistent change
mkrepo; g checkout -q -b topic; addfn; addhdr; g add .; g commit -q -m both
check fallback-consistent 0; errhas fallback-consistent "using base 'main'"

# header-only change passes, lib.rs-only ABI change fails
mkrepo; g checkout -q -b topic; addfn; g add .; g commit -q -m libonly
check fallback-lib-only 1
mkrepo; g checkout -q -b topic; addhdr; g add .; g commit -q -m hdronly
check fallback-header-only 0

# fallback to HEAD~1 when no main branch
mkrepo; g checkout -q -b topic; g branch -q -D main; addfn; g add .; g commit -q -m libonly
check fallback-head1-lib-only 1; errhas fallback-head1 "using base 'HEAD~1'"
mkrepo; g checkout -q -b topic; g branch -q -D main; addfn; addhdr; g add .; g commit -q -m both
check fallback-head1-consistent 0

# fallback to refs/connected/origin/heads/main
mkrepo; g update-ref refs/connected/origin/heads/main HEAD; g checkout -q -b topic
g branch -q -D main; addfn; g add .; g commit -q -m libonly
check fallback-connected-ref 1; errhas fallback-connected-ref "refs/connected/origin/heads/main"

# one-commit repository: nothing to compare, exit 0 with a note
mkrepo; g checkout -q -b topic; g branch -q -D main
check single-commit 0; errhas single-commit "no base ref resolves"

# explicit bases behave as before
mkrepo; g checkout -q -b topic; addfn; g add .; g commit -q -m libonly
check explicit-bad-base 2 nosuchref; errhas explicit-bad-base "cannot resolve base ref 'nosuchref'"
check explicit-origin-main 2 origin/main
check explicit-good-base 1 main

exit $fail
