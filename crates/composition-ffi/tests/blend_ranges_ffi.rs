//! `ce_blend_touched_ranges` and `ce_abi_check_blend_range`, called from Rust
//! as a C caller would: compared with `composition_blend::touched_ranges`
//! over random cases with and without a map, and with the pixels `ce_blend`
//! changes; clipping to nothing, a too-small array, and the refusals, which
//! write nothing. Host only; nothing here is a board result.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::mem::{align_of, size_of};
use core::ptr::{null, null_mut};

use composition_blend::{touched_ranges, ByteRange, CoverageMap, Rect, SrcMode, Surface};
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

/// `ce_blend_range` as the header declares it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CRange {
    offset: usize,
    length: usize,
}

/// What entries hold before a call, to see which were written.
const UNSET: CRange = CRange {
    offset: usize::MAX,
    length: 0x5a5a,
};

const INVALID: i64 = CE_ERR_INVALID_ARGUMENT as i64;
const UNSUPPORTED: i64 = CE_ERR_BLEND_UNSUPPORTED as i64;
const BAD_SURFACE: i64 = CE_ERR_BLEND_BAD_SURFACE as i64;
const BAD_MAP: i64 = CE_ERR_BLEND_BAD_MAP as i64;

fn surface(pixels: &mut [u32], (width, height, stride): (u32, u32, u32)) -> CSurface {
    CSurface {
        pixels: pixels.as_mut_ptr(),
        len: pixels.len(),
        width,
        height,
        stride,
    }
}

fn c_blend(dst: &CSurface, src: &CSurface, params: &CParams, map: Option<&mut [u32]>) -> i64 {
    let (words, count) = map.map_or((null_mut(), 0), |m| (m.as_mut_ptr(), m.len()));
    // SAFETY: the mirrors have the header's layout; every pointer comes from
    // a live slice of the length stated next to it, or must be refused.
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

/// `ce_blend_touched_ranges` with raw map and range arrays.
fn raw_ranges(
    dst: &CSurface,
    src: &CSurface,
    params: &CParams,
    map: (*const u32, usize),
    ranges: (*mut CRange, usize),
) -> i64 {
    // SAFETY: the mirrors have the header's layout; the arrays are live for
    // the length stated next to them, or must be refused before use.
    unsafe {
        ce_blend_touched_ranges(
            (dst as *const CSurface).cast(),
            (src as *const CSurface).cast(),
            (params as *const CParams).cast(),
            map.0,
            map.1,
            ranges.0.cast(),
            ranges.1,
        )
    }
}

fn c_ranges(
    dst: &CSurface,
    src: &CSurface,
    params: &CParams,
    map: Option<&[u32]>,
    ranges: &mut [CRange],
) -> i64 {
    raw_ranges(
        dst,
        src,
        params,
        map.map_or((null(), 0), |m| (m.as_ptr(), m.len())),
        (ranges.as_mut_ptr(), ranges.len()),
    )
}

/// Deterministic numbers: xorshift32.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// A number in `lo..=hi`.
    fn within(&mut self, lo: u32, hi: u32) -> u32 {
        lo + self.next() % (hi - lo + 1)
    }
}

fn words(size: (u32, u32, u32)) -> usize {
    ((size.1 - 1) * size.2 + size.0) as usize
}

// ---- Agreement ------------------------------------------------------------

#[test]
fn random_cases_agree_with_the_crate_and_cover_what_ce_blend_changes() {
    let mut rng = Rng(0x1234_5678);
    let (mut empty, mut several, mut widened, mut changed, mut second_word) = (0, 0, 0, 0, 0);
    for case in 0..3000 {
        // One case in ten is wider than the 512 pixels of a map word.
        let max_w = if case % 10 == 0 { 700 } else { 90 };
        let mut size = |max_w| {
            let w = rng.within(1, max_w);
            // Often without padding, so that full rows are contiguous.
            let pad = [0, 0, 1, 7][rng.within(0, 3) as usize];
            (w, rng.within(1, 10), w + pad)
        };
        let src_size = size(max_w);
        let dst_size = if case % 4 == 0 { src_size } else { size(max_w) };
        let (rect, pos) = if case % 4 == 0 {
            let (w, h) = (src_size.0, src_size.1);
            (Rect { x: 0, y: 0, w, h }, (0, 0))
        } else {
            let rect = Rect {
                x: rng.within(0, src_size.0),
                y: rng.within(0, src_size.1),
                w: rng.within(0, src_size.0 + 5),
                h: rng.within(0, src_size.1 + 5),
            };
            let pos = (rng.within(0, dst_size.0), rng.within(0, dst_size.1));
            (rect, pos)
        };
        let mode =
            [SrcMode::Premultiplied, SrcMode::Coverage, SrcMode::Opaque][rng.within(0, 2) as usize];
        let params = CParams {
            dst_format: [CE_FORMAT_XRGB8888, CE_FORMAT_ARGB8888][rng.within(0, 1) as usize],
            src_x: rect.x,
            src_y: rect.y,
            src_width: rect.w,
            src_height: rect.h,
            dst_x: pos.0,
            dst_y: pos.1,
            alpha: [0, 0x8000, CE_ALPHA_OPAQUE][rng.within(0, 2) as usize],
            blend: match mode {
                SrcMode::Opaque => CE_BLEND_OPAQUE,
                SrcMode::Premultiplied => CE_BLEND_PREMULTIPLIED,
                SrcMode::Coverage => CE_BLEND_COVERAGE,
            },
        };
        // Stretches of transparent and of random pixels.
        let mut src = Vec::with_capacity(words(src_size));
        while src.len() < words(src_size) {
            let clear = rng.within(0, 1) == 0;
            for _ in 0..rng.within(1, 40) {
                src.push(if clear { 0 } else { rng.next() });
            }
        }
        src.truncate(words(src_size));
        let before: Vec<u32> = (0..words(dst_size)).map(|_| rng.next()).collect();
        let mut dst = before.clone();

        // The crate's own map; the C map is the one `ce_blend` leaves.
        let mut own = vec![0; CoverageMap::words_needed(src_size.0, src_size.1).unwrap()];
        let mut own = CoverageMap::new(&mut own, src_size.0, src_size.1).unwrap();
        own.rebuild_all(&Surface {
            pixels: &src,
            width: src_size.0,
            height: src_size.1,
            stride: src_size.2,
        })
        .unwrap();
        let mut map = vec![0xdead_beef; ce_blend_map_words(src_size.0, src_size.1)];

        for with_map in [false, true] {
            dst.copy_from_slice(&before);
            let (d, s) = (surface(&mut dst, dst_size), surface(&mut src, src_size));
            let written = c_blend(&d, &s, &params, with_map.then_some(&mut map[..]));
            assert!(written >= 0, "case {case}: {written}");
            let c_map = with_map.then_some(&map[..]);
            let small = rng.within(1, 4) as usize;
            for capacity in [400, small, 0] {
                let mut expected = vec![ByteRange::default(); capacity];
                let direct = touched_ranges(
                    dst_size,
                    pos,
                    (src_size.0, src_size.1),
                    rect,
                    mode,
                    with_map.then_some(&own),
                    &mut expected,
                );
                let mut got = vec![UNSET; capacity];
                let n = c_ranges(&d, &s, &params, c_map, &mut got);
                let Ok(direct) = direct else {
                    assert_eq!((capacity, n), (0, INVALID), "case {case}");
                    continue;
                };
                assert_eq!(n, direct as i64, "case {case}, capacity {capacity}");
                for (g, e) in got.iter().zip(&expected[..direct]) {
                    let e = CRange {
                        offset: e.start,
                        length: e.end - e.start,
                    };
                    assert_eq!(*g, e, "case {case}, capacity {capacity}");
                }
                assert!(got[direct..].iter().all(|g| *g == UNSET), "case {case}");
                let used = &got[..direct];

                // SAFETY: `d` was made of `dst`, which is live and is not
                // written while this slice is used.
                let after = unsafe { core::slice::from_raw_parts(d.pixels, d.len) };
                for (i, (a, b)) in after.iter().zip(&before).enumerate() {
                    if a != b {
                        changed += 1;
                        assert!(
                            used.iter()
                                .any(|r| r.offset <= i * 4 && i * 4 + 4 <= r.offset + r.length),
                            "case {case}, capacity {capacity}: word {i} is in no range"
                        );
                    }
                }
                let bytes: usize = used.iter().map(|r| r.length).sum();
                if capacity == 400 {
                    // Nothing is widened: exactly the pixels written.
                    assert!(direct < capacity);
                    assert_eq!(bytes as i64, written * 4, "case {case}");
                    several += usize::from(direct > 1);
                    empty += usize::from(direct == 0);
                    second_word +=
                        usize::from(with_map && mode != SrcMode::Opaque && src_size.0 > 512);
                } else {
                    widened += usize::from(bytes as i64 > written * 4);
                }
            }
        }
    }
    // The cases reach what they are meant to.
    for (what, count) in [
        ("empty", empty),
        ("several", several),
        ("widened", widened),
        ("changed", changed),
        ("second_word", second_word),
    ] {
        assert!(count > 50, "{what}: {count}");
    }
}

// ---- Fixed cases ------------------------------------------------------------

/// A 48 x 4 premultiplied source, its middle run of 16 pixels transparent,
/// over a destination of the same size with a stride of 50.
struct Fixture {
    dst: Vec<u32>,
    src: Vec<u32>,
    map: Vec<u32>,
    ranges: Vec<CRange>,
    params: CParams,
}

const DST: (u32, u32, u32) = (48, 4, 50);
const SRC: (u32, u32, u32) = (48, 4, 48);
const DST_PIXEL: u32 = 0x00ab_cdef;

impl Fixture {
    /// With the map as a `ce_blend` left it, and the destination reset.
    fn new() -> Self {
        let mut f = Self {
            dst: vec![DST_PIXEL; words(DST)],
            src: (0..words(SRC))
                .map(|i| if (i % 48) / 16 == 1 { 0 } else { 0x8040_2010 })
                .collect(),
            map: vec![0; ce_blend_map_words(SRC.0, SRC.1)],
            ranges: vec![UNSET; 16],
            params: CParams {
                dst_format: CE_FORMAT_XRGB8888,
                src_x: 0,
                src_y: 0,
                src_width: SRC.0,
                src_height: SRC.1,
                dst_x: 0,
                dst_y: 0,
                alpha: CE_ALPHA_OPAQUE,
                blend: CE_BLEND_PREMULTIPLIED,
            },
        };
        let (d, s, p) = (f.dst(), f.src(), f.params);
        assert_eq!(c_blend(&d, &s, &p, Some(&mut f.map)), 32 * 4);
        f.dst.fill(DST_PIXEL);
        f
    }

    fn dst(&mut self) -> CSurface {
        surface(&mut self.dst, DST)
    }

    fn src(&mut self) -> CSurface {
        surface(&mut self.src, SRC)
    }

    /// Whether neither a pixel nor an entry was written.
    fn untouched(&self) -> bool {
        self.dst.iter().all(|&p| p == DST_PIXEL) && self.ranges.iter().all(|r| *r == UNSET)
    }
}

#[test]
fn offsets_are_bytes_from_the_start_of_the_destination() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    assert_eq!(c_ranges(&d, &s, &p, Some(&f.map), &mut f.ranges), 8);
    for row in 0..4 {
        for (i, x) in [0, 32].into_iter().enumerate() {
            let expected = CRange {
                offset: (row * 50 + x) * 4,
                length: 16 * 4,
            };
            assert_eq!(f.ranges[row * 2 + i], expected);
        }
    }
    // Without a map each row is one range.
    assert_eq!(c_ranges(&d, &s, &p, None, &mut f.ranges), 4);
    let second = CRange {
        offset: 200,
        length: 192,
    };
    assert_eq!(f.ranges[1], second);
    assert!(f.dst.iter().all(|&px| px == DST_PIXEL));
}

#[test]
fn a_too_small_array_has_its_last_entry_widened() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let end = words(DST) * 4;
    assert_eq!(c_ranges(&d, &s, &p, Some(&f.map), &mut f.ranges[..3]), 3);
    let expected = [(0, 64), (128, 64), (200, end - 200)];
    for (r, (offset, length)) in f.ranges.iter().zip(expected) {
        assert_eq!(*r, CRange { offset, length });
    }
    assert!(f.ranges[3..].iter().all(|r| *r == UNSET));
    assert_eq!(c_ranges(&d, &s, &p, Some(&f.map), &mut f.ranges[..1]), 1);
    let all = CRange {
        offset: 0,
        length: end,
    };
    assert_eq!(f.ranges[0], all);
}

#[test]
fn an_array_without_room_is_refused_unless_nothing_is_left() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let none = (null_mut(), 0);
    let map = (f.map.as_ptr(), f.map.len());
    assert_eq!(raw_ranges(&d, &s, &p, map, none), INVALID);
    assert_eq!(raw_ranges(&d, &s, &p, (null(), 0), none), INVALID);
    let outside = CParams { dst_x: 48, ..p };
    assert_eq!(raw_ranges(&d, &s, &outside, map, none), 0);
    assert!(f.untouched());
}

#[test]
fn clipping_to_nothing_gives_no_range() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let max = u32::MAX;
    for q in [
        CParams { dst_x: 48, ..p },
        CParams { dst_y: 4, ..p },
        CParams { src_x: 48, ..p },
        CParams { src_y: 4, ..p },
        CParams { src_width: 0, ..p },
        CParams { src_height: 0, ..p },
        CParams { dst_x: max, ..p },
        CParams { dst_y: max, ..p },
        CParams {
            src_x: max,
            src_width: max,
            ..p
        },
    ] {
        for map in [None, Some(&f.map[..])] {
            assert_eq!(c_ranges(&d, &s, &q, map, &mut f.ranges), 0);
        }
    }
    // Only the transparent run: covered by the rectangle, not by the map.
    let hole = CParams {
        src_x: 16,
        src_width: 16,
        ..p
    };
    assert_eq!(c_ranges(&d, &s, &hole, Some(&f.map), &mut f.ranges), 0);
    // Null pixels with length 0 are an empty surface, as for `ce_blend`.
    let empty = CSurface {
        pixels: null_mut(),
        len: 0,
        width: 0,
        height: 0,
        stride: 0,
    };
    assert_eq!(c_ranges(&d, &empty, &p, None, &mut f.ranges), 0);
    assert_eq!(c_ranges(&empty, &s, &p, None, &mut f.ranges), 0);
    assert!(f.untouched());
    // A rectangle far larger than both surfaces is clipped to them.
    let huge = CParams {
        src_width: max,
        src_height: max,
        ..p
    };
    assert_eq!(c_ranges(&d, &s, &huge, None, &mut f.ranges), 4);
}

// ---- Refusals ---------------------------------------------------------------

#[test]
fn null_arguments_are_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let (dp, sp, pp) = (
        (&d as *const CSurface).cast::<ce_blend_surface>(),
        (&s as *const CSurface).cast::<ce_blend_surface>(),
        (&p as *const CParams).cast::<ce_blend_params>(),
    );
    let out = f.ranges.as_mut_ptr().cast::<ce_blend_range>();
    // SAFETY: each pointer is null or points to a live mirror or array.
    unsafe {
        for (dp, sp, pp) in [(null(), sp, pp), (dp, null(), pp), (dp, sp, null())] {
            let n = ce_blend_touched_ranges(dp, sp, pp, null(), 0, out, 16);
            assert_eq!(n, INVALID);
        }
    }
    // Null arrays with a non-zero count.
    let out = (f.ranges.as_mut_ptr(), 16);
    assert_eq!(raw_ranges(&d, &s, &p, (null(), 4), out), INVALID);
    assert_eq!(
        raw_ranges(&d, &s, &p, (null(), 0), (null_mut(), 1)),
        INVALID
    );
    // Null pixels with a non-zero length.
    let null_pixels = |s: CSurface| CSurface {
        pixels: null_mut(),
        ..s
    };
    for (d, s) in [(null_pixels(d), s), (d, null_pixels(s))] {
        assert_eq!(c_ranges(&d, &s, &p, None, &mut f.ranges), INVALID);
    }
    assert!(f.untouched());
}

/// The refusals `ce_blend` shares: the same arguments give both one code.
#[test]
fn what_ce_blend_refuses_is_refused_with_the_same_code() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let odd = |s: CSurface| CSurface {
        pixels: s.pixels.cast::<u8>().wrapping_add(1).cast(),
        ..s
    };
    let len = |s: CSurface, len| CSurface { len, ..s };
    let stride = |s: CSurface, stride| CSurface { stride, ..s };
    let format = |dst_format| CParams { dst_format, ..p };
    let too_long = usize::MAX / 2;
    let cases = [
        (d, s, format(CE_FORMAT_RGB565), UNSUPPORTED),
        (d, s, format(0), UNSUPPORTED),
        (d, s, CParams { blend: 3, ..p }, UNSUPPORTED),
        (odd(d), s, p, INVALID),
        (d, odd(s), p, INVALID),
        (len(d, too_long), s, p, INVALID),
        (d, len(s, too_long), p, INVALID),
        (d, d, p, INVALID), // the same memory
        (len(d, d.len - 1), s, p, BAD_SURFACE),
        (d, len(s, s.len - 1), p, BAD_SURFACE),
        (stride(d, 47), s, p, BAD_SURFACE),
        (d, stride(s, 47), p, BAD_SURFACE),
        (stride(d, u32::MAX), s, p, BAD_SURFACE),
        // Refused even if the rectangle is clipped to nothing.
        (stride(d, 47), s, CParams { dst_x: 48, ..p }, BAD_SURFACE),
    ];
    for (i, (d, s, p, code)) in cases.iter().enumerate() {
        assert_eq!(c_blend(d, s, p, None), *code, "ce_blend, case {i}");
        assert_eq!(c_ranges(d, s, p, None, &mut f.ranges), *code, "case {i}");
        // With a map, on a copy: a refused `ce_blend` may change it.
        let mut map = f.map.clone();
        assert_eq!(c_blend(d, s, p, Some(&mut map)), *code, "map, case {i}");
        let n = c_ranges(d, s, p, Some(&f.map), &mut f.ranges);
        assert_eq!(n, *code, "map, case {i}");
    }
    assert!(f.untouched());
}

#[test]
fn bad_maps_are_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let out = (f.ranges.as_mut_ptr(), 16);
    let (map, n) = (f.map.as_ptr(), f.map.len());
    assert_eq!(raw_ranges(&d, &s, &p, (map, n - 1), out), BAD_MAP);
    let odd = map.cast::<u8>().wrapping_add(1).cast();
    assert_eq!(raw_ranges(&d, &s, &p, (odd, n - 1), out), INVALID);
    assert_eq!(raw_ranges(&d, &s, &p, (map, usize::MAX / 2), out), INVALID);
    // The map inside either surface.
    assert_eq!(raw_ranges(&d, &s, &p, (d.pixels, n), out), INVALID);
    assert_eq!(raw_ranges(&d, &s, &p, (s.pixels, n), out), INVALID);
    assert!(f.untouched());
    // An opaque blend does not read the map, so a short one is no error.
    let opaque = CParams {
        blend: CE_BLEND_OPAQUE,
        ..p
    };
    assert_eq!(raw_ranges(&d, &s, &opaque, (map, 1), out), 4);
}

#[test]
fn bad_range_arrays_are_refused() {
    let mut f = Fixture::new();
    let (d, s, p) = (f.dst(), f.src(), f.params);
    let map = (f.map.as_ptr(), f.map.len());
    let out = f.ranges.as_mut_ptr();
    let odd = out.cast::<u8>().wrapping_add(2).cast();
    assert_eq!(raw_ranges(&d, &s, &p, map, (odd, 1)), INVALID);
    for capacity in [usize::MAX, usize::MAX / size_of::<CRange>()] {
        assert_eq!(raw_ranges(&d, &s, &p, map, (out, capacity)), INVALID);
    }
    assert!(f.untouched());
    // Entries over the pixels of either surface, or over the map. The memory
    // is allocated as entries, so that only the overlap can be the reason.
    let mut shared = vec![UNSET; words(DST)];
    let base = shared.as_mut_ptr();
    let over = |s: CSurface| CSurface {
        pixels: base.cast(),
        ..s
    };
    assert_eq!(raw_ranges(&over(d), &s, &p, map, (base, 1)), INVALID);
    assert_eq!(raw_ranges(&d, &over(s), &p, map, (base, 1)), INVALID);
    let map = (base.cast_const().cast(), f.map.len());
    assert_eq!(raw_ranges(&d, &s, &p, map, (base, 1)), INVALID);
    assert!(shared.iter().all(|r| *r == UNSET));
    assert!(f.untouched());
}

// ---- Sizes ------------------------------------------------------------------

#[test]
fn the_range_layout_and_the_header_agree() {
    assert_eq!(size_of::<ce_blend_range>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<ce_blend_range>(), size_of::<CRange>());
    assert_eq!(align_of::<ce_blend_range>(), align_of::<CRange>());
    assert!(ce_abi_check_blend_range(size_of::<CRange>()));
    assert!(!ce_abi_check_blend_range(size_of::<CRange>() + 4));
    assert!(!ce_abi_check_blend_range(0));
    let header = include_str!("../include/composition_engine.h");
    for needle in [
        "typedef struct ce_blend_range {\n\tsize_t offset;\n\tsize_t length;\n} ce_blend_range;",
        "bool ce_abi_check_blend_range(size_t range);",
        "#define CE_ABI_CHECK_BLEND_RANGE() ce_abi_check_blend_range(sizeof(ce_blend_range))",
        "int64_t ce_blend_touched_ranges(const ce_blend_surface *dst, const ce_blend_surface *src,",
    ] {
        assert!(header.contains(needle), "{needle}");
    }
}
