#!/bin/sh
# Host test for check-header-sync.sh: fixture trees (pass and fail cases) and
# the real repository. Usage: sh scripts/check-header-sync.test.sh
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-header-sync.sh
real=$(cd "$here/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/header-sync-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0

mk() {
    mkdir -p "$1/crates/composition-ffi/src" "$1/crates/composition-ffi/include"
}

write_rust() { # dir
    cat >"$1/crates/composition-ffi/src/lib.rs" <<'RS'
struct Ops { f: Option<unsafe extern "C" fn(*mut u8)> }
/// doc
#[no_mangle]
pub extern "C" fn ce_one(a: usize) -> bool { true }
#[no_mangle]
pub unsafe extern "C" fn ce_two(
    p: *mut u8,
) -> i32 { 0 }
RS
}

write_hdr() { # dir [extra line]
    cat >"$1/crates/composition-ffi/include/composition_engine.h" <<'H'
/* ce_commented(void) is not a prototype */
typedef void (*ce_cb)(void *);
bool ce_one(size_t a);
#define CE_CHECK() \
	ce_one(1)
int32_t ce_two(uint8_t *p);
H
    if [ -n "${2:-}" ]; then echo "$2" >>"$1/crates/composition-ffi/include/composition_engine.h"; fi
}

expect() { # name want_code want_text dir
    name=$1 want=$2 text=$3 dir=$4
    out=$(sh "$script" "$dir" 2>&1)
    code=$?
    if [ "$code" -ne "$want" ] || { [ -n "$text" ] && ! printf '%s\n' "$out" | grep -qF "$text"; }; then
        echo "FAIL $name: exit $code (want $want), output: $out"
        fails=$((fails + 1))
    else
        echo "ok   $name"
    fi
}

d=$work/pass
mk "$d"; write_rust "$d"; write_hdr "$d"
expect pass 0 ok "$d"

d=$work/nohdr
mk "$d"; write_rust "$d"; write_hdr "$d"
grep -v ce_two "$d/crates/composition-ffi/include/composition_engine.h" >"$d/h.tmp"
mv "$d/h.tmp" "$d/crates/composition-ffi/include/composition_engine.h"
expect missing-from-header 1 "missing from header: ce_two" "$d"

d=$work/norust
mk "$d"; write_rust "$d"; write_hdr "$d" 'int ce_extra(void);'
expect missing-from-ffi 1 "missing from composition-ffi: ce_extra" "$d"

d=$work/nofile
mkdir -p "$d/crates/composition-ffi/src"; write_rust "$d"
expect missing-file 2 "" "$d"

# Real repository: must give a verdict (0 or 1); report it.
out=$(sh "$script" "$real" 2>&1)
code=$?
echo "real repo: exit $code"
printf '%s\n' "$out"
case $code in
    0 | 1) ;;
    *) echo "FAIL real repo: unexpected exit $code"; fails=$((fails + 1)) ;;
esac

[ "$fails" -eq 0 ] && echo "all passed"
[ "$fails" -eq 0 ]
