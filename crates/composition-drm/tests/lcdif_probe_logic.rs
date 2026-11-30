//! Host test of the pure logic of the `lcdif_probe` example.
//!
//! The example is one file with no logic module and every item private, so
//! this test can reach nothing from outside, and the example must not be
//! edited here. Two things are done instead:
//!
//! 1. The whole example is included with `#[path]`. Its own `#[cfg(test)]`
//!    module is a child of the included module, so its unit tests (argument
//!    parsing, errno names, the alpha quadrant fill, the format list) run
//!    under `cargo test -p composition-drm --test lcdif_probe_logic` and
//!    under `cargo test --workspace` without a DRM device.
//! 2. The source text is pinned: the format list of `testonly-formats`, the
//!    alpha quadrant constants and the argument limits, so an edit that
//!    changes them has to touch this file too.
//!
//! Not reachable, left as a proposal: the padded pitch of the `pitch` mode
//! is the kernel's answer to a dumb-buffer request (`DumbBuffer::pitch`), not
//! a pure function; the rest needs the example's logic moved into a module
//! with `pub(crate)` items (as `ltdc_crcprobe/logic.rs`).

#![allow(dead_code)]

#[path = "../examples/lcdif_probe.rs"]
mod probe;

const SOURCE: &str = include_str!("../examples/lcdif_probe.rs");

/// The `name:` fields of the `FORMATS` table, in order.
fn format_names() -> Vec<&'static str> {
    let table = SOURCE
        .split("const FORMATS")
        .nth(1)
        .and_then(|rest| rest.split("\n];").next())
        .expect("FORMATS table");
    table
        .lines()
        .filter_map(|l| l.trim().strip_prefix("name: \""))
        .filter_map(|l| l.split('"').next())
        .collect()
}

#[test]
fn testonly_formats_are_the_five_plus_two_controls() {
    assert_eq!(
        format_names(),
        ["RG16", "XB24", "AB24", "AR15", "XR15", "XR24", "AR24"]
    );
}

#[test]
fn alpha_quadrant_constants_are_pinned() {
    assert!(SOURCE.contains("const QUADRANT_ALPHA: [u8; 4] = [0x00, 0x40, 0xc0, 0xff];"));
    assert!(SOURCE.contains("const QUADRANT_RGB: [u8; 3] = [0xff, 0x80, 0x00];"));
}

#[test]
fn argument_limits_are_pinned() {
    assert!(
        SOURCE.contains("(None, 5u64, 64u32)"),
        "defaults: 5 s, 64 px"
    );
    assert!(SOURCE.contains("pad_pixels == 0 || pad_pixels > 4096"));
}
