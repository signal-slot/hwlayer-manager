//! Blending through a shadow buffer and copying back gives the pixels of an
//! in-place blend (`docs/precomposition-design.md` §9.5).
//!
//! *Method A* blends in place into a target that holds the base. *Method B*
//! copies the base into a shadow (the refresh), blends into the shadow and
//! copies the result to a target that holds the base. The "destination
//! rectangle" of an operation is its source rectangle clipped to the source,
//! placed at `dst_pos` and clipped to the destination.
//!
//! The rules pinned here, which a shadow option in `DrmBlender` would rely on:
//!
//! 1. Refreshing and copying only the destination rectangle is enough. The
//!    shadow may hold anything elsewhere, and its stride may differ from the
//!    target's. Target pixels and padding words outside the rectangle are
//!    left alone.
//! 2. With several operations in a frame, every refresh comes before the first
//!    blend: the union (bounding box) once, or each rectangle once. Refreshing
//!    a later rectangle after an earlier blend erases that blend where the two
//!    overlap.
//! 3. Each frame refreshes again from its own base. A shadow left from the
//!    frame before is not a valid destination: a translucent overlay would
//!    blend over the old base and over its own result.
//! 4. Copying only the [`touched_ranges`] equals copying the whole rectangle
//!    when the target already holds the base, **provided the range list did
//!    not overflow**. Too short a list widens its last entry, which can then
//!    span pixels outside the rectangle, where the shadow is not refreshed.
//!    The ranges are byte offsets for one stride, so shadow and target must
//!    share it for this way of copying.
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
            format: [DstFormat::Xrgb8888, DstFormat::Argb8888][r.below(2) as usize],
        }
    }
    fn len(&self) -> u32 {
        self.stride * self.h
    }
}

/// One overlay operation.
struct Op {
    src: Vec<u32>,
    sw: u32,
    sh: u32,
    stride: u32,
    rect: Rect,
    pos: (u32, u32),
    mode: SrcMode,
    plane_alpha: u16,
    /// Whether the blend is limited by a coverage map of the source.
    mapped: bool,
}

impl Op {
    fn random(r: &mut Rng, d: Dst) -> Self {
        let (sw, sh) = (1 + r.below(80), 1 + r.below(12));
        let stride = sw + 1 + r.below(5);
        let mode =
            [SrcMode::Opaque, SrcMode::Premultiplied, SrcMode::Coverage][r.below(3) as usize];
        // Whole runs are transparent now and then, so a map skips something.
        let mut src = vec![0u32; (stride * sh) as usize];
        for (i, p) in src.iter_mut().enumerate() {
            let x = i as u32 % stride;
            let y = i as u32 / stride;
            if (x / RUN + y) % 3 != 0 && r.below(8) != 0 {
                *p = r.next() as u32;
            }
        }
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
        let pos = (r.below(d.w + 1), r.below(d.h + 1));
        Op {
            src,
            sw,
            sh,
            stride,
            rect,
            pos,
            mode,
            plane_alpha,
            mapped: r.below(2) == 0,
        }
    }

    /// A solid straight-alpha overlay at full plane alpha, without a map.
    fn solid(w: u32, h: u32, pos: (u32, u32), pixel: u32) -> Self {
        Op {
            src: vec![pixel; (w * h) as usize],
            sw: w,
            sh: h,
            stride: w,
            rect: Rect { x: 0, y: 0, w, h },
            pos,
            mode: SrcMode::Coverage,
            plane_alpha: 0xffff,
            mapped: false,
        }
    }

    fn surface(&self) -> Surface<'_> {
        Surface {
            pixels: &self.src,
            width: self.sw,
            height: self.sh,
            stride: self.stride,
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

    /// Hands the operation's coverage map, if it uses one, to `f`.
    fn with_map<T>(&self, f: impl FnOnce(Option<&CoverageMap>) -> T) -> T {
        if !self.mapped {
            return f(None);
        }
        let mut words = vec![0u32; CoverageMap::words_needed(self.sw, self.sh).unwrap()];
        let mut map = CoverageMap::new(&mut words, self.sw, self.sh).unwrap();
        map.rebuild_all(&self.surface()).unwrap();
        f(Some(&map))
    }

    fn blend(&self, pixels: &mut [u32], stride: u32, d: Dst) {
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
        self.with_map(|map| blend(&mut dst, self.pos, &self.surface(), self.rect, &params, map))
            .unwrap();
    }

    fn ranges(&self, d: Dst, out: &mut [ByteRange]) -> usize {
        self.with_map(|map| {
            touched_ranges(
                (d.w, d.h, d.stride),
                self.pos,
                (self.sw, self.sh),
                self.rect,
                self.mode,
                map,
                out,
            )
        })
        .unwrap()
    }
}

/// Copies `rect` between two buffers of possibly different strides.
fn copy_rect(from: &[u32], from_stride: u32, to: &mut [u32], to_stride: u32, rect: Rect) {
    if rect.w == 0 {
        return;
    }
    for y in rect.y..rect.y + rect.h {
        let f = (y * from_stride + rect.x) as usize;
        let t = (y * to_stride + rect.x) as usize;
        to[t..t + rect.w as usize].copy_from_slice(&from[f..f + rect.w as usize]);
    }
}

fn union(rects: &[Rect]) -> Rect {
    let mut live = rects.iter().filter(|r| r.w > 0 && r.h > 0);
    let Some(&first) = live.next() else {
        return Rect::default();
    };
    live.fold(first, |a, b| {
        let (x, y) = (a.x.min(b.x), a.y.min(b.y));
        Rect {
            x,
            y,
            w: (a.x + a.w).max(b.x + b.w) - x,
            h: (a.y + a.h).max(b.y + b.h) - y,
        }
    })
}

/// Method A: the operations blended in place into a copy of the base.
fn in_place(base: &[u32], d: Dst, ops: &[Op]) -> Vec<u32> {
    let mut target = base.to_vec();
    for op in ops {
        op.blend(&mut target, d.stride, d);
    }
    target
}

/// Method B: refresh all of `rects`, then blend, then copy `rects` back into a
/// target that holds the base.
fn through_shadow(
    base: &[u32],
    d: Dst,
    ops: &[Op],
    rects: &[Rect],
    shadow: &mut [u32],
    shadow_stride: u32,
) -> Vec<u32> {
    for &rect in rects {
        copy_rect(base, d.stride, shadow, shadow_stride, rect);
    }
    for op in ops {
        op.blend(shadow, shadow_stride, d);
    }
    let mut target = base.to_vec();
    for &rect in rects {
        copy_rect(shadow, shadow_stride, &mut target, d.stride, rect);
    }
    target
}

#[test]
fn one_operation_through_the_destination_rectangle_equals_in_place() {
    let mut r = Rng(0x5ad0_0001);
    let mut changed = 0;
    for case in 0..2000 {
        let d = Dst::random(&mut r);
        let base = r.words(d.len());
        let ops = [Op::random(&mut r, d)];
        let shadow_stride = d.w + r.below(7);
        let mut shadow = r.words(shadow_stride * d.h);
        let a = in_place(&base, d, &ops);
        let rects = [ops[0].dst_rect(d)];
        let b = through_shadow(&base, d, &ops, &rects, &mut shadow, shadow_stride);
        assert_eq!(a, b, "case {case}");
        changed += usize::from(a != base);
    }
    assert!(changed > 500, "only {changed} cases changed a pixel");
}

/// Two to four operations; each after the first starts inside the first's
/// rectangle when that is not empty.
fn overlapping_ops(r: &mut Rng, d: Dst) -> Vec<Op> {
    let mut ops = vec![Op::random(r, d)];
    let first = ops[0].dst_rect(d);
    for _ in 0..1 + r.below(3) {
        let mut op = Op::random(r, d);
        if first.w > 0 && first.h > 0 {
            op.pos = (first.x + r.below(first.w), first.y + r.below(first.h));
        }
        ops.push(op);
    }
    ops
}

#[test]
fn overlapping_operations_refreshed_before_the_first_blend_equal_in_place() {
    let mut r = Rng(0x5ad0_0002);
    for case in 0..1000 {
        let d = Dst::random(&mut r);
        let base = r.words(d.len());
        let ops = overlapping_ops(&mut r, d);
        let rects: Vec<Rect> = ops.iter().map(|op| op.dst_rect(d)).collect();
        let a = in_place(&base, d, &ops);
        let shadow_stride = d.w + r.below(7);
        let shadow = r.words(shadow_stride * d.h);
        for (name, set) in [("each", rects.clone()), ("union", vec![union(&rects)])] {
            let mut shadow = shadow.clone();
            let b = through_shadow(&base, d, &ops, &set, &mut shadow, shadow_stride);
            assert_eq!(a, b, "case {case}, {name}");
        }
    }
}

#[test]
fn refresh_after_the_first_blend_loses_it_in_the_overlap() {
    let d = Dst {
        w: 6,
        h: 2,
        stride: 8,
        format: DstFormat::Xrgb8888,
    };
    let base = vec![0xff10_2030u32; d.len() as usize];
    let ops = [
        Op::solid(4, 2, (0, 0), 0x80ff_0000),
        Op::solid(4, 2, (2, 0), 0x8000_ff00),
    ];
    let a = in_place(&base, d, &ops);

    let mut shadow = vec![0xdead_beefu32; d.len() as usize];
    for op in &ops {
        // wrong: the second refresh undoes the first blend where they overlap
        copy_rect(&base, d.stride, &mut shadow, d.stride, op.dst_rect(d));
        op.blend(&mut shadow, d.stride, d);
    }
    let mut b = base.clone();
    for op in &ops {
        copy_rect(&shadow, d.stride, &mut b, d.stride, op.dst_rect(d));
    }

    for (i, (x, y)) in a.iter().zip(&b).enumerate() {
        let (col, row) = (i as u32 % d.stride, i as u32 / d.stride);
        let overlap = (2..4).contains(&col) && row < d.h;
        assert_eq!(x != y, overlap, "pixel ({col}, {row})");
    }
}

#[test]
fn second_frame_with_the_same_shadow_equals_in_place() {
    let mut r = Rng(0x5ad0_0003);
    for case in 0..1000 {
        let d = Dst::random(&mut r);
        let ops = overlapping_ops(&mut r, d);
        let rects: Vec<Rect> = ops.iter().map(|op| op.dst_rect(d)).collect();
        let shadow_stride = d.w + r.below(7);
        let mut shadow = r.words(shadow_stride * d.h);
        for frame in 0..2 {
            let base = r.words(d.len());
            let a = in_place(&base, d, &ops);
            let b = through_shadow(&base, d, &ops, &rects, &mut shadow, shadow_stride);
            assert_eq!(a, b, "case {case}, frame {frame}");
        }
    }
}

#[test]
fn second_frame_without_refresh_differs_for_a_translucent_overlay() {
    let d = Dst {
        w: 4,
        h: 2,
        stride: 5,
        format: DstFormat::Xrgb8888,
    };
    let ops = [Op::solid(3, 2, (1, 0), 0x80ff_ffff)];
    let rect = [ops[0].dst_rect(d)];
    let mut shadow = vec![0u32; d.len() as usize];
    // Same base in both frames, then a new one: stale either way.
    let first = vec![0xff00_0000u32; d.len() as usize];
    through_shadow(&first, d, &ops, &rect, &mut shadow, d.stride);
    for next in [first.clone(), vec![0xff40_4040u32; d.len() as usize]] {
        let mut stale = shadow.clone();
        ops[0].blend(&mut stale, d.stride, d); // no refresh
        let mut b = next.clone();
        copy_rect(&stale, d.stride, &mut b, d.stride, rect[0]);
        let a = in_place(&next, d, &ops);
        for (i, (x, y)) in a.iter().zip(&b).enumerate() {
            let (col, row) = (i as u32 % d.stride, i as u32 / d.stride);
            let inside = (1..4).contains(&col) && row < d.h;
            assert_eq!(x != y, inside, "pixel ({col}, {row})");
        }
    }
}

/// Copies the byte ranges of a buffer of words.
fn copy_ranges(from: &[u32], to: &mut [u32], ranges: &[ByteRange]) {
    for rg in ranges {
        assert_eq!((rg.start % 4, rg.end % 4), (0, 0));
        let words = rg.start / 4..rg.end / 4;
        to[words.clone()].copy_from_slice(&from[words]);
    }
}

#[test]
fn copying_the_touched_ranges_equals_copying_the_rectangle() {
    let mut r = Rng(0x5ad0_0004);
    let mut narrower = 0;
    for case in 0..2000 {
        let d = Dst::random(&mut r);
        let base = r.words(d.len());
        let ops = overlapping_ops(&mut r, d);
        let rects: Vec<Rect> = ops.iter().map(|op| op.dst_rect(d)).collect();
        let mut shadow = r.words(d.len());
        let full = through_shadow(&base, d, &ops, &rects, &mut shadow, d.stride);

        let mut target = base.clone();
        let mut copied = 0;
        for op in &ops {
            // One range per span: a row has at most ceil(80 / RUN) of them,
            // and there are at most 12 rows, so this never overflows.
            let mut out = [ByteRange::default(); 128];
            let n = op.ranges(d, &mut out);
            assert!(n < out.len());
            copy_ranges(&shadow, &mut target, &out[..n]);
            copied += out[..n].iter().map(|rg| rg.end - rg.start).sum::<usize>();
        }
        assert_eq!(full, target, "case {case}");
        let whole: usize = rects.iter().map(|x| (x.w * x.h) as usize * 4).sum();
        narrower += usize::from(copied < whole);
    }
    assert!(narrower > 50, "the map narrowed only {narrower} cases");
}

#[test]
fn overflowed_range_list_is_not_safe_to_copy() {
    let d = Dst {
        w: 6,
        h: 2,
        stride: 8,
        format: DstFormat::Xrgb8888,
    };
    let base = vec![0xff10_2030u32; d.len() as usize];
    let ops = [Op::solid(2, 2, (1, 0), 0x80ff_0000)];
    let mut shadow = vec![0xdead_beefu32; d.len() as usize];
    let full = through_shadow(&base, d, &ops, &[ops[0].dst_rect(d)], &mut shadow, d.stride);

    let mut one = [ByteRange::default(); 1];
    assert_eq!(ops[0].ranges(d, &mut one), 1);
    let mut target = base.clone();
    copy_ranges(&shadow, &mut target, &one);
    assert_ne!(full, target);

    // With the whole buffer refreshed, padding included, the same wide range
    // copies only pixels that already equal the target's.
    shadow.copy_from_slice(&base);
    ops[0].blend(&mut shadow, d.stride, d);
    let mut target = base.clone();
    copy_ranges(&shadow, &mut target, &one);
    assert_eq!(full, target);
}
