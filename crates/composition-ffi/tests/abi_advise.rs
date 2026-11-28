//! Host test of `ce_abi_check_advise` through the crate's public items.
//!
//! The function takes the caller's `sizeof` of five structures
//! (`ce_compose_target`, `ce_advise_options`, `ce_layer_advice`, `ce_advice`,
//! `ce_buffer_entry`) and returns a `bool`: `false` means refused. There is
//! no version number, no pointer argument and no out-parameter, so there is
//! no null-pointer case and no advice to report; the only result is the
//! `bool`. `tests/advise.rs` checks the mirror sizes and one off-by-one per
//! slot; this file adds the real structures' sizes, every wrong value per
//! slot, swapped arguments, and the header's macro agreeing with the Rust
//! argument order.

use core::mem::size_of;

use composition_ffi::*;

const HEADER: &str = include_str!("../include/composition_engine.h");

fn good() -> [usize; 5] {
    [
        size_of::<ce_compose_target>(),
        size_of::<ce_advise_options>(),
        size_of::<ce_layer_advice>(),
        size_of::<ce_advice>(),
        size_of::<ce_buffer_entry>(),
    ]
}

fn check(s: [usize; 5]) -> bool {
    ce_abi_check_advise(s[0], s[1], s[2], s[3], s[4])
}

const NAMES: [&str; 5] = [
    "compose_target",
    "advise_options",
    "layer_advice",
    "advice",
    "buffer_entry",
];

#[test]
fn the_sizes_of_the_real_structures_are_accepted() {
    assert!(check(good()));
    // Stateless: asking again gives the same answer.
    assert!(check(good()));
}

#[test]
fn each_wrong_field_is_refused_on_its_own() {
    for slot in 0..5 {
        for wrong in [
            0,
            good()[slot] - 1,
            good()[slot] + 1,
            good()[slot] * 2,
            usize::MAX,
        ] {
            let mut s = good();
            s[slot] = wrong;
            assert!(!check(s), "{} = {wrong} was accepted", NAMES[slot]);
        }
    }
}

#[test]
fn all_wrong_and_all_zero_are_refused() {
    assert!(!ce_abi_check_advise(0, 0, 0, 0, 0));
    let s = good().map(|v| v + 1);
    assert!(!check(s));
}

#[test]
fn swapped_arguments_are_refused_when_the_sizes_differ() {
    let g = good();
    for a in 0..5 {
        for b in (a + 1)..5 {
            if g[a] == g[b] {
                // Equal sizes cannot be told apart by this check.
                continue;
            }
            let mut s = g;
            s.swap(a, b);
            assert!(!check(s), "{} and {} swapped passed", NAMES[a], NAMES[b]);
        }
    }
}

#[test]
fn the_header_macro_passes_the_sizes_in_the_rust_order() {
    let start = HEADER
        .find("#define CE_ABI_CHECK_ADVISE()")
        .expect("macro in the header");
    let text = &HEADER[start..];
    let end = text.find("))").expect("macro end");
    let body = &text[..end];
    let mut last = 0;
    for t in [
        "ce_compose_target",
        "ce_advise_options",
        "ce_layer_advice",
        "ce_advice)",
        "ce_buffer_entry",
    ] {
        let at = body[last..]
            .find(t)
            .unwrap_or_else(|| panic!("{t} missing or out of order"));
        last += at + t.len();
    }
}
