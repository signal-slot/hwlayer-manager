//! The numeric values of the C API status codes: the header and the Rust
//! constants agree, and the table below is the stable list.
//!
//! Reachability is not repeated here. Every code of the header is already
//! returned by an entry point in an existing test:
//! - `null_args.rs`, `malformed.rs`: CE_ERR_INVALID_ARGUMENT, UNKNOWN_OUTPUT,
//!   TOO_MANY_LAYERS, UNKNOWN_BUFFER, INVALID_SOURCE, INVALID_DESTINATION,
//!   NO_PLANE, BACKEND_REJECTED, CANNOT_CLIP, DUPLICATE_BUFFER,
//!   BUFFER_TABLE_FULL, BUFFER_IN_USE, BUFFER_NOT_READY, BUFFER_NOT_WRITABLE,
//!   BUSY, TOO_MANY_OUTPUTS, TOO_MANY_BUFFERS, EVENT_QUEUE_FULL,
//!   UNEXPECTED_LATCH, BACKEND_BUSY, DEVICE_LOST, BACKEND_PLATFORM,
//!   BACKEND_UNKNOWN_BUFFER;
//! - `advise.rs`, `advise_edge_cases.rs`: CE_ERR_NO_COMPOSE_PLANE and
//!   CE_ERR_SEARCH_LIMIT (`ce_advise`; `malformed.rs` also names
//!   SEARCH_LIMIT);
//! - `release_fd.rs`: CE_ERR_NO_RELEASE_FENCE (`ce_buffer_release_fd`);
//! - `precompose_ffi.rs`: CE_ERR_ALREADY_BLENDED, NO_BLENDER,
//!   BLEND_UNKNOWN_BUFFER, BLEND_UNSUPPORTED, BLEND_PLATFORM
//!   (`ce_present_mask`);
//! - `blend_ffi.rs`: CE_ERR_BLEND_BAD_SURFACE, BLEND_BAD_MAP (`ce_blend`).
//!
//! No code is without a reachable path. `abi_check.rs` returns no status
//! code (it checks a boolean). Nothing here depends on the `ce_engine_init`
//! validation of NULL or a short storage size.

use composition_ffi::*;

const HEADER: &str = include_str!("../include/composition_engine.h");

/// Every status of the header and the Rust constant that must equal it.
const CODES: &[(&str, i32, i32)] = &[
    ("CE_OK", 0, CE_OK),
    ("CE_ERR_INVALID_ARGUMENT", -1, CE_ERR_INVALID_ARGUMENT),
    ("CE_ERR_UNKNOWN_OUTPUT", -10, CE_ERR_UNKNOWN_OUTPUT),
    ("CE_ERR_TOO_MANY_LAYERS", -11, CE_ERR_TOO_MANY_LAYERS),
    ("CE_ERR_UNKNOWN_BUFFER", -12, CE_ERR_UNKNOWN_BUFFER),
    ("CE_ERR_INVALID_SOURCE", -13, CE_ERR_INVALID_SOURCE),
    (
        "CE_ERR_INVALID_DESTINATION",
        -14,
        CE_ERR_INVALID_DESTINATION,
    ),
    ("CE_ERR_NO_PLANE", -15, CE_ERR_NO_PLANE),
    ("CE_ERR_BACKEND_REJECTED", -16, CE_ERR_BACKEND_REJECTED),
    ("CE_ERR_SEARCH_LIMIT", -17, CE_ERR_SEARCH_LIMIT),
    ("CE_ERR_CANNOT_CLIP", -18, CE_ERR_CANNOT_CLIP),
    ("CE_ERR_NO_COMPOSE_PLANE", -19, CE_ERR_NO_COMPOSE_PLANE),
    ("CE_ERR_DUPLICATE_BUFFER", -30, CE_ERR_DUPLICATE_BUFFER),
    ("CE_ERR_BUFFER_TABLE_FULL", -31, CE_ERR_BUFFER_TABLE_FULL),
    ("CE_ERR_BUFFER_IN_USE", -32, CE_ERR_BUFFER_IN_USE),
    ("CE_ERR_BUFFER_NOT_READY", -33, CE_ERR_BUFFER_NOT_READY),
    (
        "CE_ERR_BUFFER_NOT_WRITABLE",
        -34,
        CE_ERR_BUFFER_NOT_WRITABLE,
    ),
    ("CE_ERR_BUSY", -35, CE_ERR_BUSY),
    ("CE_ERR_TOO_MANY_OUTPUTS", -36, CE_ERR_TOO_MANY_OUTPUTS),
    ("CE_ERR_TOO_MANY_BUFFERS", -37, CE_ERR_TOO_MANY_BUFFERS),
    ("CE_ERR_EVENT_QUEUE_FULL", -38, CE_ERR_EVENT_QUEUE_FULL),
    ("CE_ERR_UNEXPECTED_LATCH", -39, CE_ERR_UNEXPECTED_LATCH),
    ("CE_ERR_NO_RELEASE_FENCE", -40, CE_ERR_NO_RELEASE_FENCE),
    ("CE_ERR_ALREADY_BLENDED", -41, CE_ERR_ALREADY_BLENDED),
    ("CE_ERR_BACKEND_BUSY", -50, CE_ERR_BACKEND_BUSY),
    ("CE_ERR_DEVICE_LOST", -51, CE_ERR_DEVICE_LOST),
    ("CE_ERR_BACKEND_PLATFORM", -52, CE_ERR_BACKEND_PLATFORM),
    (
        "CE_ERR_BACKEND_UNKNOWN_BUFFER",
        -53,
        CE_ERR_BACKEND_UNKNOWN_BUFFER,
    ),
    ("CE_ERR_NO_BLENDER", -60, CE_ERR_NO_BLENDER),
    (
        "CE_ERR_BLEND_UNKNOWN_BUFFER",
        -61,
        CE_ERR_BLEND_UNKNOWN_BUFFER,
    ),
    ("CE_ERR_BLEND_UNSUPPORTED", -62, CE_ERR_BLEND_UNSUPPORTED),
    ("CE_ERR_BLEND_PLATFORM", -63, CE_ERR_BLEND_PLATFORM),
    ("CE_ERR_BLEND_BAD_SURFACE", -64, CE_ERR_BLEND_BAD_SURFACE),
    ("CE_ERR_BLEND_BAD_MAP", -65, CE_ERR_BLEND_BAD_MAP),
];

/// The value a `#define NAME (-n)` or `#define NAME n` line of the header
/// gives, if the header defines the name.
fn header_value(name: &str) -> Option<i32> {
    HEADER.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next() == Some("#define") && words.next() == Some(name)).then(|| {
            let value = words.next().expect("a value");
            value
                .trim_matches(|c| c == '(' || c == ')')
                .parse()
                .expect("a number")
        })
    })
}

#[test]
fn each_code_has_the_documented_value() {
    for &(name, documented, constant) in CODES {
        assert_eq!(constant, documented, "{name}: Rust constant");
        assert_eq!(header_value(name), Some(documented), "{name}: header");
    }
}

#[test]
fn the_table_lists_every_header_status() {
    let in_header: Vec<&str> = HEADER
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let (define, name) = (words.next()?, words.next()?);
            (define == "#define" && (name == "CE_OK" || name.starts_with("CE_ERR_")))
                .then_some(name)
        })
        .collect();
    assert_eq!(in_header.len(), CODES.len(), "{in_header:?}");
    for name in in_header {
        assert!(CODES.iter().any(|c| c.0 == name), "{name} is not in CODES");
    }
}

#[test]
fn codes_are_distinct_and_only_ok_is_not_negative() {
    for (i, a) in CODES.iter().enumerate() {
        assert_eq!(a.2 >= 0, a.0 == "CE_OK", "{}", a.0);
        for b in &CODES[i + 1..] {
            assert_ne!(a.2, b.2, "{} and {} share a value", a.0, b.0);
        }
    }
}
