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
//! - [`BlendStrategy::Shadow`] blends a call that has an operation reading
//!   the destination in a block of heap memory, the shadow, and copies the
//!   result to the destination afterwards (see below). A call whose
//!   operations all only overwrite is written as under `Direct`.
//!
//! The strategy changes neither the pixels of the operations, the returned
//! count, what is refused, nor the destination's mapping and sync bracket:
//! one bracket, read-write if any operation of the call reads the
//! destination, and write-only otherwise, under all of them.
//! [`DrmBlender::last_paths`] tells which paths the last blend took.
//!
//! # The shadow
//!
//! The rules are those of `docs/drm-blender-shadow-options.md`, §2 to §7.
//! One call does three steps inside the destination's bracket:
//!
//! 1. **Refresh**, once and before the first operation: the whole clipped
//!    destination rectangle of every operation that reads the destination is
//!    copied from the destination's mapping to the shadow. The rectangle of
//!    an operation that only overwrites is not refreshed.
//! 2. **Blend** every operation, in order, into the shadow. Operations that
//!    only overwrite are written there with `composition_blend::copy_opaque`.
//! 3. **Copy** the whole clipped rectangle of every operation back to the
//!    destination, only after every operation and every close of a source
//!    has succeeded. Every pixel copied back was refreshed or overwritten.
//!
//! The rectangles are clipped as `composition_blend::blend` clips them. The
//! shadow is scratch space: nothing in it is used by a later call, so a
//! destination the producer has redrawn is always read again.
//!
//! The copy writes whole rectangles, where the in-place blend writes only
//! the runs the coverage map has set; the pixels written in addition hold the
//! value they had. An error from the call still means that the destination
//! may have been written, as for the other strategies, although with a shadow
//! only the final close of the destination can fail after a pixel of the
//! destination was written.
//!
//! [`ShadowSource`] says where a reading operation takes its source from:
//! the source's mapping (`Mapped`, S1 of the note), or a heap copy that the
//! blender makes first (`Copied`, S3). With `Copied` the source's read
//! bracket covers only that copy, the coverage map is built from the copy,
//! and the copy is made at every blend, because the blender is not told when
//! a source was redrawn. The copy is widened to whole runs of
//! `composition_blend::RUN` pixels, so that the coverage map, and with it the
//! returned count, is the one of the mapped source. An operation that only
//! overwrites is read once from its mapping under both.
//!
//! **Memory.** The shadow is `4 * capacity` bytes of heap, and `Copied` takes
//! a second block of the same size: 8294400 bytes each for a capacity of
//! 1920x1080 pixels, 2073600 bytes for 960x540. Both are allocated and
//! written once in [`DrmBlender::set_strategy`], never inside a blend, and
//! freed when another strategy is selected or the blender is dropped. A blend
//! also keeps one small record per operation, and the coverage-map words of
//! each source, which both grow once and are then reused as before.
//!
//! **Capacity.** A call needs the bounding box of the clipped destination
//! rectangles of its operations in the shadow, and with `Copied` the clipped
//! source rectangle of each reading operation, widened to whole runs, in the
//! second block. If either is more than the capacity, the whole call is
//! blended as under `Direct`, and [`DrmBlender::last_paths`] shows `in-place`
//! for it. A late frame is better than a refused one, so the call is not an
//! error; and a fallback that did not show would leave a late frame
//! unexplained, so the paths name it. The capacity does not grow by itself:
//! select the strategy again with a larger one after binding larger buffers.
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
    /// Host memory whose accesses can be made to fail.
    #[cfg(test)]
    Faulty(Faulty),
}

/// Host memory that counts its accesses and fails the start or the end of
/// the chosen one (the first is 1) with `EIO`.
#[cfg(test)]
#[derive(Debug, Default)]
struct Faulty {
    pixels: Vec<u32>,
    begins: u32,
    fail_begin: Option<u32>,
    fail_end: Option<u32>,
}

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Store::Dumb { dumb, .. } => f.debug_tuple("Dumb").field(dumb).finish(),
            Store::DmaBuf(map) => f.debug_tuple("DmaBuf").field(map).finish(),
            #[cfg(test)]
            Store::Host(px) => f.debug_tuple("Host").field(&px.len()).finish(),
            #[cfg(test)]
            Store::Faulty(faulty) => f.debug_tuple("Faulty").field(&faulty.begins).finish(),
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
    /// Host memory whose end fails.
    #[cfg(test)]
    HostBadEnd(&'a mut [u32]),
}

impl Store {
    fn begin(&mut self, access: SyncAccess) -> io::Result<Access<'_>> {
        match self {
            Store::Dumb { card, dumb } => Ok(Access::Dumb(card.map_dumb_buffer(dumb)?)),
            Store::DmaBuf(map) => Ok(Access::DmaBuf(map.begin(access)?)),
            #[cfg(test)]
            Store::Host(px) => Ok(Access::Host(px)),
            #[cfg(test)]
            Store::Faulty(faulty) => {
                faulty.begins += 1;
                if faulty.fail_begin == Some(faulty.begins) {
                    Err(io::Error::from_raw_os_error(5))
                } else if faulty.fail_end == Some(faulty.begins) {
                    Ok(Access::HostBadEnd(&mut faulty.pixels))
                } else {
                    Ok(Access::Host(&mut faulty.pixels))
                }
            }
        }
    }
}

impl Access<'_> {
    fn bytes(&self) -> &[u8] {
        match self {
            Access::Dumb(m) => m,
            Access::DmaBuf(a) => a.as_slice(),
            #[cfg(test)]
            Access::Host(px) | Access::HostBadEnd(px) => bytemuck::cast_slice(px),
        }
    }

    fn bytes_mut(&mut self) -> Option<&mut [u8]> {
        match self {
            Access::Dumb(m) => Some(m),
            Access::DmaBuf(a) => a.as_mut_slice(),
            #[cfg(test)]
            Access::Host(px) | Access::HostBadEnd(px) => Some(bytemuck::cast_slice_mut(px)),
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
            #[cfg(test)]
            Access::HostBadEnd(_) => Err(io::Error::from_raw_os_error(5)),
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
    /// A call with an operation that reads the destination is blended in a
    /// heap shadow and copied to the destination afterwards; a call without
    /// one is written as under [`BlendStrategy::Direct`]. See "The shadow" in
    /// the module documentation.
    Shadow {
        /// Where a reading operation takes its source from.
        source: ShadowSource,
        /// Pixels the shadow holds, 4 bytes each; with
        /// [`ShadowSource::Copied`] a second block of the same size is
        /// allocated. A call that needs more is blended as under
        /// [`BlendStrategy::Direct`], which [`DrmBlender::last_paths`] shows
        /// as `in-place`.
        capacity: usize,
    },
}

/// Where an operation that reads the destination takes its source from under
/// [`BlendStrategy::Shadow`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShadowSource {
    /// The source's mapping (S1 of `docs/drm-blender-shadow-options.md`, §7).
    Mapped,
    /// A heap copy of the operation's source rectangle that the blender makes
    /// at every blend (S3). The source's read bracket covers only the copy.
    Copied,
}

/// The paths the operations of one blend took; see
/// [`DrmBlender::last_paths`].
///
/// An operation counts for its path even if it wrote no pixel (a source that
/// is transparent throughout, say), but not if its rectangle is empty.
///
/// It is displayed as the names of the paths joined with `+`, in the order
/// `in-place`, `direct`, `shadow-s1`, `shadow-s3`, or as `-` if there are
/// none. A call that went through the shadow shows only the shadow's name,
/// whatever its operations are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlendPaths {
    in_place: bool,
    direct: bool,
    shadow_s1: bool,
    shadow_s3: bool,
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

    /// Whether the call was blended in the shadow with the sources read from
    /// their mappings ([`ShadowSource::Mapped`]).
    pub fn shadow_s1(self) -> bool {
        self.shadow_s1
    }

    /// Whether the call was blended in the shadow with the sources copied to
    /// heap first ([`ShadowSource::Copied`]).
    pub fn shadow_s3(self) -> bool {
        self.shadow_s3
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
        for (taken, name) in [
            (self.in_place, "in-place"),
            (self.direct, "direct"),
            (self.shadow_s1, "shadow-s1"),
            (self.shadow_s3, "shadow-s3"),
        ] {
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
    /// The heap of [`BlendStrategy::Shadow`]; empty under the others.
    scratch: Scratch,
}

/// The clipped window of one operation, as `composition_blend::blend` visits
/// it: `w` x `h` pixels from `(sx, sy)` of the source to `(dx, dy)` of the
/// destination. Empty (`w` or `h` zero) if nothing is visited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Window {
    sx: u32,
    sy: u32,
    dx: u32,
    dy: u32,
    w: u32,
    h: u32,
    /// First column and width of the window widened to whole coverage runs
    /// of the source, which is what a heap copy of the source holds.
    ex: u32,
    ew: u32,
}

impl Window {
    /// The window of `src_rect` placed at `dst_pos`, for a source and a
    /// destination of the given sizes. This is `composition_blend`'s private
    /// `window`, which `blend` and `copy_opaque` clip with; the byte-for-byte
    /// tests against the in-place path hold the two together.
    fn clip(
        src_rect: cb::Rect,
        (dx, dy): (u32, u32),
        (sw, sh): (u32, u32),
        (dw, dh): (u32, u32),
    ) -> Self {
        let sx0 = i64::from(src_rect.x.min(sw));
        let sy0 = i64::from(src_rect.y.min(sh));
        let sx1 = (i64::from(src_rect.x) + i64::from(src_rect.w)).min(i64::from(sw));
        let sy1 = (i64::from(src_rect.y) + i64::from(src_rect.h)).min(i64::from(sh));
        // The destination x of source x is x + shx.
        let shx = i64::from(dx) - i64::from(src_rect.x);
        let shy = i64::from(dy) - i64::from(src_rect.y);
        let lo_x = sx0.max(-shx);
        let hi_x = sx1.max(sx0).min(i64::from(dw) - shx);
        let lo_y = sy0.max(-shy);
        let hi_y = sy1.max(sy0).min(i64::from(dh) - shy);
        if hi_x <= lo_x || hi_y <= lo_y {
            return Self::default();
        }
        let ex = lo_x as u32 / cb::RUN * cb::RUN;
        let ex1 = (hi_x as u64).div_ceil(u64::from(cb::RUN)) * u64::from(cb::RUN);
        Self {
            sx: lo_x as u32,
            sy: lo_y as u32,
            dx: (lo_x + shx) as u32,
            dy: (lo_y + shy) as u32,
            w: (hi_x - lo_x) as u32,
            h: (hi_y - lo_y) as u32,
            ex,
            ew: ex1.min(u64::from(sw)) as u32 - ex,
        }
    }

    fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    fn rect(&self) -> cb::Rect {
        cb::Rect {
            x: self.sx,
            y: self.sy,
            w: self.w,
            h: self.h,
        }
    }
}

/// The memory of [`BlendStrategy::Shadow`]. `shadow` and `copy` are allocated
/// by [`DrmBlender::set_strategy`] and never resized by a blend.
#[derive(Debug, Default)]
struct Scratch {
    /// The shadow: `capacity` pixels. A call uses its first `bw * bh` words
    /// as a surface the size of its bounding box.
    shadow: Vec<u32>,
    /// The heap copy of one source rectangle at a time: `capacity` pixels
    /// with [`ShadowSource::Copied`], else empty.
    copy: Vec<u32>,
    /// The windows of the operations of the blend in progress, kept so that
    /// a blend does not allocate.
    windows: Vec<Window>,
    /// Pixels the last shadowed call refreshed.
    #[cfg(test)]
    refreshed: u64,
}

/// `pixels` words of heap, written once so that the first blend does not
/// take the page faults.
fn heap(pixels: usize) -> io::Result<Vec<u32>> {
    let mut block = Vec::new();
    block.try_reserve_exact(pixels).map_err(|_| {
        io::Error::new(
            io::ErrorKind::OutOfMemory,
            "no memory for the blender's shadow",
        )
    })?;
    block.resize(pixels, 0);
    Ok(block)
}

/// Copies `w` x `h` words from `(fx, fy)` of `from` to `(tx, ty)` of `to`,
/// row by row. The callers pass rectangles inside both.
fn copy_rows(
    (from, from_stride): (&[u32], usize),
    (fx, fy): (u32, u32),
    (to, to_stride): (&mut [u32], usize),
    (tx, ty): (u32, u32),
    (w, h): (u32, u32),
) {
    let w = w as usize;
    for row in 0..h as usize {
        let f = (fy as usize + row) * from_stride + fx as usize;
        let t = (ty as usize + row) * to_stride + tx as usize;
        to[t..t + w].copy_from_slice(&from[f..f + w]);
    }
}

/// The bounding box of a shadowed call in the destination: `(x, y, w, h)`.
type Bounds = (u32, u32, u32, u32);

impl DrmBlender {
    /// A blender with no buffer bound, blending in place.
    pub fn new() -> Self {
        Self::default()
    }

    /// Selects how the following blends write their operations.
    ///
    /// [`BlendStrategy::Shadow`] allocates its memory here, `4 * capacity`
    /// bytes, twice with [`ShadowSource::Copied`], and writes it once; no
    /// blend allocates or resizes it. If that fails the error is
    /// [`io::ErrorKind::OutOfMemory`], and the strategy and its memory are
    /// unchanged. Selecting any other strategy, or another capacity or
    /// source, frees the memory of the one before, after the new one was
    /// allocated. Selecting the strategy in use does nothing.
    pub fn set_strategy(&mut self, strategy: BlendStrategy) -> io::Result<()> {
        if strategy == self.strategy {
            return Ok(());
        }
        let (shadow, copy) = match strategy {
            BlendStrategy::Shadow { source, capacity } => (
                heap(capacity)?,
                match source {
                    ShadowSource::Mapped => Vec::new(),
                    ShadowSource::Copied => heap(capacity)?,
                },
            ),
            BlendStrategy::InPlace | BlendStrategy::Direct => (Vec::new(), Vec::new()),
        };
        self.scratch.shadow = shadow;
        self.scratch.copy = copy;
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
            Store::Faulty(faulty) => &faulty.pixels,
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
            Store::Faulty(faulty) => &mut faulty.pixels,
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
        scratch: &mut Scratch,
    ) -> Result<(u32, BlendPaths), BlendError> {
        let reads = plan
            .iter()
            .any(|p| cb::reads_destination(p.mode, p.plane_alpha));
        // Decided for the whole call, before anything is mapped. An operation
        // with an empty rectangle is skipped, so it does not ask for a shadow.
        let shadowed = match self.strategy {
            BlendStrategy::Shadow { source, .. }
                if ops.iter().zip(plan).any(|(op, p)| {
                    cb::reads_destination(p.mode, p.plane_alpha) && placement(op).is_some()
                }) =>
            {
                self.shadow_bounds(&db.layout, ops, plan, source, scratch)?
                    .map(|bounds| (source, bounds))
            }
            _ => None,
        };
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
            if let Some((source, bounds)) = shadowed {
                written = self.blend_shadowed(&mut dst, ops, plan, scratch, source, bounds)?;
                let placed = ops.iter().any(|op| placement(op).is_some());
                paths.shadow_s1 = placed && source == ShadowSource::Mapped;
                paths.shadow_s3 = placed && source == ShadowSource::Copied;
                return Ok((written, paths));
            }
            for (op, params) in ops.iter().zip(plan) {
                let Some((rect, pos)) = placement(op) else {
                    continue;
                };
                // Also under `Shadow`: a call without a reading operation,
                // and one above the capacity.
                let direct = self.strategy != BlendStrategy::InPlace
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

    /// Fills `scratch.windows` with the window of every operation and
    /// returns the bounding box of the call in the destination, or `None` if
    /// the call needs more than the capacity.
    fn shadow_bounds(
        &self,
        dlayout: &BufferLayout,
        ops: &[BlendOp],
        plan: &[Params],
        source: ShadowSource,
        scratch: &mut Scratch,
    ) -> Result<Option<Bounds>, BlendError> {
        scratch.windows.clear();
        // (x0, y0, x1, y1)
        let mut bounds: Option<(u32, u32, u32, u32)> = None;
        let mut fits = true;
        for (op, params) in ops.iter().zip(plan) {
            let mut win = Window::default();
            if let Some((rect, pos)) = placement(op) {
                let slayout = &self.bindings[self.index(op.src)?].layout;
                win = Window::clip(
                    rect,
                    pos,
                    (slayout.width, slayout.height),
                    (dlayout.width, dlayout.height),
                );
            }
            if !win.is_empty() {
                let (x1, y1) = (win.dx + win.w, win.dy + win.h);
                bounds = Some(match bounds {
                    None => (win.dx, win.dy, x1, y1),
                    Some((a, b, c, d)) => (a.min(win.dx), b.min(win.dy), c.max(x1), d.max(y1)),
                });
                if source == ShadowSource::Copied
                    && cb::reads_destination(params.mode, params.plane_alpha)
                    && u64::from(win.ew) * u64::from(win.h) > scratch.copy.len() as u64
                {
                    fits = false;
                }
            }
            scratch.windows.push(win);
        }
        let (x0, y0, x1, y1) = bounds.unwrap_or_default();
        let (w, h) = (x1 - x0, y1 - y0);
        if !fits || u64::from(w) * u64::from(h) > scratch.shadow.len() as u64 {
            return Ok(None);
        }
        Ok(Some((x0, y0, w, h)))
    }

    /// Refreshes the shadow from `dst`, blends every operation into it and
    /// copies the result to `dst`; see "The shadow" in the module
    /// documentation. `dst` is only read until every operation and every
    /// close of a source has succeeded. Returns the pixels blended.
    fn blend_shadowed(
        &mut self,
        dst: &mut SurfaceMut,
        ops: &[BlendOp],
        plan: &[Params],
        scratch: &mut Scratch,
        source: ShadowSource,
        (bx, by, bw, bh): Bounds,
    ) -> Result<u32, BlendError> {
        let dstride = dst.stride as usize;
        let windows = &scratch.windows;
        let copy = &mut scratch.copy;
        // `shadow_bounds` found the box within the capacity.
        let mut shadow = SurfaceMut {
            pixels: &mut scratch.shadow[..bw as usize * bh as usize],
            width: bw,
            height: bh,
            stride: bw,
        };

        // Refresh once, before the first operation, what a blend will read.
        #[cfg(test)]
        {
            scratch.refreshed = 0;
        }
        for (win, params) in windows.iter().zip(plan) {
            if win.is_empty() || !cb::reads_destination(params.mode, params.plane_alpha) {
                continue;
            }
            copy_rows(
                (dst.pixels, dstride),
                (win.dx, win.dy),
                (shadow.pixels, bw as usize),
                (win.dx - bx, win.dy - by),
                (win.w, win.h),
            );
            #[cfg(test)]
            {
                scratch.refreshed += u64::from(win.w) * u64::from(win.h);
            }
        }

        let mut written = 0u32;
        for ((op, params), win) in ops.iter().zip(plan).zip(windows) {
            let Some((rect, _)) = placement(op) else {
                continue;
            };
            let reads = cb::reads_destination(params.mode, params.plane_alpha);
            let copied = reads && source == ShadowSource::Copied && !win.is_empty();
            // Where the window is in the shadow (unused for an empty one).
            let pos = (win.dx.saturating_sub(bx), win.dy.saturating_sub(by));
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
                if win.is_empty() {
                    return Ok(0);
                }
                if !reads {
                    return cb::copy_opaque(&mut shadow, pos, &src, win.rect())
                        .map_err(blend_error);
                }
                if copied {
                    copy_rows(
                        (src.pixels, src.stride as usize),
                        (win.ex, win.sy),
                        (copy, win.ew as usize),
                        (0, 0),
                        (win.ew, win.h),
                    );
                    return Ok(0);
                }
                let map = if params.mode == SrcMode::Opaque {
                    None
                } else {
                    Some(build_map(&mut sb.map_words, &src, rect)?)
                };
                cb::blend(&mut shadow, pos, &src, win.rect(), params, map.as_ref())
                    .map_err(blend_error)
            })();
            let end = saccess.end();
            written = written.saturating_add(pixels?);
            end.map_err(platform)?;
            if copied {
                // The source is closed; blend from its heap copy, which
                // starts at a run boundary of the source.
                let src = Surface {
                    pixels: &copy[..win.ew as usize * win.h as usize],
                    width: win.ew,
                    height: win.h,
                    stride: win.ew,
                };
                let rect = cb::Rect {
                    x: win.sx - win.ex,
                    y: 0,
                    w: win.w,
                    h: win.h,
                };
                let map = if params.mode == SrcMode::Opaque {
                    None
                } else {
                    Some(build_map(&mut sb.map_words, &src, rect)?)
                };
                let pixels = cb::blend(&mut shadow, pos, &src, rect, params, map.as_ref())
                    .map_err(blend_error)?;
                written = written.saturating_add(pixels);
            }
        }

        // Every operation and every close of a source has succeeded, and the
        // rectangles are inside both surfaces: nothing below can fail.
        for win in windows {
            if !win.is_empty() {
                copy_rows(
                    (shadow.pixels, bw as usize),
                    (win.dx - bx, win.dy - by),
                    (dst.pixels, dstride),
                    (win.dx, win.dy),
                    (win.w, win.h),
                );
            }
        }
        Ok(written)
    }
}

impl Blender for DrmBlender {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        self.last_paths = BlendPaths::default();
        let mut plan = std::mem::take(&mut self.plan);
        let mut scratch = std::mem::take(&mut self.scratch);
        let result = self.prepare(dst, ops, &mut plan).and_then(|d| {
            let mut db = self.bindings.swap_remove(d);
            let result = self.blend_into(&mut db, ops, &plan, &mut scratch);
            self.bindings.push(db);
            result
        });
        self.plan = plan;
        self.scratch = scratch;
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
        let show = |in_place, direct| {
            BlendPaths {
                in_place,
                direct,
                ..BlendPaths::default()
            }
            .to_string()
        };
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

    // ---- The shadow: `docs/drm-blender-shadow-options.md`, §10, host list.

    const SOURCES: [ShadowSource; 2] = [ShadowSource::Mapped, ShadowSource::Copied];

    /// A value no test buffer holds; the shadow and the overlay copy are
    /// filled with it to show that nothing stale leaves them.
    const MARKER: u32 = 0x5AA5_C33C;

    fn shadow(mut b: DrmBlender, source: ShadowSource, capacity: usize) -> DrmBlender {
        b.set_strategy(BlendStrategy::Shadow { source, capacity })
            .unwrap();
        mark(&mut b);
        b
    }

    fn mark(b: &mut DrmBlender) {
        b.scratch.shadow.fill(MARKER);
        b.scratch.copy.fill(MARKER);
    }

    /// The path of the last blend as displayed.
    fn path(b: &DrmBlender) -> String {
        b.last_paths().to_string()
    }

    fn name(source: ShadowSource) -> &'static str {
        match source {
            ShadowSource::Mapped => "shadow-s1",
            ShadowSource::Copied => "shadow-s3",
        }
    }

    /// Address and capacity of the two heap blocks.
    fn blocks(b: &DrmBlender) -> [(*const u32, usize); 2] {
        [&b.scratch.shadow, &b.scratch.copy].map(|v| (v.as_ptr(), v.capacity()))
    }

    fn bind_faulty(b: &mut DrmBlender, id: u32, layout: BufferLayout, faulty: Faulty) {
        let binding = DrmBlender::binding(BufferId(id), layout, Store::Faulty(faulty)).unwrap();
        b.insert(binding).unwrap();
    }

    /// Three blenders with the same buffers: a 40x12 XRGB destination (1)
    /// of random pixels and ARGB sources 2 and 3 of 20x8 random pixels, with
    /// some transparent runs. In place, and the shadow with either source.
    fn trio(seed: u64, capacity: usize) -> [DrmBlender; 3] {
        let mut r = Rng(seed);
        let dst = r.words(40 * 12);
        let sources: Vec<Vec<u32>> = (0..2)
            .map(|_| {
                let mut px = r.words(20 * 8);
                px[20..40].fill(0);
                px
            })
            .collect();
        [None, Some(ShadowSource::Mapped), Some(ShadowSource::Copied)].map(|source| {
            let mut b = DrmBlender::new();
            b.bind_host(BufferId(1), layout(40, 12, XRGB), dst.clone());
            b.bind_host(BufferId(2), layout(20, 8, ARGB), sources[0].clone());
            b.bind_host(BufferId(3), layout(20, 8, ARGB), sources[1].clone());
            match source {
                Some(source) => shadow(b, source, capacity),
                None => b,
            }
        })
    }

    /// Blends `ops` in the three blenders of [`trio`] and checks that the
    /// shadowed ones give the in-place result. Returns them.
    fn same_as_in_place(seed: u64, ops: &[BlendOp]) -> [DrmBlender; 3] {
        let [mut a, mut s1, mut s3] = trio(seed, 40 * 12);
        let want = a.blend(BufferId(1), ops);
        assert!(want.is_ok());
        for b in [&mut s1, &mut s3] {
            assert_eq!(b.blend(BufferId(1), ops), want);
            for id in 1..=3 {
                assert_eq!(b.host_pixels(BufferId(id)), a.host_pixels(BufferId(id)));
            }
            assert!(!b.host_pixels(BufferId(1)).contains(&MARKER));
        }
        [a, s1, s3]
    }

    fn translucent(
        src: u32,
        (sx, sy): (i32, i32),
        (dx, dy): (i32, i32),
        (w, h): (u32, u32),
    ) -> BlendOp {
        op(
            src,
            Rect::new(sx, sy, w, h),
            Rect::new(dx, dy, w, h),
            BlendMode::Premultiplied,
        )
    }

    #[test]
    fn shadow_paths_are_displayed() {
        let show = |shadow_s1, shadow_s3| {
            BlendPaths {
                shadow_s1,
                shadow_s3,
                ..BlendPaths::default()
            }
            .to_string()
        };
        assert_eq!(show(true, false), "shadow-s1");
        assert_eq!(show(false, true), "shadow-s3");
        let all = BlendPaths {
            in_place: true,
            direct: true,
            shadow_s1: true,
            shadow_s3: false,
        };
        assert_eq!(all.to_string(), "in-place+direct+shadow-s1");
        assert!(all.shadow_s1() && !all.shadow_s3() && !all.is_empty());
    }

    #[test]
    fn window_clips_like_composition_blend() {
        // The pixels `cb::blend` writes are exactly the window's, for an
        // opaque source, whatever the clipping.
        let mut r = Rng(0x5eed_0000_0000_0a11);
        let mut empty = 0;
        for _ in 0..3000 {
            let (sw, sh, dw, dh) = (
                1 + r.below(40),
                1 + r.below(9),
                1 + r.below(40),
                1 + r.below(9),
            );
            let rect = cb::Rect {
                x: r.below(24),
                y: r.below(6),
                w: r.below(50),
                h: r.below(12),
            };
            let pos = (r.below(24), r.below(6));
            let win = Window::clip(rect, pos, (sw, sh), (dw, dh));
            let src = vec![0x00FF_FFFFu32; (sw * sh) as usize];
            let mut dst = vec![0u32; (dw * dh) as usize];
            let written = cb::copy_opaque(
                &mut SurfaceMut {
                    pixels: &mut dst,
                    width: dw,
                    height: dh,
                    stride: dw,
                },
                pos,
                &Surface {
                    pixels: &src,
                    width: sw,
                    height: sh,
                    stride: sw,
                },
                rect,
            )
            .unwrap();
            assert_eq!(written, win.w * win.h);
            empty += u32::from(win.is_empty());
            for y in 0..dh {
                for x in 0..dw {
                    let inside = !win.is_empty()
                        && (win.dx..win.dx + win.w).contains(&x)
                        && (win.dy..win.dy + win.h).contains(&y);
                    assert_eq!(dst[(y * dw + x) as usize] != 0, inside, "{win:?}");
                }
            }
            if !win.is_empty() {
                // Source and destination keep their offset, and the widened
                // columns are whole runs inside the source.
                assert_eq!(
                    i64::from(win.dx) - i64::from(win.sx),
                    i64::from(pos.0) - i64::from(rect.x)
                );
                assert_eq!(win.ex % cb::RUN, 0);
                assert!(win.ex <= win.sx && win.sx + win.w <= win.ex + win.ew);
                let end = win.ex + win.ew;
                assert!(end == sw || (end % cb::RUN == 0 && end <= sw));
                assert!(end - (win.sx + win.w) < cb::RUN);
            }
        }
        assert!(empty > 100 && empty < 2500, "{empty}");
    }

    /// §10 item 1: shadow and in place give identical bytes over the whole
    /// buffer, padding included, and the same return value.
    #[test]
    fn shadow_equals_in_place_byte_for_byte() {
        let padded = |width, height, format| BufferLayout {
            width,
            height,
            pitch: (width + 5) * 4,
            offset: 12,
            format,
        };
        let len = |l: &BufferLayout| (l.offset / 4 + l.stride() * l.height) as usize;
        for source in SOURCES {
            let mut r = Rng(0x5eed_0000_0000_0507);
            let (mut shadowed, mut fallen, mut all_opaque, mut clipped, mut several) =
                (0, 0, 0, 0, 0);
            for round in 0..3000 {
                let dl = padded(37, 11, if round % 2 == 0 { XRGB } else { ARGB });
                let pixels = r.words(len(&dl));
                let mut a = DrmBlender::new();
                // Some rounds with a capacity that many calls exceed.
                let capacity = if r.below(4) == 0 { 90 } else { 37 * 11 };
                let mut b = shadow(DrmBlender::new(), source, capacity);
                a.bind_host(BufferId(1), dl, pixels.clone());
                b.bind_host(BufferId(1), dl, pixels);
                for (id, format) in [(2, XRGB), (3, ARGB)] {
                    let sl = padded(41, 9, format);
                    let mut pixels = r.words(len(&sl));
                    // Transparent stretches, so that coverage runs are skipped.
                    for _ in 0..r.below(6) {
                        let at = r.below(pixels.len() as u32 - 60) as usize;
                        for p in &mut pixels[at..at + 60] {
                            *p &= 0x00FF_FFFF;
                        }
                    }
                    a.bind_host(BufferId(id), sl, pixels.clone());
                    b.bind_host(BufferId(id), sl, pixels);
                }

                let (mut reading, mut placed) = (false, 0);
                let ops: Vec<BlendOp> = (0..1 + r.below(4))
                    .map(|_| {
                        let src = 2 + r.below(2);
                        let mode = match r.below(4) {
                            0 | 2 if src == 3 => BlendMode::Premultiplied,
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
                            reading |= mode != BlendMode::Opaque || o.alpha != ALPHA_OPAQUE;
                            placed += 1;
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
                let paths = b.last_paths();
                let in_shadow = match source {
                    ShadowSource::Mapped => paths.shadow_s1(),
                    ShadowSource::Copied => paths.shadow_s3(),
                };
                assert!(!(paths.shadow_s1() && paths.shadow_s3()));
                if placed == 0 {
                    assert!(paths.is_empty());
                } else if !reading {
                    assert_eq!(path(&b), "direct", "{ops:?}");
                    all_opaque += 1;
                } else if in_shadow {
                    assert_eq!(path(&b), name(source), "{ops:?}");
                    shadowed += 1;
                    several += u32::from(placed > 1);
                } else {
                    assert!(paths.in_place(), "{ops:?}");
                    assert!(capacity == 90, "{ops:?}");
                    fallen += 1;
                }
            }
            for count in [shadowed, fallen, all_opaque, clipped, several] {
                assert!(count > 200, "{count}");
            }
        }
    }

    /// §10 item 2: two and three overlapping translucent operations in one
    /// call match in place; a refresh between operations would not.
    #[test]
    fn shadow_overlapping_translucent_operations_match_in_place() {
        let first = translucent(2, (0, 0), (4, 1), (20, 8));
        let second = translucent(3, (0, 0), (12, 3), (20, 8));
        let third = BlendOp {
            alpha: 0x6000,
            mode: BlendMode::Coverage,
            ..translucent(2, (2, 1), (10, 2), (16, 6))
        };
        for ops in [&[first, second][..], &[first, second, third]] {
            let [_, s1, s3] = same_as_in_place(0x5eed_0002, ops);
            assert_eq!(path(&s1), "shadow-s1");
            assert_eq!(path(&s3), "shadow-s3");
            // The overlap is refreshed with each rectangle, before the first
            // operation only.
            let area: u64 = ops
                .iter()
                .map(|o| u64::from(o.dst_rect.width * o.dst_rect.height))
                .sum();
            assert_eq!(s1.scratch.refreshed, area);
            assert_eq!(s3.scratch.refreshed, area);
        }
    }

    /// §10 item 3: distant rectangles with a marker in the shadow: no marker
    /// reaches the destination, and the pixels between them are untouched.
    #[test]
    fn shadow_distant_rectangles_leave_no_marker() {
        let left = translucent(2, (0, 0), (0, 0), (5, 3));
        let right = translucent(3, (3, 2), (33, 8), (7, 4));
        let [a, s1, s3] = same_as_in_place(0x5eed_0003, &[left, right]);
        let [before, ..] = trio(0x5eed_0003, 0);
        for b in [&a, &s1, &s3] {
            // Between the rectangles: the producer's pixels.
            for (x, y) in [(5, 0), (4, 3), (20, 6), (32, 8), (33, 7), (39, 0), (0, 11)] {
                let at = y * 40 + x;
                assert_eq!(
                    b.host_pixels(BufferId(1))[at],
                    before.host_pixels(BufferId(1))[at]
                );
            }
        }
        for b in [&s1, &s3] {
            // Only the two rectangles were refreshed, not their bounding box,
            // where the shadow still holds the marker.
            assert_eq!(b.scratch.refreshed, 5 * 3 + 7 * 4);
            assert_eq!(b.scratch.shadow[20 + 6 * 40], MARKER);
        }
    }

    /// §10 item 4: an opaque operation is not refreshed, alone and overlapped
    /// by a translucent one; a fill of a spare holding an old result gives
    /// the background exactly.
    #[test]
    fn shadow_does_not_refresh_an_opaque_operation() {
        let opaque = BlendOp {
            mode: BlendMode::Opaque,
            ..translucent(2, (0, 0), (2, 1), (20, 8))
        };
        // Alone: the direct path, and the shadow is not touched at all.
        let [_, s1, s3] = same_as_in_place(0x5eed_0004, &[opaque]);
        for b in [&s1, &s3] {
            assert_eq!(path(b), "direct");
            assert!(b.scratch.shadow.iter().all(|&p| p == MARKER));
            assert!(b.scratch.copy.iter().all(|&p| p == MARKER));
        }

        // Overlapped by a translucent one, before and after it: only the
        // translucent rectangle is refreshed.
        let over = translucent(3, (0, 0), (10, 3), (12, 6));
        for ops in [[opaque, over], [over, opaque]] {
            let [_, s1, s3] = same_as_in_place(0x5eed_0004, &ops);
            for (b, source) in [(&s1, ShadowSource::Mapped), (&s3, ShadowSource::Copied)] {
                assert_eq!(path(b), name(source));
                assert_eq!(b.scratch.refreshed, 12 * 6);
            }
        }

        // A fill: one opaque operation over a whole spare that holds an old
        // result.
        for source in SOURCES {
            let mut b = shadow(DrmBlender::new(), source, 64);
            let background: Vec<u32> = (0..32).map(|i| 0xFF00_0000 | (i * 0x01_0203)).collect();
            b.bind_host(BufferId(1), layout(8, 4, XRGB), vec![0xFFEE_DDCC; 32]);
            b.bind_host(BufferId(2), layout(8, 4, XRGB), background.clone());
            let fill = op(
                2,
                Rect::new(0, 0, 8, 4),
                Rect::new(0, 0, 8, 4),
                BlendMode::Opaque,
            );
            assert_eq!(b.blend(BufferId(1), &[fill]), Ok(32));
            assert_eq!(b.host_pixels(BufferId(1)), &background[..]);
            assert_eq!(path(&b), "direct");
        }
    }

    /// §10 item 5: two successive calls with a redrawn destination between
    /// them: the second result has nothing of the first.
    #[test]
    fn shadow_keeps_nothing_for_the_next_call() {
        let first = translucent(2, (0, 0), (4, 1), (20, 8));
        let second = translucent(3, (0, 0), (6, 2), (20, 8));
        let redrawn = Rng(0x5eed_0005).words(40 * 12);
        let [mut a, mut s1, mut s3] = trio(0x5eed_1005, 40 * 12);
        // In place sees only the redrawn frame and the second call.
        a.host_pixels_mut(BufferId(1)).copy_from_slice(&redrawn);
        let want = a.blend(BufferId(1), &[second]);
        for b in [&mut s1, &mut s3] {
            b.blend(BufferId(1), &[first]).unwrap();
            assert_ne!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
            b.host_pixels_mut(BufferId(1)).copy_from_slice(&redrawn);
            assert_eq!(b.blend(BufferId(1), &[second]), want);
            assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
        }
        // The same call again, without a redraw, blends over its own result
        // as in place does: the shadow is refreshed from the destination.
        let twice = a.blend(BufferId(1), &[second]);
        for b in [&mut s1, &mut s3] {
            assert_eq!(b.blend(BufferId(1), &[second]), twice);
            assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
        }
    }

    /// Blenders like [`trio`]'s, with `faulty` as the store of `buffer`.
    fn trio_with(seed: u64, buffer: u32, faulty: impl Fn() -> Faulty) -> [DrmBlender; 3] {
        trio(seed, 40 * 12).map(|mut b| {
            let layout = b.layout(BufferId(buffer)).unwrap();
            let pixels = b.host_pixels(BufferId(buffer)).to_vec();
            assert!(b.unbind(BufferId(buffer)));
            bind_faulty(&mut b, buffer, layout, Faulty { pixels, ..faulty() });
            b
        })
    }

    /// §10 item 6: a source failing at the second operation leaves the
    /// destination byte-identical; in place, the first operation is in it.
    #[test]
    fn shadow_source_failing_at_the_second_operation_writes_nothing() {
        let first = translucent(2, (0, 0), (4, 1), (20, 8));
        let second = translucent(3, (0, 0), (12, 3), (20, 8));
        let [before, ..] = trio(0x5eed_0006, 0);
        let before = before.host_pixels(BufferId(1));
        let [mut only_first, ..] = trio(0x5eed_0006, 0);
        only_first.blend(BufferId(1), &[first]).unwrap();
        assert_ne!(only_first.host_pixels(BufferId(1)), before);

        let failing = || Faulty {
            fail_begin: Some(1),
            ..Faulty::default()
        };
        let [mut a, mut s1, mut s3] = trio_with(0x5eed_0006, 3, failing);
        for b in [&mut a, &mut s1, &mut s3] {
            assert_eq!(
                b.blend(BufferId(1), &[first, second]),
                Err(BlendError::Platform(5))
            );
            assert!(b.last_paths().is_empty());
        }
        // Today's in-place behaviour: the first operation is in the
        // destination.
        assert_eq!(
            a.host_pixels(BufferId(1)),
            only_first.host_pixels(BufferId(1))
        );
        // With a shadow the destination still holds the producer's frame.
        assert_eq!(s1.host_pixels(BufferId(1)), before);
        assert_eq!(s3.host_pixels(BufferId(1)), before);

        // The next call, after the failure, is a whole one again.
        let mut whole = only_first;
        whole.blend(BufferId(1), &[second]).unwrap();
        for b in [&mut s1, &mut s3] {
            mark(b);
            b.blend(BufferId(1), &[first, second]).unwrap();
            assert_eq!(b.host_pixels(BufferId(1)), whole.host_pixels(BufferId(1)));
        }
    }

    /// §10 item 7: a failed close of a source prevents the copy; a failed
    /// close of the destination is reported.
    #[test]
    fn shadow_failed_closes() {
        let first = translucent(2, (0, 0), (4, 1), (20, 8));
        let second = translucent(3, (0, 0), (12, 3), (20, 8));
        let [before, ..] = trio(0x5eed_0007, 0);
        let before = before.host_pixels(BufferId(1));
        let [mut done, ..] = trio(0x5eed_0007, 0);
        done.blend(BufferId(1), &[first, second]).unwrap();

        // The close of the second, and last, source fails.
        let bad_end = || Faulty {
            fail_end: Some(1),
            ..Faulty::default()
        };
        let [mut a, mut s1, mut s3] = trio_with(0x5eed_0007, 3, bad_end);
        for b in [&mut a, &mut s1, &mut s3] {
            assert_eq!(
                b.blend(BufferId(1), &[first, second]),
                Err(BlendError::Platform(5))
            );
            assert!(b.last_paths().is_empty());
        }
        // In place both operations are in the destination by then.
        assert_eq!(a.host_pixels(BufferId(1)), done.host_pixels(BufferId(1)));
        assert_eq!(s1.host_pixels(BufferId(1)), before);
        assert_eq!(s3.host_pixels(BufferId(1)), before);

        // The close of the destination fails: reported, after the copy.
        let [mut a, mut s1, mut s3] = trio_with(0x5eed_0007, 1, bad_end);
        for b in [&mut a, &mut s1, &mut s3] {
            assert_eq!(
                b.blend(BufferId(1), &[first, second]),
                Err(BlendError::Platform(5))
            );
            assert!(b.last_paths().is_empty());
            assert_eq!(b.host_pixels(BufferId(1)), done.host_pixels(BufferId(1)));
        }

        // One destination bracket per call, and one per source and operation.
        let counting = Faulty::default;
        for buffer in [1, 3] {
            for b in &mut trio_with(0x5eed_0007, buffer, counting) {
                b.blend(BufferId(1), &[first, second, second]).unwrap();
                let begins = match &b
                    .bindings
                    .iter()
                    .find(|x| x.id == BufferId(buffer))
                    .unwrap()
                    .store
                {
                    Store::Faulty(faulty) => faulty.begins,
                    _ => unreachable!(),
                };
                assert_eq!(begins, if buffer == 1 { 1 } else { 2 });
            }
        }
    }

    /// §10 item 8, first part: the setter allocates, and no blend does.
    #[test]
    fn shadow_memory_is_allocated_by_the_setter_only() {
        for source in SOURCES {
            let strategy = BlendStrategy::Shadow {
                source,
                capacity: 40 * 12,
            };
            let [_, _, mut b] = trio(0x5eed_0008, 0);
            b.set_strategy(BlendStrategy::InPlace).unwrap();
            assert_eq!(blocks(&b).map(|(_, capacity)| capacity), [0, 0]);
            b.set_strategy(strategy).unwrap();
            assert_eq!(b.strategy(), strategy);
            // Written once, and of the size asked for.
            assert!(b.scratch.shadow.iter().all(|&p| p == 0));
            assert_eq!(b.scratch.shadow.len(), 40 * 12);
            let copy = if source == ShadowSource::Copied {
                40 * 12
            } else {
                0
            };
            assert_eq!(b.scratch.copy.len(), copy);
            let before = blocks(&b);
            assert_eq!(before.map(|(_, capacity)| capacity), [40 * 12, copy]);

            // Selecting it again keeps the blocks.
            b.set_strategy(strategy).unwrap();
            assert_eq!(blocks(&b), before);

            let small = translucent(2, (0, 0), (4, 1), (20, 8));
            let whole = translucent(3, (0, 0), (-3, -2), (60, 30));
            let opaque = BlendOp {
                mode: BlendMode::Opaque,
                ..small
            };
            let unknown = BlendOp {
                src: BufferId(9),
                ..small
            };
            for ops in [
                &[small][..],
                &[small, whole, opaque],
                &[opaque],
                &[],
                &[small, unknown],
                &[whole, small, small, whole, small, opaque, whole],
            ] {
                let _ = b.blend(BufferId(1), ops);
                assert_eq!(blocks(&b), before, "{ops:?}");
                assert_eq!(b.scratch.shadow.len(), 40 * 12);
                assert_eq!(b.scratch.copy.len(), copy);
            }

            // An allocation that fails leaves the strategy and its memory.
            let error = b
                .set_strategy(BlendStrategy::Shadow {
                    source,
                    capacity: usize::MAX,
                })
                .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::OutOfMemory);
            assert_eq!(b.strategy(), strategy);
            assert_eq!(blocks(&b), before);
            assert_eq!(b.blend(BufferId(1), &[small]), Ok(140));
            assert_eq!(path(&b), name(source));

            // Another strategy frees it.
            b.set_strategy(BlendStrategy::Direct).unwrap();
            assert_eq!(blocks(&b).map(|(_, capacity)| capacity), [0, 0]);
        }
        // From in place, a failed allocation leaves in place.
        let mut b = DrmBlender::new();
        for source in SOURCES {
            assert!(b
                .set_strategy(BlendStrategy::Shadow {
                    source,
                    capacity: usize::MAX / 2,
                })
                .is_err());
            assert_eq!(b.strategy(), BlendStrategy::InPlace);
        }
    }

    /// §10 item 8, second part: above the capacity the call is blended as
    /// `Direct` would, and the paths show it.
    #[test]
    fn shadow_above_the_capacity_blends_in_place_and_shows_it() {
        // 16x6 at (10, 3) and 5x3 at (30, 1): a bounding box of 25x8. The
        // source rectangles are whole runs or smaller than the box.
        let near = translucent(2, (0, 0), (10, 3), (16, 6));
        let far = translucent(3, (4, 2), (30, 1), (5, 3));
        let opaque = BlendOp {
            mode: BlendMode::Opaque,
            ..far
        };
        for source in SOURCES {
            for (ops, need) in [
                (&[near][..], 16 * 6),
                (&[near, far], 25 * 8),
                (&[near, opaque], 25 * 8),
            ] {
                for (capacity, fits) in [(need, true), (need - 1, false), (0, false)] {
                    let [mut a, ..] = trio(0x5eed_0018, 0);
                    let [_, _, b] = trio(0x5eed_0018, 0);
                    let mut b = shadow(b, source, capacity);
                    let want = a.blend(BufferId(1), ops);
                    let before = blocks(&b);
                    assert_eq!(b.blend(BufferId(1), ops), want);
                    assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
                    assert_eq!(blocks(&b), before);
                    let with_opaque = ops.len() == 2 && ops[1] == opaque;
                    let want = match (fits, with_opaque) {
                        (true, _) => name(source),
                        (false, false) => "in-place",
                        (false, true) => "in-place+direct",
                    };
                    assert_eq!(path(&b), want, "{ops:?} with {capacity}");
                    if !fits {
                        // The fallback does not use the shadow.
                        assert!(b.scratch.shadow.iter().all(|&p| p == MARKER));
                        assert!(b.scratch.copy.iter().all(|&p| p == MARKER));
                    }
                }
            }
        }

        // With a copied source, the source rectangle widened to whole runs
        // counts too: columns 17 to 19 of a 20-pixel source are the run from
        // 16, 4 pixels wide, over 8 rows, for a destination box of 3x8.
        let narrow = translucent(2, (17, 0), (1, 1), (3, 8));
        for (source, capacity, want) in [
            (ShadowSource::Mapped, 24, "shadow-s1"),
            (ShadowSource::Mapped, 23, "in-place"),
            (ShadowSource::Copied, 32, "shadow-s3"),
            (ShadowSource::Copied, 31, "in-place"),
        ] {
            let [mut a, _, b] = trio(0x5eed_0028, 0);
            let mut b = shadow(b, source, capacity);
            assert_eq!(
                b.blend(BufferId(1), &[narrow]),
                a.blend(BufferId(1), &[narrow])
            );
            assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
            assert_eq!(path(&b), want, "{source:?} with {capacity}");
        }
    }

    /// §10 item 8, third part: unbind and rebind at a larger size.
    #[test]
    fn shadow_after_unbinding_and_rebinding_larger() {
        for source in SOURCES {
            let mut r = Rng(0x5eed_0038);
            let small = r.words(8 * 4);
            let large = r.words(32 * 16);
            let overlay = r.words(32 * 16);
            let mut a = DrmBlender::new();
            // Room for the 8x4 destination, and for the 16x4 that a copied
            // source rectangle of 8x4 is widened to.
            let mut b = shadow(DrmBlender::new(), source, 16 * 4);
            for x in [&mut a, &mut b] {
                x.bind_host(BufferId(1), layout(8, 4, XRGB), small.clone());
                x.bind_host(BufferId(2), layout(32, 16, ARGB), overlay.clone());
            }
            let whole = translucent(2, (0, 0), (0, 0), (32, 16));
            assert_eq!(
                b.blend(BufferId(1), &[whole]),
                a.blend(BufferId(1), &[whole])
            );
            assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
            assert_eq!(path(&b), name(source));

            // The destination comes back larger; the shadow does not grow by
            // itself, so the call is blended in place, correctly.
            let before = blocks(&b);
            for x in [&mut a, &mut b] {
                assert!(x.unbind(BufferId(1)));
                x.bind_host(BufferId(1), layout(32, 16, XRGB), large.clone());
            }
            assert_eq!(blocks(&b), before);
            assert_eq!(
                b.blend(BufferId(1), &[whole]),
                a.blend(BufferId(1), &[whole])
            );
            assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
            assert_eq!(path(&b), "in-place");
            assert_eq!(blocks(&b), before);
            // A part that fits still goes through the shadow.
            let part = translucent(2, (3, 2), (20, 9), (8, 4));
            assert_eq!(b.blend(BufferId(1), &[part]), a.blend(BufferId(1), &[part]));
            assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
            assert_eq!(path(&b), name(source));

            // The client selects the larger capacity; the whole call fits.
            for x in [&mut a, &mut b] {
                x.host_pixels_mut(BufferId(1)).copy_from_slice(&large);
            }
            let mut b = shadow(b, source, 32 * 16);
            assert_eq!(b.scratch.shadow.len(), 32 * 16);
            assert_eq!(
                b.blend(BufferId(1), &[whole]),
                a.blend(BufferId(1), &[whole])
            );
            assert_eq!(b.host_pixels(BufferId(1)), a.host_pixels(BufferId(1)));
            assert_eq!(path(&b), name(source));
        }
    }

    /// The shadow changes nothing in what is refused, and a refusal writes
    /// nothing and reads nothing.
    #[test]
    fn shadow_refusals_write_nothing() {
        let o = translucent(2, (0, 0), (1, 1), (4, 2));
        let unknown = BlendOp {
            src: BufferId(7),
            ..o
        };
        let selfie = BlendOp {
            src: BufferId(1),
            ..o
        };
        for source in SOURCES {
            let mut b = shadow(host(XRGB, ARGB, 0x0010_2030, 0x8040_2010), source, 32);
            for (dst, ops, error) in [
                (9, &[o][..], BlendError::UnknownBuffer(BufferId(9))),
                (1, &[o, unknown], BlendError::UnknownBuffer(BufferId(7))),
                (1, &[o, selfie], BlendError::Unsupported),
            ] {
                assert_eq!(b.blend(BufferId(dst), ops), Err(error));
                assert!(b.last_paths().is_empty());
                assert_eq!(b.host_pixels(BufferId(1)), &[0x0010_2030; 32]);
                assert!(b.scratch.shadow.iter().all(|&p| p == MARKER));
            }
            let mut b = shadow(host(XRGB, XRGB, 0x0010_2030, 0xFFFF_FFFF), source, 32);
            assert_eq!(b.blend(BufferId(1), &[o]), Err(BlendError::Unsupported));
            assert_eq!(b.host_pixels(BufferId(1)), &[0x0010_2030; 32]);
        }
    }
}
