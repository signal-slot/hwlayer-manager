//! Cheaper ways to list the ranges of `ce_blend_touched_ranges`, studied here
//! and compared with it. The library does not use them. Their cost on thumbv7em
//! and what adopting one would involve are in
//! `docs/rt1170-ranges-merge-study.md`.
//!
//! The rule under test: the cache lines of a candidate's ranges contain every
//! cache line of today's ranges. Host only; nothing here is a board result.

// Reason: today's ranges come from the `extern "C"` function, which is `unsafe`
// to call. The candidates themselves forbid `unsafe`.
#![allow(unsafe_code)]

use candidates::{merge_lines, merge_runs, Geometry, Range};
use composition_blend::Rect;
use composition_ffi::*;

/// The candidates. The commands on the study page cut the text between the two
/// marker lines out of this file, so that what is counted is what is tested;
/// keep it free of anything but `core` and `composition_blend`.
// candidates: begin
#[forbid(unsafe_code)]
mod candidates {
    use composition_blend::{touched_ranges, ByteRange, Error, Rect, SrcMode, RUN};

    /// Bytes of a D-cache line of the Cortex-M7.
    const LINE: usize = 32;

    /// `ce_blend_range`, whose fields are private.
    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Range {
        pub offset: usize,
        pub length: usize,
    }

    /// What `write_ranges` reads from the surfaces and the parameters. The
    /// surfaces fit their memory, as `ce_blend_touched_ranges` has checked.
    #[derive(Clone, Copy, Debug)]
    pub struct Geometry {
        /// Width, height and stride.
        pub dst: (u32, u32, u32),
        pub src: (u32, u32),
        pub rect: Rect,
        pub pos: (u32, u32),
    }

    /// `write_ranges` with one change: neighbouring set runs of a row are
    /// joined first, so `touched_ranges` is called once per stretch of set runs
    /// and not once per run. Gives the same ranges as today.
    pub fn merge_runs(
        g: &Geometry,
        map: Option<&[u32]>,
        out: &mut [Range],
    ) -> Result<usize, Error> {
        let touched = |rect, pos, found: &mut [ByteRange]| {
            touched_ranges(g.dst, pos, g.src, rect, SrcMode::Opaque, None, found)
        };
        if out.is_empty() {
            return touched(g.rect, g.pos, &mut []);
        }
        let x_end = g.rect.x.saturating_add(g.rect.w).min(g.src.0);
        let y_end = g.rect.y.saturating_add(g.rect.h).min(g.src.1);
        if g.rect.x >= x_end {
            return Ok(0);
        }
        let words_per_row = g.src.0.div_ceil(RUN).div_ceil(32) as usize;
        let covered = |x: u32, y: u32| {
            map.is_none_or(|words| {
                let bit = x / RUN;
                let word = words[y as usize * words_per_row + (bit / 32) as usize];
                word >> (bit % 32) & 1 != 0
            })
        };
        // Without a map the whole row is one span; with one, a run.
        let after = |x: u32| match map {
            None => x_end,
            Some(_) => (x / RUN + 1).saturating_mul(RUN).min(x_end),
        };
        let mut used = 0usize;
        let mut last = ByteRange::default();
        for y in g.rect.y..y_end {
            let Some(dst_y) = g.pos.1.checked_add(y - g.rect.y) else {
                break;
            };
            if dst_y >= g.dst.1 {
                break;
            }
            let mut x = g.rect.x;
            while x < x_end {
                let start = x;
                x = after(start);
                if !covered(start, y) {
                    continue;
                }
                // The change: go on to the first clear run, and step over it.
                let mut end = x;
                while x < x_end {
                    let run = x;
                    x = after(run);
                    if !covered(run, y) {
                        break;
                    }
                    end = x;
                }
                let Some(dst_x) = g.pos.0.checked_add(start - g.rect.x) else {
                    break;
                };
                let rect = Rect {
                    x: start,
                    y,
                    w: end - start,
                    h: 1,
                };
                let mut found = [ByteRange::default()];
                if touched(rect, (dst_x, dst_y), &mut found)? == 0 {
                    break;
                }
                let [span] = found;
                if used > 0 && (last.end == span.start || used == out.len()) {
                    last.end = span.end;
                } else {
                    last = span;
                    used += 1;
                }
                out[used - 1] = Range {
                    offset: last.start,
                    length: last.end - last.start,
                };
            }
        }
        Ok(used)
    }

    /// Clips the rectangle once, reads the map a word at a time, and joins
    /// ranges with at most `GAP` whole cache lines between them (0: lines that
    /// touch). The lines are those of a destination that starts on a line.
    pub fn merge_lines<const GAP: usize>(
        g: &Geometry,
        map: Option<&[u32]>,
        out: &mut [Range],
    ) -> Result<usize, Error> {
        let clip = |len: u32, at: u32, src: u32, pos: u32, dst: u32| {
            len.min(src.saturating_sub(at)).min(dst.saturating_sub(pos))
        };
        let w = clip(g.rect.w, g.rect.x, g.src.0, g.pos.0, g.dst.0);
        let h = clip(g.rect.h, g.rect.y, g.src.1, g.pos.1, g.dst.1);
        if w == 0 || h == 0 {
            return Ok(0);
        }
        if out.is_empty() {
            return Err(Error::NoRoom);
        }
        let (x0, x1) = (g.rect.x, g.rect.x + w);
        let (first, last) = (x0 / RUN, (x1 - 1) / RUN);
        let words_per_row = g.src.0.div_ceil(RUN).div_ceil(32) as usize;
        let mut list = List::<GAP> {
            out,
            used: 0,
            today: 0,
            start: 0,
            end: 0,
        };
        for i in 0..h {
            let row = (g.pos.1 + i) as usize * g.dst.2 as usize + g.pos.0 as usize;
            let mut add =
                |a: u32, b: u32| list.add((row + (a - x0) as usize) * 4, (b - a) as usize * 4);
            let Some(map) = map else {
                add(x0, x1);
                continue;
            };
            let words = &map[(g.rect.y + i) as usize * words_per_row..][..words_per_row];
            for word in first / 32..=last / 32 {
                let mut bits = words[word as usize];
                if word == first / 32 {
                    bits &= u32::MAX << (first % 32);
                }
                if word == last / 32 {
                    bits &= u32::MAX >> (31 - last % 32);
                }
                while bits != 0 {
                    let set = bits.trailing_zeros();
                    let clear = set + (bits >> set).trailing_ones();
                    let run = word * 32;
                    add(
                        ((run + set) * RUN).max(x0),
                        (run + clear).saturating_mul(RUN).min(x1),
                    );
                    bits &= u32::MAX.checked_shl(clear).unwrap_or(0);
                }
            }
        }
        Ok(list.used)
    }

    struct List<'a, const GAP: usize> {
        out: &'a mut [Range],
        used: usize,
        /// Ranges today's function would have needed so far.
        today: usize,
        /// The last entry, as `[start, end)`.
        start: usize,
        end: usize,
    }

    impl<const GAP: usize> List<'_, GAP> {
        #[inline(always)]
        fn add(&mut self, start: usize, length: usize) {
            if self.used == 0 || self.end != start {
                self.today += 1;
            }
            // Today's list widens its last entry once it is full, and cleans
            // the gaps from there on. Widening at the same span keeps them.
            let joins = self.used > 0
                && (self.today > self.out.len() || start / LINE <= self.end.div_ceil(LINE) + GAP);
            if !joins {
                self.start = start;
                self.used += 1;
            }
            self.end = start + length;
            self.out[self.used - 1] = Range {
                offset: self.start,
                length: self.end - self.start,
            };
        }
    }
}
// candidates: end

// ---- Today's function -------------------------------------------------------

/// `ce_blend_surface` as the header declares it.
#[repr(C)]
struct CSurface {
    pixels: *mut u32,
    len: usize,
    width: u32,
    height: u32,
    stride: u32,
}

/// `ce_blend_params` as the header declares it.
#[repr(C)]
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

/// What entries hold before a call, to see which were written.
const UNSET: Range = Range {
    offset: usize::MAX,
    length: 0x5a5a,
};

/// `ce_blend_touched_ranges`; `None` when it refuses.
fn today(g: &Geometry, map: Option<&[u32]>, out: &mut [Range]) -> Option<usize> {
    assert!(ce_abi_check_blend_range(size_of::<Range>()));
    // Live memory of the sizes stated; the function reads no pixel.
    let words = |w: u32, h: u32, stride: u32| vec![0u32; (h * stride.max(w)) as usize];
    let mut dst = words(g.dst.0, g.dst.1, g.dst.2);
    let mut src = words(g.src.0, g.src.1, g.src.0);
    let surface = |pixels: &mut Vec<u32>, (width, height, stride)| CSurface {
        pixels: pixels.as_mut_ptr(),
        len: pixels.len(),
        width,
        height,
        stride,
    };
    let dst = surface(&mut dst, g.dst);
    let src = surface(&mut src, (g.src.0, g.src.1, g.src.0));
    let params = CParams {
        dst_format: CE_FORMAT_XRGB8888,
        src_x: g.rect.x,
        src_y: g.rect.y,
        src_width: g.rect.w,
        src_height: g.rect.h,
        dst_x: g.pos.0,
        dst_y: g.pos.1,
        alpha: CE_ALPHA_OPAQUE,
        blend: CE_BLEND_PREMULTIPLIED,
    };
    let (map, map_len) = map.map_or((core::ptr::null(), 0), |m| (m.as_ptr(), m.len()));
    // SAFETY: the mirrors have the header's layout, and every pointer comes
    // from a live slice of the length passed next to it. `Range` has the layout
    // of `ce_blend_range`.
    let n = unsafe {
        ce_blend_touched_ranges(
            (&raw const dst).cast(),
            (&raw const src).cast(),
            (&raw const params).cast(),
            map,
            map_len,
            out.as_mut_ptr().cast(),
            out.len(),
        )
    };
    if n < 0 {
        assert_eq!(n, i64::from(CE_ERR_INVALID_ARGUMENT), "{g:?}");
        return None;
    }
    Some(n as usize)
}

// ---- The comparison ---------------------------------------------------------

const LINE: usize = 32;

/// The cache lines of `ranges`, rounded out as a caller does, for a destination
/// whose first byte is `base` bytes into a line; ascending, each once.
fn lines(ranges: &[Range], base: usize) -> Vec<usize> {
    let mut all: Vec<usize> = ranges
        .iter()
        .flat_map(|r| (base + r.offset) / LINE..(base + r.offset + r.length).div_ceil(LINE))
        .collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// The first line of `needed` that `given` leaves out. Both ascending.
fn left_out(needed: &[usize], given: &[usize]) -> Option<usize> {
    needed
        .iter()
        .copied()
        .find(|line| given.binary_search(line).is_err())
}

/// Sums over cases, for the report.
#[derive(Default, Debug)]
struct Tally {
    ranges: usize,
    lines: usize,
    extra: usize,
    /// More lines than today when the destination starts inside a line.
    extra_unaligned: usize,
}

#[derive(Default, Debug)]
struct Report {
    cases: usize,
    empty: usize,
    widened: usize,
    clipped: usize,
    refused: usize,
    today: Tally,
    runs: Tally,
    lines0: Tally,
    lines2: Tally,
}

type Candidate =
    fn(&Geometry, Option<&[u32]>, &mut [Range]) -> Result<usize, composition_blend::Error>;

impl Report {
    /// Runs today's function and every candidate for one case.
    fn case(&mut self, g: &Geometry, map: Option<&[u32]>, capacity: usize) {
        self.cases += 1;
        let what = || format!("{g:?}, map {map:x?}, capacity {capacity}");
        let mut now = vec![UNSET; capacity];
        let n = today(g, map, &mut now);
        if let Some(n) = n {
            now.truncate(n);
        }
        let reference: Vec<_> = (0..LINE).step_by(4).map(|b| lines(&now, b)).collect();
        if n.is_some() {
            self.today.ranges += now.len();
            self.today.lines += reference[0].len();
            self.empty += usize::from(now.is_empty());
            let inside = |at: u32, len: u32, size: u32| at.saturating_add(len) <= size;
            self.clipped += usize::from(
                !(inside(g.rect.x, g.rect.w, g.src.0)
                    && inside(g.rect.y, g.rect.h, g.src.1)
                    && inside(g.pos.0, g.rect.w, g.dst.0)
                    && inside(g.pos.1, g.rect.h, g.dst.1)),
            );
            if n == Some(capacity) {
                let mut roomy = vec![UNSET; 4096];
                self.widened += usize::from(today(g, map, &mut roomy) != n);
            }
        } else {
            self.refused += 1;
        }
        let candidates: [(&str, Candidate, usize, &mut Tally); 3] = [
            ("merge_runs", merge_runs, 0, &mut self.runs),
            ("merge_lines::<0>", merge_lines::<0>, 0, &mut self.lines0),
            ("merge_lines::<2>", merge_lines::<2>, 2, &mut self.lines2),
        ];
        for (name, candidate, gap, tally) in candidates {
            let mut got = vec![UNSET; capacity];
            let used = candidate(g, map, &mut got).ok();
            assert_eq!(used.is_some(), n.is_some(), "{name} refuses, {}", what());
            let used = used.unwrap_or(0);
            assert!(
                got[used..].iter().all(|r| *r == UNSET),
                "{name} writes past its count, {}",
                what()
            );
            got.truncate(used);
            assert!(
                got.windows(2)
                    .all(|r| r[0].offset + r[0].length < r[1].offset),
                "{name}: not ascending, {}",
                what()
            );
            for (i, needed) in reference.iter().enumerate() {
                let given = lines(&got, i * 4);
                // The rule.
                assert_eq!(
                    left_out(needed, &given),
                    None,
                    "{name} leaves out a cache line, base {}, {}",
                    i * 4,
                    what()
                );
                let extra = given.len() - needed.len();
                if i == 0 {
                    // At most GAP lines for each range saved.
                    assert!(
                        extra <= gap * (now.len() - used),
                        "{name}: {extra} lines too many, {}",
                        what()
                    );
                    tally.ranges += used;
                    tally.lines += given.len();
                    tally.extra += extra;
                } else {
                    tally.extra_unaligned += extra;
                }
            }
            if name == "merge_runs" {
                assert_eq!(got, now, "{name}: not today's ranges, {}", what());
            }
        }
    }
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

fn whole(w: u32, h: u32) -> Rect {
    Rect { x: 0, y: 0, w, h }
}

// ---- Tests ------------------------------------------------------------------

/// The comparison itself notices one line that is missing at either end, in
/// the middle, and when a whole range is missing.
#[test]
fn the_comparison_notices_a_missing_line() {
    let range = |offset, length| Range { offset, length };
    let needed = lines(&[range(0, 96), range(160, 4)], 0);
    assert_eq!(needed, [0, 1, 2, 5]);
    for (ranges, missing) in [
        (vec![range(32, 132)], Some(0)),
        (vec![range(0, 96)], Some(5)),
        (vec![range(0, 32), range(64, 100)], Some(1)),
        (vec![range(0, 96), range(164, 4)], None), // the same line
        (vec![range(0, 164)], None),
    ] {
        assert_eq!(left_out(&needed, &lines(&ranges, 0)), missing, "{ranges:?}");
    }
    // The same bytes are on other lines when the destination is not aligned.
    assert_eq!(lines(&[range(0, 32)], 4), [0, 1]);
}

/// Every map of 3 rows of 3 runs (the last one pixel wide), with starts inside
/// a run, one-pixel rectangles, strides with and without padding, clipping at
/// the destination's right and lower edge, and 0 to 5 entries of room.
#[test]
fn every_small_map() {
    let mut report = Report::default();
    for bits in 0..512u32 {
        // The bits past the last run must not matter.
        let map = [0, 3, 6].map(|row| bits >> row & 7 | 0xffff_fff8);
        for dst in [(33, 3, 33), (40, 4, 43), (30, 2, 64)] {
            for (x, w) in [(0, 33), (5, 28), (15, 1), (15, 2), (32, 1)] {
                for pos in [(0, 0), (3, 1)] {
                    for capacity in 0..=5 {
                        let g = Geometry {
                            dst,
                            src: (33, 3),
                            rect: Rect { x, y: 0, w, h: 3 },
                            pos,
                        };
                        report.case(&g, Some(&map), capacity);
                    }
                }
            }
        }
    }
    println!("{report:#?}");
    for count in [report.empty, report.widened, report.clipped, report.refused] {
        assert!(count > 1000, "{report:#?}");
    }
}

/// Empty and full rows, every second run, and rectangles outside a surface.
#[test]
fn fixed_cases() {
    let mut report = Report::default();
    let (w, h) = (1100, 4); // 69 runs, three words of map per row
    for row in [[0u32; 3], [u32::MAX; 3], [0x5555_5555; 3], [0, u32::MAX, 0]] {
        for other in [row, [0; 3], [u32::MAX; 3]] {
            let map = [row, other, row, other].concat();
            for stride in [w, w + 1, w + 8, w + 16, w + 17, 2048] {
                for (x, y) in [(0, 0), (1, 0), (w - 1, 3), (w, 0), (0, h), (u32::MAX, 1)] {
                    for capacity in [0, 1, 2, 3, 300] {
                        let mut g = Geometry {
                            dst: (w, h, stride),
                            src: (w, h),
                            rect: whole(w, h),
                            pos: (x, y),
                        };
                        report.case(&g, Some(&map), capacity);
                        report.case(&g, None, capacity);
                        g.pos = (0, 0);
                        g.rect = Rect {
                            x,
                            y,
                            w: u32::MAX,
                            h: u32::MAX,
                        };
                        report.case(&g, Some(&map), capacity);
                    }
                }
            }
        }
    }
    // Empty surfaces.
    for (dst, src) in [
        ((0, 4, 0), (16, 4)),
        ((16, 4, 16), (0, 4)),
        ((16, 0, 16), (16, 4)),
    ] {
        let g = Geometry {
            dst,
            src,
            rect: whole(16, 4),
            pos: (0, 0),
        };
        for capacity in [0, 4] {
            report.case(&g, Some(&[u32::MAX; 4]), capacity);
        }
    }
    println!("{report:#?}");
}

#[test]
fn random_cases() {
    let mut rng = Rng(0x1357_9bdf);
    let mut report = Report::default();
    for case in 0..20_000 {
        // One case in ten is wider than the 512 pixels of a map word.
        let max_w = if case % 10 == 0 { 1200 } else { 200 };
        let src = (rng.within(1, max_w), rng.within(1, 8));
        let dst_w = if rng.within(0, 2) == 0 {
            src.0
        } else {
            rng.within(1, max_w)
        };
        let pad = [0, 0, 1, 7, 15, 16, 40][rng.within(0, 6) as usize];
        let dst = (dst_w, rng.within(1, 8), dst_w + pad);
        let (rect, pos) = if rng.within(0, 3) == 0 {
            (whole(src.0, src.1), (0, 0))
        } else {
            let x = rng.within(0, src.0);
            let y = rng.within(0, src.1);
            // One pixel, or anything up to a little too much.
            let w = if rng.within(0, 7) == 0 {
                1
            } else {
                rng.within(0, src.0 + 5)
            };
            let h = rng.within(0, src.1 + 2);
            (
                Rect { x, y, w, h },
                (rng.within(0, dst.0), rng.within(0, dst.1)),
            )
        };
        // 0 to 8 set runs in 8, at random places.
        let eighths = rng.within(0, 8);
        let map: Vec<u32> = (0..ce_blend_map_words(src.0, src.1))
            .map(|_| (0..32).fold(0, |w, b| w | u32::from(rng.within(1, 8) <= eighths) << b))
            .collect();
        let g = Geometry {
            dst,
            src,
            rect,
            pos,
        };
        for capacity in [4096, rng.within(1, 6) as usize, 0] {
            report.case(&g, Some(&map), capacity);
        }
        report.case(&g, None, 4096);
    }
    println!("{report:#?}");
    for count in [report.empty, report.widened, report.clipped, report.refused] {
        assert!(count > 1000, "{report:#?}");
    }
    // Joining touching lines costs no line; joining over a clear run does.
    assert_eq!((report.runs.extra, report.lines0.extra), (0, 0));
    assert!(report.lines0.ranges < report.today.ranges);
    assert!(report.lines2.extra > 0 && report.lines2.ranges < report.lines0.ranges);
}
