//! The blend against a floating-point reference, and the coverage map
//! against a blend without one.

use composition_blend::{blend, spans, supports, Coverage, Error, Image, ImageMut, Span, SEGMENT};
use composition_core::{BlendMode, BlendOp, BufferId, PixelFormat, Rect, Size, ALPHA_OPAQUE};

const MODES: [BlendMode; 3] = [
    BlendMode::Opaque,
    BlendMode::Premultiplied,
    BlendMode::Coverage,
];

/// A small generator (xorshift), so that failures repeat.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }

    fn below(&mut self, limit: u32) -> u32 {
        self.next() % limit
    }
}

fn bytes(pixels: &[u32]) -> Vec<u8> {
    pixels.iter().flat_map(|p| p.to_le_bytes()).collect()
}

fn pixels(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect()
}

fn op(source_rect: Rect, target_rect: Rect, alpha: u16, blend: BlendMode) -> BlendOp {
    BlendOp {
        source: BufferId(1),
        source_rect,
        target_rect,
        alpha,
        blend,
    }
}

/// The documented formula for one pixel, in floating point.
fn reference(s: u32, d: u32, mode: BlendMode, has_alpha: bool, alpha: u16) -> u32 {
    let plane = (f64::from(alpha) / 257.0).round() / 255.0;
    let pixel = if has_alpha {
        f64::from(s >> 24) / 255.0
    } else {
        1.0
    };
    let mut out = 0xFF00_0000;
    for shift in [0, 8, 16] {
        let s = f64::from(s >> shift & 0xFF);
        let d = f64::from(d >> shift & 0xFF);
        let value = match mode {
            BlendMode::Opaque => plane * s + (1.0 - plane) * d,
            BlendMode::Premultiplied => plane * s + (1.0 - plane * pixel) * d,
            BlendMode::Coverage => plane * pixel * s + (1.0 - plane * pixel) * d,
        };
        // The exact value is a fraction with an odd denominator (255 or
        // 255 * 255), so it is never half way; the small term only undoes
        // the error of floating point.
        out |= ((value + 0.5 + 1e-9).floor().min(255.0) as u32) << shift;
    }
    out
}

/// Blends one row of pixels.
fn row(s: &[u32], d: &[u32], mode: BlendMode, source: PixelFormat, alpha: u16) -> Vec<u32> {
    let size = Size::new(s.len() as u32, 1);
    let rect = Rect::new(0, 0, size.width, 1);
    let from = bytes(s);
    let mut to = bytes(d);
    let stride = to.len();
    let written = blend(
        &mut ImageMut::new(&mut to, stride, size, PixelFormat::XRGB8888).unwrap(),
        &Image::new(&from, stride, size, source).unwrap(),
        &op(rect, rect, alpha, mode),
        None,
    );
    assert_eq!(written, Ok(size.width));
    pixels(&to)
}

fn check(s: &[u32], d: &[u32], mode: BlendMode, source: PixelFormat, alpha: u16) {
    let got = row(s, d, mode, source, alpha);
    for ((s, d), got) in s.iter().zip(d).zip(got) {
        let want = reference(*s, *d, mode, source == PixelFormat::ARGB8888, alpha);
        assert_eq!(
            got, want,
            "{s:#010x} over {d:#010x}, {mode:?}, {source:?}, alpha {alpha:#x}: \
             got {got:#010x}, want {want:#010x}"
        );
    }
}

/// Every alpha with every target value, and the source values where rounding
/// and saturation can go wrong. The three channels differ, so that one
/// leaking into another shows.
#[test]
fn every_alpha_and_target_value_matches_the_reference() {
    for mode in MODES {
        for alpha in [ALPHA_OPAQUE, 0x8080, 0x0101] {
            for a in 0..=255_u32 {
                let mut s = Vec::new();
                let mut d = Vec::new();
                for value in 0..=255_u32 {
                    for colour in [0, a / 2, a, 255] {
                        s.push(a << 24 | colour << 16 | (255 - colour) << 8 | (colour / 3));
                        d.push(value << 24 | (255 - value) << 16 | value << 8 | (value / 2));
                    }
                }
                check(&s, &d, mode, PixelFormat::ARGB8888, alpha);
            }
        }
    }
}

#[test]
fn random_pixels_match_the_reference() {
    let mut random = Random(0x1234_5678_9ABC_DEF1);
    for round in 0..2000 {
        // Lengths up to several of the blocks the blend copies, and between.
        let length = 1 + round % 200;
        let s: Vec<u32> = (0..length).map(|_| random.next()).collect();
        let d: Vec<u32> = (0..length).map(|_| random.next()).collect();
        let mode = MODES[random.below(3) as usize];
        let format = [PixelFormat::XRGB8888, PixelFormat::ARGB8888][random.below(2) as usize];
        let alpha = match random.below(4) {
            0 => 0,
            1 => ALPHA_OPAQUE,
            _ => random.next() as u16,
        };
        check(&s, &d, mode, format, alpha);
    }
}

/// A picture with transparent areas, some transparent pixels with colour.
fn sparse(random: &mut Random, size: Size) -> Vec<u32> {
    let mut picture = vec![0; (size.width * size.height) as usize];
    for _ in 0..random.below(12) {
        let at = random.below(picture.len() as u32) as usize;
        let end = (at + random.below(50) as usize).min(picture.len());
        for pixel in &mut picture[at..end] {
            *pixel = match random.below(3) {
                0 => random.next() & 0x00FF_FFFF,
                _ => random.next(),
            };
        }
    }
    picture
}

fn below_rect(random: &mut Random, size: Size) -> Rect {
    let width = 1 + random.below(size.width);
    let height = 1 + random.below(size.height);
    Rect::new(
        random.below(size.width - width + 1) as i32,
        random.below(size.height - height + 1) as i32,
        width,
        height,
    )
}

#[test]
fn a_coverage_map_changes_the_work_and_not_the_picture() {
    let mut random = Random(0xFEED_5EED_0000_0001);
    let mut skipped = 0;
    for round in 0..600 {
        let size = Size::new(1 + random.below(1200), 1 + random.below(5));
        let mode = MODES[1 + round % 2];
        let mut words = vec![0; Coverage::words(size).unwrap()];
        let mut map = Coverage::new(&mut words, size).unwrap();
        let mut source = sparse(&mut random, size);
        let stride = size.width as usize * 4;
        let all = Rect::new(0, 0, size.width, size.height);
        let from = bytes(&source);
        let image = Image::new(&from, stride, size, PixelFormat::ARGB8888).unwrap();
        map.update(&image, mode, all).unwrap();

        // The producer changes a rectangle and reports it.
        let damage = below_rect(&mut random, size);
        let fresh = sparse(&mut random, size);
        for y in damage.y as u32..damage.y as u32 + damage.height {
            for x in damage.x as u32..damage.x as u32 + damage.width {
                let at = (y * size.width + x) as usize;
                source[at] = fresh[at];
            }
        }
        let from = bytes(&source);
        let image = Image::new(&from, stride, size, PixelFormat::ARGB8888).unwrap();
        map.update(&image, mode, damage).unwrap();

        // Into a larger target, whose rows have padding.
        let target_size = Size::new(size.width + 7, size.height + 3);
        let target_stride = target_size.width as usize * 4 + 12;
        let before: Vec<u8> = (0..target_stride * target_size.height as usize)
            .map(|_| random.next() as u8)
            .collect();
        let source_rect = below_rect(&mut random, size);
        let target_rect = Rect::new(
            random.below(target_size.width - source_rect.width + 1) as i32,
            random.below(target_size.height - source_rect.height + 1) as i32,
            source_rect.width,
            source_rect.height,
        );
        let op = op(source_rect, target_rect, ALPHA_OPAQUE, mode);
        let run = |map: Option<&Coverage<'_>>| {
            let mut to = before.clone();
            let mut target =
                ImageMut::new(&mut to, target_stride, target_size, PixelFormat::XRGB8888).unwrap();
            let written = blend(&mut target, &image, &op, map).unwrap();
            (to, written)
        };
        let (plain, every) = run(None);
        let (mapped, some) = run(Some(&map));
        assert_eq!(every, source_rect.width * source_rect.height);
        assert_eq!(some, spans(&op, Some(&map)).map(|s| s.width).sum::<u32>());
        skipped += every - some;

        for (at, (plain, mapped)) in plain.iter().zip(&mapped).enumerate() {
            let (x, y) = ((at % target_stride / 4) as i32, (at / target_stride) as i32);
            let inside = (target_rect.x..target_rect.x + target_rect.width as i32).contains(&x)
                && (target_rect.y..target_rect.y + target_rect.height as i32).contains(&y);
            if !inside {
                assert_eq!(*plain, before[at], "wrote outside the rectangle");
                assert_eq!(*mapped, before[at], "wrote outside the rectangle");
            } else if at % 4 != 3 {
                // The fourth byte of a pixel that was skipped keeps its value.
                assert_eq!(plain, mapped, "round {round}, byte {at}");
            }
        }
    }
    assert!(skipped > 0, "the maps skipped nothing");
}

#[test]
fn spans_join_covered_segments_and_stay_in_the_rectangle() {
    let size = Size::new(SEGMENT * 5, 2);
    let mut picture = vec![0_u32; (size.width * size.height) as usize];
    // Row 0: segments 1 and 2 and segment 4. Row 1: nothing.
    for x in [SEGMENT, SEGMENT * 3 - 1, SEGMENT * 5 - 1] {
        picture[x as usize] = 0xFF00_0000;
    }
    let from = bytes(&picture);
    let stride = size.width as usize * 4;
    let image = Image::new(&from, stride, size, PixelFormat::ARGB8888).unwrap();
    let mut words = vec![0; Coverage::words(size).unwrap()];
    let mut map = Coverage::new(&mut words, size).unwrap();
    let whole = Rect::new(0, 0, size.width, size.height);
    let everything = op(whole, whole, ALPHA_OPAQUE, BlendMode::Premultiplied);
    assert_eq!(
        spans(&everything, Some(&map)).count(),
        2,
        "a new map covers all"
    );
    // Damage may reach beyond the image.
    map.update(
        &image,
        BlendMode::Premultiplied,
        Rect::new(-9, -9, 4096, 4096),
    )
    .unwrap();

    let part = Rect::new(SEGMENT as i32 + 5, 0, SEGMENT * 3, 2);
    let at = Rect::new(3, 7, part.width, part.height);
    let op = op(part, at, ALPHA_OPAQUE, BlendMode::Premultiplied);
    let span = |source_x: u32, width| Span {
        source_x,
        source_y: 0,
        target_x: 3 + source_x - part.x as u32,
        target_y: 7,
        width,
    };
    assert_eq!(
        spans(&op, Some(&map)).collect::<Vec<_>>(),
        [span(SEGMENT + 5, SEGMENT * 2 - 5), span(SEGMENT * 4, 5)]
    );
}

#[test]
fn a_transparent_pixel_with_colour_counts_only_when_premultiplied() {
    let size = Size::new(1, 1);
    let from = 0x00FF_FFFF_u32.to_le_bytes();
    let image = Image::new(&from, 4, size, PixelFormat::ARGB8888).unwrap();
    let one = Rect::new(0, 0, 1, 1);
    for (mode, count) in [(BlendMode::Premultiplied, 1), (BlendMode::Coverage, 0)] {
        let mut words = [0];
        let mut map = Coverage::new(&mut words, size).unwrap();
        map.update(&image, mode, one).unwrap();
        let op = op(one, one, ALPHA_OPAQUE, mode);
        assert_eq!(spans(&op, Some(&map)).count(), count, "{mode:?}");
    }
}

#[test]
fn what_does_not_fit_is_refused() {
    let size = Size::new(4, 2);
    let xrgb = PixelFormat::XRGB8888;
    let from = [0; 32];
    // The last row needs no padding.
    assert!(Image::new(&from[..28 + 4], 16, size, xrgb).is_ok());
    assert!(Image::new(&[0; 36], 20, size, xrgb).is_ok());
    assert_eq!(
        Image::new(&[0; 35], 20, size, xrgb).unwrap_err(),
        Error::Layout
    );
    assert_eq!(
        Image::new(&from, 15, size, xrgb).unwrap_err(),
        Error::Layout
    );
    assert_eq!(
        Image::new(&from, 16, size, PixelFormat::RGB565).unwrap_err(),
        Error::Format
    );
    let huge = Size::new(u32::MAX, u32::MAX);
    assert_eq!(
        Image::new(&from, usize::MAX, huge, xrgb).unwrap_err(),
        Error::Layout
    );
    assert!(supports(xrgb, PixelFormat::ARGB8888));
    assert!(!supports(PixelFormat::RGB565, PixelFormat::ARGB8888));
    assert!(!supports(xrgb, PixelFormat::RGB565));

    let image = Image::new(&from, 16, size, PixelFormat::ARGB8888).unwrap();
    let mut to = [7; 32];
    let mut target = ImageMut::new(&mut to, 16, size, xrgb).unwrap();
    let whole = Rect::new(0, 0, 4, 2);
    for (source_rect, target_rect) in [
        (whole, Rect::new(0, 0, 4, 1)),
        (whole, Rect::new(1, 0, 4, 2)),
        (whole, Rect::new(0, -1, 4, 2)),
        (Rect::new(-1, 0, 4, 2), whole),
        (Rect::new(i32::MAX, 0, 4, 2), whole),
    ] {
        let op = op(source_rect, target_rect, ALPHA_OPAQUE, BlendMode::Opaque);
        assert_eq!(blend(&mut target, &image, &op, None), Err(Error::Rect));
    }
    // A map of some other source.
    let other = Size::new(4, 3);
    let mut words = [0; 3];
    assert_eq!(
        Coverage::new(&mut words[..2], other).unwrap_err(),
        Error::Layout
    );
    let map = Coverage::new(&mut words, other).unwrap();
    let op = op(whole, whole, ALPHA_OPAQUE, BlendMode::Premultiplied);
    assert_eq!(
        blend(&mut target, &image, &op, Some(&map)),
        Err(Error::Layout)
    );
    assert_eq!(to, [7; 32], "a refused blend wrote");
}
