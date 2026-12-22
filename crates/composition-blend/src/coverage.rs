//! Which parts of a source are not transparent, and the runs of pixels a
//! blend visits.

use composition_core::{BlendMode, BlendOp, Rect, Size};

use crate::{Error, Image, BYTES};

/// Pixels of a row one bit of a [`Coverage`] map stands for.
pub const SEGMENT: u32 = 32;

/// One bit per [`SEGMENT`] pixels of each row of a source image: clear only
/// if blending those pixels changes nothing.
///
/// The memory is the caller's, [`Coverage::words`] of it. A new map has every
/// bit set, which is always correct; [`Coverage::update`] then clears what it
/// finds transparent.
#[derive(Debug)]
pub struct Coverage<'a> {
    words: &'a mut [u32],
    size: Size,
}

/// Words one row of a map takes.
fn words_per_row(size: Size) -> usize {
    size.width.div_ceil(SEGMENT).div_ceil(u32::BITS) as usize
}

impl<'a> Coverage<'a> {
    /// Number of words a map of a source of `size` needs, or `None` if that
    /// is more than the platform can address.
    pub fn words(size: Size) -> Option<usize> {
        words_per_row(size).checked_mul(size.height as usize)
    }

    /// A map of a source of `size` with every segment covered.
    pub fn new(words: &'a mut [u32], size: Size) -> Result<Self, Error> {
        let map = Self::from_words(words, size)?;
        map.words.fill(u32::MAX);
        Ok(map)
    }

    /// The map that an earlier `Coverage` of the same size left in `words`.
    pub fn from_words(words: &'a mut [u32], size: Size) -> Result<Self, Error> {
        let needed = Self::words(size).ok_or(Error::Layout)?;
        let words = words.get_mut(..needed).ok_or(Error::Layout)?;
        Ok(Self { words, size })
    }

    pub(crate) fn size(&self) -> Size {
        self.size
    }

    /// Brings the map up to date after `source` changed inside `damage`, for
    /// blends with `mode`. The part of `damage` outside the image is ignored.
    ///
    /// The mode matters because a pixel with alpha 0 still adds its colour
    /// when premultiplied, but not with `Coverage`. A map used with another
    /// mode has to be updated entirely first.
    pub fn update(
        &mut self,
        source: &Image<'_>,
        mode: BlendMode,
        damage: Rect,
    ) -> Result<(), Error> {
        if source.size != self.size {
            return Err(Error::Layout);
        }
        let range = |start: i32, length: u32, limit: u32| {
            let end = (i64::from(start) + i64::from(length)).clamp(0, i64::from(limit));
            (i64::from(start).clamp(0, end) as u32, end as u32)
        };
        let (left, right) = range(damage.x, damage.width, self.size.width);
        let (top, bottom) = range(damage.y, damage.height, self.size.height);
        if left == right {
            return Ok(());
        }
        // Little-endian: the last byte of a pixel is its alpha.
        let visible = |pixel: &[u8]| match mode {
            _ if !source.has_alpha() => true,
            BlendMode::Opaque => true,
            BlendMode::Premultiplied => pixel != [0; BYTES],
            BlendMode::Coverage => pixel[3] != 0,
        };
        // Scanned in a copy, for sources mapped without a cache.
        let mut copy = [0; SEGMENT as usize * BYTES];
        for y in top..bottom {
            // A segment is scanned as a whole even if only part of it is
            // damaged: its bit speaks for all its pixels.
            for segment in left / SEGMENT..right.div_ceil(SEGMENT) {
                let x = segment * SEGMENT;
                let width = SEGMENT.min(self.size.width - x);
                let pixels = source.row(x, y, width);
                let copy = &mut copy[..pixels.len()];
                copy.copy_from_slice(pixels);
                let covered = copy.chunks_exact(BYTES).any(visible);
                let word = &mut self.words
                    [y as usize * words_per_row(self.size) + (segment / u32::BITS) as usize];
                let bit = 1 << (segment % u32::BITS);
                if covered {
                    *word |= bit;
                } else {
                    *word &= !bit;
                }
            }
        }
        Ok(())
    }

    /// Whether the segment holding the pixel at `x`, `y` is covered.
    fn covers(&self, x: u32, y: u32) -> bool {
        let segment = x / SEGMENT;
        let word =
            self.words[y as usize * words_per_row(self.size) + (segment / u32::BITS) as usize];
        word >> (segment % u32::BITS) & 1 != 0
    }
}

/// A run of pixels of one row that a blend reads in the source and reads and
/// writes in the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// First pixel in the source.
    pub source_x: u32,
    /// Row in the source.
    pub source_y: u32,
    /// First pixel in the target.
    pub target_x: u32,
    /// Row in the target.
    pub target_y: u32,
    /// Number of pixels, not 0.
    pub width: u32,
}

/// Iterator over the [`Span`]s of a blend, by row and then left to right; see
/// [`spans`].
#[derive(Debug)]
pub struct Spans<'a> {
    coverage: Option<&'a Coverage<'a>>,
    source: Rect,
    target: Rect,
    /// Next pixel to look at, relative to the rectangles.
    x: u32,
    y: u32,
}

/// The runs of pixels [`blend`](crate::blend) visits for `op` with the same
/// `coverage`: whole rows without a map, else joined covered segments.
///
/// Pass `None` for a blend that does not use the map (`Opaque`, or a source
/// format without alpha). The rectangles must be inside their images, and
/// the map must be the source's, as `blend` checks.
pub fn spans<'a>(op: &BlendOp, coverage: Option<&'a Coverage<'a>>) -> Spans<'a> {
    Spans {
        coverage,
        source: op.source_rect,
        target: op.target_rect,
        x: 0,
        y: 0,
    }
}

impl Spans<'_> {
    /// First position from `x` in the current row, at a segment boundary or
    /// `x` itself, whose coverage is `wanted`; the row's width if none.
    fn seek(&self, mut x: u32, wanted: bool) -> u32 {
        let width = self.source.width;
        let Some(map) = self.coverage else {
            return if wanted { x } else { width };
        };
        let left = self.source.x as u32;
        let row = self.source.y as u32 + self.y;
        while x < width && map.covers(left + x, row) != wanted {
            x += SEGMENT - (left + x) % SEGMENT;
        }
        x.min(width)
    }
}

impl Iterator for Spans<'_> {
    type Item = Span;

    fn next(&mut self) -> Option<Span> {
        while self.y < self.source.height {
            let start = self.seek(self.x, true);
            if start < self.source.width {
                let end = self.seek(start, false);
                self.x = end;
                return Some(Span {
                    source_x: self.source.x as u32 + start,
                    source_y: self.source.y as u32 + self.y,
                    target_x: self.target.x as u32 + start,
                    target_y: self.target.y as u32 + self.y,
                    width: end - start,
                });
            }
            self.x = 0;
            self.y += 1;
        }
        None
    }
}
