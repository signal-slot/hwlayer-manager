//! Host test of `ce_abi_check` through the crate's own public items.
//!
//! `ce_abi_check` takes the caller's sizes of six structures and the engine
//! storage size and returns a `bool`: there is no version number and no error
//! code in this ABI, so "refused" means `false`. `tests/malformed.rs` already
//! covers the check with C-layout mirrors (accepts the mirror sizes, rejects
//! each wrong slot); this file adds what it lacks: the sizes of the crate's
//! real structures, zero and off-by-one sizes, and the header text agreeing
//! with the Rust constants (`CE_ENGINE_SIZE`, `CE_ENGINE_ALIGN`, the argument
//! order of `CE_ABI_CHECK()`).

use core::mem::{align_of, size_of};

use composition_ffi::*;

const HEADER: &str = include_str!("../include/composition_engine.h");

fn abi(sizes: [usize; 7]) -> bool {
    ce_abi_check(
        sizes[0], sizes[1], sizes[2], sizes[3], sizes[4], sizes[5], sizes[6],
    )
}

fn good() -> [usize; 7] {
    [
        size_of::<ce_capabilities>(),
        size_of::<ce_layer>(),
        size_of::<ce_frame>(),
        size_of::<ce_event>(),
        size_of::<ce_backend_ops>(),
        size_of::<ce_assignment>(),
        CE_ENGINE_SIZE,
    ]
}

fn header_define(name: &str) -> usize {
    HEADER
        .lines()
        .find_map(|line| {
            let mut words = line.split_whitespace();
            (words.next() == Some("#define") && words.next() == Some(name))
                .then(|| words.next().expect("value").parse().expect("number"))
        })
        .unwrap_or_else(|| panic!("{name} is not defined in the header"))
}

#[test]
fn matching_sizes_are_accepted() {
    assert!(abi(good()));
}

#[test]
fn any_wrong_size_is_refused() {
    for slot in 0..7 {
        for wrong in [0, good()[slot] - 1, good()[slot] + 1, usize::MAX] {
            let mut sizes = good();
            sizes[slot] = wrong;
            assert!(!abi(sizes), "slot {slot} size {wrong} was accepted");
        }
    }
}

#[test]
fn all_zero_sizes_are_refused() {
    assert!(!abi([0; 7]));
}

#[test]
fn swapped_arguments_are_refused() {
    // The check is positional: the right values in another order fail.
    let mut sizes = good();
    sizes.swap(0, 6);
    assert!(!abi(sizes));
}

#[test]
fn header_constants_equal_the_rust_constants() {
    assert_eq!(header_define("CE_ENGINE_SIZE"), CE_ENGINE_SIZE);
    assert_eq!(header_define("CE_ENGINE_ALIGN"), CE_ENGINE_ALIGN);
    assert!(align_of::<ce_layer>() <= CE_ENGINE_ALIGN);
}

#[test]
fn header_macro_passes_the_arguments_in_the_functions_order() {
    let text = HEADER.replace("\\\n", " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let declaration = "bool ce_abi_check(size_t capabilities, size_t layer, size_t frame, \
         size_t event, size_t backend_ops, size_t assignment, size_t engine_size);";
    assert!(text.contains(declaration), "declaration changed");
    let call = "ce_abi_check(sizeof(ce_capabilities), sizeof(ce_layer), sizeof(ce_frame), \
         sizeof(ce_event), sizeof(ce_backend_ops), sizeof(ce_assignment), CE_ENGINE_SIZE)";
    assert!(text.contains(call), "CE_ABI_CHECK() argument order changed");
}

// ---- ce_abi_check_precompose -----------------------------------------------

fn precompose(sizes: [usize; 4]) -> bool {
    ce_abi_check_precompose(sizes[0], sizes[1], sizes[2], sizes[3])
}

fn good_precompose() -> [usize; 4] {
    [
        size_of::<ce_blend_source>(),
        size_of::<ce_composition>(),
        size_of::<ce_blend_op>(),
        size_of::<ce_blender>(),
    ]
}

#[test]
fn precompose_matching_sizes_are_accepted() {
    assert!(precompose(good_precompose()));
    // The header's sizes, written out (see tests/abi_layout.rs).
    let p = size_of::<usize>();
    assert!(precompose([36, 556, 40, 2 * p]));
}

#[test]
fn precompose_any_wrong_size_is_refused() {
    for slot in 0..4 {
        for wrong in [
            0,
            good_precompose()[slot] - 1,
            good_precompose()[slot] + 1,
            usize::MAX,
        ] {
            let mut sizes = good_precompose();
            sizes[slot] = wrong;
            assert!(!precompose(sizes), "slot {slot} size {wrong} was accepted");
        }
    }
    assert!(!precompose([0; 4]));
    let mut swapped = good_precompose();
    swapped.swap(0, 2);
    assert!(!precompose(swapped));
}

#[test]
fn precompose_header_macro_passes_the_arguments_in_the_functions_order() {
    let text = HEADER.replace("\\\n", " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let declaration = "bool ce_abi_check_precompose(size_t blend_source, size_t composition, \
         size_t blend_op, size_t blender);";
    assert!(text.contains(declaration), "declaration changed");
    let call = "ce_abi_check_precompose(sizeof(ce_blend_source), sizeof(ce_composition), \
         sizeof(ce_blend_op), sizeof(ce_blender))";
    assert!(
        text.contains(call),
        "CE_ABI_CHECK_PRECOMPOSE() argument order changed"
    );
}

#[test]
fn the_first_two_checks_keep_their_signatures() {
    // CE_ABI_CHECK() and CE_ABI_CHECK_ADVISE() callers are unchanged: the
    // pre-composition structures have a check of their own.
    let check: extern "C" fn(usize, usize, usize, usize, usize, usize, usize) -> bool =
        ce_abi_check;
    let advise: extern "C" fn(usize, usize, usize, usize, usize) -> bool = ce_abi_check_advise;
    let _ = (check, advise);
}

// ---- several compositions per frame ------------------------------------------
//
// `docs/precomposition-q10-multi.md`, Recommendation (ii): no new structure,
// so `ce_abi_check` and `ce_abi_check_precompose` keep their arguments and
// accept the same sizes; `CE_MAX_COMPOSITIONS` agrees on both sides.

#[test]
fn multi_compositions_leave_both_size_checks_unchanged() {
    // The header's sizes of the first check, written out as before.
    assert!(abi(good()));
    assert_eq!(CE_ENGINE_SIZE, 28672);
    let p = size_of::<usize>();
    assert!(precompose([36, 556, 40, 2 * p]));
}

#[test]
fn max_compositions_agrees_with_the_header_and_the_engine() {
    assert_eq!(header_define("CE_MAX_COMPOSITIONS"), CE_MAX_COMPOSITIONS);
    assert_eq!(
        CE_MAX_COMPOSITIONS,
        composition_core::limits::MAX_COMPOSITIONS
    );
    let text = HEADER.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains("#define CE_REJECT_COMPOSE_BELOW (1u << 17)"));
    assert_eq!(
        CE_REJECT_COMPOSE_BELOW,
        composition_core::RejectReasons::COMPOSE_BELOW.bits()
    );
}

#[test]
fn multi_declarations_match_the_rust_signatures() {
    let text = HEADER.split_whitespace().collect::<Vec<_>>().join(" ");
    for declaration in [
        "ce_status ce_set_max_compositions(ce_engine *engine, uint32_t n);",
        "ce_status ce_validate_multi(ce_engine *engine, const ce_frame *frame, \
         uint32_t compose_mask, ce_composition *out, size_t out_count, uint32_t *written, \
         ce_error_info *info);",
        "ce_status ce_present_multi(ce_engine *engine, const ce_frame *frame, \
         uint32_t compose_mask, uint64_t *submission, ce_composition *out, \
         size_t out_count, uint32_t *written, ce_error_info *info);",
        // The single-composition calls keep their arguments.
        "ce_status ce_validate_mask(ce_engine *engine, const ce_frame *frame, \
         uint32_t compose_mask, ce_composition *composition, ce_error_info *info);",
        "ce_status ce_present_mask(ce_engine *engine, const ce_frame *frame, \
         uint32_t compose_mask, uint64_t *submission, ce_composition *composition, \
         ce_error_info *info);",
    ] {
        assert!(text.contains(declaration), "header lacks {declaration}");
    }
    type SetMax = unsafe extern "C" fn(*mut ce_engine, u32) -> ce_status;
    type ValidateMulti = unsafe extern "C" fn(
        *mut ce_engine,
        *const ce_frame,
        u32,
        *mut ce_composition,
        usize,
        *mut u32,
        *mut ce_error_info,
    ) -> ce_status;
    type PresentMulti = unsafe extern "C" fn(
        *mut ce_engine,
        *const ce_frame,
        u32,
        *mut u64,
        *mut ce_composition,
        usize,
        *mut u32,
        *mut ce_error_info,
    ) -> ce_status;
    type ValidateMask = unsafe extern "C" fn(
        *mut ce_engine,
        *const ce_frame,
        u32,
        *mut ce_composition,
        *mut ce_error_info,
    ) -> ce_status;
    type PresentMask = unsafe extern "C" fn(
        *mut ce_engine,
        *const ce_frame,
        u32,
        *mut u64,
        *mut ce_composition,
        *mut ce_error_info,
    ) -> ce_status;
    let _: (
        SetMax,
        ValidateMulti,
        PresentMulti,
        ValidateMask,
        PresentMask,
    ) = (
        ce_set_max_compositions,
        ce_validate_multi,
        ce_present_multi,
        ce_validate_mask,
        ce_present_mask,
    );
}

// ---- the fill of a spare -----------------------------------------------------
//
// `docs/precomposition-q10-stopped-producer.md`, §5: `ce_fill_buffer` takes
// scalars, the existing `ce_blender` table and out pointers; no structure is
// added or changed, so both size checks and `CE_ENGINE_SIZE` stay as they are.

#[test]
fn fill_buffer_declaration_matches_the_rust_signature() {
    let text = HEADER.split_whitespace().collect::<Vec<_>>().join(" ");
    let declaration = "ce_status ce_fill_buffer(ce_engine *engine, uint32_t spare, \
         uint32_t background, const ce_blender *blender, uint32_t *pixels, \
         ce_error_info *info);";
    assert!(text.contains(declaration), "header lacks {declaration}");
    type Fill = unsafe extern "C" fn(
        *mut ce_engine,
        u32,
        u32,
        *const ce_blender,
        *mut u32,
        *mut ce_error_info,
    ) -> ce_status;
    let _: Fill = ce_fill_buffer;
}

#[test]
fn fill_buffer_leaves_both_size_checks_unchanged() {
    assert!(abi(good()));
    assert_eq!(CE_ENGINE_SIZE, 28672);
    assert_eq!(header_define("CE_ENGINE_SIZE"), CE_ENGINE_SIZE);
    let p = size_of::<usize>();
    assert!(precompose([36, 556, 40, 2 * p]));
}
