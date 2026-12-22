//! The arithmetic of one row.

use composition_core::BlendMode;

use crate::{Image, ImageMut, Memory, MemoryMut, Span, BYTES};

const OPAQUE: u32 = 255;
/// Two colour channels of a pixel, each with room above it for a product.
const PAIR: u32 = 0x00FF_00FF;
const FOURTH_BYTE: u32 = 0xFF00_0000;

/// A 16-bit plane alpha as the nearest 8-bit one.
pub(crate) fn plane_alpha(alpha: u16) -> u32 {
    (u32::from(alpha) + 128) / 257
}

/// Pixels copied at a time by [`blend_span`].
const BLOCK: usize = 64;

/// Blends the pixels of `span`, which must be inside both images.
///
/// Display buffers are often mapped without a cache, where every load goes
/// to memory on its own. So the pixels are copied in blocks to the stack,
/// blended there and copied back: the copies use the widest loads there are.
pub(crate) fn blend_span<T: MemoryMut + ?Sized, S: Memory + ?Sized>(
    target: &mut ImageMut<'_, T>,
    source: &Image<'_, S>,
    span: &Span,
    mode: BlendMode,
    plane: u32,
) {
    let mut from = [0; BLOCK * BYTES];
    let mut to = [0; BLOCK * BYTES];
    // An opaque copy does not depend on what is beneath.
    let reads_target = (mode, plane) != (BlendMode::Opaque, OPAQUE);
    for done in (0..span.width).step_by(BLOCK) {
        let bytes = BLOCK.min((span.width - done) as usize) * BYTES;
        let (from, to) = (&mut from[..bytes], &mut to[..bytes]);
        source.read(span.source_x + done, span.source_y, from);
        let (x, y) = (span.target_x + done, span.target_y);
        if reads_target {
            target.read(x, y, to);
        }
        blend_block(to, from, mode, plane);
        target.write(x, y, to);
    }
}

fn blend_block(target: &mut [u8], source: &[u8], mode: BlendMode, plane: u32) {
    match (mode, plane) {
        (_, 0) => {
            // Only the fourth byte changes.
            each(target, source, |_, d| d | FOURTH_BYTE);
        }
        (BlendMode::Opaque, OPAQUE) => each(target, source, |s, _| s | FOURTH_BYTE),
        (BlendMode::Premultiplied, OPAQUE) => each(target, source, premultiplied),
        (BlendMode::Opaque, _) => each(target, source, |s, d| {
            channels(s, d, |s, d| s * plane + d * (OPAQUE - plane), 1)
        }),
        (BlendMode::Premultiplied, _) => each(target, source, |s, d| {
            let keep = OPAQUE * OPAQUE - plane * (s >> 24);
            channels(s, d, |s, d| s * plane * OPAQUE + d * keep, OPAQUE)
        }),
        (BlendMode::Coverage, _) => each(target, source, |s, d| {
            let take = plane * (s >> 24);
            let keep = OPAQUE * OPAQUE - take;
            channels(s, d, |s, d| s * take + d * keep, OPAQUE)
        }),
    }
}

/// Replaces each target pixel `d` with `mix(s, d)`.
#[inline(always)]
fn each(target: &mut [u8], source: &[u8], mix: impl Fn(u32, u32) -> u32) {
    for (to, from) in target
        .chunks_exact_mut(BYTES)
        .zip(source.chunks_exact(BYTES))
    {
        let s = u32::from_le_bytes([from[0], from[1], from[2], from[3]]);
        let d = u32::from_le_bytes([to[0], to[1], to[2], to[3]]);
        to.copy_from_slice(&mix(s, d).to_le_bytes());
    }
}

/// The usual case, two channels at a time: `s + (1 - a) d`.
#[inline(always)]
fn premultiplied(s: u32, d: u32) -> u32 {
    let rest = OPAQUE - (s >> 24);
    let low = add_saturating(s & PAIR, scale(d & PAIR, rest));
    let high = add_saturating((s >> 8) & PAIR, scale((d >> 8) & PAIR, rest));
    low | high << 8 | FOURTH_BYTE
}

/// `pair * factor / 255` for both channels, rounded to nearest. Exact: the
/// largest product is 255 * 255, for which the two additions still fit in 16
/// bits.
#[inline(always)]
fn scale(pair: u32, factor: u32) -> u32 {
    let product = pair * factor + 0x0080_0080;
    ((product + ((product >> 8) & PAIR)) >> 8) & PAIR
}

#[inline(always)]
fn add_saturating(a: u32, b: u32) -> u32 {
    let sum = a + b;
    let carry = sum & 0x0100_0100;
    (sum | (carry - (carry >> 8))) & PAIR
}

/// Applies `mix`, whose result is a colour times 255 times `scale`, to the
/// three colour channels, rounds to nearest and limits to 255.
#[inline(always)]
fn channels(s: u32, d: u32, mix: impl Fn(u32, u32) -> u32, scale: u32) -> u32 {
    let unit = OPAQUE * scale;
    let channel = |shift: u32| {
        let value = mix((s >> shift) & 0xFF, (d >> shift) & 0xFF);
        ((value + unit / 2) / unit).min(OPAQUE) << shift
    };
    channel(0) | channel(8) | channel(16) | FOURTH_BYTE
}
