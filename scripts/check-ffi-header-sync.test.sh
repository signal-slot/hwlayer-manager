#!/bin/sh
# Test check-ffi-header-sync.sh with fake lib.rs / header pairs.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
chk=$here/check-ffi-header-sync.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/ffi-sync.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0

rs_base='// pub extern "C" fn ce_commented(x: u32) {}
/* #[no_mangle] pub extern "C" fn ce_block() {} */
#[no_mangle]
pub extern "C" fn ce_a(x: u32) -> u32 { x }
#[no_mangle]
pub unsafe extern "C" fn ce_b(
    p: *mut u8,
) -> i32 { 0 }
struct S { cb: Option<unsafe extern "C" fn(*mut u8) -> i32> }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_ops { pub cb: Option<unsafe extern "C" fn(*mut u8) -> i32> }
pub const CE_OK: i32 = 0;
pub const CE_ERR_X: i32 = -7;
pub const CE_BIT: u32 = 1 << 3;
pub const CE_ENUM_A: u8 = 0;
pub const CE_ENUM_B: u8 = 1;
'
h_base='/* ce_in_comment(void); */
#ifndef X_H_
#define X_H_
#define CE_MACRO(a, b) ((a) + (b))
#define CE_OK 0
#define CE_ERR_X (-7)
#define CE_BIT (1u << 3)
enum { CE_ENUM_A = 0, CE_ENUM_B };
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { int (*cb)(void *); } ce_ops;
typedef int (*ce_cb)(void *);
unsigned ce_a(unsigned x);
int ce_b(unsigned char *p,
         int q);
#ifdef __cplusplus
}
#endif
#endif
'

# run NAME EXPECTED_EXIT PATTERN
run() {
	name=$1
	want=$2
	pat=$3
	out=$(sh "$chk" --rust "$tmp/l.rs" --header "$tmp/h.h" 2>&1)
	rc=$?
	last=$(printf '%s\n' "$out" | tail -n 1)
	if [ "$want" -eq 0 ]; then verdict="FFI-HEADER PASS"; else verdict="FFI-HEADER FAIL"; fi
	if [ "$rc" -ne "$want" ] || [ "$last" != "$verdict" ] ||
		! printf '%s\n' "$out" | grep -q -- "$pat"; then
		echo "not ok - $name (rc=$rc)"
		printf '%s\n' "$out"
		fail=1
	else
		echo "ok - $name"
	fi
}

printf '%s' "$rs_base" >"$tmp/l.rs"
printf '%s' "$h_base" >"$tmp/h.h"
run match 0 '^FFI-HEADER PASS$'

printf '%s\n#[no_mangle]\npub extern "C" fn ce_new() {}\n' "$rs_base" >"$tmp/l.rs"
run missing-in-header 1 '^FFI-HEADER MISSING-IN-HEADER: ce_new$'

printf '%s' "$rs_base" >"$tmp/l.rs"
printf '%s\nint ce_extra(void);\n' "$h_base" >"$tmp/h.h"
run missing-in-rust 1 '^FFI-HEADER MISSING-IN-RUST: ce_extra$'

printf '%s\n#[unsafe(no_mangle)]\npub unsafe extern "C" fn ce_c() {}\n' "$rs_base" >"$tmp/l.rs"
printf '%s' "$h_base" >"$tmp/h.h"
run unsafe-no-mangle 1 'MISSING-IN-HEADER: ce_c$'

# --- struct/enum types
printf '%s\n#[repr(C)]\npub struct ce_new_t { pub a: u32 }\n#[repr(C, align(8))]\npub enum ce_new_e { A }\n' "$rs_base" >"$tmp/l.rs"
printf '%s' "$h_base" >"$tmp/h.h"
run type-missing-in-header 1 '^FFI-HEADER MISSING-TYPE-IN-HEADER: ce_new_e ce_new_t$'

printf '%s' "$rs_base" >"$tmp/l.rs"
printf '%s\ntypedef struct ce_extra_t { int a; } ce_extra_t;\ntypedef enum { CE_Q } ce_extra_e;\n' "$h_base" >"$tmp/h.h"
run type-missing-in-rust 1 '^FFI-HEADER MISSING-TYPE-IN-RUST: ce_extra_e ce_extra_t$'

# a struct without repr(C) is not an exported type
printf '%s\npub struct ce_plain { a: u32 }\n' "$rs_base" >"$tmp/l.rs"
printf '%s' "$h_base" >"$tmp/h.h"
run non-repr-c-ignored 0 '^FFI-HEADER PASS$'

# --- opaque forward typedefs (handles)
# `typedef struct NAME NAME;` (with or without a distinct tag) is opaque in
# C: no layout, only pointers. Rust may define it without repr(C).
printf '%s\npub struct ce_handle(*mut u8, u32);\npub struct ce_ctx(u32);\n' "$rs_base" >"$tmp/l.rs"
printf '%s\ntypedef struct ce_handle ce_handle;\ntypedef struct ce_ctx_s ce_ctx;\n' "$h_base" >"$tmp/h.h"
run opaque-handle-exempt 0 '^FFI-HEADER PASS$'

# the opaque typedef is still reported when Rust has no type of that name
printf '%s' "$rs_base" >"$tmp/l.rs"
printf '%s\ntypedef struct ce_handle ce_handle;\n' "$h_base" >"$tmp/h.h"
run opaque-handle-missing-in-rust 1 '^FFI-HEADER MISSING-TYPE-IN-RUST: ce_handle$'

# the exemption is only for body-less typedefs: a struct typedef with a
# body and a plain (non-repr(C)) Rust struct is still a mismatch
printf '%s\npub struct ce_plain { a: u32 }\n' "$rs_base" >"$tmp/l.rs"
printf '%s\ntypedef struct ce_plain { int a; } ce_plain;\n' "$h_base" >"$tmp/h.h"
run body-typedef-not-exempt 1 '^FFI-HEADER MISSING-TYPE-IN-RUST: ce_plain$'

# the exemption covers only that one type: constants still fail
printf '%s\npub struct ce_handle(*mut u8, u32);\npub const CE_BAD: u32 = 4;\n' "$rs_base" >"$tmp/l.rs"
printf '%s\ntypedef struct ce_handle ce_handle;\n#define CE_BAD 5\n' "$h_base" >"$tmp/h.h"
run opaque-handle-keeps-const-mismatch 1 '^FFI-HEADER CONST-MISMATCH: CE_BAD(rust=4,header=5)$'

# --- constants
printf '%s\npub const CE_ONLY_RS: u32 = 4;\n' "$rs_base" >"$tmp/l.rs"
run const-missing-in-header 1 '^FFI-HEADER MISSING-CONST-IN-HEADER: CE_ONLY_RS$'

printf '%s' "$rs_base" >"$tmp/l.rs"
printf '%s\n#define CE_ONLY_H 9\nenum { CE_ONLY_ENUM = 2 };\n' "$h_base" >"$tmp/h.h"
run const-missing-in-rust 1 '^FFI-HEADER MISSING-CONST-IN-RUST: CE_ONLY_ENUM CE_ONLY_H$'

# value differs: plain, shifted and implicit enum value
printf '%s' "$rs_base" | sed 's/CE_ERR_X: i32 = -7/CE_ERR_X: i32 = -8/; s/1 << 3/1 << 4/; s/CE_ENUM_B: u8 = 1/CE_ENUM_B: u8 = 2/' >"$tmp/l.rs"
printf '%s' "$h_base" >"$tmp/h.h"
run const-value-differs 1 '^FFI-HEADER CONST-MISMATCH: CE_BIT(rust=16,header=8) CE_ENUM_B(rust=2,header=1) CE_ERR_X(rust=-8,header=-7)$'

# same value spelled differently is not a mismatch
printf '%s\npub const CE_HEX: u32 = u32::MAX;\npub const CE_SPELL: u32 = 0x10;\n' "$rs_base" >"$tmp/l.rs"
printf '%s\n#define CE_HEX 0xFFFFFFFFu\n#define CE_SPELL (uint32_t)(1u << 4)\n' "$h_base" >"$tmp/h.h"
run const-spelling-ok 0 '^FFI-HEADER PASS$'

# values compared across spellings: 0x10 versus a shifted 1u differ
printf '%s\npub const CE_HEX: u32 = 0x10;\n' "$rs_base" >"$tmp/l.rs"
printf '%s\n#define CE_HEX (1u << 5)\n' "$h_base" >"$tmp/h.h"
run const-value-differs-macro 1 '^FFI-HEADER CONST-MISMATCH: CE_HEX(rust=16,header=32)$'

# function-like macro used in a constant
printf '%s\npub const CE_FMT: u32 = 0x36314752;\n' "$rs_base" >"$tmp/l.rs"
printf '%s\n#define CE_FOURCC(a, b, c, d) ((uint32_t)(a) | ((uint32_t)(b) << 8) | ((uint32_t)(c) << 16) | ((uint32_t)(d) << 24))\n#define CE_FMT CE_FOURCC(0x52, 0x47, 0x31, 0x36)\n' "$h_base" >"$tmp/h.h"
run const-macro-value 0 '^FFI-HEADER PASS$'

printf '%s' "$h_base" >"$tmp/h.h"
sh "$chk" --rust "$tmp/none" --header "$tmp/h.h" >/dev/null 2>&1
rc=$?
if [ "$rc" -eq 2 ]; then echo "ok - unreadable file"; else echo "not ok - unreadable file (rc=$rc)"; fail=1; fi

[ "$fail" -eq 0 ] && echo "all tests passed"
exit "$fail"
