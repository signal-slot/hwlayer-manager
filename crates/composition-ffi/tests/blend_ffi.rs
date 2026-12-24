//! `ce_blend`, `ce_blend_map_words` and `ce_abi_check_blend`, called from
//! Rust as a C caller would, and compared with `composition_blend::blend`
//! called directly on the same pixels: opaque copy, premultiplied and
//! coverage blends at 50 %, with and without a coverage map, clipped
//! rectangles, and the refusals (null pointers, short memory, short map,
//! overlap, misalignment, unknown format or mode), which leave the
//! destination as it was. Host only; nothing here is a board result.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::mem::{align_of, size_of};
use core::ptr::{null, null_mut};

use composition_blend::{
    blend, CoverageMap, DstFormat, Params, Rect, SrcMode, Surface, SurfaceMut,
};
use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------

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
#[derive(Clone, Copy)]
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

fn surface(pixels: &mut [u32], width: u32, height: u32, stride: u32) -> CSurface {
    CSurface {
        pixels: pixels.as_mut_ptr(),
        len: pixels.len(),
        width,
        height,
        stride,
    }
}

/// Calls `ce_blend` through the mirrors.
fn c_blend(dst: &CSurface, src: &CSurface, params: &CParams, map: Option<&mut [u32]>) -> i64 {
    let (words, count) = match map {
        Some(m) => (m.as_mut_ptr(), m.len()),
        None => (null_mut(), 0),
    };
    // SAFETY: the mirrors have the header's layout (checked in
    // `structure_sizes_match_the_header`); every pointer comes from a live
    // slice of the length stated next to it.
    unsafe {
        ce_blend(
            (dst as *const CSurface).cast(),
            (src as *const CSurface).cast(),
            (params as *const CParams).cast(),
            words,
            count,
        )
    }
}

/// Deterministic ARGB words: a 32-bit LCG.
fn pattern(n: usize, seed: u32) -> Vec<u32> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x
        })
        .collect()
}

/// Premultiplies each word's colour by its alpha (so the source is a valid
/// premultiplied image) and clears the alpha of every third block of 16
/// pixels of each row of `stride` words, so a coverage map has holes.
fn premultiplied_with_holes(mut v: Vec<u32>, stride: u32) -> Vec<u32> {
    for (i, p) in v.iter_mut().enumerate() {
        let x = i % stride as usize;
        let a = if (x / 16) % 3 == 2 { 0 } else { *p >> 24 };
        let c = |s: u32| (((*p >> s) & 0xff) * a / 255) << s;
        *p = a << 24 | c(16) | c(8) | c(0);
    }
    v
}

fn mode_code(mode: SrcMode) -> u8 {
    match mode {
        SrcMode::Opaque => CE_BLEND_OPAQUE,
        SrcMode::Premultiplied => CE_BLEND_PREMULTIPLIED,
        SrcMode::Coverage => CE_BLEND_COVERAGE,
    }
}

fn format_code(format: DstFormat) -> u32 {
    match format {
        DstFormat::Xrgb8888 => CE_FORMAT_XRGB8888,
        DstFormat::Argb8888 => CE_FORMAT_ARGB8888,
    }
}

/// One blend case: sizes, rectangle, position and parameters.
#[derive(Clone, Copy)]
struct Case {
    dst: (u32, u32, u32),
    src: (u32, u32, u32),
    rect: Rect,
    pos: (u32, u32),
    format: DstFormat,
    mode: SrcMode,
    alpha: u16,
}

/// Runs `case` through `ce_blend` (with or without a map) and through
/// `composition_blend::blend` (with or without a map, the same choice), and
/// asserts equal counts and equal destination pixels. Returns the count.
fn compare(case: Case, with_map: bool) -> u32 {
    let (dw, dh, ds) = case.dst;
    let (sw, sh, ss) = case.src;
    let dst_len = ((dh - 1) * ds + dw) as usize;
    let src_len = ((sh - 1) * ss + sw) as usize;
    let mut src = premultiplied_with_holes(pattern(src_len, 7), ss);
    let dst0 = pattern(dst_len, 99);
    let params = Params {
        dst_format: case.format,
        mode: case.mode,
        plane_alpha: case.alpha,
    };

    // Directly.
    let mut expected = dst0.clone();
    let mut words = vec![0u32; CoverageMap::words_needed(sw, sh).unwrap()];
    let direct_src = Surface {
        pixels: &src,
        width: sw,
        height: sh,
        stride: ss,
    };
    let map = with_map.then(|| {
        let mut m = CoverageMap::new(&mut words, sw, sh).unwrap();
        m.rebuild_all(&direct_src).unwrap();
        m
    });
    let direct = blend(
        &mut SurfaceMut {
            pixels: &mut expected,
            width: dw,
            height: dh,
            stride: ds,
        },
        case.pos,
        &direct_src,
        case.rect,
        &params,
        map.as_ref(),
    )
    .unwrap();

    // Through the C ABI.
    let mut got = dst0.clone();
    let c_params = CParams {
        dst_format: format_code(case.format),
        src_x: case.rect.x,
        src_y: case.rect.y,
        src_width: case.rect.w,
        src_height: case.rect.h,
        dst_x: case.pos.0,
        dst_y: case.pos.1,
        alpha: case.alpha,
        blend: mode_code(case.mode),
    };
    let mut c_words = vec![0xdead_beef_u32; ce_blend_map_words(sw, sh)];
    let n = c_blend(
        &surface(&mut got, dw, dh, ds),
        &surface(&mut src, sw, sh, ss),
        &c_params,
        with_map.then_some(&mut c_words[..]),
    );
    assert_eq!(n, i64::from(direct), "count");
    assert!(
        got == expected,
        "pixels differ from composition_blend::blend"
    );
    direct
}

const FULL: u16 = CE_ALPHA_OPAQUE;
const HALF: u16 = 0x8000;

#[test]
fn opaque_copy_is_exact() {
    let (w, h) = (37u32, 9u32);
    let mut src = pattern((w * h) as usize, 3);
    let mut dst = vec![0u32; (w * h) as usize];
    for with_map in [false, true] {
        let mut map = vec![0u32; ce_blend_map_words(w, h)];
        let params = CParams {
            dst_format: CE_FORMAT_ARGB8888,
            src_x: 0,
            src_y: 0,
            src_width: w,
            src_height: h,
            dst_x: 0,
            dst_y: 0,
            alpha: FULL,
            blend: CE_BLEND_OPAQUE,
        };
        dst.fill(0x1234_5678);
        let n = c_blend(
            &surface(&mut dst, w, h, w),
            &surface(&mut src, w, h, w),
            &params,
            with_map.then_some(&mut map[..]),
        );
        assert_eq!(n, i64::from(w * h));
        // An opaque source's alpha byte is ignored and written as 0xFF.
        for (d, s) in dst.iter().zip(&src) {
            assert_eq!(*d, s | 0xff00_0000);
        }
    }
}

#[test]
fn premultiplied_half_matches_the_crate() {
    for format in [DstFormat::Xrgb8888, DstFormat::Argb8888] {
        for with_map in [false, true] {
            let case = Case {
                dst: (64, 20, 70),
                src: (48, 12, 50),
                rect: Rect {
                    x: 0,
                    y: 0,
                    w: 48,
                    h: 12,
                },
                pos: (5, 3),
                format,
                mode: SrcMode::Premultiplied,
                alpha: HALF,
            };
            let n = compare(case, with_map);
            if with_map {
                // Every third run of 16 is transparent: 32 of 48 per row.
                assert_eq!(n, 32 * 12);
            } else {
                assert_eq!(n, 48 * 12);
            }
        }
    }
}

#[test]
fn coverage_and_opaque_half_match_the_crate() {
    for mode in [SrcMode::Coverage, SrcMode::Opaque, SrcMode::Premultiplied] {
        for alpha in [FULL, HALF, 0] {
            for with_map in [false, true] {
                compare(
                    Case {
                        dst: (40, 40, 40),
                        src: (33, 17, 40),
                        rect: Rect {
                            x: 1,
                            y: 2,
                            w: 30,
                            h: 14,
                        },
                        pos: (4, 6),
                        format: DstFormat::Argb8888,
                        mode,
                        alpha,
                    },
                    with_map,
                );
            }
        }
    }
}

#[test]
fn a_map_changes_which_pixels_are_visited_not_the_result() {
    let case = Case {
        dst: (96, 8, 96),
        src: (96, 8, 96),
        rect: Rect {
            x: 0,
            y: 0,
            w: 96,
            h: 8,
        },
        pos: (0, 0),
        format: DstFormat::Xrgb8888,
        mode: SrcMode::Premultiplied,
        alpha: HALF,
    };
    // Both paths are compared with the crate; the pixels of both equal the
    // crate's, so they equal each other.
    let without = compare(case, false);
    let with = compare(case, true);
    assert!(with < without, "{with} < {without}");
}

#[test]
fn clipped_rectangles_match_the_crate() {
    let base = Case {
        dst: (32, 16, 32),
        src: (24, 24, 24),
        rect: Rect {
            x: 0,
            y: 0,
            w: 24,
            h: 24,
        },
        pos: (20, 10),
        format: DstFormat::Argb8888,
        mode: SrcMode::Premultiplied,
        alpha: FULL,
    };
    // Past the right and bottom edges of the destination: 12 x 6 remain.
    assert_eq!(compare(base, false), 12 * 6);
    // A source rectangle reaching past the source: 4 x 4 remain.
    let past_source = Case {
        rect: Rect {
            x: 20,
            y: 20,
            w: 100,
            h: 100,
        },
        pos: (0, 0),
        ..base
    };
    assert_eq!(compare(past_source, false), 4 * 4);
    // Entirely outside the destination: nothing written.
    let outside = Case {
        pos: (32, 0),
        ..base
    };
    assert_eq!(compare(outside, true), 0);
    // An empty rectangle: nothing written.
    let empty = Case {
        rect: Rect {
            x: 3,
            y: 3,
            w: 0,
            h: 5,
        },
        ..base
    };
    assert_eq!(compare(empty, true), 0);
}

// ---- Refusals -------------------------------------------------------------

/// A valid 16 x 4 blend of a premultiplied source over an XRGB destination.
struct Fixture {
    dst: Vec<u32>,
    src: Vec<u32>,
    map: Vec<u32>,
    params: CParams,
}

impl Fixture {
    fn new() -> Self {
        Self {
            dst: vec![0x00ab_cdef; 16 * 4],
            src: vec![0x8040_2010; 16 * 4],
            map: vec![0; ce_blend_map_words(16, 4)],
            params: CParams {
                dst_format: CE_FORMAT_XRGB8888,
                src_x: 0,
                src_y: 0,
                src_width: 16,
                src_height: 4,
                dst_x: 0,
                dst_y: 0,
                alpha: FULL,
                blend: CE_BLEND_PREMULTIPLIED,
            },
        }
    }

    fn dst(&mut self) -> CSurface {
        surface(&mut self.dst, 16, 4, 16)
    }

    fn src(&mut self) -> CSurface {
        surface(&mut self.src, 16, 4, 16)
    }

    fn untouched(&self) -> bool {
        self.dst.iter().all(|&p| p == 0x00ab_cdef)
    }
}

#[test]
fn the_fixture_itself_blends() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    assert_eq!(c_blend(&d, &s, &p, Some(&mut f.map)), 64);
    assert!(!f.untouched());
}

#[test]
fn null_arguments_are_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let (dp, sp, pp) = (
        (&d as *const CSurface).cast::<ce_blend_surface>(),
        (&s as *const CSurface).cast::<ce_blend_surface>(),
        (&p as *const CParams).cast::<ce_blend_params>(),
    );
    let bad = i64::from(CE_ERR_INVALID_ARGUMENT);
    // SAFETY: each pointer is null or points to a live mirror whose own
    // pointers come from live slices of the stated lengths.
    unsafe {
        assert_eq!(ce_blend(null(), sp, pp, null_mut(), 0), bad);
        assert_eq!(ce_blend(dp, null(), pp, null_mut(), 0), bad);
        assert_eq!(ce_blend(dp, sp, null(), null_mut(), 0), bad);
        // A null map with a non-zero count.
        assert_eq!(ce_blend(dp, sp, pp, null_mut(), 4), bad);
    }
    // Null pixels with a non-zero length, on either side.
    let null_dst = CSurface {
        pixels: null_mut(),
        ..d
    };
    assert_eq!(c_blend(&null_dst, &s, &p, None), bad);
    let null_src = CSurface {
        pixels: null_mut(),
        ..s
    };
    assert_eq!(c_blend(&d, &null_src, &p, None), bad);
    assert!(f.untouched());
}

#[test]
fn null_pixels_with_length_zero_is_an_empty_surface() {
    let mut f = Fixture::new();
    let (d, p) = (f.dst(), f.params);
    let empty = CSurface {
        pixels: null_mut(),
        len: 0,
        width: 0,
        height: 0,
        stride: 0,
    };
    assert_eq!(c_blend(&d, &empty, &p, None), 0);
    assert_eq!(c_blend(&empty, &empty, &p, None), 0);
    assert!(f.untouched());
}

#[test]
fn short_memory_and_bad_strides_are_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let bad = i64::from(CE_ERR_BLEND_BAD_SURFACE);
    // One word short of (height - 1) * stride + width.
    let short_dst = CSurface { len: 63, ..d };
    assert_eq!(c_blend(&short_dst, &s, &p, None), bad);
    let short_src = CSurface { len: 63, ..s };
    assert_eq!(c_blend(&d, &short_src, &p, Some(&mut f.map)), bad);
    // A stride below the width.
    let narrow = CSurface { stride: 15, ..d };
    assert_eq!(c_blend(&narrow, &s, &p, None), bad);
    // Rows that need more than the memory: a stride the length cannot hold.
    let wide = CSurface { stride: 17, ..s };
    assert_eq!(c_blend(&d, &wide, &p, None), bad);
    assert!(f.untouched());
}

#[test]
fn a_short_map_is_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    assert_eq!(f.map.len(), 4);
    assert_eq!(
        c_blend(&d, &s, &p, Some(&mut f.map[..3])),
        i64::from(CE_ERR_BLEND_BAD_MAP)
    );
    assert!(f.untouched());
    // An opaque blend neither builds nor reads the map.
    let opaque = CParams {
        blend: CE_BLEND_OPAQUE,
        ..p
    };
    assert_eq!(c_blend(&d, &s, &opaque, Some(&mut f.map[..1])), 64);
}

#[test]
fn unknown_formats_and_modes_are_unsupported() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let unsupported = i64::from(CE_ERR_BLEND_UNSUPPORTED);
    for format in [CE_FORMAT_RGB565, CE_FORMAT_NV12, 0] {
        let q = CParams {
            dst_format: format,
            ..p
        };
        assert_eq!(c_blend(&d, &s, &q, None), unsupported);
    }
    let q = CParams { blend: 3, ..p };
    assert_eq!(c_blend(&d, &s, &q, None), unsupported);
    assert!(f.untouched());
}

#[test]
fn overlapping_memory_is_refused() {
    let mut f = Fixture::new();
    let p = f.params;
    let bad = i64::from(CE_ERR_INVALID_ARGUMENT);
    // Source and destination in the same memory, or halves that overlap.
    let d = f.dst();
    assert_eq!(c_blend(&d, &d, &p, None), bad);
    let mut one = vec![0x8040_2010u32; 16 * 8];
    let base = one.as_mut_ptr();
    let low = CSurface {
        pixels: base,
        len: 64,
        width: 16,
        height: 4,
        stride: 16,
    };
    // SAFETY: 63 words into a 128-word allocation.
    let high = CSurface {
        pixels: unsafe { base.add(63) },
        ..low
    };
    assert_eq!(c_blend(&low, &high, &p, None), bad);
    // Adjacent, not overlapping, is accepted.
    // SAFETY: 64 words into a 128-word allocation.
    let next = CSurface {
        pixels: unsafe { base.add(64) },
        ..low
    };
    assert_eq!(c_blend(&low, &next, &p, None), 64);
    // A map inside the destination or the source.
    let s = f.src();
    // SAFETY: the mirrors' pointers come from live slices of their lengths;
    // the map points into the destination, which `ce_blend` must refuse.
    unsafe {
        let (dp, sp, pp) = (
            (&d as *const CSurface).cast::<ce_blend_surface>(),
            (&s as *const CSurface).cast::<ce_blend_surface>(),
            (&p as *const CParams).cast::<ce_blend_params>(),
        );
        assert_eq!(ce_blend(dp, sp, pp, d.pixels.add(8), 4), bad);
        assert_eq!(ce_blend(dp, sp, pp, s.pixels, 4), bad);
    }
    assert!(f.untouched());
}

#[test]
fn misaligned_and_oversized_pointers_are_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let bad = i64::from(CE_ERR_INVALID_ARGUMENT);
    let odd = CSurface {
        pixels: d.pixels.cast::<u8>().wrapping_add(1).cast::<u32>(),
        len: 60,
        ..d
    };
    assert_eq!(c_blend(&odd, &s, &p, None), bad);
    let huge = CSurface {
        len: usize::MAX / 2,
        ..s
    };
    assert_eq!(c_blend(&d, &huge, &p, None), bad);
    // SAFETY: the pointers come from live slices; the map pointer is
    // misaligned, which `ce_blend` must refuse before using it.
    unsafe {
        let words = f.map.as_mut_ptr().cast::<u8>().add(1).cast::<u32>();
        assert_eq!(
            ce_blend(
                (&d as *const CSurface).cast(),
                (&s as *const CSurface).cast(),
                (&p as *const CParams).cast(),
                words,
                2,
            ),
            bad
        );
    }
    assert!(f.untouched());
}

// ---- Sizes ------------------------------------------------------------------

#[test]
fn map_words_follow_the_crate() {
    for (w, h) in [
        (0, 0),
        (1, 1),
        (16, 1),
        (17, 3),
        (512, 2),
        (513, 2),
        (1920, 1080),
    ] {
        assert_eq!(
            ce_blend_map_words(w, h),
            CoverageMap::words_needed(w, h).unwrap(),
            "{w} x {h}"
        );
    }
    // 1920 pixels are 120 runs, 4 words per row.
    assert_eq!(ce_blend_map_words(1920, 1080), 4 * 1080);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(ce_blend_map_words(u32::MAX, u32::MAX), usize::MAX);
}

#[test]
fn structure_sizes_match_the_header() {
    let p = size_of::<usize>();
    // ce_blend_surface: pointer, size_t, three uint32_t, padded to a pointer.
    let surface = (2 * p + 12).div_ceil(p) * p;
    assert_eq!(size_of::<CSurface>(), surface);
    assert_eq!(size_of::<ce_blend_surface>(), surface);
    assert_eq!(align_of::<ce_blend_surface>(), align_of::<CSurface>());
    // ce_blend_params: seven uint32_t, a uint16_t and a uint8_t, padded.
    assert_eq!(size_of::<CParams>(), 32);
    assert_eq!(size_of::<ce_blend_params>(), 32);
    assert_eq!(align_of::<ce_blend_params>(), 4);
    assert!(ce_abi_check_blend(surface, 32));
    assert!(!ce_abi_check_blend(32, surface + 8));
    assert!(!ce_abi_check_blend(0, 0));
}

#[test]
fn the_header_declares_the_blend_api() {
    let header = include_str!("../include/composition_engine.h");
    for needle in [
        "typedef struct ce_blend_surface {",
        "typedef struct ce_blend_params {",
        "bool ce_abi_check_blend(size_t surface, size_t params);",
        "size_t ce_blend_map_words(uint32_t width, uint32_t height);",
        "int64_t ce_blend(const ce_blend_surface *dst, const ce_blend_surface *src,",
        "#define CE_ABI_CHECK_BLEND()",
    ] {
        assert!(header.contains(needle), "{needle}");
    }
}
