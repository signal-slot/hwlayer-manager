//! Software blend for backends that implement
//! [`DisplayBackend::blend`](composition_core::DisplayBackend::blend).
//!
//! The crate works on pixels the platform has already mapped, as slices or
//! as [`Memory`] of its own: it knows nothing of buffer ids, mappings or
//! caches. A backend
//!
//! 1. answers `can_blend` with [`supports`],
//! 2. wraps its mappings in an [`Image`] and an [`ImageMut`],
//! 3. calls [`blend`] with the engine's [`BlendOp`].
//!
//! An overlay that is mostly transparent is cheaper with a [`Coverage`] map,
//! kept by the backend per source buffer: runs of transparent pixels are then
//! neither read nor written. [`spans`] gives the pixels a blend will touch,
//! which is what a CPU without coherent caches has to invalidate before and
//! clean after.
//!
//! # Arithmetic
//!
//! With `s`, `a` the source colour and alpha, `d` the target colour and `p`
//! the plane alpha rounded to 8 bits, all taken as fractions of 255, each
//! colour channel becomes
//!
//! | Mode | Result |
//! | --- | --- |
//! | `Opaque` | `p s + (1 - p) d` |
//! | `Premultiplied` | `p s + (1 - p a) d` |
//! | `Coverage` | `p a s + (1 - p a) d` |
//!
//! rounded once to the nearest of the 256 values, and limited to 255 where a
//! premultiplied source is brighter than its alpha allows. The formulas are
//! those of the `pixel blend mode` property of Linux KMS. The target is
//! taken as opaque, as the engine requires of it, and the fourth byte of
//! every pixel written is `0xFF`.
//!
//! # Example
//!
//! ```
//! use composition_blend::{blend, Image, ImageMut};
//! use composition_core::{BlendMode, BlendOp, BufferId, PixelFormat, Rect, Size, ALPHA_OPAQUE};
//!
//! // Half-transparent premultiplied white over black, one pixel.
//! let source = 0x8080_8080_u32.to_le_bytes();
//! let mut target = [0; 4];
//! let one = Size::new(1, 1);
//! let op = BlendOp {
//!     source: BufferId(1),
//!     source_rect: Rect::new(0, 0, 1, 1),
//!     target_rect: Rect::new(0, 0, 1, 1),
//!     alpha: ALPHA_OPAQUE,
//!     blend: BlendMode::Premultiplied,
//! };
//! let written = blend(
//!     &mut ImageMut::new(&mut target, 4, one, PixelFormat::XRGB8888).unwrap(),
//!     &Image::new(&source, 4, one, PixelFormat::ARGB8888).unwrap(),
//!     &op,
//!     None,
//! );
//! assert_eq!(written, Ok(1));
//! assert_eq!(u32::from_le_bytes(target), 0xFF80_8080);
//! ```

#![no_std]
#![forbid(unsafe_code)]

mod coverage;
mod pixel;

pub use coverage::{spans, Coverage, Span, Spans, SEGMENT};

use composition_core::{BlendMode, BlendOp, PixelFormat, Rect, Size};

/// Bytes of a pixel in every supported format.
const BYTES: usize = 4;

/// Why an image or a blend was refused. Nothing was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The pixel format is not one [`supports`] accepts.
    Format,
    /// The rows are longer than the stride, or the memory is shorter than
    /// the image or the map.
    Layout,
    /// The two rectangles differ in size, or one is not inside its image.
    Rect,
}

/// Whether [`blend`] can blend a `source` into a `target` of these formats.
/// Both must be linear.
pub fn supports(target: PixelFormat, source: PixelFormat) -> bool {
    supported(target) && supported(source)
}

fn supported(format: PixelFormat) -> bool {
    matches!(format, PixelFormat::XRGB8888 | PixelFormat::ARGB8888)
}

fn check_layout(len: usize, stride: usize, size: Size, format: PixelFormat) -> Result<(), Error> {
    if !supported(format) {
        return Err(Error::Format);
    }
    let row = (size.width as usize)
        .checked_mul(BYTES)
        .ok_or(Error::Layout)?;
    let needed = match (size.height as usize).checked_sub(1) {
        None => 0,
        Some(above) => above
            .checked_mul(stride)
            .and_then(|start| start.checked_add(row))
            .ok_or(Error::Layout)?,
    };
    if row > stride || needed > len {
        return Err(Error::Layout);
    }
    Ok(())
}

/// Memory that is read by copying bytes out of it.
///
/// A plain slice is one. Memory that others write to at any time, such as a
/// mapped DMA-BUF, cannot soundly be a slice, but can implement this.
pub trait Memory {
    /// Size in bytes.
    fn size(&self) -> usize;

    /// Fills `to` with the bytes from `at` on. Asked only for bytes inside
    /// [`Memory::size`]; it may panic for others.
    fn read(&self, at: usize, to: &mut [u8]);
}

/// [`Memory`] that can also be written.
pub trait MemoryMut: Memory {
    /// Writes `from` to the bytes from `at` on, under the same condition as
    /// [`Memory::read`].
    fn write(&mut self, at: usize, from: &[u8]);
}

impl Memory for [u8] {
    fn size(&self) -> usize {
        self.len()
    }

    #[inline]
    fn read(&self, at: usize, to: &mut [u8]) {
        to.copy_from_slice(&self[at..at + to.len()]);
    }
}

impl MemoryMut for [u8] {
    #[inline]
    fn write(&mut self, at: usize, from: &[u8]) {
        self[at..at + from.len()].copy_from_slice(from);
    }
}

/// Pixels to read.
#[derive(Debug)]
pub struct Image<'a, M: ?Sized = [u8]> {
    memory: &'a M,
    stride: usize,
    size: Size,
    format: PixelFormat,
}

impl<M: ?Sized> Clone for Image<'_, M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M: ?Sized> Copy for Image<'_, M> {}

impl<'a> Image<'a> {
    /// An image of `size` whose rows start every `stride` bytes.
    pub fn new(
        bytes: &'a [u8],
        stride: usize,
        size: Size,
        format: PixelFormat,
    ) -> Result<Self, Error> {
        Self::in_memory(bytes, stride, size, format)
    }
}

impl<'a, M: Memory + ?Sized> Image<'a, M> {
    /// Like [`Image::new`], in any [`Memory`].
    pub fn in_memory(
        memory: &'a M,
        stride: usize,
        size: Size,
        format: PixelFormat,
    ) -> Result<Self, Error> {
        check_layout(memory.size(), stride, size, format)?;
        Ok(Self {
            memory,
            stride,
            size,
            format,
        })
    }

    /// Fills `to` with the pixels from `x`, `y` on, which must be inside the
    /// row.
    fn read(&self, x: u32, y: u32, to: &mut [u8]) {
        self.memory
            .read(y as usize * self.stride + x as usize * BYTES, to);
    }

    fn has_alpha(&self) -> bool {
        self.format == PixelFormat::ARGB8888
    }
}

/// Pixels to blend into.
#[derive(Debug)]
pub struct ImageMut<'a, M: ?Sized = [u8]> {
    memory: &'a mut M,
    stride: usize,
    size: Size,
}

impl<'a> ImageMut<'a> {
    /// An image of `size` whose rows start every `stride` bytes.
    pub fn new(
        bytes: &'a mut [u8],
        stride: usize,
        size: Size,
        format: PixelFormat,
    ) -> Result<Self, Error> {
        Self::in_memory(bytes, stride, size, format)
    }
}

impl<'a, M: MemoryMut + ?Sized> ImageMut<'a, M> {
    /// Like [`ImageMut::new`], in any [`MemoryMut`].
    pub fn in_memory(
        memory: &'a mut M,
        stride: usize,
        size: Size,
        format: PixelFormat,
    ) -> Result<Self, Error> {
        check_layout(memory.size(), stride, size, format)?;
        Ok(Self {
            memory,
            stride,
            size,
        })
    }

    fn read(&self, x: u32, y: u32, to: &mut [u8]) {
        self.memory
            .read(y as usize * self.stride + x as usize * BYTES, to);
    }

    fn write(&mut self, x: u32, y: u32, from: &[u8]) {
        self.memory
            .write(y as usize * self.stride + x as usize * BYTES, from);
    }
}

/// Whether `rect` is inside an image of `size`.
fn inside(rect: &Rect, size: Size) -> bool {
    let fits = |start: i32, length: u32, limit: u32| {
        start >= 0 && i64::from(start) + i64::from(length) <= i64::from(limit)
    };
    fits(rect.x, rect.width, size.width) && fits(rect.y, rect.height, size.height)
}

/// Blends `op.source_rect` of `source` into `op.target_rect` of `target` and
/// returns the number of pixels written.
///
/// `coverage` must describe `source` as it is now and for this blend mode
/// ([`Coverage::update`]). It is not used where every pixel counts: with
/// `Opaque`, and for a source format without alpha.
pub fn blend<T: MemoryMut + ?Sized, S: Memory + ?Sized>(
    target: &mut ImageMut<'_, T>,
    source: &Image<'_, S>,
    op: &BlendOp,
    coverage: Option<&Coverage<'_>>,
) -> Result<u32, Error> {
    if (op.source_rect.width, op.source_rect.height)
        != (op.target_rect.width, op.target_rect.height)
        || !inside(&op.source_rect, source.size)
        || !inside(&op.target_rect, target.size)
    {
        return Err(Error::Rect);
    }
    // Without pixel alpha the three modes are the same.
    let mode = if source.has_alpha() {
        op.blend
    } else {
        BlendMode::Opaque
    };
    let coverage = coverage.filter(|_| mode != BlendMode::Opaque);
    if coverage.is_some_and(|map| map.size() != source.size) {
        return Err(Error::Layout);
    }
    let alpha = pixel::plane_alpha(op.alpha);
    let mut written = 0;
    for span in spans(op, coverage) {
        pixel::blend_span(target, source, &span, mode, alpha);
        written += span.width;
    }
    Ok(written)
}
