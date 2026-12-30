//! Blending from a scratch copy of each overlay, through a shadow, gives the
//! target pixels of an in-place blend (option S3 of
//! `docs/drm-blender-shadow-options.md` §7).
//!
//! *Method A* blends each overlay, read where it is, into a target that holds
//! the base. *Method S3* refreshes a shadow from the base; then, for each
//! operation in order, copies the overlay's visible window into the top-left
//! corner of a scratch buffer and blends from the scratch copy into the shadow;
//! then copies the result to a target that holds the base. The "visible window"
//! is the part of the source rectangle that is inside the source and lands
//! inside the target; "destination rectangle" is where it lands. A coverage
//! map, where one is used, is built over the surface the blend reads.
//!
//! The rules established:
//!
//! 1. For opaque, premultiplied and straight-alpha overlays, at any plane
//!    alpha, to both destination formats, with or without a coverage map, S3
//!    leaves exactly the target words of method A, padding included.
//! 2. The visible window is all of the overlay that needs copying. The scratch
//!    buffer may hold anything elsewhere, and its stride is free: it need not
//!    be the overlay's.
//! 3. An overlay clipped at the target's right or bottom edge, or by its own
//!    size, needs only the clipped window; one that is wholly outside needs
//!    nothing. A target position is unsigned, so a blend cannot clip at the
//!    left or top edge and the window always starts at the source rectangle's
//!    corner.
//! 4. Overlapping operations may share one scratch buffer, each copying just
//!    before its own blend, provided the shadow is refreshed for all of them
//!    before the first blend and they blend in the order of method A.
//! 5. Target words outside the destination rectangles stay as they were.
//! 6. A scratch copy is valid only for the overlay content it was taken from:
//!    after the overlay changes, blending the old copy gives the old overlay.
//!    Every redrawn frame needs a new copy.
//! 7. The equivalence is of pixels, **not of [`blend`]'s return value** when a
//!    coverage map is used. The map's runs of [`RUN`] pixels are counted from
//!    the corner of the surface read, so a map over the scratch copy groups the
//!    pixels differently and may report more or fewer pixels written than
//!    method A does. Without a map (always so for an opaque overlay) the
//!    counts are equal.
#![allow(missing_docs)]
use composition_blend::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % n as u64) as u32
    }
    fn words(&mut self, n: u32) -> Vec<u32> {
        (0..n).map(|_| self.next() as u32).collect()
    }
}

const MODES: [SrcMode; 3] = [SrcMode::Opaque, SrcMode::Premultiplied, SrcMode::Coverage];
const FORMATS: [DstFormat; 2] = [DstFormat::Xrgb8888, DstFormat::Argb8888];

/// Destination geometry; `stride` is that of the base and the target.
#[derive(Clone, Copy)]
struct Dst {
    w: u32,
    h: u32,
    stride: u32,
    format: DstFormat,
}

impl Dst {
    fn random(r: &mut Rng) -> Self {
        let (w, h) = (1 + r.below(80), 1 + r.below(12));
        Dst {
            w,
            h,
            stride: w + 1 + r.below(6),
            format: FORMATS[r.below(2) as usize],
        }
    }
    fn len(&self) -> u32 {
        self.stride * self.h
    }
}

/// One overlay operation.
#[derive(Clone)]
struct Op {
    src: Vec<u32>,
    sw: u32,
    sh: u32,
    stride: u32,
    rect: Rect,
    pos: (u32, u32),
    mode: SrcMode,
    plane_alpha: u16,
    /// Whether the blend is limited by a coverage map.
    mapped: bool,
}

/// Overlay words with transparent runs now and then, so a map skips something,
/// and alphas of 0, 255 and in between.
fn overlay_words(r: &mut Rng, sh: u32, stride: u32) -> Vec<u32> {
    let mut src = vec![0u32; (stride * sh) as usize];
    for (i, p) in src.iter_mut().enumerate() {
        let (x, y) = (i as u32 % stride, i as u32 / stride);
        if (x / RUN + y) % 3 != 0 && r.below(8) != 0 {
            *p = r.next() as u32;
            if r.below(4) == 0 {
                *p |= 0xff00_0000;
            }
        }
    }
    src
}

impl Op {
    fn random(r: &mut Rng, d: Dst) -> Self {
        let (sw, sh) = (1 + r.below(80), 1 + r.below(12));
        let stride = sw + 1 + r.below(5);
        let src = overlay_words(r, sh, stride);
        let rect = Rect {
            x: r.below(sw),
            y: r.below(sh),
            w: 1 + r.below(sw + 4),
            h: 1 + r.below(sh + 4),
        };
        let plane_alpha = match r.below(4) {
            0 => 0xffff,
            1 => 0,
            _ => r.next() as u16,
        };
        Op {
            src,
            sw,
            sh,
            stride,
            rect,
            pos: (r.below(d.w + 1), r.below(d.h + 1)),
            mode: MODES[r.below(3) as usize],
            plane_alpha,
            mapped: r.below(2) == 0,
        }
    }

    /// A whole `w` x `h` overlay of random words at full plane alpha, without a
    /// map, with a stride two words wider than the overlay.
    fn whole(r: &mut Rng, (w, h): (u32, u32), pos: (u32, u32), mode: SrcMode) -> Self {
        Op {
            src: r.words((w + 2) * h),
            sw: w,
            sh: h,
            stride: w + 2,
            rect: Rect { x: 0, y: 0, w, h },
            pos,
            mode,
            plane_alpha: 0xffff,
            mapped: false,
        }
    }

    fn dst_rect(&self, d: Dst) -> Rect {
        let w = self.rect.w.min(self.sw.saturating_sub(self.rect.x));
        let h = self.rect.h.min(self.sh.saturating_sub(self.rect.y));
        let (x, y) = (self.pos.0.min(d.w), self.pos.1.min(d.h));
        Rect {
            x,
            y,
            w: w.min(d.w - x),
            h: h.min(d.h - y),
        }
    }

    /// The visible window, in source coordinates.
    fn window(&self, d: Dst) -> Rect {
        let to = self.dst_rect(d);
        Rect {
            x: self.rect.x,
            y: self.rect.y,
            w: to.w,
            h: to.h,
        }
    }

    /// Blends `rect` of `src` as this operation and returns `blend`'s count.
    fn blend_from(
        &self,
        src: &Surface,
        rect: Rect,
        pixels: &mut [u32],
        stride: u32,
        d: Dst,
    ) -> u32 {
        let params = Params {
            dst_format: d.format,
            mode: self.mode,
            plane_alpha: self.plane_alpha,
        };
        let mut dst = SurfaceMut {
            pixels,
            width: d.w,
            height: d.h,
            stride,
        };
        if !self.mapped {
            return blend(&mut dst, self.pos, src, rect, &params, None).unwrap();
        }
        let mut words = vec![0u32; CoverageMap::words_needed(src.width, src.height).unwrap()];
        let mut map = CoverageMap::new(&mut words, src.width, src.height).unwrap();
        map.rebuild_all(src).unwrap();
        blend(&mut dst, self.pos, src, rect, &params, Some(&map)).unwrap()
    }

    /// Blends straight from the overlay.
    fn blend_direct(&self, pixels: &mut [u32], stride: u32, d: Dst) -> u32 {
        let src = Surface {
            pixels: &self.src,
            width: self.sw,
            height: self.sh,
            stride: self.stride,
        };
        self.blend_from(&src, self.rect, pixels, stride, d)
    }

    /// Copies the visible window to the top-left corner of `scratch`.
    fn copy_to_scratch(&self, d: Dst, scratch: &mut [u32], scratch_stride: u32) {
        let win = self.window(d);
        let at = Rect {
            x: 0,
            y: 0,
            w: win.w,
            h: win.h,
        };
        copy_rect(
            (&self.src, self.stride, (win.x, win.y)),
            (scratch, scratch_stride),
            at,
        );
    }

    /// Blends from what `scratch` holds, without copying.
    fn blend_scratch(
        &self,
        scratch: &[u32],
        scratch_stride: u32,
        pixels: &mut [u32],
        stride: u32,
        d: Dst,
    ) -> u32 {
        let win = self.window(d);
        let src = Surface {
            pixels: scratch,
            width: win.w,
            height: win.h,
            stride: scratch_stride,
        };
        let rect = Rect {
            x: 0,
            y: 0,
            w: win.w,
            h: win.h,
        };
        self.blend_from(&src, rect, pixels, stride, d)
    }
}

/// Copies the rows of `to_rect` in `to`, reading them from `from` starting at
/// the pixel `from_at`.
fn copy_rect(
    (from, from_stride, from_at): (&[u32], u32, (u32, u32)),
    (to, to_stride): (&mut [u32], u32),
    to_rect: Rect,
) {
    if to_rect.w == 0 {
        return;
    }
    let w = to_rect.w as usize;
    for y in 0..to_rect.h {
        let f = ((from_at.1 + y) * from_stride + from_at.0) as usize;
        let t = ((to_rect.y + y) * to_stride + to_rect.x) as usize;
        to[t..t + w].copy_from_slice(&from[f..f + w]);
    }
}

/// Target words and the sum of `blend`'s return values.
#[derive(Debug, PartialEq)]
struct Outcome {
    target: Vec<u32>,
    written: u32,
}

/// Method A.
fn in_place(base: &[u32], d: Dst, ops: &[Op]) -> Outcome {
    let mut target = base.to_vec();
    let written = ops
        .iter()
        .map(|op| op.blend_direct(&mut target, d.stride, d))
        .sum();
    Outcome { target, written }
}

/// The shadow and the scratch buffer, both starting with arbitrary words.
struct Buffers {
    shadow: Vec<u32>,
    shadow_stride: u32,
    scratch: Vec<u32>,
    scratch_stride: u32,
}

impl Buffers {
    /// Large enough for every window of `ops`; neither stride is tied to the
    /// target's or to an overlay's.
    fn random(r: &mut Rng, d: Dst, ops: &[Op]) -> Self {
        let shadow_stride = d.w + r.below(7);
        let widest = ops.iter().map(|op| op.window(d).w).max().unwrap_or(0);
        let tallest = ops.iter().map(|op| op.window(d).h).max().unwrap_or(0);
        let mut scratch_stride = widest + r.below(9);
        while ops.iter().any(|op| op.stride == scratch_stride) {
            scratch_stride += 1;
        }
        Buffers {
            shadow: r.words(shadow_stride * d.h),
            shadow_stride,
            scratch: r.words(scratch_stride * tallest),
            scratch_stride,
        }
    }
}

/// Method S3.
fn through_scratch(base: &[u32], d: Dst, ops: &[Op], b: &mut Buffers) -> Outcome {
    for op in ops {
        let rect = op.dst_rect(d);
        copy_rect(
            (base, d.stride, (rect.x, rect.y)),
            (&mut b.shadow, b.shadow_stride),
            rect,
        );
    }
    let mut written = 0;
    for op in ops {
        op.copy_to_scratch(d, &mut b.scratch, b.scratch_stride);
        written += op.blend_scratch(
            &b.scratch,
            b.scratch_stride,
            &mut b.shadow,
            b.shadow_stride,
            d,
        );
    }
    let mut target = base.to_vec();
    for op in ops {
        let rect = op.dst_rect(d);
        copy_rect(
            (&b.shadow, b.shadow_stride, (rect.x, rect.y)),
            (&mut target, d.stride),
            rect,
        );
    }
    Outcome { target, written }
}

fn inside(rect: Rect, x: u32, y: u32) -> bool {
    x >= rect.x && x - rect.x < rect.w && y >= rect.y && y - rect.y < rect.h
}

/// Rules 1, 2 and 7 (the equal counts).
#[test]
fn opaque_premultiplied_and_straight_alpha_overlays_equal_in_place() {
    let mut r = Rng(0x5c4a_0001);
    for mode in MODES {
        for format in FORMATS {
            for mapped in [false, true] {
                let mut changed = 0;
                for case in 0..400 {
                    let d = Dst {
                        format,
                        ..Dst::random(&mut r)
                    };
                    let mut op = Op::random(&mut r, d);
                    (op.mode, op.mapped) = (mode, mapped);
                    let ops = [op];
                    let base = r.words(d.len());
                    let mut buffers = Buffers::random(&mut r, d, &ops);
                    let a = in_place(&base, d, &ops);
                    let s3 = through_scratch(&base, d, &ops, &mut buffers);
                    let what = format!("{mode:?} {format:?} mapped {mapped} case {case}");
                    assert_eq!(a.target, s3.target, "{what}");
                    if !mapped || mode == SrcMode::Opaque {
                        assert_eq!(a.written, s3.written, "{what}");
                    }
                    changed += usize::from(a.target != base);
                }
                assert!(
                    changed > 100,
                    "{mode:?}: only {changed} cases changed a pixel"
                );
            }
        }
    }
}

/// Rule 2.
#[test]
fn scratch_stride_need_not_be_the_overlay_stride() {
    let mut r = Rng(0x5c4a_0002);
    let d = Dst {
        w: 24,
        h: 6,
        stride: 27,
        format: DstFormat::Xrgb8888,
    };
    let base = r.words(d.len());
    for mode in MODES {
        // A 10 x 4 window out of a wider overlay.
        let mut op = Op::whole(&mut r, (20, 4), (3, 1), mode);
        op.rect = Rect {
            x: 5,
            y: 0,
            w: 10,
            h: 4,
        };
        let ops = [op];
        let a = in_place(&base, d, &ops);
        // The window's width, narrower than the overlay's stride of 22, equal
        // to it, and wider.
        for scratch_stride in [10, 11, 22, 41] {
            let mut buffers = Buffers {
                shadow: r.words(d.len()),
                shadow_stride: d.stride,
                scratch: r.words(scratch_stride * 4),
                scratch_stride,
            };
            let s3 = through_scratch(&base, d, &ops, &mut buffers);
            assert_eq!(a, s3, "{mode:?}, stride {scratch_stride}");
        }
    }
}

/// Rules 3 and 5.
#[test]
fn overlay_clipped_at_the_target_edges_equals_in_place() {
    let mut r = Rng(0x5c4a_0003);
    let d = Dst {
        w: 20,
        h: 8,
        stride: 23,
        format: DstFormat::Argb8888,
    };
    let base = r.words(d.len());
    let whole = Rect {
        x: 0,
        y: 0,
        w: 9,
        h: 5,
    };
    // (position, source rectangle, size of the visible window)
    let cases = [
        ((15, 1), whole, (5, 5)), // right edge
        ((2, 6), whole, (9, 2)),  // bottom edge
        ((17, 5), whole, (3, 3)), // bottom right corner
        ((19, 7), whole, (1, 1)), // one pixel left
        ((20, 1), whole, (0, 5)), // wholly past the right edge
        ((2, 30), whole, (9, 0)), // wholly past the bottom edge
        // the source rectangle runs off the overlay
        (
            (2, 1),
            Rect {
                x: 6,
                y: 3,
                ..whole
            },
            (3, 2),
        ),
        // and off the overlay and the target together
        (
            (18, 7),
            Rect {
                x: 6,
                y: 3,
                ..whole
            },
            (2, 1),
        ),
    ];
    for mode in MODES {
        for (pos, rect, size) in cases {
            let mut op = Op::whole(&mut r, (9, 5), pos, mode);
            op.rect = rect;
            let win = op.window(d);
            assert_eq!((win.w, win.h), size, "{pos:?} {rect:?}");
            let ops = [op];
            // The scratch buffer holds the window and not a row or word more.
            let mut buffers = Buffers {
                shadow: r.words(d.len()),
                shadow_stride: d.stride,
                scratch: r.words(win.w * win.h),
                scratch_stride: win.w,
            };
            let a = in_place(&base, d, &ops);
            let s3 = through_scratch(&base, d, &ops, &mut buffers);
            assert_eq!(a, s3, "{mode:?} {pos:?} {rect:?}");
            assert_eq!(a.written, win.w * win.h);
        }
    }
}

/// Rules 4 and 5.
#[test]
fn two_overlapping_overlays_sharing_the_scratch_equal_in_place() {
    let mut r = Rng(0x5c4a_0004);
    let d = Dst {
        w: 16,
        h: 6,
        stride: 19,
        format: DstFormat::Xrgb8888,
    };
    let base = r.words(d.len());
    for lower in MODES {
        for upper in MODES {
            let ops = [
                Op::whole(&mut r, (9, 4), (1, 0), lower),
                Op::whole(&mut r, (7, 4), (6, 2), upper),
            ];
            // They overlap in 4 x 2 pixels.
            assert!(inside(ops[0].dst_rect(d), 6, 2) && inside(ops[1].dst_rect(d), 9, 3));
            let a = in_place(&base, d, &ops);
            let mut buffers = Buffers::random(&mut r, d, &ops);
            let s3 = through_scratch(&base, d, &ops, &mut buffers);
            assert_eq!(a, s3, "{lower:?} under {upper:?}");
        }
    }

    // Random pairs, the second starting inside the first.
    for case in 0..1000 {
        let d = Dst::random(&mut r);
        let base = r.words(d.len());
        let first = Op::random(&mut r, d);
        let mut second = Op::random(&mut r, d);
        let under = first.dst_rect(d);
        if under.w > 0 && under.h > 0 {
            second.pos = (under.x + r.below(under.w), under.y + r.below(under.h));
        }
        let ops = [first, second];
        let mut buffers = Buffers::random(&mut r, d, &ops);
        let a = in_place(&base, d, &ops);
        let s3 = through_scratch(&base, d, &ops, &mut buffers);
        assert_eq!(a.target, s3.target, "case {case}");
    }
}

/// Rule 5.
#[test]
fn pixels_outside_the_destination_rectangles_stay_unchanged() {
    let mut r = Rng(0x5c4a_0005);
    let mut kept = 0;
    for case in 0..1000 {
        let d = Dst::random(&mut r);
        let base = r.words(d.len());
        let ops = [Op::random(&mut r, d), Op::random(&mut r, d)];
        let mut buffers = Buffers::random(&mut r, d, &ops);
        let s3 = through_scratch(&base, d, &ops, &mut buffers);
        for (i, (was, is)) in base.iter().zip(&s3.target).enumerate() {
            let (x, y) = (i as u32 % d.stride, i as u32 / d.stride);
            if !ops.iter().any(|op| inside(op.dst_rect(d), x, y)) {
                assert_eq!(was, is, "case {case}, pixel ({x}, {y})");
                kept += 1;
            }
        }
    }
    assert!(kept > 10_000, "only {kept} pixels were outside");
}

/// Rule 6.
#[test]
fn stale_scratch_copy_differs_after_the_overlay_changes() {
    let mut r = Rng(0x5c4a_0006);
    let d = Dst {
        w: 6,
        h: 3,
        stride: 8,
        format: DstFormat::Xrgb8888,
    };
    let mut op = Op::whole(&mut r, (3, 2), (2, 1), SrcMode::Coverage);
    op.src.fill(0x80ff_0000); // half-transparent red
    let base = vec![0xff10_2030u32; d.len() as usize];
    let mut buffers = Buffers::random(&mut r, d, std::slice::from_ref(&op));
    let first = through_scratch(&base, d, std::slice::from_ref(&op), &mut buffers);
    assert_eq!(first, in_place(&base, d, std::slice::from_ref(&op)));

    // The overlay is redrawn: half-transparent green.
    op.src.fill(0x8000_ff00);
    let a = in_place(&base, d, std::slice::from_ref(&op));

    // Refresh and copy back as usual, but keep the scratch copy.
    let rect = op.dst_rect(d);
    copy_rect(
        (&base, d.stride, (rect.x, rect.y)),
        (&mut buffers.shadow, buffers.shadow_stride),
        rect,
    );
    op.blend_scratch(
        &buffers.scratch,
        buffers.scratch_stride,
        &mut buffers.shadow,
        buffers.shadow_stride,
        d,
    );
    let mut stale = base.clone();
    copy_rect(
        (&buffers.shadow, buffers.shadow_stride, (rect.x, rect.y)),
        (&mut stale, d.stride),
        rect,
    );
    assert_eq!(stale, first.target, "the old overlay is shown again");
    for (i, (x, y)) in a.target.iter().zip(&stale).enumerate() {
        let (col, row) = (i as u32 % d.stride, i as u32 / d.stride);
        assert_eq!(x != y, inside(rect, col, row), "pixel ({col}, {row})");
    }

    // With the copy taken again, the two agree.
    let again = through_scratch(&base, d, std::slice::from_ref(&op), &mut buffers);
    assert_eq!(again, a);
}

/// Rule 7.
#[test]
fn coverage_map_over_the_scratch_copy_changes_the_count_not_the_pixels() {
    let d = Dst {
        w: 64,
        h: 1,
        stride: 64,
        format: DstFormat::Xrgb8888,
    };
    let base = vec![0xff10_2030u32; 64];
    let mut r = Rng(0x5c4a_0007);
    // (covered source pixels, count in place, count from the scratch copy);
    // the window is source pixels 8..40.
    let cases: [(&[usize], u32, u32); 3] = [
        // runs 0 and 1 of the overlay, one run of the copy: fewer
        (&[15, 16], 24, 16),
        // the window's part of run 0 is half a run: more
        (&[8], 8, 16),
        // covered only outside the window, in a run that reaches into it
        (&[0], 8, 0),
    ];
    for (covered, direct, copied) in cases {
        let mut op = Op::whole(&mut r, (64, 1), (0, 0), SrcMode::Coverage);
        op.src.fill(0);
        for &x in covered {
            op.src[x] = 0x80ff_0000;
        }
        op.rect = Rect {
            x: 8,
            y: 0,
            w: 32,
            h: 1,
        };
        op.mapped = true;
        let ops = [op];
        let mut buffers = Buffers::random(&mut r, d, &ops);
        let a = in_place(&base, d, &ops);
        let s3 = through_scratch(&base, d, &ops, &mut buffers);
        assert_eq!(a.target, s3.target, "{covered:?}");
        assert_eq!((a.written, s3.written), (direct, copied), "{covered:?}");
    }
}
