//! Layout of `ce_readiness_ops` and the readiness constants, checked against
//! `include/composition_engine.h`: what a C backend that waits for readiness
//! tokens (`backends/twoplane/ce_twoplane.c`, `ce_twoplane_readiness_ops`)
//! relies on.
//!
//! As in `abi_layout.rs`, expected values are written out from the header
//! (the line is cited next to the assert), not computed from the Rust types.
//! The crate's `ce_readiness_ops` has private fields, so a mirror declared
//! as the header declares it carries the field offsets, and the real type's
//! size and alignment must equal the mirror's. The header text is read too,
//! so that a member moved or retyped there fails here. Safe code only.

// The mirror fields are only named by `offset_of!`.
#![allow(dead_code)]

use core::ffi::c_void;
use core::mem::{align_of, offset_of, size_of};

use composition_ffi as ffi;

const HEADER: &str = include_str!("../include/composition_engine.h");

const P: usize = size_of::<usize>();

/// `ce_readiness_ops` as the header declares it (header lines 467 to 489).
#[repr(C)]
struct ReadinessOps {
    set_readiness: Option<unsafe extern "C" fn(*mut c_void, u32, u64) -> i32>,
    clear_readiness: Option<unsafe extern "C" fn(*mut c_void, u32)>,
    readiness_failed: Option<unsafe extern "C" fn(*mut c_void, u64)>,
}

#[test]
fn readiness_ops_layout() {
    // Three function pointers, in the header's order.
    assert_eq!(size_of::<ReadinessOps>(), 3 * P);
    assert_eq!(align_of::<ReadinessOps>(), P);
    assert_eq!(offset_of!(ReadinessOps, set_readiness), 0); // header line 477
    assert_eq!(offset_of!(ReadinessOps, clear_readiness), P); // header line 482
    assert_eq!(offset_of!(ReadinessOps, readiness_failed), 2 * P); // header line 488

    // The real type: what ce_set_readiness_ops compares ops_size with.
    assert_eq!(
        size_of::<ffi::ce_readiness_ops>(),
        size_of::<ReadinessOps>()
    );
    assert_eq!(
        align_of::<ffi::ce_readiness_ops>(),
        align_of::<ReadinessOps>()
    );
}

/// The members of `typedef struct ce_readiness_ops { ... }` in the header,
/// in order, with comments removed.
fn header_readiness_members() -> Vec<String> {
    let start = HEADER
        .find("typedef struct ce_readiness_ops {")
        .expect("ce_readiness_ops in the header");
    let body = &HEADER[start..];
    let body = &body[body.find('{').unwrap() + 1..body.find("} ce_readiness_ops;").unwrap()];
    let mut text = String::new();
    let mut rest = body;
    while let Some(open) = rest.find("/*") {
        text.push_str(&rest[..open]);
        rest = &rest[open + rest[open..].find("*/").unwrap() + 2..];
    }
    text.push_str(rest);
    text.split(';')
        .map(|m| m.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|m| !m.is_empty())
        .collect()
}

#[test]
fn header_declares_the_mirrored_members() {
    assert_eq!(
        header_readiness_members(),
        [
            "ce_status (*set_readiness)(void *ctx, uint32_t buffer, uint64_t token)",
            "void (*clear_readiness)(void *ctx, uint32_t buffer)",
            "void (*readiness_failed)(void *ctx, uint64_t token)",
        ]
    );
    assert!(HEADER.contains(
        "ce_status ce_set_readiness_ops(ce_engine *engine, const ce_readiness_ops *ops, \
         size_t ops_size);"
    ));
    assert!(HEADER.contains(
        "#define CE_SET_READINESS_OPS(engine, ops) \\\n\
         \tce_set_readiness_ops((engine), (ops), sizeof(ce_readiness_ops))"
    ));
}

#[test]
fn readiness_constants() {
    assert_eq!(ffi::CE_READINESS_NONE, 0); // header line 420
    assert_eq!(ffi::CE_READINESS_PENDING, 1); // header line 421
    assert_eq!(ffi::CE_READINESS_FAILED, 2); // header line 422
    assert_eq!(ffi::CE_READINESS_TIMED_OUT, 3); // header line 423
                                                // What set_readiness and commit return in the two-plane backend.
    assert_eq!(ffi::CE_OK, 0); // header line 50
    assert_eq!(ffi::CE_ERR_BACKEND_REJECTED, -16); // header line 59
    assert_eq!(ffi::CE_ERR_BACKEND_BUSY, -50); // header line 76
                                               // What ce_present returns for a pending buffer without readiness hooks.
    assert_eq!(ffi::CE_ERR_BUFFER_NOT_READY, -33); // header line 68

    for (name, value) in [
        ("CE_READINESS_NONE", ffi::CE_READINESS_NONE),
        ("CE_READINESS_PENDING", ffi::CE_READINESS_PENDING),
        ("CE_READINESS_FAILED", ffi::CE_READINESS_FAILED),
        ("CE_READINESS_TIMED_OUT", ffi::CE_READINESS_TIMED_OUT),
    ] {
        let line = format!("\t{name} = {value},");
        assert!(HEADER.contains(&line), "header lacks `{}`", line.trim());
    }
    for (name, value) in [
        ("CE_ERR_BACKEND_REJECTED", ffi::CE_ERR_BACKEND_REJECTED),
        ("CE_ERR_BACKEND_BUSY", ffi::CE_ERR_BACKEND_BUSY),
        ("CE_ERR_BUFFER_NOT_READY", ffi::CE_ERR_BUFFER_NOT_READY),
    ] {
        let line = format!("#define {name} ({value})");
        assert!(HEADER.contains(&line), "header lacks `{line}`");
    }
}
