//! Layout of the blend structures and the blocker constants, checked against
//! `include/composition_engine.h`.
//!
//! As in `abi_layout.rs`: the crate's types have private fields, so mirrors
//! declared as the header declares them carry the offsets, and the real
//! types must have the mirrors' size and alignment. `tests/c/blend.c` of
//! composition-ffi-staticlib asserts the same numbers from the C side.

// The mirror fields are only named by `offset_of!`.
#![allow(dead_code)]

use core::ffi::c_void;
use core::mem::{align_of, offset_of, size_of};

use composition_ffi as ffi;

const HEADER: &str = include_str!("../include/composition_engine.h");

#[repr(C)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
struct BlendOp {
    source: u32,
    source_rect: Rect,
    target_rect: Rect,
    alpha: u16,
    blend: u8,
}

#[repr(C)]
struct BlendOps {
    can_blend: Option<unsafe extern "C" fn(*mut c_void, u32, *const BlendOp) -> bool>,
    blend: Option<unsafe extern "C" fn(*mut c_void, u32, *const BlendOp, *mut u32) -> i32>,
}

#[repr(C)]
struct Composition {
    target: u32,
    layers: u32,
}

/// The members of a structure in the header, without comments.
fn members(name: &str) -> Vec<String> {
    let start = HEADER.find(&format!("typedef struct {name} {{")).unwrap();
    let body = &HEADER[start..];
    let body = &body[body.find('{').unwrap() + 1..body.find(&format!("}} {name};")).unwrap()];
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
fn layouts() {
    assert_eq!(size_of::<BlendOp>(), 40);
    assert_eq!(offset_of!(BlendOp, source), 0);
    assert_eq!(offset_of!(BlendOp, source_rect), 4);
    assert_eq!(offset_of!(BlendOp, target_rect), 20);
    assert_eq!(offset_of!(BlendOp, alpha), 36);
    assert_eq!(offset_of!(BlendOp, blend), 38);
    assert_eq!(size_of::<ffi::ce_blend_op>(), size_of::<BlendOp>());
    assert_eq!(align_of::<ffi::ce_blend_op>(), align_of::<BlendOp>());

    assert_eq!(size_of::<BlendOps>(), 2 * size_of::<usize>());
    assert_eq!(offset_of!(BlendOps, can_blend), 0);
    assert_eq!(offset_of!(BlendOps, blend), size_of::<usize>());
    assert_eq!(size_of::<ffi::ce_blend_ops>(), size_of::<BlendOps>());

    assert_eq!(size_of::<Composition>(), 8);
    assert_eq!(offset_of!(Composition, layers), 4);
    assert_eq!(size_of::<ffi::ce_composition>(), size_of::<Composition>());
}

#[test]
fn members_are_those_of_the_header() {
    assert_eq!(
        members("ce_blend_op"),
        [
            "uint32_t source",
            "ce_rect source_rect",
            "ce_rect target_rect",
            "uint16_t alpha",
            "uint8_t blend"
        ]
    );
    assert_eq!(
        members("ce_blend_ops"),
        [
            "bool (*can_blend)(void *ctx, uint32_t target, const ce_blend_op *op)",
            "ce_status (*blend)(void *ctx, uint32_t target, const ce_blend_op *op, \
             uint32_t *pixels)"
        ]
    );
    assert_eq!(
        members("ce_composition"),
        ["uint32_t target", "uint32_t layers"]
    );
}

#[test]
fn blocker_constants() {
    for (name, value, constant) in [
        ("NOT_ALLOWED", 1, ffi::CE_COMPOSE_BLOCKER_NOT_ALLOWED),
        (
            "TARGET_NOT_WRITABLE",
            2,
            ffi::CE_COMPOSE_BLOCKER_TARGET_NOT_WRITABLE,
        ),
        (
            "TARGET_NOT_OPAQUE",
            3,
            ffi::CE_COMPOSE_BLOCKER_TARGET_NOT_OPAQUE,
        ),
        ("SCALED", 4, ffi::CE_COMPOSE_BLOCKER_SCALED),
        ("TRANSFORMED", 5, ffi::CE_COMPOSE_BLOCKER_TRANSFORMED),
        ("OUTSIDE_TARGET", 6, ffi::CE_COMPOSE_BLOCKER_OUTSIDE_TARGET),
        ("TARGET_SHARED", 7, ffi::CE_COMPOSE_BLOCKER_TARGET_SHARED),
        ("BACKEND", 8, ffi::CE_COMPOSE_BLOCKER_BACKEND),
    ] {
        assert_eq!(constant, value, "{name}");
        let line = format!("CE_COMPOSE_BLOCKER_{name} = {value},");
        assert!(HEADER.contains(&line), "{line} is not in the header");
    }
}
