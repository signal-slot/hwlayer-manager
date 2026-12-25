//! The contract of a pre-composition blender
//! (`docs/precomposition-design.md`, §6.1).
//!
//! When a plan has a [`crate::Composition`], [`crate::Engine::commit_with_blender`]
//! asks a [`Blender`] to blend the layers *U1 … Un* into the buffer of the
//! destination layer *D* before it commits the frame. Only the platform can
//! map a buffer's memory and maintain the caches around the access, so the
//! core sees opaque [`BufferId`]s here as everywhere else, and the blender
//! is implemented by the platform (`composition-drm` over mapped dumb
//! buffers and DMA-BUFs, an MCU backend over its own addresses).
//!
//! The blender is synchronous: when [`Blender::blend`] returns, the sources
//! are no longer read, and the engine reports their buffers
//! [`crate::DisplayEvent::Released`] then (§5).

use crate::types::{BlendMode, BufferId, Rect};

/// One source blended over the destination buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BlendOp {
    /// Buffer read, the buffer of the blended layer.
    pub src: BufferId,
    /// Region of `src` read, in its pixels, already clipped.
    pub src_rect: Rect,
    /// Region of the destination written, in its pixels, already clipped.
    /// Same size as `src_rect`: blended layers are unscaled.
    pub dst_rect: Rect,
    /// Constant alpha of the layer, [`crate::ALPHA_OPAQUE`] for none.
    pub alpha: u16,
    /// How the source's pixels combine with the destination's.
    pub mode: BlendMode,
}

/// Why a blend did not happen, or did not complete.
///
/// After a failed [`Blender::blend`] the destination holds whatever the
/// blender left; the engine counts it blended anyway and refuses to blend
/// into it again until the producer redraws it (§5), or until
/// [`crate::Engine::fill_buffer`] fills it from a background buffer (an
/// [`BlendMode::Opaque`] copy through this same trait).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlendError {
    /// The plan has a composition but no blender was given to the commit.
    /// Nothing was written.
    NoBlender,
    /// The blender cannot access this buffer (not mapped, not imported).
    UnknownBuffer(BufferId),
    /// The blender does not implement a format or a blend mode of the
    /// operation.
    Unsupported,
    /// A platform-specific failure, such as an errno of a cache operation.
    Platform(i32),
}

/// Blends layers into the buffer beneath them; implemented by the platform.
pub trait Blender {
    /// Blends `src` over `dst` for each operation, in order. Rectangles are
    /// in buffer pixels and already clipped. Returns the pixels written.
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError>;
}

/// A borrowed blender, so that the client keeps it while the engine uses it.
impl<B: Blender + ?Sized> Blender for &mut B {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        (**self).blend(dst, ops)
    }
}
