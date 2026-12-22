//! Blending between dumb buffers with the CPU, for frames with more layers
//! than planes ([`composition_core::precompose`]).
//!
//! Only dumb buffers are blended: mapping an imported DMA-BUF takes an
//! `mmap` of its own, which this crate, free of `unsafe`, cannot do.

use std::cell::Cell;
use std::io;

use composition_blend::{blend, supports, Coverage, Image, ImageMut};
use composition_core::{BlendError, BlendMode, BlendOp, PixelFormat, Rect, Size};
use drm::buffer::Buffer;
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::Device as _;

use crate::Card;

/// Redrawn parts remembered per buffer. With more of them the map is dropped,
/// so that a buffer drawn often and never blended does not collect them.
const MAX_DAMAGE: usize = 16;

/// A dumb buffer and what is known of its transparent parts.
#[derive(Debug)]
pub(crate) struct Dumb {
    pub(crate) buffer: DumbBuffer,
    /// The words of its coverage map and the mode they were made for, since
    /// the last change of the content outside `damage`.
    coverage: Option<(BlendMode, Vec<u32>)>,
    /// The parts drawn again since the map was made.
    damage: Vec<Rect>,
    /// A descriptor of the memory was handed out: the content can change
    /// without the backend knowing, so no map is kept.
    exported: Cell<bool>,
}

impl Dumb {
    pub(crate) fn new(buffer: DumbBuffer) -> Self {
        Self {
            buffer,
            coverage: None,
            damage: Vec::new(),
            exported: Cell::new(false),
        }
    }

    /// The content is about to change anywhere.
    pub(crate) fn changes(&mut self) {
        self.coverage = None;
        self.damage.clear();
    }

    /// The content is about to change inside `damage` only.
    pub(crate) fn changes_in(&mut self, damage: &[Rect]) {
        if self.coverage.is_none() {
            return;
        }
        if self.damage.len() + damage.len() > MAX_DAMAGE {
            self.changes();
        } else {
            self.damage.extend_from_slice(damage);
        }
    }

    pub(crate) fn export(&self) {
        self.exported.set(true);
    }

    fn size(&self) -> Size {
        let (width, height) = self.buffer.size();
        Size::new(width, height)
    }

    fn format(&self) -> PixelFormat {
        PixelFormat(self.buffer.format() as u32)
    }

    /// Whether `source` can be blended into this buffer.
    pub(crate) fn takes(&self, source: &Dumb) -> bool {
        supports(self.format(), source.format())
    }

    /// Blends `source` into this buffer as `op` says.
    pub(crate) fn blend(
        &mut self,
        card: &Card,
        source: &mut Dumb,
        op: &BlendOp,
    ) -> Result<u32, BlendError> {
        self.changes();
        let (size, format) = (source.size(), source.format());
        let pitch = source.buffer.pitch() as usize;
        let from = card
            .map_dumb_buffer(&mut source.buffer)
            .map_err(|e| platform(&e))?;
        let image = Image::new(from.as_ref(), pitch, size, format).map_err(refused)?;

        // Taken out, so that a map that could not be updated is not kept.
        let known = source.coverage.take();
        let damage = std::mem::take(&mut source.damage);
        if !source.exported.get() && op.blend != BlendMode::Opaque {
            let words = match known {
                Some((mode, mut words)) if mode == op.blend => {
                    let mut map = Coverage::from_words(&mut words, size).map_err(refused)?;
                    for part in damage {
                        map.update(&image, op.blend, part).map_err(refused)?;
                    }
                    words
                }
                _ => {
                    let mut words = vec![0; Coverage::words(size).ok_or(BlendError::Unsupported)?];
                    let whole = Rect::new(0, 0, size.width, size.height);
                    Coverage::new(&mut words, size)
                        .and_then(|mut map| map.update(&image, op.blend, whole))
                        .map_err(refused)?;
                    words
                }
            };
            source.coverage = Some((op.blend, words));
        }
        let map = source
            .coverage
            .as_mut()
            .map(|(_, words)| Coverage::from_words(words, size))
            .transpose()
            .map_err(refused)?;

        let (size, format) = (self.size(), self.format());
        let pitch = self.buffer.pitch() as usize;
        let mut to = card
            .map_dumb_buffer(&mut self.buffer)
            .map_err(|e| platform(&e))?;
        let mut target = ImageMut::new(to.as_mut(), pitch, size, format).map_err(refused)?;
        blend(&mut target, &image, op, map.as_ref()).map_err(refused)
    }
}

fn platform(error: &io::Error) -> BlendError {
    BlendError::Platform(error.raw_os_error().unwrap_or(0))
}

/// The pixels are not what `can_blend` and the engine promised.
fn refused(_: composition_blend::Error) -> BlendError {
    BlendError::Unsupported
}
