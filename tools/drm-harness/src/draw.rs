//! CPU drawing into 32-bit linear buffers (XRGB8888 / ARGB8888).
//!
//! Colours are `0xAARRGGBB`; the formats store them little-endian.

use composition_core::Rect;

/// Opaque colours used by the scenarios.
pub mod colour {
    /// Dark blue.
    pub const BLUE: u32 = 0xFF00_2080;
    /// Red.
    pub const RED: u32 = 0xFFE0_1010;
    /// Green.
    pub const GREEN: u32 = 0xFF10_C010;
    /// White.
    pub const WHITE: u32 = 0xFFFF_FFFF;
    /// Black.
    pub const BLACK: u32 = 0xFF00_0000;
    /// Mid grey.
    pub const GREY: u32 = 0xFF60_6060;
    /// Yellow.
    pub const YELLOW: u32 = 0xFFF0_E000;
    /// Red at half pixel alpha, premultiplied.
    pub const RED_HALF_PREMULTIPLIED: u32 = 0x8070_0808;
}

/// The colours of a scene: one set per palette name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Dark blue.
    pub blue: u32,
    /// Red.
    pub red: u32,
    /// Green.
    pub green: u32,
    /// White.
    pub white: u32,
    /// Black.
    pub black: u32,
    /// Mid grey.
    pub grey: u32,
    /// Yellow.
    pub yellow: u32,
    /// Red at half pixel alpha, premultiplied.
    pub red_half_premultiplied: u32,
}

impl Palette {
    /// The harness's own colours (the `colour` constants).
    pub const HARNESS: Palette = Palette {
        blue: colour::BLUE,
        red: colour::RED,
        green: colour::GREEN,
        white: colour::WHITE,
        black: colour::BLACK,
        grey: colour::GREY,
        yellow: colour::YELLOW,
        red_half_premultiplied: colour::RED_HALF_PREMULTIPLIED,
    };
    /// Colours below full scale that stay apart on a camera that clips.
    pub const CAMERA: Palette = Palette {
        blue: 0xFF00_1860,
        red: 0xFFA0_0808,
        green: 0xFF08_9008,
        white: 0xFF80_8080,
        black: 0xFF00_0000,
        grey: 0xFF38_3838,
        yellow: 0xFFA0_9000,
        red_half_premultiplied: 0x8050_0404,
    };
    /// The valid names, for usage messages.
    pub const NAMES: [&'static str; 2] = ["harness", "camera"];

    /// The palette called `name`.
    pub fn by_name(name: &str) -> Option<Palette> {
        match name {
            "harness" => Some(Palette::HARNESS),
            "camera" => Some(Palette::CAMERA),
            _ => None,
        }
    }
}

impl Default for Palette {
    fn default() -> Self {
        Palette::HARNESS
    }
}

/// Fills `rect` (clipped to the buffer) with `colour`.
pub fn fill(pixels: &mut [u8], pitch: usize, rect: Rect, colour: u32) {
    let width = pitch / 4;
    let height = pixels.len() / pitch.max(1);
    let x0 = rect.x.max(0) as usize;
    let y0 = rect.y.max(0) as usize;
    let x1 = ((rect.x as i64 + rect.width as i64).max(0) as usize).min(width);
    let y1 = ((rect.y as i64 + rect.height as i64).max(0) as usize).min(height);
    if x0 >= x1 {
        return;
    }
    let bytes = colour.to_le_bytes();
    let mut row = Vec::with_capacity((x1 - x0) * 4);
    for _ in x0..x1 {
        row.extend_from_slice(&bytes);
    }
    for y in y0..y1 {
        let at = y * pitch + x0 * 4;
        pixels[at..at + row.len()].copy_from_slice(&row);
    }
}

/// Draws a `thickness`-pixel frame just inside `rect`.
pub fn border(pixels: &mut [u8], pitch: usize, rect: Rect, thickness: u32, colour: u32) {
    let t = thickness.min(rect.width / 2).min(rect.height / 2);
    let (x, y, w, h) = (rect.x, rect.y, rect.width, rect.height);
    fill(pixels, pitch, Rect::new(x, y, w, t), colour);
    fill(
        pixels,
        pitch,
        Rect::new(x, y + (h - t) as i32, w, t),
        colour,
    );
    fill(pixels, pitch, Rect::new(x, y, t, h), colour);
    fill(
        pixels,
        pitch,
        Rect::new(x + (w - t) as i32, y, t, h),
        colour,
    );
}

/// Fills `rect` with a checkerboard of `cell`-pixel squares.
pub fn checker(pixels: &mut [u8], pitch: usize, rect: Rect, cell: u32, a: u32, b: u32) {
    let cell = cell.max(1);
    let mut y = 0;
    while y < rect.height {
        let mut x = 0;
        while x < rect.width {
            let colour = if (x / cell + y / cell) % 2 == 0 { a } else { b };
            fill(
                pixels,
                pitch,
                Rect::new(
                    rect.x + x as i32,
                    rect.y + y as i32,
                    cell.min(rect.width - x),
                    cell.min(rect.height - y),
                ),
                colour,
            );
            x += cell;
        }
        y += cell;
    }
}

/// FNV-1a over the visible bytes of a buffer: `width * 4` bytes of each row.
pub fn checksum(pixels: &[u8], pitch: usize, width: u32, height: u32) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let row = width as usize * 4;
    for y in 0..height as usize {
        let start = y * pitch;
        for byte in &pixels[start..start + row] {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

/// One drawing step. Scenarios describe pictures as lists of steps, so that
/// the same picture can be drawn here or by a producer process (the steps
/// travel over its socket, see `producer.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// [`fill`].
    Fill {
        /// Area.
        rect: Rect,
        /// Colour.
        colour: u32,
    },
    /// [`border`].
    Border {
        /// Outer edge of the frame.
        rect: Rect,
        /// Width of the frame in pixels.
        thickness: u32,
        /// Colour.
        colour: u32,
    },
    /// [`checker`].
    Checker {
        /// Area.
        rect: Rect,
        /// Side of a square in pixels.
        cell: u32,
        /// Colour of the first square.
        a: u32,
        /// Colour of the other squares.
        b: u32,
    },
}

/// Draws `ops` in order.
pub fn apply(pixels: &mut [u8], pitch: usize, ops: &[Op]) {
    for op in ops {
        match *op {
            Op::Fill { rect, colour } => fill(pixels, pitch, rect, colour),
            Op::Border {
                rect,
                thickness,
                colour,
            } => border(pixels, pitch, rect, thickness, colour),
            Op::Checker { rect, cell, a, b } => checker(pixels, pitch, rect, cell, a, b),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn palette_by_name_knows_both_names_and_refuses_others() {
        assert_eq!(Palette::by_name("harness"), Some(Palette::HARNESS));
        assert_eq!(Palette::by_name("camera"), Some(Palette::CAMERA));
        assert_eq!(Palette::by_name("nope"), None);
        assert_eq!(Palette::by_name("Camera"), None);
        assert_eq!(Palette::by_name(""), None);
        assert_eq!(Palette::default(), Palette::HARNESS);
        for name in Palette::NAMES {
            assert!(Palette::by_name(name).is_some(), "{name}");
        }
    }

    #[test]
    fn palette_harness_is_the_old_constants_byte_for_byte() {
        let h = Palette::HARNESS;
        assert_eq!(h.blue, 0xFF00_2080);
        assert_eq!(h.red, 0xFFE0_1010);
        assert_eq!(h.green, 0xFF10_C010);
        assert_eq!(h.white, 0xFFFF_FFFF);
        assert_eq!(h.black, 0xFF00_0000);
        assert_eq!(h.grey, 0xFF60_6060);
        assert_eq!(h.yellow, 0xFFF0_E000);
        assert_eq!(h.red_half_premultiplied, 0x8070_0808);
    }

    #[test]
    fn palette_camera_has_the_contract_values() {
        let c = Palette::CAMERA;
        assert_eq!(c.blue, 0xFF00_1860);
        assert_eq!(c.red, 0xFFA0_0808);
        assert_eq!(c.green, 0xFF08_9008);
        assert_eq!(c.white, 0xFF80_8080);
        assert_eq!(c.black, 0xFF00_0000);
        assert_eq!(c.grey, 0xFF38_3838);
        assert_eq!(c.yellow, 0xFFA0_9000);
        assert_eq!(c.red_half_premultiplied, 0x8050_0404);
    }

    #[test]
    fn palette_fill_draws_the_selected_colours() {
        for p in [Palette::HARNESS, Palette::CAMERA] {
            let mut px = vec![0u8; 4 * 2 * 2];
            apply(
                &mut px,
                8,
                &[Op::Fill {
                    rect: Rect::new(0, 0, 2, 2),
                    colour: p.yellow,
                }],
            );
            assert_eq!(&px[..4], &p.yellow.to_le_bytes());
        }
    }

    use super::*;

    #[test]
    fn apply_draws_steps_in_order() {
        let pitch = 4 * 4;
        let mut pixels = vec![0u8; pitch * 4];
        apply(
            &mut pixels,
            pitch,
            &[
                Op::Fill {
                    rect: Rect::new(0, 0, 4, 4),
                    colour: colour::RED,
                },
                Op::Border {
                    rect: Rect::new(0, 0, 4, 4),
                    thickness: 1,
                    colour: colour::WHITE,
                },
            ],
        );
        let at = |x: usize, y: usize| {
            u32::from_le_bytes(pixels[y * pitch + x * 4..][..4].try_into().unwrap())
        };
        assert_eq!(at(0, 0), colour::WHITE);
        assert_eq!(at(1, 1), colour::RED);
        assert_eq!(at(3, 2), colour::WHITE);
    }

    /// Test buffer: `w`x`h` visible pixels plus `pad` sentinel pixels per row.
    struct Buf {
        pixels: Vec<u8>,
        pitch: usize,
        w: usize,
        h: usize,
    }

    const SENTINEL: u8 = 0xA5;

    impl Buf {
        fn new(w: usize, h: usize, pad: usize) -> Self {
            let pitch = (w + pad) * 4;
            Self {
                pixels: vec![SENTINEL; pitch * h],
                pitch,
                w,
                h,
            }
        }
        fn at(&self, x: usize, y: usize) -> u32 {
            u32::from_le_bytes(
                self.pixels[y * self.pitch + x * 4..][..4]
                    .try_into()
                    .unwrap(),
            )
        }
        fn padding_untouched(&self) -> bool {
            (0..self.h).all(|y| {
                self.pixels[y * self.pitch + self.w * 4..(y + 1) * self.pitch]
                    .iter()
                    .all(|b| *b == SENTINEL)
            })
        }
        fn corners_centre(&self) -> [u32; 5] {
            let (r, b) = (self.w - 1, self.h - 1);
            [
                self.at(0, 0),
                self.at(r, 0),
                self.at(0, b),
                self.at(r, b),
                self.at(self.w / 2, self.h / 2),
            ]
        }
    }

    const ALL: [u32; 8] = [
        colour::BLUE,
        colour::RED,
        colour::GREEN,
        colour::WHITE,
        colour::BLACK,
        colour::GREY,
        colour::YELLOW,
        colour::RED_HALF_PREMULTIPLIED,
    ];

    #[test]
    fn colour_constants_are_pinned() {
        assert_eq!(colour::BLUE, 0xFF00_2080);
        assert_eq!(colour::RED, 0xFFE0_1010);
        assert_eq!(colour::GREEN, 0xFF10_C010);
        assert_eq!(colour::WHITE, 0xFFFF_FFFF);
        assert_eq!(colour::BLACK, 0xFF00_0000);
        assert_eq!(colour::GREY, 0xFF60_6060);
        assert_eq!(colour::YELLOW, 0xFFF0_E000);
        assert_eq!(colour::RED_HALF_PREMULTIPLIED, 0x8070_0808);
    }

    #[test]
    fn fill_byte_order_is_b_g_r_a_for_xrgb_and_argb() {
        // XRGB8888 / ARGB8888 are little-endian words: memory is B, G, R, A/X.
        let mut b = Buf::new(2, 1, 0);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            0x4411_2233,
        );
        assert_eq!(&b.pixels[..4], &[0x33, 0x22, 0x11, 0x44]);
        assert_eq!(&b.pixels[4..8], &[0x33, 0x22, 0x11, 0x44]);
        let mut b = Buf::new(1, 1, 0);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            colour::BLUE,
        );
        assert_eq!(&b.pixels[..4], &[0x80, 0x20, 0x00, 0xFF]);
        let mut b = Buf::new(1, 1, 0);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            colour::RED_HALF_PREMULTIPLIED,
        );
        assert_eq!(&b.pixels[..4], &[0x08, 0x08, 0x70, 0x80]);
    }

    #[test]
    fn fill_every_colour_round_trips() {
        for c in ALL {
            let mut b = Buf::new(3, 3, 0);
            fill(
                &mut b.pixels,
                b.pitch,
                Rect::new(0, 0, b.w as u32, b.h as u32),
                c,
            );
            assert_eq!(b.corners_centre(), [c; 5]);
        }
    }

    #[test]
    fn fill_whole_buffer_with_stride_keeps_padding() {
        let mut b = Buf::new(5, 4, 3);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            colour::GREEN,
        );
        assert_eq!(b.corners_centre(), [colour::GREEN; 5]);
        assert!(b.padding_untouched());
        assert_eq!(b.pitch, 32);
    }

    #[test]
    fn fill_uses_stride_for_row_addressing() {
        let mut b = Buf::new(3, 3, 2);
        fill(&mut b.pixels, b.pitch, Rect::new(0, 2, 3, 1), colour::RED);
        assert_eq!(b.at(0, 1), u32::from_le_bytes([SENTINEL; 4]));
        assert_eq!(b.at(0, 2), colour::RED);
        assert_eq!(b.at(2, 2), colour::RED);
    }

    #[test]
    fn fill_partial_rect_leaves_outside_untouched() {
        let mut b = Buf::new(6, 6, 0);
        fill(&mut b.pixels, b.pitch, Rect::new(2, 1, 3, 2), colour::WHITE);
        let s = u32::from_le_bytes([SENTINEL; 4]);
        for y in 0..6 {
            for x in 0..6 {
                let inside = (2..5).contains(&x) && (1..3).contains(&y);
                assert_eq!(
                    b.at(x, y),
                    if inside { colour::WHITE } else { s },
                    "{x},{y}"
                );
            }
        }
    }

    #[test]
    fn fill_clips_negative_and_oversized_rects() {
        let mut b = Buf::new(4, 4, 0);
        fill(&mut b.pixels, b.pitch, Rect::new(-3, -3, 5, 5), colour::RED);
        assert_eq!(b.at(1, 1), colour::RED);
        assert_ne!(b.at(2, 2), colour::RED);
        assert_ne!(b.at(3, 3), colour::RED);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(2, 2, 100, 100),
            colour::GREEN,
        );
        assert_eq!(b.at(3, 3), colour::GREEN);
        assert_eq!(b.at(2, 2), colour::GREEN);
        // Entirely outside, empty and wholly negative rects change nothing.
        let before = b.pixels.clone();
        fill(&mut b.pixels, b.pitch, Rect::new(4, 0, 2, 2), colour::BLACK);
        fill(&mut b.pixels, b.pitch, Rect::new(0, 4, 2, 2), colour::BLACK);
        fill(&mut b.pixels, b.pitch, Rect::new(0, 0, 0, 3), colour::BLACK);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(-5, 0, 3, 3),
            colour::BLACK,
        );
        assert_eq!(b.pixels, before);
    }

    #[test]
    fn fill_odd_sizes() {
        for (w, h) in [(1, 1), (3, 5), (7, 3), (5, 1), (1, 7), (13, 9)] {
            for pad in [0, 1, 5] {
                let mut b = Buf::new(w, h, pad);
                fill(
                    &mut b.pixels,
                    b.pitch,
                    Rect::new(0, 0, b.w as u32, b.h as u32),
                    colour::YELLOW,
                );
                assert_eq!(b.corners_centre(), [colour::YELLOW; 5], "{w}x{h}+{pad}");
                assert!(b.padding_untouched(), "{w}x{h}+{pad}");
            }
        }
    }

    #[test]
    fn border_colours_edges_and_leaves_centre() {
        let mut b = Buf::new(9, 7, 2);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            colour::BLUE,
        );
        border(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            2,
            colour::WHITE,
        );
        let [tl, tr, bl, br, centre] = b.corners_centre();
        assert_eq!([tl, tr, bl, br], [colour::WHITE; 4]);
        assert_eq!(centre, colour::BLUE);
        for (x, y, c) in [
            (1, 3, colour::WHITE),
            (2, 3, colour::BLUE),
            (7, 3, colour::WHITE),
            (6, 3, colour::BLUE),
            (4, 1, colour::WHITE),
            (4, 2, colour::BLUE),
            (4, 5, colour::WHITE),
            (4, 4, colour::BLUE),
        ] {
            assert_eq!(b.at(x, y), c, "{x},{y}");
        }
        assert!(b.padding_untouched());
    }

    #[test]
    fn border_thickness_is_limited_to_half_the_size() {
        // 5x3 with a huge thickness: t = min(5/2, 3/2) = 1.
        let mut b = Buf::new(5, 3, 0);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            colour::BLACK,
        );
        border(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            50,
            colour::RED,
        );
        assert_eq!(b.at(0, 0), colour::RED);
        assert_eq!(b.at(4, 2), colour::RED);
        assert_eq!(b.at(2, 1), colour::BLACK);
        assert_eq!(b.at(1, 1), colour::BLACK);
    }

    #[test]
    fn border_offset_rect_and_zero_thickness() {
        let mut b = Buf::new(8, 8, 0);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            colour::BLACK,
        );
        border(
            &mut b.pixels,
            b.pitch,
            Rect::new(2, 2, 4, 4),
            1,
            colour::GREEN,
        );
        assert_eq!(b.at(2, 2), colour::GREEN);
        assert_eq!(b.at(5, 5), colour::GREEN);
        assert_eq!(b.at(3, 3), colour::BLACK);
        assert_eq!(b.at(1, 1), colour::BLACK);
        assert_eq!(b.at(6, 6), colour::BLACK);
        let before = b.pixels.clone();
        border(
            &mut b.pixels,
            b.pitch,
            Rect::new(2, 2, 4, 4),
            0,
            colour::WHITE,
        );
        assert_eq!(b.pixels, before);
    }

    #[test]
    fn checker_alternates_cells_starting_with_a() {
        let mut b = Buf::new(8, 8, 3);
        checker(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            2,
            colour::WHITE,
            colour::BLACK,
        );
        assert_eq!(
            [b.at(0, 0), b.at(7, 0), b.at(0, 7), b.at(7, 7)],
            [colour::WHITE, colour::BLACK, colour::BLACK, colour::WHITE]
        );
        assert_eq!(b.at(1, 1), colour::WHITE);
        assert_eq!(b.at(2, 0), colour::BLACK);
        assert_eq!(b.at(0, 2), colour::BLACK);
        assert_eq!(b.at(2, 2), colour::WHITE);
        assert!(b.padding_untouched());
    }

    #[test]
    fn checker_odd_size_partial_cells() {
        let mut b = Buf::new(5, 3, 1);
        checker(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            2,
            colour::RED,
            colour::GREEN,
        );
        let row0: Vec<u32> = (0..5).map(|x| b.at(x, 0)).collect();
        assert_eq!(
            row0,
            [
                colour::RED,
                colour::RED,
                colour::GREEN,
                colour::GREEN,
                colour::RED
            ]
        );
        let row2: Vec<u32> = (0..5).map(|x| b.at(x, 2)).collect();
        assert_eq!(
            row2,
            [
                colour::GREEN,
                colour::GREEN,
                colour::RED,
                colour::RED,
                colour::GREEN
            ]
        );
        assert_eq!(b.at(4, 1), colour::RED);
        assert!(b.padding_untouched());
    }

    #[test]
    fn checker_zero_cell_acts_as_one_pixel_cells() {
        let mut b = Buf::new(3, 3, 0);
        checker(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            0,
            colour::WHITE,
            colour::BLACK,
        );
        assert_eq!(b.at(0, 0), colour::WHITE);
        assert_eq!(b.at(1, 0), colour::BLACK);
        assert_eq!(b.at(0, 1), colour::BLACK);
        assert_eq!(b.at(1, 1), colour::WHITE);
        assert_eq!(b.at(2, 2), colour::WHITE);
    }

    #[test]
    fn checker_in_offset_rect_stays_inside() {
        let mut b = Buf::new(8, 8, 0);
        fill(
            &mut b.pixels,
            b.pitch,
            Rect::new(0, 0, b.w as u32, b.h as u32),
            colour::GREY,
        );
        checker(
            &mut b.pixels,
            b.pitch,
            Rect::new(2, 2, 4, 4),
            2,
            colour::WHITE,
            colour::BLACK,
        );
        assert_eq!(b.at(2, 2), colour::WHITE);
        assert_eq!(b.at(4, 2), colour::BLACK);
        assert_eq!(b.at(5, 5), colour::WHITE);
        assert_eq!(b.at(1, 1), colour::GREY);
        assert_eq!(b.at(6, 6), colour::GREY);
    }

    #[test]
    fn checksum_ignores_padding_and_sees_pixels() {
        let mut a = Buf::new(5, 3, 0);
        let mut p = Buf::new(5, 3, 4);
        for b in [&mut a, &mut p] {
            fill(
                &mut b.pixels,
                b.pitch,
                Rect::new(0, 0, b.w as u32, b.h as u32),
                colour::RED,
            );
            border(
                &mut b.pixels,
                b.pitch,
                Rect::new(0, 0, b.w as u32, b.h as u32),
                1,
                colour::WHITE,
            );
        }
        assert_eq!(
            checksum(&a.pixels, a.pitch, 5, 3),
            checksum(&p.pixels, p.pitch, 5, 3)
        );
        let base = checksum(&p.pixels, p.pitch, 5, 3);
        p.pixels[5 * 4] ^= 0xFF;
        assert_eq!(checksum(&p.pixels, p.pitch, 5, 3), base);
        p.pixels[0] ^= 0x01;
        assert_ne!(checksum(&p.pixels, p.pitch, 5, 3), base);
    }

    #[test]
    fn checksum_empty_is_fnv_offset_basis() {
        assert_eq!(checksum(&[], 0, 0, 0), 0xcbf2_9ce4_8422_2325);
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for _ in 0..4 {
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        assert_eq!(checksum(&[0, 0, 0, 0], 4, 1, 1), h);
    }

    #[test]
    fn apply_with_stride_and_empty_ops() {
        let mut b = Buf::new(5, 5, 3);
        let before = b.pixels.clone();
        apply(&mut b.pixels, b.pitch, &[]);
        assert_eq!(b.pixels, before);
        let full = Rect::new(0, 0, b.w as u32, b.h as u32);
        apply(
            &mut b.pixels,
            b.pitch,
            &[
                Op::Fill {
                    rect: full,
                    colour: colour::BLUE,
                },
                Op::Checker {
                    rect: Rect::new(1, 1, 3, 3),
                    cell: 1,
                    a: colour::YELLOW,
                    b: colour::RED,
                },
            ],
        );
        assert_eq!(b.at(0, 0), colour::BLUE);
        assert_eq!(b.at(1, 1), colour::YELLOW);
        assert_eq!(b.at(2, 1), colour::RED);
        assert_eq!(b.at(4, 4), colour::BLUE);
        assert!(b.padding_untouched());
    }
}
