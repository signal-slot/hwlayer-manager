//! Pins [`copy_opaque`] to [`blend`] with an opaque source at full plane alpha:
//! the same destination words, padding included, the same count and the same
//! errors (`docs/drm-blender-shadow-options.md` section 8, option C).
#![allow(missing_docs)]
use composition_blend::*;

const FORMATS: [DstFormat; 2] = [DstFormat::Xrgb8888, DstFormat::Argb8888];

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

/// `(width, height, stride)` and the length of the slice in words.
type Shape = (u32, u32, u32, usize);

/// A shape whose slice is exactly as long as its rows with padding.
fn full(width: u32, height: u32, stride: u32) -> Shape {
    (width, height, stride, (stride * height) as usize)
}

/// Runs both functions on the same random buffers, compares the results and
/// the whole destinations, and returns the common result.
fn check(
    r: &mut Rng,
    (sw, sh, ss, slen): Shape,
    (dw, dh, ds, dlen): Shape,
    rect: Rect,
    pos: (u32, u32),
) -> Result<u32, Error> {
    // Random words throughout: any source alpha byte, and padding that differs
    // between pixels so that a read or write beside the rectangle shows.
    let src: Vec<u32> = (0..slen).map(|_| r.word()).collect();
    let before: Vec<u32> = (0..dlen).map(|_| r.word()).collect();
    let source = Surface {
        pixels: &src,
        width: sw,
        height: sh,
        stride: ss,
    };

    let mut got = before.clone();
    let result = copy_opaque(
        &mut SurfaceMut {
            pixels: &mut got,
            width: dw,
            height: dh,
            stride: ds,
        },
        pos,
        &source,
        rect,
    );

    for dst_format in FORMATS {
        let mut want = before.clone();
        let blended = blend(
            &mut SurfaceMut {
                pixels: &mut want,
                width: dw,
                height: dh,
                stride: ds,
            },
            pos,
            &source,
            rect,
            &Params {
                dst_format,
                mode: SrcMode::Opaque,
                plane_alpha: u16::MAX,
            },
            None,
        );
        let case = format!(
            "{dst_format:?} src {:?} dst {:?} {rect:?} at {pos:?}",
            (sw, sh, ss, slen),
            (dw, dh, ds, dlen)
        );
        assert_eq!(result, blended, "{case}");
        assert_eq!(got, want, "{case}");
    }
    if result.is_err() {
        assert_eq!(got, before);
    }
    result
}

#[test]
fn clipping_cases_match_blend() {
    let mut r = Rng(0xc11f_0000_0000_0003);
    let src = full(7, 5, 11);
    let dst = full(9, 8, 14);
    let rect = |x, y, w, h| Rect { x, y, w, h };
    // (rectangle, position, pixels written)
    let cases = [
        // inside
        (rect(2, 1, 3, 2), (4, 3), 6),
        // partly outside the source, the destination, both
        (rect(4, 3, 10, 10), (1, 1), 6),
        (rect(0, 0, 7, 5), (6, 6), 6),
        (rect(0, 0, u32::MAX, u32::MAX), (0, 0), 35),
        (rect(1, 1, u32::MAX, u32::MAX), (8, 7), 1),
        // wholly outside
        (rect(7, 0, 3, 3), (0, 0), 0),
        (rect(0, 5, 3, 3), (0, 0), 0),
        (rect(0, 0, 3, 3), (9, 0), 0),
        (rect(0, 0, 3, 3), (0, 8), 0),
        (rect(u32::MAX, u32::MAX, 3, 3), (u32::MAX, u32::MAX), 0),
        // empty
        (rect(0, 0, 0, 3), (0, 0), 0),
        (rect(0, 0, 3, 0), (0, 0), 0),
    ];
    for (rect, pos, want) in cases {
        assert_eq!(
            check(&mut r, src, dst, rect, pos),
            Ok(want),
            "{rect:?} at {pos:?}"
        );
    }
}

#[test]
fn empty_surfaces_write_nothing() {
    let mut r = Rng(0x5eed_0000_0000_0004);
    let some = full(4, 3, 4);
    let rect = Rect {
        x: 0,
        y: 0,
        w: 4,
        h: 3,
    };
    for empty in [(0, 3, 0, 0), (4, 0, 0, 0), (0, 0, 0, 0)] {
        assert_eq!(check(&mut r, empty, some, rect, (0, 0)), Ok(0));
        assert_eq!(check(&mut r, some, empty, rect, (0, 0)), Ok(0));
    }
}

#[test]
fn short_buffers_and_bad_strides_give_the_errors_of_blend() {
    let mut r = Rng(0xbad5_0000_0000_0005);
    let good = full(5, 4, 7);
    // The last row needs no padding: 3 * 7 + 5 words are enough.
    let tight = (5, 4, 7, 26);
    let bad = [
        (5, 4, 7, 25),
        (5, 4, 7, 0),
        (5, 4, 4, 28),
        (5, 4, 0, 28),
        (5, u32::MAX, u32::MAX, 28),
    ];
    // The surfaces are validated even when nothing would be written.
    for rect in [(0, 0, 5, 4), (9, 9, 1, 1), (0, 0, 0, 0)] {
        let rect = Rect {
            x: rect.0,
            y: rect.1,
            w: rect.2,
            h: rect.3,
        };
        assert!(check(&mut r, tight, tight, rect, (0, 0)).is_ok());
        for b in bad {
            for (src, dst) in [(b, good), (good, b), (b, b)] {
                assert_eq!(
                    check(&mut r, src, dst, rect, (0, 0)),
                    Err(Error::BadSurface)
                );
            }
        }
    }
}

#[test]
fn random_geometry_matches_blend() {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..4000 {
        let (sw, sh) = (1 + r.below(40), 1 + r.below(8));
        let (dw, dh) = (1 + r.below(40), 1 + r.below(8));
        let (ss, ds) = (sw + r.below(4), dw + r.below(4));
        let rect = Rect {
            x: r.below(sw + 2),
            y: r.below(sh + 2),
            w: r.below(sw + 8),
            h: r.below(sh + 8),
        };
        let pos = (r.below(dw + 2), r.below(dh + 2));
        check(&mut r, full(sw, sh, ss), full(dw, dh, ds), rect, pos).unwrap();
    }
}
