//! A pre-composition blender over mapped dumb buffers and DMA-BUFs
//! (`docs/precomposition-design.md`, §6 and §8 step 3).
//!
//! [`DrmBlender`] implements [`composition_core::Blender`]: when a plan has a
//! composition, [`composition_core::Engine::commit_with_blender`] hands it
//! the destination buffer and one [`BlendOp`] per blended layer, and the
//! blender writes the layers into the destination's pixels with the CPU,
//! using `composition-blend`'s integer blend and coverage map.
//!
//! The engine owns the [`DrmBackend`] while it commits, so the blender is a
//! separate object that keeps its own access to each buffer. A
//! [`BufferId`] is bound to the blender once, as either
//!
//! - a dumb buffer of a backend ([`DrmBlender::bind_dumb`]), mapped with the
//!   `drm` crate's `map_dumb_buffer` through the blender's own duplicate of
//!   the backend's descriptor, for the length of one blend; or
//! - a DMA-BUF ([`DrmBlender::bind_dmabuf`]), mapped once with
//!   [`DmaBufMapping`] and accessed inside a `DMA_BUF_IOCTL_SYNC` bracket per
//!   blend: `SYNC_START` with write (read-write if a blend reads the
//!   destination) on the destination, read on each source, `SYNC_END` after.
//!
//! # Cache maintenance
//!
//! A DMA-BUF's bracket covers the whole buffer: the kernel's sync ioctl has
//! no range, so `composition_blend::touched_ranges` has nothing to drive.
//! A dumb buffer has no user-space cache operation at all; its mapping is
//! whatever the driver's `mmap` gives (write-combined or coherent on the
//! drivers read so far, `docs/imx8mp-dumb-buffer-cpu-access-source.md`). A
//! driver with a cached, non-coherent dumb mapping needs the DMA-BUF path.
//!
//! # Coverage maps
//!
//! For each operation whose mode reads the source's alpha, the source's
//! coverage map is built over the operation's source rectangle (the only
//! part the blend visits), and the blend then visits only the covered runs.
//! The map is built at every blend, which is right whatever the producer
//! did since. `composition_blend::CoverageMap::new` clears the words it is
//! given, so a map cannot be kept between blends and refreshed from the
//! producer's damage only without a change to that crate; the words are
//! kept per source, so a blend allocates nothing once a buffer has been a
//! source. `Opaque` operations use no map.
//!
//! # Strategies
//!
//! [`DrmBlender::set_strategy`] chooses how operations are written. The
//! choice is the client's: the blender never changes it, because which one is
//! faster depends on the board, the overlay and its memory
//! (`docs/drm-blender-shadow-options.md`, §9).
//!
//! - [`BlendStrategy::InPlace`], the default, blends every operation in the
//!   destination's mapping with `composition_blend::blend`, whose pixel loop
//!   takes the old destination pixel even where the result ignores it.
//! - [`BlendStrategy::Direct`] writes an operation that only overwrites (an
//!   `Opaque` one at full plane alpha, where
//!   `composition_blend::reads_destination` is false) with
//!   `composition_blend::copy_opaque`, which never loads the destination. The
//!   other operations of the same call are blended in place, and the order of
//!   the operations is kept.
//!
//! The strategy changes neither the pixels, the returned count, what is
//! refused, nor the mappings and sync brackets: the destination's bracket is
//! read-write if any operation of the call reads the destination, and
//! write-only otherwise, under both. [`DrmBlender::last_paths`] tells which
//! paths the last blend took.
//!
//! # What is refused
//!
//! Before anything is written: an unbound buffer
//! ([`BlendError::UnknownBuffer`]), a destination other than XRGB8888 or
//! ARGB8888, a source other than ARGB8888 for `Premultiplied` and `Coverage`
//! or other than XRGB8888/ARGB8888 for `Opaque`, a source that is the
//! destination itself, and a big-endian host ([`BlendError::Unsupported`]),
//! as the planner's composition conditions (§4.2) say. A failed map or sync
//! ioctl is [`BlendError::Platform`] with its `errno`, and may come after
//! part of the destination was written, which the engine accounts for (§5).
//!
//! All `unsafe` stays in `composition-fd` and the `drm` crate; the cast of
//! mapped bytes to pixel words is `bytemuck`'s checked one.

use std::io;
use std::os::fd::{AsFd, BorrowedFd};

use composition_blend::{self as cb, CoverageMap, DstFormat, Params, SrcMode, Surface, SurfaceMut};
use composition_core::{BlendError, BlendMode, BlendOp, Blender, BufferId, PixelFormat};
use composition_fd::dma_buf::SyncAccess;
use composition_fd::dma_buf_map::{DmaBufAccess, DmaBufMapping};
use drm::control::dumbbuffer::{DumbBuffer, DumbMapping};
use drm::control::Device as ControlDevice;

use crate::{Card, DrmBackend};

/// Where a buffer's pixels are in its mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferLayout {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Bytes per row; a multiple of 4.
    pub pitch: u32,
    /// Offset of the first pixel in the DMA-BUF, in bytes; a multiple of 4.
    pub offset: u32,
    /// Pixel format. Binding accepts any; a blend refuses formats it does
    /// not implement.
    pub format: PixelFormat,
}

impl BufferLayout {
    /// Bytes the pixels span from the start of the mapping, or `None` on
    /// overflow or a geometry the blend cannot use (pitch or offset not a
    /// multiple of 4, pitch shorter than a row, an empty buffer).
    fn span(&self) -> Option<usize> {
        if self.width == 0
            || self.height == 0
            || self.pitch % 4 != 0
            || self.offset % 4 != 0
            || u64::from(self.pitch) < u64::from(self.width) * 4
        {
            return None;
        }
        let rows = u64::from(self.height - 1) * u64::from(self.pitch);
        let end = u64::from(self.offset) + rows + u64::from(self.width) * 4;
        usize::try_from(end).ok()
    }

    fn stride(&self) -> u32 {
        self.pitch / 4
    }
}

/// How a buffer's memory is reached.
enum Store {
    /// A dumb buffer, mapped per blend through the blender's own duplicate
    /// of the backend's descriptor (GEM handles belong to the open file
    /// description, which the duplicate shares).
    Dumb { card: Card, dumb: DumbBuffer },
    /// A DMA-BUF, mapped once.
    DmaBuf(DmaBufMapping),
    /// Host memory, for the tests of this module.
    #[cfg(test)]
    Host(Vec<u32>),
}

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Store::Dumb { dumb, .. } => f.debug_tuple("Dumb").field(dumb).finish(),
            Store::DmaBuf(map) => f.debug_tuple("DmaBuf").field(map).finish(),
            #[cfg(test)]
            Store::Host(px) => f.debug_tuple("Host").field(&px.len()).finish(),
        }
    }
}

/// An open access to a buffer's bytes; ends the DMA-BUF bracket or unmaps
/// the dumb buffer when ended or dropped.
enum Access<'a> {
    Dumb(DumbMapping<'a>),
    DmaBuf(DmaBufAccess<'a>),
    #[cfg(test)]
    Host(&'a mut [u32]),
}

impl Store {
    fn begin(&mut self, access: SyncAccess) -> io::Result<Access<'_>> {
        match self {
            Store::Dumb { card, dumb } => Ok(Access::Dumb(card.map_dumb_buffer(dumb)?)),
            Store::DmaBuf(map) => Ok(Access::DmaBuf(map.begin(access)?)),
            #[cfg(test)]
            Store::Host(px) => Ok(Access::Host(px)),
        }
    }
}

impl Access<'_> {
    fn bytes(&self) -> &[u8] {
        match self {
            Access::Dumb(m) => m,
            Access::DmaBuf(a) => a.as_slice(),
            #[cfg(test)]
            Access::Host(px) => bytemuck::cast_slice(px),
        }
    }

    fn bytes_mut(&mut self) -> Option<&mut [u8]> {
        match self {
            Access::Dumb(m) => Some(m),
            Access::DmaBuf(a) => a.as_mut_slice(),
            #[cfg(test)]
            Access::Host(px) => Some(bytemuck::cast_slice_mut(px)),
        }
    }

    /// Ends the access, reporting a failed `SYNC_END`.
    fn end(self) -> io::Result<()> {
        match self {
            Access::Dumb(m) => {
                drop(m);
                Ok(())
            }
            Access::DmaBuf(a) => a.end(),
            #[cfg(test)]
            Access::Host(_) => Ok(()),
        }
    }
}

/// `EINVAL`: a mapping shorter than its layout, which binding prevents.
const EINVAL: i32 = 22;

/// The pixel words of `layout` in `bytes` (from the start of the mapping).
/// The span from the offset is a whole number of words, since the offset
/// and the pitch are multiples of 4; a mapping is page-aligned, so the cast
/// does not fail on alignment.
fn words<'a>(bytes: &'a [u8], layout: &BufferLayout) -> Result<&'a [u32], BlendError> {
    let end = layout.span().ok_or(BlendError::Unsupported)?;
    let bytes = bytes
        .get(layout.offset as usize..end)
        .ok_or(BlendError::Platform(EINVAL))?;
    bytemuck::try_cast_slice(bytes).map_err(|_| BlendError::Platform(EINVAL))
}

fn words_mut<'a>(bytes: &'a mut [u8], layout: &BufferLayout) -> Result<&'a mut [u32], BlendError> {
    let end = layout.span().ok_or(BlendError::Unsupported)?;
    let bytes = bytes
        .get_mut(layout.offset as usize..end)
        .ok_or(BlendError::Platform(EINVAL))?;
    bytemuck::try_cast_slice_mut(bytes).map_err(|_| BlendError::Platform(EINVAL))
}

fn platform(error: io::Error) -> BlendError {
    // An error without an errno (none of the calls here make one) is
    // reported as EIO.
    BlendError::Platform(error.raw_os_error().unwrap_or(5))
}

#[derive(Debug)]
struct Binding {
    id: BufferId,
    layout: BufferLayout,
    store: Store,
    /// Coverage map words, kept so that a blend allocates nothing once the
    /// buffer has been a source.
    map_words: Vec<u32>,
}

/// The destination format of a blend, or `Unsupported`.
pub fn dst_format(format: PixelFormat) -> Result<DstFormat, BlendError> {
    match format {
        PixelFormat::XRGB8888 => Ok(DstFormat::Xrgb8888),
        PixelFormat::ARGB8888 => Ok(DstFormat::Argb8888),
        _ => Err(BlendError::Unsupported),
    }
}

/// How a source of `format` blended with `mode` is read, or `Unsupported`
/// (the formats of `docs/precomposition-design.md` §4.2).
pub fn src_mode(format: PixelFormat, mode: BlendMode) -> Result<SrcMode, BlendError> {
    match (mode, format) {
        (BlendMode::Opaque, PixelFormat::XRGB8888 | PixelFormat::ARGB8888) => Ok(SrcMode::Opaque),
        (BlendMode::Premultiplied, PixelFormat::ARGB8888) => Ok(SrcMode::Premultiplied),
        (BlendMode::Coverage, PixelFormat::ARGB8888) => Ok(SrcMode::Coverage),
        _ => Err(BlendError::Unsupported),
    }
}

/// `composition-blend`'s parameters for `op` from a source of `src` format
/// into a destination of `dst` format.
pub fn params(op: &BlendOp, src: PixelFormat, dst: PixelFormat) -> Result<Params, BlendError> {
    Ok(Params {
        dst_format: dst_format(dst)?,
        mode: src_mode(src, op.mode)?,
        plane_alpha: op.alpha,
    })
}

/// The source rectangle and destination position of `op` in
/// `composition-blend`'s unsigned coordinates. The rectangles are clipped
/// already; a negative edge, which a clipped rectangle does not have, is
/// cut from both so that they stay aligned. `None` if nothing is left.
pub fn placement(op: &BlendOp) -> Option<(cb::Rect, (u32, u32))> {
    let cut_x = (-i64::from(op.src_rect.x.min(op.dst_rect.x))).max(0);
    let cut_y = (-i64::from(op.src_rect.y.min(op.dst_rect.y))).max(0);
    // Same size by contract; the smaller one bounds the copy if not.
    let w = i64::from(op.src_rect.width.min(op.dst_rect.width)) - cut_x;
    let h = i64::from(op.src_rect.height.min(op.dst_rect.height)) - cut_y;
    if w <= 0 || h <= 0 {
        return None;
    }
    let sx = i64::from(op.src_rect.x) + cut_x;
    let sy = i64::from(op.src_rect.y) + cut_y;
    let dx = i64::from(op.dst_rect.x) + cut_x;
    let dy = i64::from(op.dst_rect.y) + cut_y;
    Some((
        cb::Rect {
            x: sx as u32,
            y: sy as u32,
            w: w as u32,
            h: h as u32,
        },
        (dx as u32, dy as u32),
    ))
}

/// The layout of a dumb buffer. YCbCr is refused: the size of an `NV12`
/// allocation counts the CbCr rows, so it is not the picture's.
fn dumb_layout(
    (width, height): (u32, u32),
    format: PixelFormat,
    pitch: u32,
) -> io::Result<BufferLayout> {
    if format.is_known_yuv() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "the blender does not take YCbCr dumb buffers",
        ));
    }
    Ok(BufferLayout {
        width,
        height,
        pitch,
        offset: 0,
        format,
    })
}

fn blend_error(error: cb::Error) -> BlendError {
    match error {
        // The layouts were checked when bound and the map is sized here,
        // so these mean a mapping shorter than its layout.
        cb::Error::BadSurface | cb::Error::BadMap | cb::Error::NoRoom => {
            BlendError::Platform(EINVAL)
        }
    }
}

/// Builds the coverage map of `src` over `rect`, the only part a blend of
/// `rect` visits, in `words`.
fn build_map<'w>(
    words: &'w mut Vec<u32>,
    src: &Surface,
    rect: cb::Rect,
) -> Result<CoverageMap<'w>, BlendError> {
    let need = CoverageMap::words_needed(src.width, src.height).ok_or(BlendError::Unsupported)?;
    words.resize(need, 0);
    let mut map = CoverageMap::new(words, src.width, src.height).map_err(blend_error)?;
    map.rebuild_damage(src, &[rect]).map_err(blend_error)?;
    Ok(map)
}

/// How a [`DrmBlender`] writes the operations of a blend; see the module
/// documentation. The pixels are the same under every strategy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlendStrategy {
    /// Every operation is blended in the destination's mapping.
    #[default]
    InPlace,
    /// Operations that only overwrite the destination are written without
    /// loading it; the others are blended in place.
    Direct,
}

/// The paths the operations of one blend took; see
/// [`DrmBlender::last_paths`].
///
/// An operation counts for its path even if it wrote no pixel (a source that
/// is transparent throughout, say), but not if its rectangle is empty.
///
/// It is displayed as the names of the paths joined with `+`, `in-place`
/// before `direct`, or as `-` if there are none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlendPaths {
    in_place: bool,
    direct: bool,
}

impl BlendPaths {
    /// Whether an operation was blended in the destination's mapping.
    pub fn in_place(self) -> bool {
        self.in_place
    }

    /// Whether an operation was written without loading the destination.
    pub fn direct(self) -> bool {
        self.direct
    }

    /// Whether no path was taken.
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}

impl std::fmt::Display for BlendPaths {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() {
            return f.write_str("-");
        }
        let mut separator = "";
        for (taken, name) in [(self.in_place, "in-place"), (self.direct, "direct")] {
            if taken {
                write!(f, "{separator}{name}")?;
                separator = "+";
            }
        }
        Ok(())
    }
}

/// A [`composition_core::Blender`] over dumb buffers and DMA-BUFs; see the
/// module documentation.
#[derive(Debug, Default)]
pub struct DrmBlender {
    bindings: Vec<Binding>,
    /// Parameters of the operations of the blend in progress, kept so that
    /// a blend does not allocate.
    plan: Vec<Params>,
    strategy: BlendStrategy,
    last_paths: BlendPaths,
}

impl DrmBlender {
    /// A blender with no buffer bound, blending in place.
    pub fn new() -> Self {
        Self::default()
    }

    /// Selects how the following blends write their operations.
    ///
    /// Neither of today's strategies can fail to be selected. The result is
    /// there for one that needs memory of its own, which is allocated here
    /// and never inside a blend; on an error the strategy is unchanged.
    pub fn set_strategy(&mut self, strategy: BlendStrategy) -> io::Result<()> {
        self.strategy = strategy;
        Ok(())
    }

    /// The strategy in use.
    pub fn strategy(&self) -> BlendStrategy {
        self.strategy
    }

    /// The paths the last blend took: empty before the first blend, after
    /// one that failed, and after one with nothing to write.
    pub fn last_paths(&self) -> BlendPaths {
        self.last_paths
    }

    fn insert(&mut self, binding: Binding) -> io::Result<()> {
        if self.bindings.iter().any(|b| b.id == binding.id) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "buffer id already bound to the blender",
            ));
        }
        self.bindings.push(binding);
        Ok(())
    }

    fn binding(id: BufferId, layout: BufferLayout, store: Store) -> io::Result<Binding> {
        if layout.span().is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "buffer geometry the blender cannot use",
            ));
        }
        Ok(Binding {
            id,
            layout,
            store,
            map_words: Vec::new(),
        })
    }

    /// Binds `buffer`, a dumb buffer of `backend` made by
    /// [`DrmBackend::create_dumb_buffer`], to the blender.
    ///
    /// The blender keeps a duplicate of the backend's descriptor and the
    /// buffer's GEM handle. Unbind the buffer ([`DrmBlender::unbind`])
    /// before [`DrmBackend::remove_buffer`] destroys it: the handle is not
    /// reference counted, and a later dumb buffer may reuse it.
    ///
    /// A YCbCr dumb buffer is refused with [`io::ErrorKind::Unsupported`]:
    /// no blend reads or writes one.
    pub fn bind_dumb(&mut self, backend: &DrmBackend, buffer: BufferId) -> io::Result<()> {
        let dumb = backend
            .dumb_buffer(buffer)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such dumb buffer"))?;
        let layout = dumb_layout(
            drm::buffer::Buffer::size(&dumb),
            PixelFormat(drm::buffer::Buffer::format(&dumb) as u32),
            drm::buffer::Buffer::pitch(&dumb),
        )?;
        let card = Card::from_fd(backend.card().as_fd().try_clone_to_owned()?);
        let binding = Self::binding(buffer, layout, Store::Dumb { card, dumb })?;
        self.insert(binding)
    }

    /// Binds `buffer` to the DMA-BUF `fd` with `layout`, mapping it once.
    ///
    /// The DMA-BUF must be exported read-write (`DRM_RDWR`), or mapping
    /// fails with `EACCES`. The mapping keeps its own duplicate of `fd`.
    pub fn bind_dmabuf(
        &mut self,
        buffer: BufferId,
        fd: BorrowedFd<'_>,
        layout: BufferLayout,
    ) -> io::Result<()> {
        let len = layout.span().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "buffer geometry the blender cannot use",
            )
        })?;
        let map = DmaBufMapping::new(fd, len)?;
        let binding = Self::binding(buffer, layout, Store::DmaBuf(map))?;
        self.insert(binding)
    }

    #[cfg(test)]
    fn bind_host(&mut self, buffer: BufferId, layout: BufferLayout, pixels: Vec<u32>) {
        let binding = Self::binding(buffer, layout, Store::Host(pixels)).unwrap();
        self.insert(binding).unwrap();
    }

    #[cfg(test)]
    fn host_pixels(&self, buffer: BufferId) -> &[u32] {
        match &self.bindings.iter().find(|b| b.id == buffer).unwrap().store {
            Store::Host(px) => px,
            _ => panic!("not a host buffer"),
        }
    }

    #[cfg(test)]
    fn host_pixels_mut(&mut self, buffer: BufferId) -> &mut [u32] {
        match &mut self
            .bindings
            .iter_mut()
            .find(|b| b.id == buffer)
            .unwrap()
            .store
        {
            Store::Host(px) => px,
            _ => panic!("not a host buffer"),
        }
    }

    /// Removes `buffer`'s binding, unmapping it. Returns whether it was
    /// bound.
    pub fn unbind(&mut self, buffer: BufferId) -> bool {
        let before = self.bindings.len();
        self.bindings.retain(|b| b.id != buffer);
        self.bindings.len() != before
    }

    /// Whether `buffer` is bound.
    pub fn is_bound(&self, buffer: BufferId) -> bool {
        self.bindings.iter().any(|b| b.id == buffer)
    }

    /// The layout `buffer` was bound with.
    pub fn layout(&self, buffer: BufferId) -> Option<BufferLayout> {
        self.bindings
            .iter()
            .find(|b| b.id == buffer)
            .map(|b| b.layout)
    }

    fn index(&self, buffer: BufferId) -> Result<usize, BlendError> {
        self.bindings
            .iter()
            .position(|b| b.id == buffer)
            .ok_or(BlendError::UnknownBuffer(buffer))
    }

    /// Checks every operation before anything is mapped or written.
    fn prepare(
        &self,
        dst: BufferId,
        ops: &[BlendOp],
        plan: &mut Vec<Params>,
    ) -> Result<usize, BlendError> {
        if cfg!(target_endian = "big") {
            // DRM's formats are little-endian; the words would be swapped.
            return Err(BlendError::Unsupported);
        }
        let d = self.index(dst)?;
        let dst_fmt = self.bindings[d].layout.format;
        dst_format(dst_fmt)?;
        plan.clear();
        for op in ops {
            let s = self.index(op.src)?;
            if s == d {
                return Err(BlendError::Unsupported);
            }
            plan.push(params(op, self.bindings[s].layout.format, dst_fmt)?);
        }
        Ok(d)
    }
}

impl DrmBlender {
    /// The blend proper, with the destination's binding taken out of
    /// `self.bindings` so that its bracket stays open across the sources'.
    /// Returns the pixels written and the paths taken.
    fn blend_into(
        &mut self,
        db: &mut Binding,
        ops: &[BlendOp],
        plan: &[Params],
    ) -> Result<(u32, BlendPaths), BlendError> {
        let reads = plan
            .iter()
            .any(|p| cb::reads_destination(p.mode, p.plane_alpha));
        let access = if reads {
            SyncAccess::ReadWrite
        } else {
            SyncAccess::Write
        };
        let dlayout = db.layout;
        let mut daccess = db.store.begin(access).map_err(platform)?;
        let result = (|| {
            let dbytes = daccess.bytes_mut().ok_or(BlendError::Platform(EINVAL))?;
            let mut dst = SurfaceMut {
                pixels: words_mut(dbytes, &dlayout)?,
                width: dlayout.width,
                height: dlayout.height,
                stride: dlayout.stride(),
            };
            let mut written = 0u32;
            let mut paths = BlendPaths::default();
            for (op, params) in ops.iter().zip(plan) {
                let Some((rect, pos)) = placement(op) else {
                    continue;
                };
                let direct = self.strategy == BlendStrategy::Direct
                    && !cb::reads_destination(params.mode, params.plane_alpha);
                let s = self.index(op.src)?;
                let sb = &mut self.bindings[s];
                let slayout = sb.layout;
                let saccess = sb.store.begin(SyncAccess::Read).map_err(platform)?;
                let pixels = (|| {
                    let src = Surface {
                        pixels: words(saccess.bytes(), &slayout)?,
                        width: slayout.width,
                        height: slayout.height,
                        stride: slayout.stride(),
                    };
                    if direct {
                        paths.direct = true;
                        return cb::copy_opaque(&mut dst, pos, &src, rect).map_err(blend_error);
                    }
                    paths.in_place = true;
                    let map = if params.mode == SrcMode::Opaque {
                        None
                    } else {
                        Some(build_map(&mut sb.map_words, &src, rect)?)
                    };
                    cb::blend(&mut dst, pos, &src, rect, params, map.as_ref()).map_err(blend_error)
                })();
                let end = saccess.end();
                written = written.saturating_add(pixels?);
                end.map_err(platform)?;
            }
            Ok((written, paths))
        })();
        let end = daccess.end();
        let done = result?;
        end.map_err(platform)?;
        Ok(done)
    }
}

impl Blender for DrmBlender {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        self.last_paths = BlendPaths::default();
        let mut plan = std::mem::take(&mut self.plan);
        let result = self.prepare(dst, ops, &mut plan).and_then(|d| {
            let mut db = self.bindings.swap_remove(d);
            let result = self.blend_into(&mut db, ops, &plan);
            self.bindings.push(db);
            result
        });
        self.plan = plan;
        let (written, paths) = result?;
        self.last_paths = paths;
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::Rect;
    use composition_core::ALPHA_OPAQUE;

    const XRGB: PixelFormat = PixelFormat::XRGB8888;
    const ARGB: PixelFormat = PixelFormat::ARGB8888;

    fn layout(w: u32, h: u32, format: PixelFormat) -> BufferLayout {
        BufferLayout {
            width: w,
            height: h,
            pitch: w * 4,
            offset: 0,
            format,
        }
    }

    fn op(src: u32, sr: Rect, dr: Rect, mode: BlendMode) -> BlendOp {
        BlendOp {
            src: BufferId(src),
            src_rect: sr,
            dst_rect: dr,
            alpha: ALPHA_OPAQUE,
            mode,
        }
    }

    #[test]
    fn formats_follow_the_planner_conditions() {
        assert_eq!(dst_format(XRGB), Ok(DstFormat::Xrgb8888));
        assert_eq!(dst_format(ARGB), Ok(DstFormat::Argb8888));
        assert_eq!(
            dst_format(PixelFormat::XBGR8888),
            Err(BlendError::Unsupported)
        );
        assert_eq!(
            dst_format(PixelFormat::RGB565),
            Err(BlendError::Unsupported)
        );
        for format in [XRGB, ARGB] {
            assert_eq!(src_mode(format, BlendMode::Opaque), Ok(SrcMode::Opaque));
        }
        assert_eq!(
            src_mode(ARGB, BlendMode::Premultiplied),
            Ok(SrcMode::Premultiplied)
        );
        assert_eq!(src_mode(ARGB, BlendMode::Coverage), Ok(SrcMode::Coverage));
        for mode in [BlendMode::Premultiplied, BlendMode::Coverage] {
            assert_eq!(src_mode(XRGB, mode), Err(BlendError::Unsupported));
        }
        assert_eq!(
            src_mode(PixelFormat::ABGR8888, BlendMode::Opaque),
            Err(BlendError::Unsupported)
        );
    }

    #[test]
    fn params_carry_mode_and_plane_alpha() {
        let mut o = op(
            2,
            Rect::new(0, 0, 1, 1),
            Rect::new(0, 0, 1, 1),
            BlendMode::Coverage,
        );
        o.alpha = 0x8000;
        assert_eq!(
            params(&o, ARGB, XRGB),
            Ok(Params {
                dst_format: DstFormat::Xrgb8888,
                mode: SrcMode::Coverage,
                plane_alpha: 0x8000,
            })
        );
    }

    #[test]
    fn placement_maps_rects_and_cuts_negative_edges() {
        let o = op(
            2,
            Rect::new(3, 4, 10, 20),
            Rect::new(30, 40, 10, 20),
            BlendMode::Opaque,
        );
        assert_eq!(
            placement(&o),
            Some((
                cb::Rect {
                    x: 3,
                    y: 4,
                    w: 10,
                    h: 20
                },
                (30, 40)
            ))
        );
        let o = op(
            2,
            Rect::new(0, 0, 10, 10),
            Rect::new(-3, -2, 10, 10),
            BlendMode::Opaque,
        );
        assert_eq!(
            placement(&o),
            Some((
                cb::Rect {
                    x: 3,
                    y: 2,
                    w: 7,
                    h: 8
                },
                (0, 0)
            ))
        );
        let o = op(
            2,
            Rect::new(0, 0, 10, 10),
            Rect::new(-10, 0, 10, 10),
            BlendMode::Opaque,
        );
        assert_eq!(placement(&o), None);
        let o = op(
            2,
            Rect::new(0, 0, 0, 5),
            Rect::new(0, 0, 0, 5),
            BlendMode::Opaque,
        );
        assert_eq!(placement(&o), None);
    }

    #[test]
    fn layouts_the_blend_cannot_use_are_refused_at_bind() {
        let mut ok = layout(4, 4, XRGB);
        assert_eq!(ok.span(), Some(64));
        ok.offset = 8;
        assert_eq!(ok.span(), Some(72));
        for bad in [
            BufferLayout {
                pitch: 15,
                ..layout(4, 4, XRGB)
            },
            BufferLayout {
                pitch: 12,
                ..layout(4, 4, XRGB)
            },
            BufferLayout {
                offset: 2,
                ..layout(4, 4, XRGB)
            },
            layout(0, 4, XRGB),
            layout(4, 0, XRGB),
        ] {
            assert_eq!(bad.span(), None, "{bad:?}");
            assert!(DrmBlender::binding(BufferId(1), bad, Store::Host(vec![0; 64])).is_err());
        }
    }

    /// A blender with a 8x4 destination (1) and a 4x2 source (2).
    fn host(dst_fmt: PixelFormat, src_fmt: PixelFormat, dst: u32, src: u32) -> DrmBlender {
        let mut b = DrmBlender::new();
        b.bind_host(BufferId(1), layout(8, 4, dst_fmt), vec![dst; 32]);
        b.bind_host(BufferId(2), layout(4, 2, src_fmt), vec![src; 8]);
        b
    }

    #[test]
    fn refusals_write_nothing() {
        let o = op(
            2,
            Rect::new(0, 0, 4, 2),
            Rect::new(1, 1, 4, 2),
            BlendMode::Premultiplied,
        );
        let mut b = host(XRGB, ARGB, 0xFF10_2030, 0xFFFF_FFFF);
        assert_eq!(
            b.blend(BufferId(9), &[o]),
            Err(BlendError::UnknownBuffer(BufferId(9)))
        );
        // An unknown source after a valid one: nothing is written either.
        let unknown = BlendOp {
            src: BufferId(7),
            ..o
        };
        assert_eq!(
            b.blend(BufferId(1), &[o, unknown]),
            Err(BlendError::UnknownBuffer(BufferId(7)))
        );
        let selfie = BlendOp {
            src: BufferId(1),
            ..o
        };
        assert_eq!(
            b.blend(BufferId(1), &[selfie]),
            Err(BlendError::Unsupported)
        );
        assert!(b.host_pixels(BufferId(1)).iter().all(|&p| p == 0xFF10_2030));

        // Unsupported formats, destination and source.
        let mut b = host(PixelFormat::XBGR8888, ARGB, 0, 0xFFFF_FFFF);
        assert_eq!(b.blend(BufferId(1), &[o]), Err(BlendError::Unsupported));
        let mut b = host(XRGB, XRGB, 0, 0xFFFF_FFFF);
        assert_eq!(b.blend(BufferId(1), &[o]), Err(BlendError::Unsupported));
        assert!(b.host_pixels(BufferId(1)).iter().all(|&p| p == 0));
        // ... while an opaque XRGB source is fine.
        let opaque = BlendOp {
            mode: BlendMode::Opaque,
            ..o
        };
        assert_eq!(b.blend(BufferId(1), &[opaque]), Ok(8));
    }

    #[test]
    fn blend_writes_the_destination_rect_like_composition_blend() {
        // Premultiplied half-transparent white over a dark XRGB background.
        let src_px = 0x8080_8080;
        let mut b = host(XRGB, ARGB, 0x0010_2030, src_px);
        let o = op(
            2,
            Rect::new(0, 0, 4, 2),
            Rect::new(2, 1, 4, 2),
            BlendMode::Premultiplied,
        );
        assert_eq!(b.blend(BufferId(1), &[o]), Ok(8));

        let mut expect = vec![0x0010_2030u32; 32];
        let src = vec![src_px; 8];
        cb::blend(
            &mut SurfaceMut {
                pixels: &mut expect,
                width: 8,
                height: 4,
                stride: 8,
            },
            (2, 1),
            &Surface {
                pixels: &src,
                width: 4,
                height: 2,
                stride: 4,
            },
            cb::Rect {
                x: 0,
                y: 0,
                w: 4,
                h: 2,
            },
            &Params {
                dst_format: DstFormat::Xrgb8888,
                mode: SrcMode::Premultiplied,
                plane_alpha: ALPHA_OPAQUE,
            },
            None,
        )
        .unwrap();
        assert_eq!(b.host_pixels(BufferId(1)), &expect[..]);
        // Outside the rect the destination, X byte included, is untouched.
        assert_eq!(b.host_pixels(BufferId(1))[0], 0x0010_2030);
        assert_ne!(b.host_pixels(BufferId(1))[8 + 2], 0x0010_2030);
    }

    #[test]
    fn ops_are_blended_in_order_and_pixels_summed() {
        let mut b = host(XRGB, ARGB, 0xFF00_0000, 0xFFFF_0000);
        b.bind_host(BufferId(3), layout(4, 2, ARGB), vec![0xFF00_FF00; 8]);
        let red = op(
            2,
            Rect::new(0, 0, 4, 2),
            Rect::new(0, 0, 4, 2),
            BlendMode::Premultiplied,
        );
        let green = BlendOp {
            src: BufferId(3),
            dst_rect: Rect::new(2, 0, 4, 2),
            ..red
        };
        assert_eq!(b.blend(BufferId(1), &[red, green]), Ok(16));
        let px = b.host_pixels(BufferId(1));
        assert_eq!(
            &px[..7],
            &[
                0xFFFF_0000,
                0xFFFF_0000,
                0xFF00_FF00,
                0xFF00_FF00,
                0xFF00_FF00,
                0xFF00_FF00,
                0xFF00_0000,
            ]
        );
    }

    #[test]
    fn coverage_map_skips_transparent_runs_and_is_rebuilt_each_blend() {
        // A 32x1 source: the first run (16 px) transparent, the second opaque.
        let mut b = DrmBlender::new();
        b.bind_host(BufferId(1), layout(32, 1, XRGB), vec![0xFF00_0000; 32]);
        let mut src = vec![0u32; 32];
        src[16..].fill(0xFFFF_FFFF);
        b.bind_host(BufferId(2), layout(32, 1, ARGB), src);
        let o = op(
            2,
            Rect::new(0, 0, 32, 1),
            Rect::new(0, 0, 32, 1),
            BlendMode::Premultiplied,
        );
        assert_eq!(b.blend(BufferId(1), &[o]), Ok(16), "only the covered run");
        assert_eq!(&b.host_pixels(BufferId(1))[..16], &[0xFF00_0000; 16]);
        assert_eq!(&b.host_pixels(BufferId(1))[16..], &[0xFFFF_FFFF; 16]);

        // The producer redraws the source; the next blend sees it.
        b.host_pixels_mut(BufferId(2))[3] = 0xFF00_00FF;
        assert_eq!(b.blend(BufferId(1), &[o]), Ok(32));
        assert_eq!(b.host_pixels(BufferId(1))[3], 0xFF00_00FF);
        b.host_pixels_mut(BufferId(2)).fill(0);
        assert_eq!(b.blend(BufferId(1), &[o]), Ok(0));

        // An opaque operation ignores alpha and the map.
        let opaque = BlendOp {
            mode: BlendMode::Opaque,
            ..o
        };
        assert_eq!(b.blend(BufferId(1), &[opaque]), Ok(32));
        assert_eq!(b.host_pixels(BufferId(1)), &[0xFF00_0000; 32]);
    }

    #[test]
    fn a_destination_blended_into_is_rescanned_as_a_source() {
        let mut b = DrmBlender::new();
        b.bind_host(BufferId(1), layout(16, 1, ARGB), vec![0; 16]);
        b.bind_host(BufferId(2), layout(16, 1, ARGB), vec![0xFFFF_FFFF; 16]);
        b.bind_host(BufferId(3), layout(16, 1, XRGB), vec![0xFF00_0000; 16]);
        let o = |src| {
            op(
                src,
                Rect::new(0, 0, 16, 1),
                Rect::new(0, 0, 16, 1),
                BlendMode::Premultiplied,
            )
        };
        assert_eq!(b.blend(BufferId(3), &[o(1)]), Ok(0));
        assert_eq!(b.blend(BufferId(1), &[o(2)]), Ok(16));
        assert_eq!(b.blend(BufferId(3), &[o(1)]), Ok(16));
        assert_eq!(b.host_pixels(BufferId(3)), &[0xFFFF_FFFF; 16]);
    }

    #[test]
    fn plane_alpha_and_argb_destination_match_composition_blend() {
        let mut b = host(ARGB, ARGB, 0x8040_2010, 0xC0A0_8060);
        let mut o = op(
            2,
            Rect::new(1, 0, 3, 2),
            Rect::new(4, 2, 3, 2),
            BlendMode::Coverage,
        );
        o.alpha = 0x9999;
        assert_eq!(b.blend(BufferId(1), &[o]), Ok(6));
        let mut expect = vec![0x8040_2010u32; 32];
        let src = vec![0xC0A0_8060u32; 8];
        cb::blend(
            &mut SurfaceMut {
                pixels: &mut expect,
                width: 8,
                height: 4,
                stride: 8,
            },
            (4, 2),
            &Surface {
                pixels: &src,
                width: 4,
                height: 2,
                stride: 4,
            },
            cb::Rect {
                x: 1,
                y: 0,
                w: 3,
                h: 2,
            },
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Coverage,
                plane_alpha: 0x9999,
            },
            None,
        )
        .unwrap();
        assert_eq!(b.host_pixels(BufferId(1)), &expect[..]);
    }

    #[test]
    fn pitch_and_offset_are_honoured() {
        // Destination 2x2 at byte offset 8 with a pitch of 4 pixels.
        let mut b = DrmBlender::new();
        let dl = BufferLayout {
            width: 2,
            height: 2,
            pitch: 16,
            offset: 8,
            format: XRGB,
        };
        b.bind_host(BufferId(1), dl, vec![0x1111_1111; 2 + 4 + 2]);
        b.bind_host(BufferId(2), layout(2, 2, XRGB), vec![0xFFAB_CDEF; 4]);
        let o = op(
            2,
            Rect::new(0, 0, 2, 2),
            Rect::new(0, 0, 2, 2),
            BlendMode::Opaque,
        );
        assert_eq!(b.blend(BufferId(1), &[o]), Ok(4));
        assert_eq!(
            b.host_pixels(BufferId(1)),
            &[
                0x1111_1111,
                0x1111_1111,
                0xFFAB_CDEF,
                0xFFAB_CDEF,
                0x1111_1111,
                0x1111_1111,
                0xFFAB_CDEF,
                0xFFAB_CDEF,
            ]
        );
    }

    #[test]
    fn a_short_mapping_is_a_platform_error() {
        let mut b = DrmBlender::new();
        b.bind_host(BufferId(1), layout(4, 4, XRGB), vec![0; 15]);
        b.bind_host(BufferId(2), layout(4, 4, XRGB), vec![0; 16]);
        let o = op(
            2,
            Rect::new(0, 0, 4, 4),
            Rect::new(0, 0, 4, 4),
            BlendMode::Opaque,
        );
        assert_eq!(
            b.blend(BufferId(1), &[o]),
            Err(BlendError::Platform(EINVAL))
        );
        // The binding survives the failure.
        assert!(b.is_bound(BufferId(1)));
    }

    #[test]
    fn a_yuv_dumb_buffer_has_no_blend_layout() {
        // Pitches a blend could use, so that only the format refuses them.
        for format in [PixelFormat::NV12, PixelFormat::YUYV] {
            let error = dumb_layout((16, 24), format, 64).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Unsupported);
        }
        for format in [XRGB, ARGB, PixelFormat::RGB565] {
            assert_eq!(
                dumb_layout((16, 24), format, 64).unwrap(),
                BufferLayout {
                    width: 16,
                    height: 24,
                    pitch: 64,
                    offset: 0,
                    format,
                }
            );
        }
    }

    #[test]
    fn binding_twice_and_unbinding() {
        let mut b = DrmBlender::new();
        b.bind_host(BufferId(1), layout(1, 1, XRGB), vec![0]);
        assert!(
            DrmBlender::binding(BufferId(1), layout(1, 1, XRGB), Store::Host(vec![0]))
                .and_then(|x| b.insert(x))
                .is_err()
        );
        assert!(b.is_bound(BufferId(1)));
        assert_eq!(b.layout(BufferId(1)), Some(layout(1, 1, XRGB)));
        assert!(b.unbind(BufferId(1)));
        assert!(!b.unbind(BufferId(1)));
    }

    #[test]
    fn a_descriptor_that_is_not_a_dma_buf_fails_at_the_bracket() {
        // A regular file maps, but its SYNC_START fails (ENOTTY): the blend
        // reports the errno and hands out no bytes.
        let dir = std::env::temp_dir();
        let path = dir.join(format!("drm-blender-test-{}", std::process::id()));
        let file = std::fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        file.set_len(4096).unwrap();
        let _ = std::fs::remove_file(&path);
        let mut b = DrmBlender::new();
        b.bind_dmabuf(BufferId(1), file.as_fd(), layout(4, 4, XRGB))
            .unwrap();
        b.bind_dmabuf(BufferId(2), file.as_fd(), layout(4, 4, ARGB))
            .unwrap();
        let o = op(
            2,
            Rect::new(0, 0, 4, 4),
            Rect::new(0, 0, 4, 4),
            BlendMode::Premultiplied,
        );
        assert_eq!(b.blend(BufferId(1), &[o]), Err(BlendError::Platform(25)));
        // A geometry the blend cannot use is refused before mapping.
        assert!(b
            .bind_dmabuf(
                BufferId(3),
                file.as_fd(),
                BufferLayout {
                    pitch: 0,
                    ..layout(4, 4, XRGB)
                }
            )
            .is_err());
    }

    fn direct(mut b: DrmBlender) -> DrmBlender {
        b.set_strategy(BlendStrategy::Direct).unwrap();
        b
    }

    /// `(in_place, direct)` of the last blend.
    fn taken(b: &DrmBlender) -> (bool, bool) {
        let paths = b.last_paths();
        assert_eq!(paths.is_empty(), !paths.in_place() && !paths.direct());
        (paths.in_place(), paths.direct())
    }

    #[test]
    fn the_default_strategy_is_in_place() {
        assert_eq!(BlendStrategy::default(), BlendStrategy::InPlace);
        let mut b = DrmBlender::new();
        assert_eq!(b.strategy(), BlendStrategy::InPlace);
        assert!(b.last_paths().is_empty());
        b.set_strategy(BlendStrategy::Direct).unwrap();
        assert_eq!(b.strategy(), BlendStrategy::Direct);
        b.set_strategy(BlendStrategy::InPlace).unwrap();
        assert_eq!(b.strategy(), BlendStrategy::InPlace);
    }

    #[test]
    fn paths_are_displayed_joined() {
        let show = |in_place, direct| BlendPaths { in_place, direct }.to_string();
        assert_eq!(show(false, false), "-");
        assert_eq!(show(true, false), "in-place");
        assert_eq!(show(false, true), "direct");
        assert_eq!(show(true, true), "in-place+direct");
    }

    #[test]
    fn last_paths_tells_what_the_last_blend_did() {
        let opaque = op(
            2,
            Rect::new(0, 0, 4, 2),
            Rect::new(1, 1, 4, 2),
            BlendMode::Opaque,
        );
        let faded = BlendOp {
            alpha: ALPHA_OPAQUE - 1,
            ..opaque
        };
        let translucent = BlendOp {
            mode: BlendMode::Premultiplied,
            ..opaque
        };
        let empty = BlendOp {
            src_rect: Rect::new(0, 0, 0, 2),
            dst_rect: Rect::new(0, 0, 0, 2),
            ..opaque
        };
        let unknown = BlendOp {
            src: BufferId(7),
            ..opaque
        };

        let mut b = host(XRGB, ARGB, 0, 0x8011_2233);
        for o in [opaque, faded, translucent] {
            b.blend(BufferId(1), &[o]).unwrap();
            assert_eq!(taken(&b), (true, false), "{o:?}");
        }

        let mut b = direct(b);
        assert_eq!(taken(&b), (true, false), "a switch is not a blend");
        for (ops, want) in [
            (&[opaque][..], (false, true)),
            (&[faded], (true, false)),
            (&[translucent], (true, false)),
            (&[opaque, translucent], (true, true)),
            (&[translucent, opaque], (true, true)),
            (&[opaque, empty], (false, true)),
            (&[empty], (false, false)),
            (&[], (false, false)),
        ] {
            b.blend(BufferId(1), ops).unwrap();
            assert_eq!(taken(&b), want, "{ops:?}");
        }

        // An error empties it, whether it comes from the first checks ...
        b.blend(BufferId(1), &[opaque]).unwrap();
        assert!(b.blend(BufferId(1), &[opaque, unknown]).is_err());
        assert_eq!(taken(&b), (false, false));
        // ... or after an operation was written.
        b.bind_host(BufferId(3), layout(4, 2, XRGB), vec![0; 7]);
        let short = BlendOp {
            src: BufferId(3),
            ..opaque
        };
        b.blend(BufferId(1), &[opaque]).unwrap();
        assert_eq!(
            b.blend(BufferId(1), &[opaque, short]),
            Err(BlendError::Platform(EINVAL))
        );
        assert_eq!(taken(&b), (false, false));
    }

    #[test]
    fn direct_refusals_write_nothing() {
        let o = op(
            2,
            Rect::new(0, 0, 4, 2),
            Rect::new(1, 1, 4, 2),
            BlendMode::Opaque,
        );
        let unknown = BlendOp {
            src: BufferId(7),
            ..o
        };
        let selfie = BlendOp {
            src: BufferId(1),
            ..o
        };
        // `Premultiplied` needs an ARGB source.
        let wrong = BlendOp {
            mode: BlendMode::Premultiplied,
            ..o
        };
        let mut b = direct(host(XRGB, XRGB, 0x0010_2030, 0xFFFF_FFFF));
        for (dst, ops, error) in [
            (9, &[o][..], BlendError::UnknownBuffer(BufferId(9))),
            (1, &[o, unknown], BlendError::UnknownBuffer(BufferId(7))),
            (1, &[o, selfie], BlendError::Unsupported),
            (1, &[o, wrong], BlendError::Unsupported),
        ] {
            assert_eq!(b.blend(BufferId(dst), ops), Err(error));
            assert!(b.last_paths().is_empty());
            assert_eq!(b.host_pixels(BufferId(1)), &[0x0010_2030; 32]);
        }
        for (dst, src) in [(PixelFormat::XBGR8888, XRGB), (XRGB, PixelFormat::XBGR8888)] {
            let mut b = direct(host(dst, src, 0x0010_2030, 0xFFFF_FFFF));
            assert_eq!(b.blend(BufferId(1), &[o]), Err(BlendError::Unsupported));
            assert_eq!(b.host_pixels(BufferId(1)), &[0x0010_2030; 32]);
        }
    }

    struct Rng(u64);

    impl Rng {
        fn word(&mut self) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 16) as u32
        }

        fn below(&mut self, n: u32) -> u32 {
            self.word() % n
        }

        fn words(&mut self, n: usize) -> Vec<u32> {
            (0..n).map(|_| self.word()).collect()
        }
    }

    #[test]
    fn direct_equals_in_place_byte_for_byte() {
        // Padded and offset buffers, so that a write outside the picture is
        // seen; sources 2 (XRGB) and 3 (ARGB).
        let padded = |width, height, format| BufferLayout {
            width,
            height,
            pitch: (width + 5) * 4,
            offset: 12,
            format,
        };
        let len = |l: &BufferLayout| (l.offset / 4 + l.stride() * l.height) as usize;
        let mut r = Rng(0x5eed_0000_0000_0506);
        // How often each interesting case came up.
        let (mut only_direct, mut mixed, mut clipped, mut argb_opaque) = (0, 0, 0, 0);
        for round in 0..2000 {
            let dl = padded(37, 11, if round % 2 == 0 { XRGB } else { ARGB });
            let pixels = r.words(len(&dl));
            let mut a = DrmBlender::new();
            let mut b = direct(DrmBlender::new());
            a.bind_host(BufferId(1), dl, pixels.clone());
            b.bind_host(BufferId(1), dl, pixels);
            for (id, format) in [(2, XRGB), (3, ARGB)] {
                let sl = padded(41, 9, format);
                let pixels = r.words(len(&sl));
                a.bind_host(BufferId(id), sl, pixels.clone());
                b.bind_host(BufferId(id), sl, pixels);
            }

            let (mut direct_ops, mut in_place_ops) = (false, false);
            let ops: Vec<BlendOp> = (0..1 + r.below(4))
                .map(|_| {
                    let src = 2 + r.below(2);
                    let mode = match r.below(4) {
                        0 if src == 3 => BlendMode::Premultiplied,
                        1 if src == 3 => BlendMode::Coverage,
                        _ => BlendMode::Opaque,
                    };
                    let (w, h) = (1 + r.below(45), 1 + r.below(12));
                    let (sx, sy) = (r.below(30) as i32, r.below(6) as i32);
                    let (dx, dy) = (r.below(50) as i32 - 12, r.below(14) as i32 - 4);
                    let mut o = op(src, Rect::new(sx, sy, w, h), Rect::new(dx, dy, w, h), mode);
                    if r.below(4) == 0 {
                        o.alpha = r.word() as u16;
                    }
                    if placement(&o).is_some() {
                        if mode == BlendMode::Opaque && o.alpha == ALPHA_OPAQUE {
                            direct_ops = true;
                            argb_opaque += u32::from(src == 3);
                        } else {
                            in_place_ops = true;
                        }
                        clipped += u32::from(dx < 0 || dy < 0 || dx as u32 + w > 37);
                    }
                    o
                })
                .collect();

            let want = a.blend(BufferId(1), &ops);
            assert!(want.is_ok());
            assert_eq!(b.blend(BufferId(1), &ops), want, "{ops:?}");
            for id in 1..=3 {
                assert_eq!(
                    b.host_pixels(BufferId(id)),
                    a.host_pixels(BufferId(id)),
                    "buffer {id}, {ops:?}"
                );
            }
            assert_eq!(taken(&a), (direct_ops || in_place_ops, false));
            assert_eq!(taken(&b), (in_place_ops, direct_ops));
            only_direct += u32::from(direct_ops && !in_place_ops);
            mixed += u32::from(direct_ops && in_place_ops);
        }
        for count in [only_direct, mixed, clipped, argb_opaque] {
            assert!(count > 200, "{count}");
        }
    }
}
