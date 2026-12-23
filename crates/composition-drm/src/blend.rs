//! Blending between buffers with the CPU, for frames with more layers than
//! planes ([`composition_core::precompose`]).

use std::cell::Cell;
use std::io;
use std::time::Duration;

use composition_blend::{
    blend, supports, Coverage, Error as Refused, Image, ImageMut, Memory, MemoryMut,
};
use composition_core::{BlendError, BlendMode, BlendOp, BufferInfo, Modifier, Rect};
use composition_dmabuf::{Mapping, Reading, Writing};
use drm::buffer::Buffer;
use drm::control::dumbbuffer::{DumbBuffer, DumbMapping};
use drm::control::Device as _;

use crate::{Card, DmabufPlane};

/// Redrawn parts remembered per buffer. With more of them the map is dropped,
/// so that a buffer drawn often and never blended does not collect them.
const MAX_DAMAGE: usize = 16;

/// How long a blend waits for the devices still working on an imported
/// buffer. Some frames at the usual refresh rates: longer than a producer
/// that is merely late, short enough to go on without one that hangs.
const PATIENCE: Duration = Duration::from_millis(100);

/// The memory of a buffer the CPU can blend.
#[derive(Debug)]
enum Store {
    Dumb(DumbBuffer),
    /// A DMA-BUF, whose pixels start at `offset`.
    Imported {
        mapping: Mapping,
        offset: usize,
    },
}

/// A buffer the CPU can blend and what is known of its transparent parts.
#[derive(Debug)]
pub(crate) struct Pixels {
    store: Store,
    info: BufferInfo,
    pitch: usize,
    /// The words of its coverage map and the mode they were made for, since
    /// the last change of the content outside `damage`.
    coverage: Option<(BlendMode, Vec<u32>)>,
    /// The parts drawn again since the map was made.
    damage: Vec<Rect>,
    /// Others can write to the memory, without the backend seeing it. The
    /// map then holds only for a blend before which `damage` was `reported`.
    shared: Cell<bool>,
    reported: bool,
}

impl Pixels {
    pub(crate) fn dumb(buffer: DumbBuffer, info: BufferInfo) -> Self {
        let pitch = buffer.pitch() as usize;
        Self::new(Store::Dumb(buffer), info, pitch, false)
    }

    /// The pixels of an imported buffer, or `None` if they cannot be blended:
    /// other formats and layouts than [`composition_blend`] knows, and memory
    /// the CPU cannot map.
    pub(crate) fn imported(info: BufferInfo, planes: &[DmabufPlane<'_>]) -> Option<Self> {
        let [plane] = planes else { return None };
        if info.modifier != Modifier::LINEAR || !supports(info.format, info.format) {
            return None;
        }
        let mapping = Mapping::new(plane.fd).ok()?;
        let (pitch, offset) = (plane.pitch as usize, plane.offset as usize);
        // Its layout has to fit, which the display's driver judged for its
        // own purposes only.
        let bytes = Extent(mapping.len().checked_sub(offset)?);
        Image::in_memory(&bytes, pitch, info.size, info.format).ok()?;
        Some(Self::new(
            Store::Imported { mapping, offset },
            info,
            pitch,
            true,
        ))
    }

    fn new(store: Store, info: BufferInfo, pitch: usize, shared: bool) -> Self {
        Self {
            store,
            info,
            pitch,
            coverage: None,
            damage: Vec::new(),
            shared: Cell::new(shared),
            reported: false,
        }
    }

    pub(crate) fn as_dumb(&self) -> Option<&DumbBuffer> {
        match &self.store {
            Store::Dumb(buffer) => Some(buffer),
            Store::Imported { .. } => None,
        }
    }

    pub(crate) fn as_dumb_mut(&mut self) -> Option<&mut DumbBuffer> {
        match &mut self.store {
            Store::Dumb(buffer) => Some(buffer),
            Store::Imported { .. } => None,
        }
    }

    pub(crate) fn into_dumb(self) -> Option<DumbBuffer> {
        match self.store {
            Store::Dumb(buffer) => Some(buffer),
            Store::Imported { .. } => None,
        }
    }

    /// The content is about to change anywhere.
    pub(crate) fn changes(&mut self) {
        self.coverage = None;
        self.damage.clear();
    }

    /// The backend's client says what changed, whoever changed it.
    pub(crate) fn report(&mut self, damage: &[Rect]) {
        self.reported = true;
        self.changes_in(damage);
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

    /// A descriptor of the memory was handed out.
    pub(crate) fn export(&self) {
        self.shared.set(true);
    }

    /// Whether `source` can be blended into this buffer.
    pub(crate) fn takes(&self, source: &Pixels) -> bool {
        let writable = match &self.store {
            Store::Dumb(_) => true,
            Store::Imported { mapping, .. } => mapping.writable(),
        };
        writable && supports(self.info.format, source.info.format)
    }

    /// Blends `source` into this buffer as `op` says.
    pub(crate) fn blend(
        &mut self,
        card: &Card,
        source: &mut Pixels,
        op: &BlendOp,
    ) -> Result<u32, BlendError> {
        self.changes();
        let from = match &mut source.store {
            Store::Dumb(buffer) => Source::Dumb(map(card, buffer)?),
            Store::Imported { mapping, offset } => {
                Source::Imported(mapping.read(PATIENCE).map_err(|e| platform(&e))?, *offset)
            }
        };
        let mut to = match &mut self.store {
            Store::Dumb(buffer) => Target::Dumb(map(card, buffer)?),
            Store::Imported { mapping, offset } => {
                Target::Imported(mapping.write(PATIENCE).map_err(|e| platform(&e))?, *offset)
            }
        };

        let BufferInfo { size, format, .. } = source.info;
        let image = Image::in_memory(&from, source.pitch, size, format).map_err(refused)?;
        // Taken out, so that a map that could not be updated is not kept.
        let known = source.coverage.take();
        let damage = std::mem::take(&mut source.damage);
        let reported = std::mem::take(&mut source.reported);
        let known =
            known.filter(|(mode, _)| *mode == op.blend && (reported || !source.shared.get()));
        if op.blend != BlendMode::Opaque {
            let words = match known {
                Some((_, mut words)) => {
                    let mut map = Coverage::from_words(&mut words, size).map_err(refused)?;
                    for part in damage {
                        map.update(&image, op.blend, part).map_err(refused)?;
                    }
                    words
                }
                None => {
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

        let BufferInfo { size, format, .. } = self.info;
        let mut target = ImageMut::in_memory(&mut to, self.pitch, size, format).map_err(refused)?;
        let written = blend(&mut target, &image, op, map.as_ref()).map_err(refused)?;
        // The devices see the pixels only if this succeeds.
        if let Target::Imported(writing, _) = to {
            writing.finish().map_err(|e| platform(&e))?;
        }
        if let Source::Imported(reading, _) = from {
            reading.finish().map_err(|e| platform(&e))?;
        }
        Ok(written)
    }
}

fn map<'a>(card: &Card, buffer: &'a mut DumbBuffer) -> Result<DumbMapping<'a>, BlendError> {
    card.map_dumb_buffer(buffer).map_err(|e| platform(&e))
}

/// Memory of a size and nothing else, to check a layout against.
struct Extent(usize);

impl Memory for Extent {
    fn size(&self) -> usize {
        self.0
    }

    fn read(&self, _at: usize, to: &mut [u8]) {
        to.fill(0);
    }
}

/// The source's memory during a blend.
enum Source<'a> {
    Dumb(DumbMapping<'a>),
    Imported(Reading<'a>, usize),
}

impl Memory for Source<'_> {
    fn size(&self) -> usize {
        match self {
            Self::Dumb(mapping) => mapping.as_ref().len(),
            Self::Imported(reading, offset) => reading.len() - offset,
        }
    }

    #[inline]
    fn read(&self, at: usize, to: &mut [u8]) {
        match self {
            Self::Dumb(mapping) => mapping.as_ref().read(at, to),
            Self::Imported(reading, offset) => reading.copy_out(offset + at, to),
        }
    }
}

/// The target's memory during a blend.
enum Target<'a> {
    Dumb(DumbMapping<'a>),
    Imported(Writing<'a>, usize),
}

impl Memory for Target<'_> {
    fn size(&self) -> usize {
        match self {
            Self::Dumb(mapping) => mapping.as_ref().len(),
            Self::Imported(writing, offset) => writing.len() - offset,
        }
    }

    #[inline]
    fn read(&self, at: usize, to: &mut [u8]) {
        match self {
            Self::Dumb(mapping) => mapping.as_ref().read(at, to),
            Self::Imported(writing, offset) => writing.copy_out(offset + at, to),
        }
    }
}

impl MemoryMut for Target<'_> {
    #[inline]
    fn write(&mut self, at: usize, from: &[u8]) {
        match self {
            Self::Dumb(mapping) => mapping.as_mut().write(at, from),
            Self::Imported(writing, offset) => writing.copy_in(*offset + at, from),
        }
    }
}

/// Errors made here and not by a system call have no `errno` of their own.
fn platform(error: &io::Error) -> BlendError {
    BlendError::Platform(match error.kind() {
        io::ErrorKind::TimedOut => rustix::io::Errno::TIMEDOUT.raw_os_error(),
        _ => error.raw_os_error().unwrap_or(0),
    })
}

/// The pixels are not what `can_blend` and the engine promised.
fn refused(_: Refused) -> BlendError {
    BlendError::Unsupported
}
