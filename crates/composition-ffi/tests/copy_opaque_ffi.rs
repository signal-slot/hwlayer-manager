//! `ce_blend_copy_opaque`, called from Rust as a C caller would: the same
//! return value and destination memory as `ce_blend` with an opaque source
//! at full plane alpha, over sizes, strides, clipped positions and both
//! destination formats; and the refusals (another source mode, a lower plane
//! alpha, unknown format, null, short, overlapping or misaligned memory),
//! which leave the destination as it was. Host only; nothing here is a board
//! result.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::mem::{align_of, size_of};
use core::ptr::{null, null_mut};

use composition_ffi::*;

/// `ce_blend_surface` as the header declares it.
#[repr(C)]
#[derive(Clone, Copy)]
struct CSurface {
    pixels: *mut u32,
    len: usize,
    width: u32,
    height: u32,
    stride: u32,
}

/// `ce_blend_params` as the header declares it.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct CParams {
    dst_format: u32,
    src_x: u32,
    src_y: u32,
    src_width: u32,
    src_height: u32,
    dst_x: u32,
    dst_y: u32,
    alpha: u16,
    blend: u8,
}

fn surface(pixels: &mut [u32], (width, height, stride): (u32, u32, u32)) -> CSurface {
    CSurface {
        pixels: pixels.as_mut_ptr(),
        len: pixels.len(),
        width,
        height,
        stride,
    }
}

/// Calls `ce_blend_copy_opaque` through the mirrors.
fn c_copy(dst: &CSurface, src: &CSurface, params: &CParams) -> i64 {
    // SAFETY: the mirrors have the header's layout (checked in
    // `the_mirrors_and_the_header_agree`); their pointers come from live
    // slices of the stated lengths, or are ones the call must refuse.
    unsafe {
        ce_blend_copy_opaque(
            (dst as *const CSurface).cast(),
            (src as *const CSurface).cast(),
            (params as *const CParams).cast(),
        )
    }
}

/// Calls `ce_blend` without a map through the mirrors.
fn c_blend(dst: &CSurface, src: &CSurface, params: &CParams) -> i64 {
    // SAFETY: as in `c_copy`.
    unsafe {
        ce_blend(
            (dst as *const CSurface).cast(),
            (src as *const CSurface).cast(),
            (params as *const CParams).cast(),
            null_mut(),
            0,
        )
    }
}

/// Deterministic ARGB words, alpha bytes of every value: a 32-bit LCG.
fn pattern(n: usize, seed: u32) -> Vec<u32> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x
        })
        .collect()
}

// ---- The same result as ce_blend -------------------------------------------

/// Runs both calls on equal memory with a few words to spare after the last
/// row, compares the return values and the whole memory (row padding and
/// spare words included), and returns the count.
fn compare(dst: (u32, u32, u32), src: (u32, u32, u32), params: &CParams) -> i64 {
    let words = |(_, h, stride): (u32, u32, u32)| (h * stride) as usize + 5;
    let mut source = pattern(words(src), 7);
    let before = pattern(words(dst), 99);
    let (mut blended, mut copied) = (before.clone(), before.clone());
    let s = surface(&mut source, src);
    let expected = c_blend(&surface(&mut blended, dst), &s, params);
    let got = c_copy(&surface(&mut copied, dst), &s, params);
    let case = format!("dst {dst:?} src {src:?} {params:x?}");
    assert!(expected >= 0, "ce_blend refused: {case}");
    assert_eq!(got, expected, "count: {case}");
    assert!(copied == blended, "pixels: {case}");
    assert_eq!(source, pattern(words(src), 7), "source written: {case}");
    got
}

#[test]
fn the_pixels_and_the_count_are_those_of_ce_blend() {
    let sizes = [(1, 1), (3, 7), (16, 4), (33, 9)];
    let (mut written, mut nothing) = (0, 0);
    for (dw, dh) in [(1, 1), (17, 5), (40, 12)] {
        for (sw, sh) in sizes {
            for (dst_pad, src_pad) in [(0, 0), (3, 0), (0, 5), (7, 2)] {
                // Whole source, an inner part, one reaching past the source,
                // one that starts outside it, and an empty one.
                let rects = [
                    (0, 0, sw, sh),
                    (sw / 2, sh / 2, sw / 2 + 1, sh / 2 + 1),
                    (sw - 1, sh - 1, 100, u32::MAX),
                    (sw, 0, 4, 4),
                    (0, 0, 0, sh),
                ];
                // Inside, over the right and bottom edges, and outside.
                let positions = [
                    (0, 0),
                    (dw / 2, dh / 2),
                    (dw - 1, dh - 1),
                    (dw, 0),
                    (0, u32::MAX),
                ];
                for (src_x, src_y, src_width, src_height) in rects {
                    for (dst_x, dst_y) in positions {
                        for dst_format in [CE_FORMAT_XRGB8888, CE_FORMAT_ARGB8888] {
                            let params = CParams {
                                dst_format,
                                src_x,
                                src_y,
                                src_width,
                                src_height,
                                dst_x,
                                dst_y,
                                alpha: CE_ALPHA_OPAQUE,
                                blend: CE_BLEND_OPAQUE,
                            };
                            let n =
                                compare((dw, dh, dw + dst_pad), (sw, sh, sw + src_pad), &params);
                            if n > 0 {
                                written += 1;
                            } else {
                                nothing += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(written > 0 && nothing > 0, "{written} {nothing}");
}

/// A 16 x 4 opaque copy at (2, 1) of a 20 x 6 destination.
struct Fixture {
    dst: Vec<u32>,
    src: Vec<u32>,
    params: CParams,
}

const DST: (u32, u32, u32) = (20, 6, 20);
const SRC: (u32, u32, u32) = (16, 4, 16);
const BEFORE: u32 = 0x12ab_cdef;

impl Fixture {
    fn new() -> Self {
        Self {
            dst: vec![BEFORE; 20 * 6],
            src: pattern(16 * 4, 3),
            params: CParams {
                dst_format: CE_FORMAT_ARGB8888,
                src_x: 0,
                src_y: 0,
                src_width: 16,
                src_height: 4,
                dst_x: 2,
                dst_y: 1,
                alpha: CE_ALPHA_OPAQUE,
                blend: CE_BLEND_OPAQUE,
            },
        }
    }

    fn parts(&mut self) -> (CSurface, CSurface, CParams) {
        (
            surface(&mut self.dst, DST),
            surface(&mut self.src, SRC),
            self.params,
        )
    }

    fn untouched(&self) -> bool {
        self.dst.iter().all(|&p| p == BEFORE)
    }
}

/// Stated without `ce_blend`: the colours, 0xFF on top, nothing outside.
#[test]
fn colours_are_copied_and_the_alpha_byte_is_set() {
    for dst_format in [CE_FORMAT_XRGB8888, CE_FORMAT_ARGB8888] {
        let mut f = Fixture::new();
        f.params.dst_format = dst_format;
        let (d, s, p) = f.parts();
        assert_eq!(c_copy(&d, &s, &p), 64);
        for (i, &got) in f.dst.iter().enumerate() {
            let (x, y) = (i % 20, i / 20);
            let want = if (2..18).contains(&x) && (1..5).contains(&y) {
                f.src[(y - 1) * 16 + x - 2] | 0xff00_0000
            } else {
                BEFORE
            };
            assert_eq!(got, want, "({x}, {y})");
        }
    }
}

#[test]
fn null_pixels_with_length_zero_is_an_empty_surface() {
    let mut f = Fixture::new();
    let (d, s, p) = f.parts();
    let empty = CSurface {
        pixels: null_mut(),
        len: 0,
        width: 0,
        height: 0,
        stride: 0,
    };
    assert_eq!(c_copy(&d, &empty, &p), 0);
    assert_eq!(c_copy(&empty, &s, &p), 0);
    assert!(f.untouched());
}

// ---- Refusals ---------------------------------------------------------------

#[test]
fn what_is_not_an_overwrite_is_unsupported_and_not_blended() {
    let mut f = Fixture::new();
    let (d, s, p) = f.parts();
    let unsupported = i64::from(CE_ERR_BLEND_UNSUPPORTED);
    for blend in [CE_BLEND_PREMULTIPLIED, CE_BLEND_COVERAGE, 3, u8::MAX] {
        assert_eq!(c_copy(&d, &s, &CParams { blend, ..p }), unsupported);
    }
    for alpha in [0, 1, 0x8000, CE_ALPHA_OPAQUE - 1] {
        assert_eq!(c_copy(&d, &s, &CParams { alpha, ..p }), unsupported);
    }
    for dst_format in [CE_FORMAT_RGB565, CE_FORMAT_NV12, 0] {
        assert_eq!(c_copy(&d, &s, &CParams { dst_format, ..p }), unsupported);
    }
    assert!(f.untouched());
}

#[test]
fn null_arguments_are_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = f.parts();
    let (dp, sp, pp) = (
        (&d as *const CSurface).cast::<ce_blend_surface>(),
        (&s as *const CSurface).cast::<ce_blend_surface>(),
        (&p as *const CParams).cast::<ce_blend_params>(),
    );
    let bad = i64::from(CE_ERR_INVALID_ARGUMENT);
    // SAFETY: each pointer is null or points to a live mirror whose own
    // pointers come from live slices of the stated lengths.
    unsafe {
        assert_eq!(ce_blend_copy_opaque(null(), sp, pp), bad);
        assert_eq!(ce_blend_copy_opaque(dp, null(), pp), bad);
        assert_eq!(ce_blend_copy_opaque(dp, sp, null()), bad);
        assert_eq!(ce_blend_copy_opaque(null(), null(), null()), bad);
    }
    assert!(f.untouched());
}

/// Every refusal shared with `ce_blend`: both calls give the code.
#[test]
fn bad_memory_is_refused_as_by_ce_blend() {
    let mut f = Fixture::new();
    let (d, s, p) = f.parts();
    let odd = |c: CSurface| CSurface {
        pixels: c.pixels.cast::<u8>().wrapping_add(1).cast(),
        len: c.len - 1,
        ..c
    };
    let null_pixels = |c: CSurface| CSurface {
        pixels: null_mut(),
        ..c
    };
    let huge = |c: CSurface| CSurface {
        len: usize::MAX / 2,
        ..c
    };
    let short = |c: CSurface| CSurface {
        len: c.len - 1,
        ..c
    };
    let narrow = |c: CSurface| CSurface {
        stride: c.width - 1,
        ..c
    };
    let wide = |c: CSurface| CSurface {
        stride: c.width + 1,
        ..c
    };
    let overflowing = |c: CSurface| CSurface {
        height: u32::MAX,
        stride: u32::MAX,
        ..c
    };
    // The source's last word is the destination's first, and the reverse.
    let ends_in_dst = CSurface {
        pixels: d.pixels.wrapping_sub(s.len - 1),
        ..s
    };
    let starts_in_dst = CSurface {
        pixels: d.pixels.wrapping_add(d.len - 1),
        ..s
    };
    let (argument, size) = (CE_ERR_INVALID_ARGUMENT, CE_ERR_BLEND_BAD_SURFACE);
    let cases = [
        (null_pixels(d), s, argument),
        (d, null_pixels(s), argument),
        (odd(d), s, argument),
        (d, odd(s), argument),
        (huge(d), s, argument),
        (d, huge(s), argument),
        (d, d, argument),
        (d, ends_in_dst, argument),
        (d, starts_in_dst, argument),
        (short(d), s, size),
        (d, short(s), size),
        (narrow(d), s, size),
        (d, narrow(s), size),
        (wide(d), s, size),
        (d, wide(s), size),
        (overflowing(d), s, size),
        (d, overflowing(s), size),
    ];
    for (i, (dst, src, code)) in cases.iter().enumerate() {
        assert_eq!(c_copy(dst, src, &p), i64::from(*code), "copy, case {i}");
        assert_eq!(c_blend(dst, src, &p), i64::from(*code), "blend, case {i}");
    }
    assert!(f.untouched());
}

#[test]
fn adjacent_memory_is_accepted() {
    let mut one = pattern(16 * 8, 5);
    let (low, high) = one.split_at_mut(64);
    let (d, s) = (surface(low, SRC), surface(high, SRC));
    let p = CParams {
        dst_x: 0,
        dst_y: 0,
        ..Fixture::new().params
    };
    assert_eq!(c_copy(&d, &s, &p), 64);
    assert_eq!(c_copy(&s, &d, &p), 64);
}

// ---- The header -------------------------------------------------------------

#[test]
fn the_mirrors_and_the_header_agree() {
    assert_eq!(size_of::<CSurface>(), size_of::<ce_blend_surface>());
    assert_eq!(align_of::<CSurface>(), align_of::<ce_blend_surface>());
    assert_eq!(size_of::<CParams>(), size_of::<ce_blend_params>());
    assert_eq!(align_of::<CParams>(), align_of::<ce_blend_params>());
    // No structure is added: the check of `ce_blend`'s covers this call.
    assert!(ce_abi_check_blend(
        size_of::<CSurface>(),
        size_of::<CParams>()
    ));
    let header = include_str!("../include/composition_engine.h");
    let text = header.split_whitespace().collect::<Vec<_>>().join(" ");
    let declaration = "int64_t ce_blend_copy_opaque(const ce_blend_surface *dst, \
         const ce_blend_surface *src, const ce_blend_params *params);";
    assert!(text.contains(declaration), "header lacks {declaration}");
    let _: unsafe extern "C" fn(
        *const ce_blend_surface,
        *const ce_blend_surface,
        *const ce_blend_params,
    ) -> i64 = ce_blend_copy_opaque;
}
