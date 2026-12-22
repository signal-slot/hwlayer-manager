//! Pre-composition: blending layers in place into the layer beneath them.
//!
//! When a frame has more visible layers than the output has planes, the
//! engine can blend some of them into the buffer of the layer below and show
//! that buffer on one plane (`docs/precomposition-design.md`). This is not
//! hardware composition, and it never happens unasked:
//!
//! - the client names the layers that may be blended, per frame
//!   ([`crate::Engine::validate_with`]);
//! - the producer of the buffer written into allowed it
//!   ([`crate::Engine::register_engine_writable`]);
//! - the backend can do it ([`crate::DisplayBackend::can_blend`]).
//!
//! A [`Composition`] is one *target* layer and the contiguous run of layers
//! directly above it. The plan reports it apart from its plane assignments
//! ([`crate::Plan::composition`]), so counting assignments counts hardware
//! planes only.

use crate::limits::MAX_LAYERS;
use crate::planner::{clip_to_output, BufferLookup};
use crate::types::{BlendMode, BufferId, Frame, Layer, Rect, Size, Transform, ALPHA_OPAQUE};

const _: () = assert!(MAX_LAYERS <= 32);

/// A set of layers of one frame, by their index in [`Frame::layers`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LayerMask(u32);

impl LayerMask {
    /// No layer.
    pub const NONE: Self = Self(0);
    /// Every layer.
    pub const ALL: Self = Self(u32::MAX);

    /// The set with the given bits: bit `n` is the layer with index `n`.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// The bits of the set.
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// The set with `layer` added. An index no frame can have adds nothing.
    pub const fn with(self, layer: usize) -> Self {
        if layer < MAX_LAYERS {
            Self(self.0 | 1 << layer)
        } else {
            self
        }
    }

    /// Whether `layer` is in the set.
    pub const fn contains(self, layer: usize) -> bool {
        layer < MAX_LAYERS && self.0 & (1 << layer) != 0
    }

    /// Whether the set is empty.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Number of layers in the set.
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }
}

/// Layers a plan blends into the buffer of the layer beneath them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Composition {
    target: u8,
    layers: LayerMask,
}

impl Composition {
    /// Index in the frame of the layer whose buffer is written into. It is
    /// on a plane.
    pub const fn target(&self) -> usize {
        self.target as usize
    }

    /// The layers blended into it. None of them is on a plane.
    pub const fn layers(&self) -> LayerMask {
        self.layers
    }
}

/// One layer to blend into the target buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlendOp {
    /// Buffer to read.
    pub source: BufferId,
    /// Region to read, in pixels of `source`.
    pub source_rect: Rect,
    /// Region to write, in pixels of the target buffer; the same size as
    /// `source_rect`.
    pub target_rect: Rect,
    /// Constant alpha of the layer, [`ALPHA_OPAQUE`] for none.
    pub alpha: u16,
    /// How the layer's pixels combine with the target's.
    pub blend: BlendMode,
}

/// Why a backend could not blend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlendError {
    /// The backend does not blend, or not these buffers.
    Unsupported,
    /// The buffer was not imported into this backend.
    UnknownBuffer(BufferId),
    /// A platform error, with a backend-defined code such as `errno`.
    Platform(i32),
}

/// Why a layer the client allowed to be blended cannot be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComposeBlocker {
    /// The layer is not among those the client allowed to be blended.
    NotAllowed,
    /// The layer would be the target, but its buffer was not registered as
    /// engine-writable.
    TargetNotWritable,
    /// The layer would be the target, but it is translucent: what is
    /// beneath it would show through the blended result wrongly.
    TargetNotOpaque,
    /// The layer is scaled.
    Scaled,
    /// The layer is rotated or reflected.
    Transformed,
    /// Part of the layer is outside the target layer.
    OutsideTarget,
    /// The target's buffer is used by another layer of the frame too, which
    /// would show the blended pixels.
    TargetShared,
    /// The backend cannot blend this layer's buffer into the target's.
    Backend,
}

/// Indices of the layers visible on the output, from bottom to top.
pub(crate) struct Stack {
    order: [u8; MAX_LAYERS],
    count: usize,
}

impl Stack {
    /// The stack of a frame the planner found well-formed.
    pub(crate) fn new(frame: &Frame<'_>, output: Size) -> Self {
        let mut stack = Self {
            order: [0; MAX_LAYERS],
            count: 0,
        };
        for (index, layer) in frame.layers.iter().enumerate().take(MAX_LAYERS) {
            if visible(layer, output).is_none() {
                continue;
            }
            // Insertion after every layer that is not above keeps layers of
            // equal z in frame order, as the planner stacks them.
            let mut at = stack.count;
            while at > 0 && frame.layers[stack.order[at - 1] as usize].z_order > layer.z_order {
                stack.order[at] = stack.order[at - 1];
                at -= 1;
            }
            stack.order[at] = index as u8;
            stack.count += 1;
        }
        stack
    }

    pub(crate) fn len(&self) -> usize {
        self.count
    }

    /// The composition of the layers at positions `low + 1 ..= high` into
    /// the one at `low`, or the layer that prevents it and why.
    pub(crate) fn compose<L: BufferLookup>(
        &self,
        frame: &Frame<'_>,
        output: Size,
        buffers: &L,
        allowed: LayerMask,
        (low, high): (usize, usize),
        can_blend: impl Fn(BufferId, &BlendOp) -> bool,
    ) -> Result<Composition, (usize, ComposeBlocker)> {
        let target_index = self.order[low] as usize;
        let mut composition = Composition {
            target: target_index as u8,
            layers: LayerMask::NONE,
        };
        // What the client asked for is looked at first: a run it did not
        // allow says nothing about why the ones it did allow are impossible.
        let blended = || {
            self.order[low + 1..=high]
                .iter()
                .map(|index| *index as usize)
        };
        for index in blended() {
            if !allowed.contains(index) {
                return Err((index, ComposeBlocker::NotAllowed));
            }
            composition.layers = composition.layers.with(index);
        }
        let target = &frame.layers[target_index];
        let refuse = |blocker| Err((target_index, blocker));
        if !buffers.engine_writable(target.buffer) {
            return refuse(ComposeBlocker::TargetNotWritable);
        }
        let opaque = target.blend == BlendMode::Opaque
            || buffers
                .buffer_info(target.buffer)
                .is_some_and(|info| info.format.is_known_opaque());
        if !opaque || target.alpha != ALPHA_OPAQUE {
            return refuse(ComposeBlocker::TargetNotOpaque);
        }
        one_to_one(target).map_err(|blocker| (target_index, blocker))?;
        let shared = |(index, layer): (usize, &Layer)| {
            index != target_index && layer.buffer == target.buffer
        };
        if frame.layers.iter().enumerate().any(shared) {
            return refuse(ComposeBlocker::TargetShared);
        }
        for index in blended() {
            let layer = &frame.layers[index];
            one_to_one(layer).map_err(|blocker| (index, blocker))?;
            let op =
                blend_op(target, layer, output).ok_or((index, ComposeBlocker::OutsideTarget))?;
            if !can_blend(target.buffer, &op) {
                return Err((index, ComposeBlocker::Backend));
            }
        }
        Ok(composition)
    }

    /// Calls `each` with the blend of every layer of `composition`, from
    /// bottom to top.
    pub(crate) fn for_each_op<E>(
        &self,
        frame: &Frame<'_>,
        output: Size,
        composition: Composition,
        mut each: impl FnMut(&BlendOp) -> Result<(), E>,
    ) -> Result<(), E> {
        let target = &frame.layers[composition.target()];
        for index in &self.order[..self.count] {
            let index = *index as usize;
            if !composition.layers.contains(index) {
                continue;
            }
            // The composition was made from this frame, so the layer has a
            // blend.
            if let Some(op) = blend_op(target, &frame.layers[index], output) {
                each(&op)?;
            }
        }
        Ok(())
    }
}

/// The part of a layer that is on the output: source and destination.
fn visible(layer: &Layer, output: Size) -> Option<(Rect, Rect)> {
    clip_to_output(layer, output).ok().flatten()
}

fn one_to_one(layer: &Layer) -> Result<(), ComposeBlocker> {
    if layer.transform != Transform::Normal {
        return Err(ComposeBlocker::Transformed);
    }
    if (layer.source.width, layer.source.height)
        != (layer.destination.width, layer.destination.height)
    {
        return Err(ComposeBlocker::Scaled);
    }
    Ok(())
}

/// The blend of `layer` into `target`, both one to one, or `None` if a
/// visible part of `layer` is outside `target`.
fn blend_op(target: &Layer, layer: &Layer, output: Size) -> Option<BlendOp> {
    let (target_source, on) = visible(target, output)?;
    let (source_rect, at) = visible(layer, output)?;
    // Both are inside the output here, so the sums stay in range.
    let right = |r: &Rect| r.x as i64 + r.width as i64;
    let bottom = |r: &Rect| r.y as i64 + r.height as i64;
    if at.x < on.x || at.y < on.y || right(&at) > right(&on) || bottom(&at) > bottom(&on) {
        return None;
    }
    Some(BlendOp {
        source: layer.buffer,
        source_rect,
        target_rect: Rect::new(
            target_source.x + (at.x - on.x),
            target_source.y + (at.y - on.y),
            at.width,
            at.height,
        ),
        alpha: layer.alpha,
        blend: layer.blend,
    })
}
