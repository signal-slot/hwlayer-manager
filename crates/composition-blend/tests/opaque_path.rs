//! Pins the opaque path (`SrcMode::Opaque` at plane alpha `0xFFFF`) against
//! the general arithmetic, so that a later shortcut in the pixel loop cannot
//! change a result (`docs/composition-blend-loop-study.md`).
#![allow(missing_docs)]
use composition_blend::*;

const FORMATS: [DstFormat; 2] = [DstFormat::Xrgb8888, DstFormat::Argb8888];
const SOURCE_ALPHAS: [u32; 5] = [0, 1, 127, 254, 255];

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
    fn word(&mut self) -> u32 {
        self.next() as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % n as u64) as u32
    }
}

/// The general arithmetic for an opaque source pixel, written independently
/// of the crate: the effective alpha is `plane / 65535`, and each result is
/// `num / 65535` rounded half up.
fn general(s: u32, d: u32, plane: u16, fmt: DstFormat) -> u32 {
    let a = u64::from(plane);
    let mix = |s: u32, d: u32| {
        let num = u64::from(s) * a + u64::from(d) * (65535 - a);
        ((2 * num + 65535) / (2 * 65535)).min(255) as u32
    };
    let byte = |w: u32, shift: u32| (w >> shift) & 0xff;
    let alpha = match fmt {
        DstFormat::Xrgb8888 => 255,
        DstFormat::Argb8888 => mix(255, byte(d, 24)),
    };
    [0, 8, 16].iter().fold(alpha << 24, |out, &sh| {
        out | (mix(byte(s, sh), byte(d, sh)) << sh)
    })
}

/// Blends the whole of `src` over a copy of `dst`, both `width` pixels per row
/// without padding.
fn blended(
    dst: &[u32],
    src: &[u32],
    width: u32,
    fmt: DstFormat,
    mode: SrcMode,
    plane: u16,
) -> Vec<u32> {
    let height = src.len() as u32 / width;
    let mut out = dst.to_vec();
    let n = blend(
        &mut SurfaceMut {
            pixels: &mut out,
            width,
            height,
            stride: width,
        },
        (0, 0),
        &Surface {
            pixels: src,
            width,
            height,
            stride: width,
        },
        Rect {
            x: 0,
            y: 0,
            w: width,
            h: height,
        },
        &Params {
            dst_format: fmt,
            mode,
            plane_alpha: plane,
        },
        None,
    )
    .unwrap();
    assert_eq!(n as usize, src.len());
    out
}

/// 256 pixels per row. One row per (source alpha, colour channel): the channel
/// takes every value while the other two are random.
fn every_channel_value(r: &mut Rng) -> Vec<u32> {
    let mut v = Vec::new();
    for sa in SOURCE_ALPHAS {
        for shift in [0u32, 8, 16] {
            for c in 0..256u32 {
                let other = r.word() & 0x00ff_ffff & !(0xff << shift);
                v.push(sa << 24 | other | c << shift);
            }
        }
    }
    v
}

/// Old destination contents of very different kinds.
fn destinations(r: &mut Rng, src: &[u32]) -> Vec<Vec<u32>> {
    vec![
        vec![0; src.len()],
        vec![u32::MAX; src.len()],
        src.iter().map(|s| !s).collect(),
        src.iter().map(|_| r.word()).collect(),
        src.iter().map(|_| r.word()).collect(),
    ]
}

#[test]
fn full_plane_alpha_gives_source_colour_and_alpha_255() {
    let mut r = Rng(0x0fa9_0e55_1234_5678);
    let src = every_channel_value(&mut r);
    let want: Vec<u32> = src.iter().map(|s| s | 0xff00_0000).collect();
    for dst in destinations(&mut r, &src) {
        for fmt in FORMATS {
            let got = blended(&dst, &src, 256, fmt, SrcMode::Opaque, 0xffff);
            assert_eq!(got, want, "{fmt:?}");
            for ((&s, &d), &g) in src.iter().zip(&dst).zip(&got) {
                assert_eq!(g, general(s, d, 0xffff, fmt));
            }
        }
    }
    assert!(!reads_destination(SrcMode::Opaque, 0xffff));
}

#[test]
fn opaque_equals_the_other_modes_with_source_alpha_255() {
    let mut r = Rng(0x5eed_0000_0000_0002);
    let src = every_channel_value(&mut r);
    let solid: Vec<u32> = src.iter().map(|s| s | 0xff00_0000).collect();
    let mut planes = vec![0xffff, 0xfffe, 0xff7f, 0xff7e, 0x8000, 0x7fff, 1, 0];
    planes.extend((0..8).map(|_| r.word() as u16));
    for dst in destinations(&mut r, &src) {
        for fmt in FORMATS {
            for &plane in &planes {
                let opaque = blended(&dst, &src, 256, fmt, SrcMode::Opaque, plane);
                for mode in [SrcMode::Premultiplied, SrcMode::Coverage] {
                    let other = blended(&dst, &solid, 256, fmt, mode, plane);
                    assert_eq!(opaque, other, "{fmt:?} {mode:?} plane {plane:#x}");
                }
            }
        }
    }
}

/// Every (source channel, destination channel) pair, in all four bytes, just
/// below full plane alpha and at zero.
///
/// With an opaque source the arithmetic at `0xFF7F..=0xFFFE` rounds to the same
/// words as the shortcut, because `255 * (65535 - plane) < 32767.5`. The first
/// plane alpha where the two differ is `0xFF7E`.
#[test]
fn other_plane_alphas_follow_the_general_arithmetic() {
    let mut src = Vec::new();
    let mut dst = Vec::new();
    for s in 0..256u32 {
        for d in 0..256u32 {
            // Source alpha is ignored; vary it so that it would show.
            src.push(((s ^ d) << 24) | (s * 0x01_0101));
            dst.push(d * 0x0101_0101);
        }
    }
    for fmt in FORMATS {
        for (plane, differs) in [
            (0xfffe, false),
            (0xff7f, false),
            (0xff7e, true),
            (0x8000, true),
            (0, true),
        ] {
            let got = blended(&dst, &src, 256, fmt, SrcMode::Opaque, plane);
            let mut off_shortcut = 0usize;
            for ((&s, &d), &g) in src.iter().zip(&dst).zip(&got) {
                assert_eq!(
                    g,
                    general(s, d, plane, fmt),
                    "{fmt:?} plane {plane:#x} src {s:#010x} dst {d:#010x}"
                );
                off_shortcut += usize::from(g != s | 0xff00_0000);
            }
            assert_eq!(off_shortcut > 0, differs, "{fmt:?} plane {plane:#x}");
            assert!(reads_destination(SrcMode::Opaque, plane));
        }
    }
}

/// One blend between surfaces with their own strides, checked word by word.
/// Returns the number of pixels written.
fn check_geometry(
    r: &mut Rng,
    (sw, sh, ss): (u32, u32, u32),
    (dw, dh, ds): (u32, u32, u32),
    rect: Rect,
    pos: (u32, u32),
) -> u32 {
    // Source padding holds a colour that no pixel has, so a read of it shows.
    const PADDING: u32 = 0x5aff_00ff;
    let mut src = vec![PADDING; (ss * sh) as usize];
    for y in 0..sh {
        for x in 0..sw {
            let w = r.word();
            src[(y * ss + x) as usize] = if w & 0x00ff_ffff == PADDING & 0x00ff_ffff {
                0
            } else {
                w
            };
        }
    }
    // No destination word has top byte 0xFF, so every written word changes.
    let before: Vec<u32> = (0..ds * dh).map(|_| r.word() & 0x7fff_ffff).collect();
    let source = Surface {
        pixels: &src,
        width: sw,
        height: sh,
        stride: ss,
    };
    // An empty map: `Opaque` must ignore it.
    let mut map_words = vec![0; CoverageMap::words_needed(sw, sh).unwrap()];
    let map = CoverageMap::new(&mut map_words, sw, sh).unwrap();

    let mut total = 0;
    for fmt in FORMATS {
        let mut after = before.clone();
        let count = blend(
            &mut SurfaceMut {
                pixels: &mut after,
                width: dw,
                height: dh,
                stride: ds,
            },
            pos,
            &source,
            rect,
            &Params {
                dst_format: fmt,
                mode: SrcMode::Opaque,
                plane_alpha: 0xffff,
            },
            Some(&map),
        )
        .unwrap();

        // Expected contents, from the definition of the rectangle: offset
        // (i, j) in it goes from source to destination if both surfaces hold it.
        let mut want = before.clone();
        let mut written = 0;
        for y in 0..dh {
            for x in 0..dw {
                if x < pos.0 || y < pos.1 {
                    continue;
                }
                let (i, j) = (x - pos.0, y - pos.1);
                let sx = u64::from(rect.x) + u64::from(i);
                let sy = u64::from(rect.y) + u64::from(j);
                if i < rect.w && j < rect.h && sx < u64::from(sw) && sy < u64::from(sh) {
                    let s = src[(sy * u64::from(ss) + sx) as usize];
                    want[(y * ds + x) as usize] = s | 0xff00_0000;
                    written += 1;
                }
            }
        }
        assert_eq!(after, want, "{rect:?} at {pos:?}");
        assert_eq!(count, written);

        let changed: Vec<usize> = (0..after.len())
            .filter(|&i| after[i] != before[i])
            .collect();
        assert_eq!(count as usize, changed.len());

        let mut out = vec![ByteRange::default(); dh as usize + 1];
        let n = touched_ranges(
            (dw, dh, ds),
            pos,
            (sw, sh),
            rect,
            SrcMode::Opaque,
            Some(&map),
            &mut out,
        )
        .unwrap();
        let mut ranged = Vec::new();
        for range in &out[..n] {
            assert!(range.start < range.end);
            assert_eq!((range.start % 4, range.end % 4), (0, 0));
            ranged.extend(range.start / 4..range.end / 4);
        }
        assert_eq!(ranged, changed, "{rect:?} at {pos:?}");
        total = count;
    }
    total
}

/// The rectangle and position are unsigned, so nothing can start left of or
/// above a surface: clipping cuts at the right and bottom of the source and of
/// the destination, and the left and top edges must be exactly where asked.
#[test]
fn clipping_and_padding_write_only_the_clipped_rectangle() {
    let mut r = Rng(0xc11f_0000_0000_0003);
    let src = (7, 5, 11);
    let dst = (9, 8, 14);
    let rect = |x, y, w, h| Rect { x, y, w, h };
    // (rectangle, position, pixels written)
    let cases = [
        // inside: all four edges are the rectangle's own
        (rect(2, 1, 3, 2), (4, 3), 6),
        // cut by the right and bottom of the source
        (rect(4, 3, 10, 10), (1, 1), 6),
        // cut by the right and bottom of the destination
        (rect(0, 0, 7, 5), (6, 6), 6),
        // on the left and top edges of both
        (rect(0, 0, 2, 2), (0, 0), 4),
        // larger than everything
        (rect(0, 0, u32::MAX, u32::MAX), (0, 0), 35),
        (rect(1, 1, u32::MAX, u32::MAX), (8, 7), 1),
        // nothing left
        (rect(7, 0, 3, 3), (0, 0), 0),
        (rect(0, 5, 3, 3), (0, 0), 0),
        (rect(0, 0, 3, 3), (9, 0), 0),
        (rect(0, 0, 3, 3), (0, 8), 0),
        (rect(0, 0, 0, 3), (0, 0), 0),
        (rect(u32::MAX, u32::MAX, 3, 3), (u32::MAX, u32::MAX), 0),
    ];
    for (rect, pos, want) in cases {
        assert_eq!(
            check_geometry(&mut r, src, dst, rect, pos),
            want,
            "{rect:?} at {pos:?}"
        );
    }
}

#[test]
fn random_geometry_agrees_with_count_and_touched_ranges() {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..2000 {
        let (sw, sh) = (1 + r.below(40), 1 + r.below(8));
        let (dw, dh) = (1 + r.below(40), 1 + r.below(8));
        // Padding of zero now and then, so that full rows merge into one range.
        let (ss, ds) = (sw + r.below(4), dw + r.below(4));
        let rect = Rect {
            x: r.below(sw + 2),
            y: r.below(sh + 2),
            w: r.below(sw + 8),
            h: r.below(sh + 8),
        };
        let pos = (r.below(dw + 2), r.below(dh + 2));
        check_geometry(&mut r, (sw, sh, ss), (dw, dh, ds), rect, pos);
    }
}
