//! C ABI of the composition engine.
//!
//! The C side supplies a backend as a table of functions
//! ([`ce_backend_ops`]) and the storage for the engine; this crate wraps
//! [`composition_core::Engine`] around it. The declarations here must match
//! `include/composition_engine.h`, which is written by hand; `ce_abi_check`
//! lets a C program verify the structure sizes.
//!
//! This is the one crate that needs `unsafe`: it dereferences pointers handed
//! over by C. Each function states what it requires of them.

#![cfg_attr(not(feature = "std"), no_std)]
#![allow(unsafe_code)]
#![allow(non_camel_case_types)]
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::mem::{align_of, size_of, MaybeUninit};

use composition_core::limits::{
    MAX_BUFFERS, MAX_FORMATS, MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES, MAX_RESOURCE_GROUPS,
};
use composition_core::{
    AdviceError, AdviseOptions, Assignment, BackendError, BackendEvent, BlendError, BlendMode,
    BlendOp, Blocker, BufferId, BufferInfo, BufferLookup, BufferState, Capabilities,
    ComposeBlocker, ComposeTarget, DisplayBackend, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, LayerMask, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, Placement,
    Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, PresentError, ReadinessState, ReadyToken, Rect,
    RejectReasons, ResourceGroup, ScaleLimits, SearchLimits, Size, SubmissionId, Transform,
    Verdict, Zpos, MAX_CANDIDATES,
};

/// Status code: zero for success, negative otherwise.
pub type ce_status = i32;

/// Success.
pub const CE_OK: ce_status = 0;
/// A pointer was null or a value out of range.
pub const CE_ERR_INVALID_ARGUMENT: ce_status = -1;
/// The backend has no such output.
pub const CE_ERR_UNKNOWN_OUTPUT: ce_status = -10;
/// More layers than the engine supports.
pub const CE_ERR_TOO_MANY_LAYERS: ce_status = -11;
/// The buffer is not registered.
pub const CE_ERR_UNKNOWN_BUFFER: ce_status = -12;
/// A source rectangle is empty or outside its buffer.
pub const CE_ERR_INVALID_SOURCE: ce_status = -13;
/// A destination rectangle is empty or not on the output.
pub const CE_ERR_INVALID_DESTINATION: ce_status = -14;
/// No legal plane assignment exists.
pub const CE_ERR_NO_PLANE: ce_status = -15;
/// The backend rejected every assignment tried.
pub const CE_ERR_BACKEND_REJECTED: ce_status = -16;
/// The planning search hit its limits.
pub const CE_ERR_SEARCH_LIMIT: ce_status = -17;
/// A layer reaches beyond the output and cannot be clipped exactly.
pub const CE_ERR_CANNOT_CLIP: ce_status = -18;
/// `ce_advise`: no plane takes the composition target on this output.
pub const CE_ERR_NO_COMPOSE_PLANE: ce_status = -19;
/// `ce_present_blending`: neither the planes nor a blend fit the frame.
pub const CE_ERR_NO_COMPOSITION: ce_status = -20;
/// The buffer identifier is already registered.
pub const CE_ERR_DUPLICATE_BUFFER: ce_status = -30;
/// No room for another buffer.
pub const CE_ERR_BUFFER_TABLE_FULL: ce_status = -31;
/// The buffer is submitted or on screen.
pub const CE_ERR_BUFFER_IN_USE: ce_status = -32;
/// The buffer is still being drawn.
pub const CE_ERR_BUFFER_NOT_READY: ce_status = -33;
/// The buffer is not being drawn.
pub const CE_ERR_BUFFER_NOT_WRITABLE: ce_status = -34;
/// A submission is still waiting to be latched.
pub const CE_ERR_BUSY: ce_status = -35;
/// More outputs in use than the engine tracks.
pub const CE_ERR_TOO_MANY_OUTPUTS: ce_status = -36;
/// More buffers in a submission than the engine tracks.
pub const CE_ERR_TOO_MANY_BUFFERS: ce_status = -37;
/// The event queue is full; poll events and retry.
pub const CE_ERR_EVENT_QUEUE_FULL: ce_status = -38;
/// The backend reported a latch that matches no pending submission.
pub const CE_ERR_UNEXPECTED_LATCH: ce_status = -39;
/// `ce_buffer_release_fd`: no release fence to hand over (no hooks, no
/// `CE_EVENT_RELEASED` since the last take, or the backend has none).
pub const CE_ERR_NO_RELEASE_FENCE: ce_status = -40;
/// The buffer holds blended layers the frame does not have.
pub const CE_ERR_ALREADY_BLENDED: ce_status = -41;
/// The backend cannot take a commit yet.
pub const CE_ERR_BACKEND_BUSY: ce_status = -50;
/// The display resources are gone.
pub const CE_ERR_DEVICE_LOST: ce_status = -51;
/// A platform error; the code is in `ce_error_info.platform`.
pub const CE_ERR_BACKEND_PLATFORM: ce_status = -52;
/// The backend does not know the buffer.
pub const CE_ERR_BACKEND_UNKNOWN_BUFFER: ce_status = -53;
/// The blend hook failed.
pub const CE_ERR_BLEND: ce_status = -54;

/// Bytes of storage the header reserves for one engine.
pub const CE_ENGINE_SIZE: usize = 28672;
/// Alignment the header requires for the engine storage.
pub const CE_ENGINE_ALIGN: usize = 8;

/// `ce_layer_advice.placement`: on a plane, see the assignment.
pub const CE_PLACE_PLANE: u8 = 0;
/// `ce_layer_advice.placement`: drawn by the caller into the composition
/// buffer.
pub const CE_PLACE_COMPOSE: u8 = 1;
/// `ce_layer_advice.placement`: entirely off the output.
pub const CE_PLACE_HIDDEN: u8 = 2;

/// `ce_layer_advice.blocker`: on a plane, or hidden.
pub const CE_BLOCKER_NONE: u8 = 0;
/// No plane can take the layer alone; see `reasons`.
pub const CE_BLOCKER_STATIC: u8 = 1;
/// Fits a plane alone, not together with the others.
pub const CE_BLOCKER_COMBINATION: u8 = 2;
/// The check callback refused it.
pub const CE_BLOCKER_BACKEND: u8 = 3;
/// Cannot be clipped exactly to the output.
pub const CE_BLOCKER_CLIP: u8 = 4;
/// The search budget ended first.
pub const CE_BLOCKER_BUDGET: u8 = 5;

/// `ce_assignment.layer` of the composition target, in `ce_advice.compose`
/// and in what `ce_advise` hands to the check callback.
pub const CE_COMPOSE_LAYER: u32 = u32::MAX;

/// `ce_buffer_readiness`: no token (finished without one, or it signalled).
pub const CE_READINESS_NONE: i32 = 0;
/// `ce_buffer_readiness`: complete once the token signals.
pub const CE_READINESS_PENDING: i32 = 1;
/// `ce_buffer_readiness`: the token was reported failed.
pub const CE_READINESS_FAILED: i32 = 2;
/// `ce_buffer_readiness`: the token did not signal within the readiness
/// timeout.
pub const CE_READINESS_TIMED_OUT: i32 = 3;

// Constants the header defines with `#define` or in an anonymous enum. They
// are repeated here so scripts/check-ffi-header-sync.sh can compare each name
// and value; tests/abi_constants.rs asserts every value.
/// Header `CE_MAX_OUTPUTS`: outputs one engine serves.
pub const CE_MAX_OUTPUTS: usize = 4;
/// Header `CE_MAX_PLANES`: planes per output set.
pub const CE_MAX_PLANES: usize = 16;
/// Header `CE_MAX_LAYERS`: layers in one frame.
pub const CE_MAX_LAYERS: usize = 16;
/// Header `CE_MAX_FORMATS`: formats per plane.
pub const CE_MAX_FORMATS: usize = 32;
/// Header `CE_MAX_BUFFERS`: registered buffers.
pub const CE_MAX_BUFFERS: usize = 64;
/// Header `CE_MAX_RESOURCE_GROUPS`: shared-resource groups.
pub const CE_MAX_RESOURCE_GROUPS: usize = 8;
/// FourCC `RG16`.
pub const CE_FORMAT_RGB565: u32 = 0x36314752;
/// FourCC `XR24`.
pub const CE_FORMAT_XRGB8888: u32 = 0x34325258;
/// FourCC `AR24`.
pub const CE_FORMAT_ARGB8888: u32 = 0x34325241;
/// FourCC `NV12`.
pub const CE_FORMAT_NV12: u32 = 0x3231564e;
/// Plain raster layout modifier.
pub const CE_MODIFIER_LINEAR: u64 = 0;
/// `ce_layer.alpha` for no plane alpha.
pub const CE_ALPHA_OPAQUE: u16 = 0xFFFF;
/// `ce_error_info.reasons` bit 0.
pub const CE_REJECT_OUTPUT: u32 = 1 << 0;
/// `ce_error_info.reasons` bit 1.
pub const CE_REJECT_FORMAT: u32 = 1 << 1;
/// `ce_error_info.reasons` bit 2.
pub const CE_REJECT_SCALING: u32 = 1 << 2;
/// `ce_error_info.reasons` bit 3.
pub const CE_REJECT_SOURCE_SIZE: u32 = 1 << 3;
/// `ce_error_info.reasons` bit 4.
pub const CE_REJECT_ALPHA: u32 = 1 << 4;
/// `ce_error_info.reasons` bit 5.
pub const CE_REJECT_BLEND: u32 = 1 << 5;
/// `ce_error_info.reasons` bit 6.
pub const CE_REJECT_TRANSFORM: u32 = 1 << 6;
/// `ce_error_info.reasons` bit 7.
pub const CE_REJECT_FULL_OUTPUT: u32 = 1 << 7;
/// `ce_error_info.reasons` bit 8.
pub const CE_REJECT_Z_ORDER: u32 = 1 << 8;
/// `ce_error_info.reasons` bit 9.
pub const CE_REJECT_RESOURCE: u32 = 1 << 9;
/// `ce_error_info.reasons` bit 10.
pub const CE_REJECT_IN_USE: u32 = 1 << 10;
/// `ce_layer.blend` value.
pub const CE_BLEND_OPAQUE: u8 = 0;
/// `ce_layer.blend` value.
pub const CE_BLEND_PREMULTIPLIED: u8 = 1;
/// `ce_layer.blend` value.
pub const CE_BLEND_COVERAGE: u8 = 2;
/// `ce_layer.transform` value.
pub const CE_TRANSFORM_NORMAL: u8 = 0;
/// `ce_layer.transform` value.
pub const CE_TRANSFORM_ROTATE_90: u8 = 1;
/// `ce_layer.transform` value.
pub const CE_TRANSFORM_ROTATE_180: u8 = 2;
/// `ce_layer.transform` value.
pub const CE_TRANSFORM_ROTATE_270: u8 = 3;
/// `ce_layer.transform` value.
pub const CE_TRANSFORM_FLIP_H: u8 = 4;
/// `ce_layer.transform` value.
pub const CE_TRANSFORM_FLIP_V: u8 = 5;
/// `ce_plane_caps.kind` value.
pub const CE_PLANE_PRIMARY: u8 = 0;
/// `ce_plane_caps.kind` value.
pub const CE_PLANE_OVERLAY: u8 = 1;
/// `ce_plane_caps.kind` value.
pub const CE_PLANE_CURSOR: u8 = 2;
/// Layer trait bit in `ce_resource_group.consumers`.
pub const CE_TRAIT_ANY: u32 = 1 << 0;
/// Layer trait bit in `ce_resource_group.consumers`.
pub const CE_TRAIT_SCALED_H: u32 = 1 << 1;
/// Layer trait bit in `ce_resource_group.consumers`.
pub const CE_TRAIT_SCALED_V: u32 = 1 << 2;
/// Layer trait bit in `ce_resource_group.consumers`.
pub const CE_TRAIT_YUV: u32 = 1 << 3;
/// `ce_backend_event.kind` value.
pub const CE_BACKEND_LATCHED: u8 = 0;
/// `ce_backend_event.kind` value.
pub const CE_BACKEND_DEVICE_LOST: u8 = 1;
/// `ce_backend_event.kind` value.
pub const CE_BACKEND_CAPABILITIES_CHANGED: u8 = 2;
/// `ce_buffer_state` value.
pub const CE_BUFFER_UNKNOWN: i32 = -1;
/// `ce_buffer_state` value.
pub const CE_BUFFER_WRITABLE: i32 = 0;
/// `ce_buffer_state` value.
pub const CE_BUFFER_READY: i32 = 1;
/// `ce_buffer_state` value.
pub const CE_BUFFER_SUBMITTED: i32 = 2;
/// `ce_buffer_state` value.
pub const CE_BUFFER_SCANNING: i32 = 3;
/// `ce_error_info.reasons` value with `CE_ERR_NO_COMPOSITION`: the layer is
/// not among the blendable ones.
pub const CE_COMPOSE_BLOCKER_NOT_ALLOWED: u32 = 1;
/// The layer beneath is not engine-writable.
pub const CE_COMPOSE_BLOCKER_TARGET_NOT_WRITABLE: u32 = 2;
/// The layer beneath is translucent.
pub const CE_COMPOSE_BLOCKER_TARGET_NOT_OPAQUE: u32 = 3;
/// The layer is scaled.
pub const CE_COMPOSE_BLOCKER_SCALED: u32 = 4;
/// The layer is rotated or flipped.
pub const CE_COMPOSE_BLOCKER_TRANSFORMED: u32 = 5;
/// The layer reaches beyond the one beneath.
pub const CE_COMPOSE_BLOCKER_OUTSIDE_TARGET: u32 = 6;
/// Another layer shows the buffer of the layer beneath.
pub const CE_COMPOSE_BLOCKER_TARGET_SHARED: u32 = 7;
/// The backend cannot blend these buffers.
pub const CE_COMPOSE_BLOCKER_BACKEND: u32 = 8;
/// `ce_event.kind` value.
pub const CE_EVENT_PRESENTED: u8 = 0;
/// `ce_event.kind` value.
pub const CE_EVENT_DROPPED: u8 = 1;
/// `ce_event.kind` value.
pub const CE_EVENT_RELEASED: u8 = 2;
/// `ce_event.kind` value.
pub const CE_EVENT_DEVICE_LOST: u8 = 3;
/// `ce_event.kind` value.
pub const CE_EVENT_CAPABILITIES_CHANGED: u8 = 4;
/// `ce_event.kind` value.
pub const CE_EVENT_LATCH_TIMEOUT: u8 = 5;

const _: () = {
    assert!(CE_MAX_OUTPUTS == MAX_OUTPUTS);
    assert!(CE_MAX_PLANES == MAX_PLANES);
    assert!(CE_MAX_LAYERS == MAX_LAYERS);
    assert!(CE_MAX_FORMATS == MAX_FORMATS);
    assert!(CE_MAX_BUFFERS == composition_core::limits::MAX_BUFFERS);
    assert!(CE_MAX_RESOURCE_GROUPS == MAX_RESOURCE_GROUPS);
    assert!(CE_FORMAT_RGB565 == PixelFormat::RGB565.0);
    assert!(CE_FORMAT_XRGB8888 == PixelFormat::XRGB8888.0);
    assert!(CE_FORMAT_ARGB8888 == PixelFormat::ARGB8888.0);
    assert!(CE_FORMAT_NV12 == PixelFormat::NV12.0);
    assert!(CE_MODIFIER_LINEAR == Modifier::LINEAR.0);
    assert!(CE_ALPHA_OPAQUE == composition_core::ALPHA_OPAQUE);
    assert!(CE_REJECT_OUTPUT == RejectReasons::OUTPUT.bits());
    assert!(CE_REJECT_FORMAT == RejectReasons::FORMAT.bits());
    assert!(CE_REJECT_SCALING == RejectReasons::SCALING.bits());
    assert!(CE_REJECT_SOURCE_SIZE == RejectReasons::SOURCE_SIZE.bits());
    assert!(CE_REJECT_ALPHA == RejectReasons::ALPHA.bits());
    assert!(CE_REJECT_BLEND == RejectReasons::BLEND.bits());
    assert!(CE_REJECT_TRANSFORM == RejectReasons::TRANSFORM.bits());
    assert!(CE_REJECT_FULL_OUTPUT == RejectReasons::FULL_OUTPUT.bits());
    assert!(CE_REJECT_Z_ORDER == RejectReasons::Z_ORDER.bits());
    assert!(CE_REJECT_RESOURCE == RejectReasons::RESOURCE.bits());
    assert!(CE_REJECT_IN_USE == RejectReasons::IN_USE.bits());
    assert!(CE_TRAIT_ANY == LayerTraits::ANY.0 as u32);
    assert!(CE_TRAIT_SCALED_H == LayerTraits::SCALED_H.0 as u32);
    assert!(CE_TRAIT_SCALED_V == LayerTraits::SCALED_V.0 as u32);
    assert!(CE_TRAIT_YUV == LayerTraits::YUV.0 as u32);
};

const _: () = assert!(size_of::<Engine<CBackend>>() <= CE_ENGINE_SIZE);
const _: () = assert!(align_of::<Engine<CBackend>>() <= CE_ENGINE_ALIGN);

/// A rectangle: origin `x`, `y` (may be negative) and size in pixels.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ce_rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// See `ce_buffer_info` in the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_buffer_info {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

/// One layer of a frame: a buffer region (`source`, in buffer pixels) shown in
/// an output region (`destination`). `blend` is 0 opaque, 1 premultiplied,
/// 2 coverage; `transform` is 0 to 5 (normal, rotate 90/180/270, flip H/V);
/// other values are refused.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_layer {
    buffer: u32,
    source: ce_rect,
    destination: ce_rect,
    z_order: i32,
    alpha: u16,
    blend: u8,
    transform: u8,
}

/// See `ce_frame` in the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_frame {
    layers: *const ce_layer,
    layer_count: usize,
    output: u32,
}

/// See `ce_assignment` in the header.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ce_assignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: ce_rect,
    destination: ce_rect,
}

/// A pixel format with its modifier, as supported by a plane.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_format {
    modifier: u64,
    format: u32,
}

/// What one plane can do. `kind` is 0 primary, 1 overlay, 2 cursor; a plane
/// with another kind is kept in the list but is unusable. Entries the engine
/// cannot interpret are dropped or masked, never widened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_plane_caps {
    formats: [ce_format; MAX_FORMATS],
    format_count: u32,
    id: u32,
    outputs: u32,
    max_upscale: u32,
    max_downscale: u32,
    max_source_width: u32,
    max_source_height: u32,
    zpos_min: i32,
    zpos_max: i32,
    kind: u8,
    can_scale: u8,
    plane_alpha: u8,
    blend_modes: u8,
    transforms: u8,
    zpos_mutable: u8,
    full_output_only: u8,
}

/// One output (display) and its size in pixels.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_output_caps {
    id: u32,
    width: u32,
    height: u32,
    refresh_mhz: u32,
}

/// See `ce_resource_group` in the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_resource_group {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

/// See `ce_capabilities` in the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_capabilities {
    planes: [ce_plane_caps; MAX_PLANES],
    outputs: [ce_output_caps; MAX_OUTPUTS],
    groups: [ce_resource_group; MAX_RESOURCE_GROUPS],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
}

/// An event reported by the backend's `poll_event` callback: `kind` 0 latched,
/// 1 device lost, 2 capabilities changed; other kinds are skipped.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_backend_event {
    submission: u64,
    output: u32,
    kind: u8,
}

/// See `ce_backend_ops` in the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_backend_ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut ce_capabilities)>,
    check: Option<
        unsafe extern "C" fn(*mut c_void, *const ce_frame, *const ce_assignment, usize) -> i32,
    >,
    commit: Option<
        unsafe extern "C" fn(*mut c_void, u64, *const ce_frame, *const ce_assignment, usize) -> i32,
    >,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut ce_backend_event) -> bool>,
}

/// See `ce_readiness_ops` in the header. Registered separately from
/// [`ce_backend_ops`] by [`ce_set_readiness_ops`], so that the size of the
/// latter, which `ce_abi_check` verifies, stays as it was.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_readiness_ops {
    set_readiness: Option<unsafe extern "C" fn(*mut c_void, u32, u64) -> i32>,
    clear_readiness: Option<unsafe extern "C" fn(*mut c_void, u32)>,
    readiness_failed: Option<unsafe extern "C" fn(*mut c_void, u64)>,
}

/// See `ce_release_fence_ops` in the header. Registered separately from
/// [`ce_backend_ops`] by [`ce_set_release_fence_ops`], like
/// [`ce_readiness_ops`], so that no structure `ce_abi_check` verifies
/// changes. The hook is called with the `ctx` of `ce_engine_init`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_release_fence_ops {
    take_release_fd: Option<unsafe extern "C" fn(*mut c_void, u32, *mut i32) -> i32>,
}

/// One blend asked of a [`ce_blend_ops`] backend; see the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_blend_op {
    source: u32,
    source_rect: ce_rect,
    target_rect: ce_rect,
    alpha: u16,
    blend: u8,
}

/// See `ce_blend_ops` in the header. Registered separately from
/// [`ce_backend_ops`] by [`ce_set_blend_ops`], like [`ce_readiness_ops`].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_blend_ops {
    can_blend: Option<unsafe extern "C" fn(*mut c_void, u32, *const ce_blend_op) -> bool>,
    blend: Option<unsafe extern "C" fn(*mut c_void, u32, *const ce_blend_op, *mut u32) -> i32>,
}

/// Which layers `ce_present_blending` blended: bit `i` of `layers` is layer
/// `i` of the frame. `layers` is 0 if there was no blend.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ce_composition {
    target: u32,
    layers: u32,
}

/// An event from `ce_poll_event`; the fields a kind does not use are zero.
/// `kind` 0 presented, 1 dropped, 2 released, 3 device lost, 4 capabilities
/// changed, 5 latch timeout. `kind` 3 (device lost) comes last, after
/// the Dropped and Released events of a pending frame; `kind` 4
/// (capabilities changed) leaves a pending submission valid.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_event {
    submission: u64,
    output: u32,
    buffer: u32,
    kind: u8,
}

/// See `ce_error_info` in the header. `info` may be null in `ce_advise`;
/// when given, `status` equals the return value.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ce_error_info {
    status: ce_status,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

/// See `ce_compose_target` in the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_compose_target {
    modifier: u64,
    format: u32,
    blend: u8,
    enabled: u8,
}

/// See `ce_advise_options` in the header. `options` must not be null; the
/// `compose` target is only looked at when `compose.enabled` is non-zero.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_advise_options {
    max_steps: u32,
    max_backend_checks: u32,
    max_candidates: u32,
    compose: ce_compose_target,
}

/// The advice for one layer of the frame given to `ce_advise`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ce_layer_advice {
    assignment: ce_assignment,
    reasons: u32,
    placement: u8,
    blocker: u8,
}

/// See `ce_advice` in the header. The caller must supply a whole one:
/// `ce_advise` has no output-length parameter. Written in full on `CE_OK`,
/// untouched otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_advice {
    layers: [ce_layer_advice; MAX_LAYERS],
    compose: ce_assignment,
    layer_count: u32,
    compose_low: u32,
    compose_high: u32,
    has_compose: u8,
}

/// See `ce_buffer_entry` in the header. The table may be null only with a
/// count of zero; the first entry of an id wins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_buffer_entry {
    buffer: u32,
    info: ce_buffer_info,
}

/// The check callback of `ce_backend_ops` and `ce_advise`.
type CheckFn =
    unsafe extern "C" fn(*mut c_void, *const ce_frame, *const ce_assignment, usize) -> i32;

/// A backend implemented by C functions.
pub struct CBackend {
    ops: ce_backend_ops,
    ctx: *mut c_void,
    /// Where the C backend describes itself: the second field of the
    /// `ce_engine` that holds this backend, in the caller's storage, which
    /// does not move. Not on the stack: it is about 9 KiB.
    raw_caps: *mut ce_capabilities,
    /// The readiness hooks, if the C backend registered them with a
    /// `set_readiness` function: it then waits for readiness tokens itself.
    readiness: Option<ce_readiness_ops>,
    /// The release-fence hook, if registered with
    /// `ce_set_release_fence_ops`.
    release_fence: Option<ce_release_fence_ops>,
    /// The blend hooks, if registered with `ce_set_blend_ops`.
    blend: Option<ce_blend_ops>,
    /// Buffers for which `ce_poll_event` delivered a `CE_EVENT_RELEASED`
    /// that `ce_buffer_release_fd` has not consumed yet.
    released: ReleaseMarks,
}

/// A set of buffer ids, at most one entry per registered buffer: an entry is
/// added only for a Released event (of a registered buffer) and removed by a
/// take or when the buffer is unregistered.
struct ReleaseMarks {
    ids: [u32; MAX_BUFFERS],
    len: usize,
}

impl ReleaseMarks {
    const fn new() -> Self {
        Self {
            ids: [0; MAX_BUFFERS],
            len: 0,
        }
    }

    fn position(&self, buffer: u32) -> Option<usize> {
        self.ids[..self.len].iter().position(|&id| id == buffer)
    }

    fn contains(&self, buffer: u32) -> bool {
        self.position(buffer).is_some()
    }

    /// Marks `buffer`. A Released buffer is registered (the engine refuses
    /// to unregister a buffer in use) and unregistering clears its mark, so
    /// the set never holds more than `MAX_BUFFERS` entries; were it full,
    /// the mark would simply not be recorded.
    fn insert(&mut self, buffer: u32) {
        if self.contains(buffer) {
            return;
        }
        if self.len < MAX_BUFFERS {
            self.ids[self.len] = buffer;
            self.len += 1;
        }
    }

    /// Unmarks `buffer`; returns whether it was marked.
    fn remove(&mut self, buffer: u32) -> bool {
        let Some(at) = self.position(buffer) else {
            return false;
        };
        self.len -= 1;
        self.ids[at] = self.ids[self.len];
        true
    }
}

/// The engine as seen from C; opaque. Its storage is provided by the caller
/// to `ce_engine_init`.
pub struct ce_engine(Engine<CBackend>, ce_capabilities);

fn blend_from(value: u8) -> Option<BlendMode> {
    Some(match value {
        0 => BlendMode::Opaque,
        1 => BlendMode::Premultiplied,
        2 => BlendMode::Coverage,
        _ => return None,
    })
}

fn transform_from(value: u8) -> Option<Transform> {
    Some(match value {
        0 => Transform::Normal,
        1 => Transform::Rotate90,
        2 => Transform::Rotate180,
        3 => Transform::Rotate270,
        4 => Transform::FlipH,
        5 => Transform::FlipV,
        _ => return None,
    })
}

fn rect_from(rect: ce_rect) -> Rect {
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}

fn rect_to(rect: Rect) -> ce_rect {
    ce_rect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}

/// The Rust form of a C layer, `None` if its blend or transform is unknown.
fn layer_from(raw: ce_layer) -> Option<Layer> {
    Some(Layer {
        buffer: BufferId(raw.buffer),
        source: rect_from(raw.source),
        destination: rect_from(raw.destination),
        z_order: raw.z_order,
        alpha: raw.alpha,
        blend: blend_from(raw.blend)?,
        transform: transform_from(raw.transform)?,
    })
}

fn layer_to(layer: &Layer) -> ce_layer {
    ce_layer {
        buffer: layer.buffer.0,
        source: rect_to(layer.source),
        destination: rect_to(layer.destination),
        z_order: layer.z_order,
        alpha: layer.alpha,
        blend: layer.blend as u8,
        transform: layer.transform as u8,
    }
}

fn blend_op_to(op: &BlendOp) -> ce_blend_op {
    ce_blend_op {
        source: op.source.0,
        source_rect: rect_to(op.source_rect),
        target_rect: rect_to(op.target_rect),
        alpha: op.alpha,
        blend: op.blend as u8,
    }
}

/// The `CE_COMPOSE_BLOCKER_*` value of a blocker.
fn compose_blocker_to(blocker: ComposeBlocker) -> u32 {
    match blocker {
        ComposeBlocker::NotAllowed => CE_COMPOSE_BLOCKER_NOT_ALLOWED,
        ComposeBlocker::TargetNotWritable => CE_COMPOSE_BLOCKER_TARGET_NOT_WRITABLE,
        ComposeBlocker::TargetNotOpaque => CE_COMPOSE_BLOCKER_TARGET_NOT_OPAQUE,
        ComposeBlocker::Scaled => CE_COMPOSE_BLOCKER_SCALED,
        ComposeBlocker::Transformed => CE_COMPOSE_BLOCKER_TRANSFORMED,
        ComposeBlocker::OutsideTarget => CE_COMPOSE_BLOCKER_OUTSIDE_TARGET,
        ComposeBlocker::TargetShared => CE_COMPOSE_BLOCKER_TARGET_SHARED,
        ComposeBlocker::Backend => CE_COMPOSE_BLOCKER_BACKEND,
    }
}

/// The C form of an assignment; the composition target's `layer`
/// (`usize::MAX`) becomes `CE_COMPOSE_LAYER`.
fn assignment_to(assignment: &Assignment) -> ce_assignment {
    ce_assignment {
        layer: u32::try_from(assignment.layer).unwrap_or(CE_COMPOSE_LAYER),
        plane: assignment.plane.0,
        plane_index: assignment.plane_index as u32,
        zpos: assignment.zpos,
        source: rect_to(assignment.source),
        destination: rect_to(assignment.destination),
    }
}

/// Converts what the C backend reported, dropping anything malformed.
/// Under-reporting is safe; inventing capabilities is not.
fn capabilities_from(raw: &ce_capabilities, caps: &mut Capabilities) {
    caps.replace_pending = raw.replace_pending != 0;
    for output in raw.outputs.iter().take(raw.output_count as usize) {
        let _ = caps.outputs.push(OutputCaps {
            id: OutputId(output.id),
            size: Size::new(output.width, output.height),
            refresh_mhz: output.refresh_mhz,
        });
    }
    for plane in raw.planes.iter().take(raw.plane_count as usize) {
        let kind = match plane.kind {
            0 => PlaneKind::Primary,
            1 => PlaneKind::Overlay,
            2 => PlaneKind::Cursor,
            // Keep the slot so that plane indices stay aligned with the C
            // side, but make the plane unusable.
            _ => {
                let _ = caps.planes.push(PlaneCaps {
                    id: PlaneId(plane.id),
                    ..PlaneCaps::default()
                });
                continue;
            }
        };
        let mut converted = PlaneCaps {
            id: PlaneId(plane.id),
            kind,
            outputs: plane.outputs,
            scaling: (plane.can_scale != 0).then_some(ScaleLimits {
                max_upscale: plane.max_upscale,
                max_downscale: plane.max_downscale,
            }),
            max_source: (plane.max_source_width != 0 && plane.max_source_height != 0)
                .then_some(Size::new(plane.max_source_width, plane.max_source_height)),
            plane_alpha: plane.plane_alpha != 0,
            blend_modes: plane.blend_modes & 0b111,
            transforms: plane.transforms & 0b11_1111,
            zpos: if plane.zpos_mutable != 0 {
                Zpos::Range {
                    min: plane.zpos_min,
                    max: plane.zpos_max,
                }
            } else {
                Zpos::Fixed(plane.zpos_min)
            },
            full_output_only: plane.full_output_only != 0,
            ..PlaneCaps::default()
        };
        for format in plane.formats.iter().take(plane.format_count as usize) {
            let _ = converted.formats.push(FormatModifier {
                format: PixelFormat(format.format),
                modifier: Modifier(format.modifier),
            });
        }
        let _ = caps.planes.push(converted);
    }
    for group in raw.groups.iter().take(raw.group_count as usize) {
        let _ = caps.resource_groups.push(ResourceGroup {
            consumers: LayerTraits(group.consumers & 0b1111),
            planes: group.planes,
            capacity: group.capacity,
        });
    }
}

fn backend_error(code: i32) -> BackendError {
    match code {
        CE_ERR_BACKEND_REJECTED => BackendError::Rejected,
        CE_ERR_BACKEND_BUSY => BackendError::Busy,
        CE_ERR_DEVICE_LOST => BackendError::DeviceLost,
        other => BackendError::Platform(other),
    }
}

impl CBackend {
    /// Consumes the pending-release mark of `buffer` and asks the C backend
    /// for its release fence: the fd, or the status `ce_buffer_release_fd`
    /// returns. The hook is called only with hooks registered and a mark
    /// set, and the mark is cleared whatever the hook returns.
    fn take_release_fd(&mut self, buffer: u32) -> Result<i32, ce_status> {
        let Some(take) = self.release_fence.and_then(|ops| ops.take_release_fd) else {
            return Err(CE_ERR_NO_RELEASE_FENCE);
        };
        if !self.released.remove(buffer) {
            return Err(CE_ERR_NO_RELEASE_FENCE);
        }
        let mut fd: i32 = -1;
        // SAFETY: `fd` is a live local, valid for writes; the function and
        // `ctx` were supplied through `ce_set_release_fence_ops` and
        // `ce_engine_init`, whose callers vouch for them.
        let code = unsafe { take(self.ctx, buffer, &mut fd) };
        match code {
            // CE_OK with no descriptor is a broken backend, not a fence; any
            // descriptor it may hold is not taken over.
            CE_OK if fd >= 0 => Ok(fd),
            CE_OK => Err(CE_ERR_BACKEND_PLATFORM),
            code if code < 0 => Err(code),
            // A positive value is not a status.
            _ => Err(CE_ERR_BACKEND_PLATFORM),
        }
    }

    /// Runs `call` with the frame and plan in their C form.
    fn with_c_frame(
        &mut self,
        frame: &Frame<'_>,
        plan: &Plan,
        call: impl FnOnce(&ce_backend_ops, *mut c_void, &ce_frame, &[ce_assignment]) -> i32,
    ) -> Result<(), BackendError> {
        let mut layers = [MaybeUninit::<ce_layer>::uninit(); MAX_LAYERS];
        let count = frame.layers.len().min(MAX_LAYERS);
        for (slot, layer) in layers.iter_mut().zip(frame.layers) {
            slot.write(layer_to(layer));
        }
        let c_frame = ce_frame {
            layers: layers.as_ptr().cast(),
            layer_count: count,
            output: frame.output.0,
        };
        let mut assignments = [ce_assignment::default(); MAX_LAYERS];
        let assigned = plan.assignments();
        for (slot, assignment) in assignments.iter_mut().zip(assigned) {
            *slot = assignment_to(assignment);
        }
        let code = call(
            &self.ops,
            self.ctx,
            &c_frame,
            &assignments[..assigned.len().min(MAX_LAYERS)],
        );
        if code == CE_OK {
            return Ok(());
        }
        Err(match code {
            // The backend names no buffer; report the first one of the frame
            // that the caller can then inspect.
            CE_ERR_BACKEND_UNKNOWN_BUFFER => {
                BackendError::UnknownBuffer(frame.layers.first().map_or(BufferId(0), |l| l.buffer))
            }
            other => backend_error(other),
        })
    }
}

impl DisplayBackend for CBackend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        let Some(capabilities) = self.ops.capabilities else {
            return;
        };
        let raw = self.raw_caps;
        // SAFETY: `raw` points to the second field of the `ce_engine` that
        // owns this backend (`ce_engine_init`), valid for reads and writes
        // and used by nothing else; zero is a valid value of every field of
        // `ce_capabilities`, and it is cleared in place, not through a
        // zeroed temporary on the stack. The function and `ctx` were
        // supplied together through `ce_engine_init`, whose caller vouches
        // for them.
        unsafe {
            raw.write_bytes(0, 1);
            capabilities(self.ctx, raw);
            capabilities_from(&*raw, caps);
        }
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.with_c_frame(frame, plan, |ops, ctx, frame, assignments| {
            match ops.check {
                // SAFETY: the pointers refer to live locals for the duration of
                // the call; see `capabilities` for the function pointer.
                Some(check) => unsafe {
                    check(ctx, frame, assignments.as_ptr(), assignments.len())
                },
                None => CE_OK,
            }
        })
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        self.with_c_frame(frame, plan, |ops, ctx, frame, assignments| {
            match ops.commit {
                // SAFETY: as in `check`.
                Some(commit) => unsafe {
                    commit(
                        ctx,
                        submission.0,
                        frame,
                        assignments.as_ptr(),
                        assignments.len(),
                    )
                },
                None => CE_ERR_DEVICE_LOST,
            }
        })
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        let poll_event = self.ops.poll_event?;
        loop {
            let mut raw = MaybeUninit::<ce_backend_event>::zeroed();
            // SAFETY: `raw` is valid for writes and zero-initialised; see
            // `capabilities` for the function pointer.
            let raw = unsafe {
                if !poll_event(self.ctx, raw.as_mut_ptr()) {
                    return None;
                }
                raw.assume_init()
            };
            match raw.kind {
                0 => {
                    return Some(BackendEvent::Latched {
                        output: OutputId(raw.output),
                        submission: SubmissionId(raw.submission),
                    })
                }
                1 => return Some(BackendEvent::DeviceLost),
                2 => return Some(BackendEvent::CapabilitiesChanged),
                // Unknown kinds are skipped rather than guessed at.
                _ => continue,
            }
        }
    }

    fn can_blend(&self, target: BufferId, op: &BlendOp) -> bool {
        let Some(can_blend) = self.blend.and_then(|ops| ops.can_blend) else {
            return false;
        };
        // SAFETY: the operation is a live local; the function and `ctx` were
        // supplied through `ce_set_blend_ops` and `ce_engine_init`, whose
        // callers vouch for them.
        unsafe { can_blend(self.ctx, target.0, &blend_op_to(op)) }
    }

    fn blend(&mut self, target: BufferId, op: &BlendOp) -> Result<u32, BlendError> {
        let Some(blend) = self.blend.and_then(|ops| ops.blend) else {
            return Err(BlendError::Unsupported);
        };
        let mut pixels = 0;
        // SAFETY: as in `can_blend`; `pixels` is a live local too.
        match unsafe { blend(self.ctx, target.0, &blend_op_to(op), &mut pixels) } {
            CE_OK => Ok(pixels),
            code => Err(BlendError::Platform(code)),
        }
    }

    fn waits_for_readiness(&self) -> bool {
        self.readiness.is_some()
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        // Without hooks the engine never calls this; refuse rather than
        // ignore the token if it does.
        let Some(set_readiness) = self.readiness.and_then(|ops| ops.set_readiness) else {
            return Err(BackendError::Rejected);
        };
        // SAFETY: the function and `ctx` were supplied through
        // `ce_set_readiness_ops` and `ce_engine_init`, whose callers vouch
        // for them.
        match unsafe { set_readiness(self.ctx, buffer.0, token.0) } {
            CE_OK => Ok(()),
            CE_ERR_BACKEND_UNKNOWN_BUFFER => Err(BackendError::UnknownBuffer(buffer)),
            other => Err(backend_error(other)),
        }
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        if let Some(clear_readiness) = self.readiness.and_then(|ops| ops.clear_readiness) {
            // SAFETY: as in `set_readiness`.
            unsafe { clear_readiness(self.ctx, buffer.0) }
        }
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        if let Some(readiness_failed) = self.readiness.and_then(|ops| ops.readiness_failed) {
            // SAFETY: as in `set_readiness`.
            unsafe { readiness_failed(self.ctx, token.0) }
        }
    }
}

fn describe(error: Error) -> ce_error_info {
    let mut info = ce_error_info::default();
    info.status = match error {
        Error::Plan(plan) => match plan {
            PlanError::UnknownOutput(_) => CE_ERR_UNKNOWN_OUTPUT,
            PlanError::TooManyLayers { .. } => CE_ERR_TOO_MANY_LAYERS,
            PlanError::UnknownBuffer { layer, buffer } => {
                info.layer = layer as u32;
                info.buffer = buffer.0;
                CE_ERR_UNKNOWN_BUFFER
            }
            PlanError::InvalidSource { layer } => {
                info.layer = layer as u32;
                CE_ERR_INVALID_SOURCE
            }
            PlanError::InvalidDestination { layer } => {
                info.layer = layer as u32;
                CE_ERR_INVALID_DESTINATION
            }
            PlanError::CannotClip { layer } => {
                info.layer = layer as u32;
                CE_ERR_CANNOT_CLIP
            }
            PlanError::NoPlane { layer, reasons } => {
                info.layer = layer as u32;
                info.reasons = reasons.bits();
                CE_ERR_NO_PLANE
            }
            PlanError::BackendRejected { .. } | PlanError::Aborted => CE_ERR_BACKEND_REJECTED,
            PlanError::LimitExceeded => CE_ERR_SEARCH_LIMIT,
            PlanError::NoComposition { layer, blocker } => {
                info.layer = layer as u32;
                info.reasons = compose_blocker_to(blocker);
                CE_ERR_NO_COMPOSITION
            }
        },
        Error::Present(present) => match present {
            PresentError::UnknownBuffer(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_UNKNOWN_BUFFER
            }
            PresentError::DuplicateBuffer(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_DUPLICATE_BUFFER
            }
            PresentError::BufferTableFull => CE_ERR_BUFFER_TABLE_FULL,
            PresentError::BufferInUse(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_BUFFER_IN_USE
            }
            PresentError::BufferNotReady(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_BUFFER_NOT_READY
            }
            PresentError::BufferNotWritable(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_BUFFER_NOT_WRITABLE
            }
            PresentError::AlreadyBlended(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_ALREADY_BLENDED
            }
            PresentError::Busy(_) => CE_ERR_BUSY,
            PresentError::TooManyOutputs => CE_ERR_TOO_MANY_OUTPUTS,
            PresentError::TooManyBuffers => CE_ERR_TOO_MANY_BUFFERS,
            PresentError::EventQueueFull => CE_ERR_EVENT_QUEUE_FULL,
            PresentError::UnexpectedLatch { .. } => CE_ERR_UNEXPECTED_LATCH,
        },
        Error::Backend(backend) => match backend {
            BackendError::Rejected => CE_ERR_BACKEND_REJECTED,
            BackendError::Busy => CE_ERR_BACKEND_BUSY,
            BackendError::UnknownBuffer(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_BACKEND_UNKNOWN_BUFFER
            }
            BackendError::DeviceLost => CE_ERR_DEVICE_LOST,
            BackendError::Platform(code) => {
                info.platform = code;
                CE_ERR_BACKEND_PLATFORM
            }
        },
        Error::Blend(blend) => {
            match blend {
                BlendError::Unsupported => {}
                BlendError::UnknownBuffer(buffer) => info.buffer = buffer.0,
                BlendError::Platform(code) => info.platform = code,
            }
            CE_ERR_BLEND
        }
        // Planning and committing are one call here, so these cannot occur,
        // except when the backend changes its capabilities in between.
        Error::StalePlan | Error::PlanMismatch => CE_ERR_INVALID_ARGUMENT,
    };
    info
}

fn status(result: Result<(), Error>) -> ce_status {
    match result {
        Ok(()) => CE_OK,
        Err(error) => describe(error).status,
    }
}

/// Returns true if the caller's structure sizes match this library.
#[no_mangle]
pub extern "C" fn ce_abi_check(
    capabilities: usize,
    layer: usize,
    frame: usize,
    event: usize,
    backend_ops: usize,
    assignment: usize,
    engine_size: usize,
) -> bool {
    capabilities == size_of::<ce_capabilities>()
        && assignment == size_of::<ce_assignment>()
        && layer == size_of::<ce_layer>()
        && frame == size_of::<ce_frame>()
        && event == size_of::<ce_event>()
        && backend_ops == size_of::<ce_backend_ops>()
        && engine_size == CE_ENGINE_SIZE
}

/// Returns true if the caller's sizes of the `ce_advise` structures match
/// this library. A second function, so that `ce_abi_check` keeps its
/// signature.
#[no_mangle]
pub extern "C" fn ce_abi_check_advise(
    compose_target: usize,
    advise_options: usize,
    layer_advice: usize,
    advice: usize,
    buffer_entry: usize,
) -> bool {
    compose_target == size_of::<ce_compose_target>()
        && advise_options == size_of::<ce_advise_options>()
        && layer_advice == size_of::<ce_layer_advice>()
        && advice == size_of::<ce_advice>()
        && buffer_entry == size_of::<ce_buffer_entry>()
}

/// Creates an engine in caller-provided storage.
///
/// Returns null, writing nothing, if `storage`, `ops` or `ctx` is null,
/// `size` is below `CE_ENGINE_SIZE` or `storage` is not aligned to
/// `CE_ENGINE_ALIGN`.
///
/// # Safety
///
/// `storage` must be valid for writes of `size` bytes and stay untouched by
/// the caller afterwards. `ops` must point to a valid table whose functions
/// are safe to call with `ctx` for as long as the engine is used.
#[no_mangle]
pub unsafe extern "C" fn ce_engine_init(
    storage: *mut c_void,
    size: usize,
    ops: *const ce_backend_ops,
    ctx: *mut c_void,
) -> *mut ce_engine {
    // All arguments are checked before any memory is touched.
    if storage.is_null()
        || ops.is_null()
        || ctx.is_null()
        || size < CE_ENGINE_SIZE
        || (storage as usize) % CE_ENGINE_ALIGN != 0
    {
        return core::ptr::null_mut();
    }
    let engine = storage.cast::<ce_engine>();
    // SAFETY: `ops` is valid per the contract; `storage` is large enough,
    // aligned and writable as checked above and per the contract.
    unsafe {
        // The backend's description area first, cleared in place: zero is a
        // valid value of every field. The engine is built straight into the
        // storage too; neither is assembled on the stack and copied.
        let raw_caps = &raw mut (*engine).1;
        raw_caps.write_bytes(0, 1);
        let backend = CBackend {
            ops: *ops,
            ctx,
            raw_caps,
            readiness: None,
            release_fence: None,
            blend: None,
            released: ReleaseMarks::new(),
        };
        let placed = &raw mut (*engine).0;
        placed.write(Engine::new_unprobed(backend));
        (*placed).probe();
    }
    engine
}

/// Registers a buffer.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`; `info` must be valid or null.
#[no_mangle]
pub unsafe extern "C" fn ce_register_buffer(
    engine: *mut ce_engine,
    buffer: u32,
    info: *const ce_buffer_info,
) -> ce_status {
    // SAFETY: per the contract both are valid when not null.
    let (Some(engine), Some(info)) = (unsafe { engine.as_mut() }, unsafe { info.as_ref() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    status(
        engine
            .0
            .register_buffer(BufferId(buffer), buffer_info_from(info)),
    )
}

/// Registers a buffer the engine may blend other layers into.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`; `info` must be valid or null.
#[no_mangle]
pub unsafe extern "C" fn ce_register_engine_writable(
    engine: *mut ce_engine,
    buffer: u32,
    info: *const ce_buffer_info,
) -> ce_status {
    // SAFETY: per the contract both are valid when not null.
    let (Some(engine), Some(info)) = (unsafe { engine.as_mut() }, unsafe { info.as_ref() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    status(
        engine
            .0
            .register_engine_writable(BufferId(buffer), buffer_info_from(info)),
    )
}

/// Removes a buffer.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_unregister_buffer(engine: *mut ce_engine, buffer: u32) -> ce_status {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) => {
            let result = status(engine.0.unregister_buffer(BufferId(buffer)));
            if result == CE_OK {
                // A buffer registered again under this id must not inherit
                // a release it never had.
                engine.0.backend_mut().released.remove(buffer);
            }
            result
        }
        None => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Hands an idle buffer to the producer.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_begin_write(engine: *mut ce_engine, buffer: u32) -> ce_status {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) => status(engine.0.begin_write(BufferId(buffer))),
        None => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Declares a buffer complete.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_finish_write(engine: *mut ce_engine, buffer: u32) -> ce_status {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) => status(engine.0.finish_write(BufferId(buffer))),
        None => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Returns the state of a buffer: 0 writable, 1 ready, 2 submitted, 3 scanning,
/// or -1 if it is not registered or `engine` is null.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_buffer_state(engine: *const ce_engine, buffer: u32) -> i32 {
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_ref() }) else {
        return -1;
    };
    match engine.0.buffer_state(BufferId(buffer)) {
        None => -1,
        Some(BufferState::Writable) => 0,
        Some(BufferState::Ready) => 1,
        Some(BufferState::Submitted) => 2,
        Some(BufferState::Scanning) => 3,
    }
}

/// Plans and submits a frame.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`. `frame` must be valid, with
/// `layers` pointing to `layer_count` layers (it may be null if the count is
/// zero). `submission` and `info` must each be valid for writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_present(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    submission: *mut u64,
    info: *mut ce_error_info,
) -> ce_status {
    // SAFETY: the contract is the same.
    unsafe {
        present_with(engine, frame, submission, info, |engine, frame| {
            engine.present(frame)
        })
    }
}

/// Plans and submits a frame, blending some of the `blendable` layers into
/// the one beneath them if the planes do not suffice.
///
/// # Safety
///
/// As [`ce_present`]; `composition` must be valid for writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_present_blending(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    blendable: u32,
    composition: *mut ce_composition,
    submission: *mut u64,
    info: *mut ce_error_info,
) -> ce_status {
    let mut blended = ce_composition::default();
    // SAFETY: the contract is the same.
    let status = unsafe {
        present_with(engine, frame, submission, info, |engine, frame| {
            let plan = engine.validate_with(frame, LayerMask::from_bits(blendable))?;
            if let Some(composition) = plan.composition() {
                blended = ce_composition {
                    target: composition.target() as u32,
                    layers: composition.layers().bits(),
                };
            }
            engine.commit(frame, &plan)
        })
    };
    if status == CE_OK {
        // SAFETY: valid for writes or null per the contract.
        if let Some(composition) = unsafe { composition.as_mut() } {
            *composition = blended;
        }
    }
    status
}

/// Reads a C frame, calls `present` with it and reports the result.
///
/// # Safety
///
/// As [`ce_present`].
#[inline(always)]
unsafe fn present_with(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    submission: *mut u64,
    info: *mut ce_error_info,
    present: impl FnOnce(&mut Engine<CBackend>, &Frame<'_>) -> Result<SubmissionId, Error>,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    let invalid = ce_error_info {
        status: CE_ERR_INVALID_ARGUMENT,
        ..ce_error_info::default()
    };
    // SAFETY: per the contract both are valid when not null.
    let (Some(engine), Some(frame)) = (unsafe { engine.as_mut() }, unsafe { frame.as_ref() })
    else {
        return report(invalid);
    };
    if frame.layer_count > MAX_LAYERS {
        return report(ce_error_info {
            status: CE_ERR_TOO_MANY_LAYERS,
            ..ce_error_info::default()
        });
    }
    if frame.layer_count > 0 && frame.layers.is_null() {
        return report(invalid);
    }
    let mut layers = [Layer::new(BufferId(0), Rect::default(), Rect::default(), 0); MAX_LAYERS];
    for (index, slot) in layers.iter_mut().enumerate().take(frame.layer_count) {
        // SAFETY: `layers` points to `layer_count` layers per the contract.
        let Some(layer) = layer_from(unsafe { *frame.layers.add(index) }) else {
            return report(ce_error_info {
                layer: index as u32,
                ..invalid
            });
        };
        *slot = layer;
    }
    let frame = Frame {
        output: OutputId(frame.output),
        layers: &layers[..frame.layer_count],
    };
    match present(&mut engine.0, &frame) {
        Ok(id) => {
            // SAFETY: `submission` is valid for writes or null per the
            // contract.
            if let Some(submission) = unsafe { submission.as_mut() } {
                *submission = id.0;
            }
            report(ce_error_info::default())
        }
        Err(error) => report(describe(error)),
    }
}

/// Takes the next event: 1 with `*event` filled, 0 for none, negative on a
/// backend inconsistency.
///
/// On a device loss with a pending frame the events come in this order:
/// Dropped (the pending submission), Released (its buffers), Released (the
/// on-screen buffer, if any), DeviceLost last. Every buffer ends READY.
/// CapabilitiesChanged does not invalidate a pending submission: it still
/// latches and is reported as Presented in queue order.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`; `event` must be valid for
/// writes.
#[no_mangle]
pub unsafe extern "C" fn ce_poll_event(engine: *mut ce_engine, event: *mut ce_event) -> i32 {
    // SAFETY: per the contract both are valid when not null.
    let (Some(engine), Some(out)) = (unsafe { engine.as_mut() }, unsafe { event.as_mut() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    let event = match engine.0.poll_event() {
        Ok(Some(event)) => event,
        Ok(None) => return 0,
        Err(error) => return describe(error).status,
    };
    *out = ce_event {
        submission: 0,
        output: 0,
        buffer: 0,
        kind: 0,
    };
    match event {
        DisplayEvent::Presented { output, submission } => {
            out.kind = 0;
            out.output = output.0;
            out.submission = submission.0;
        }
        DisplayEvent::Dropped { output, submission } => {
            out.kind = 1;
            out.output = output.0;
            out.submission = submission.0;
        }
        DisplayEvent::Released { buffer } => {
            out.kind = 2;
            out.buffer = buffer.0;
            // Delivered to the caller: one release fence may now be taken
            // with `ce_buffer_release_fd`.
            engine.0.backend_mut().released.insert(buffer.0);
        }
        DisplayEvent::DeviceLost => out.kind = 3,
        DisplayEvent::CapabilitiesChanged => out.kind = 4,
        DisplayEvent::LatchTimeout { output, submission } => {
            out.kind = 5;
            out.output = output.0;
            out.submission = submission.0;
        }
    }
    1
}

/// Sets the latch timeout in ticks; zero turns it off.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_set_latch_timeout(engine: *mut ce_engine, ticks: u64) -> ce_status {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) => {
            engine.0.set_latch_timeout((ticks != 0).then_some(ticks));
            CE_OK
        }
        None => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Tells the engine the current time in ticks. Returns
/// `CE_ERR_INVALID_ARGUMENT` if `engine` is null.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_advance_time(engine: *mut ce_engine, now: u64) -> ce_status {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) => {
            engine.0.advance_time(now);
            CE_OK
        }
        None => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Declares a buffer handed over with content that is complete once `token`
/// signals. Token 0 is refused: use `ce_finish_write` for complete content.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_finish_write_ready(
    engine: *mut ce_engine,
    buffer: u32,
    token: u64,
) -> ce_status {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) if token != 0 => status(
            engine
                .0
                .finish_write_pending(BufferId(buffer), ReadyToken(token)),
        ),
        _ => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Readiness of a buffer: a `CE_READINESS_*` value, with the token in
/// `*token` (if not null) unless it is `CE_READINESS_NONE`, or -1 if the
/// buffer is not registered or `engine` is null.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`; `token` must be valid for
/// writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_buffer_readiness(
    engine: *const ce_engine,
    buffer: u32,
    token: *mut u64,
) -> i32 {
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_ref() }) else {
        return -1;
    };
    let buffer = BufferId(buffer);
    if engine.0.buffer_state(buffer).is_none() {
        return -1;
    }
    let (value, state) = match engine.0.readiness(buffer) {
        None => return CE_READINESS_NONE,
        Some(state @ ReadinessState::Pending(_)) => (CE_READINESS_PENDING, state),
        Some(state @ ReadinessState::Failed(_)) => (CE_READINESS_FAILED, state),
        Some(state @ ReadinessState::TimedOut(_)) => (CE_READINESS_TIMED_OUT, state),
    };
    // SAFETY: `token` is valid for writes or null per the contract.
    if let Some(token) = unsafe { token.as_mut() } {
        *token = state.token().0;
    }
    value
}

/// Reports that `token` signalled. Returns how many buffers were pending on
/// it (0 changes nothing), or a negative status.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_readiness_signalled(engine: *mut ce_engine, token: u64) -> i32 {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        // At most one entry per registered buffer: the count fits.
        Some(engine) if token != 0 => engine.0.readiness_signalled(ReadyToken(token)) as i32,
        _ => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Reports that `token` will never signal. Returns how many buffers were
/// pending on it (0 changes nothing), or a negative status;
/// `CE_ERR_EVENT_QUEUE_FULL` changes nothing.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_readiness_failed(engine: *mut ce_engine, token: u64) -> i32 {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) if token != 0 => match engine.0.readiness_failed(ReadyToken(token)) {
            Ok(count) => count as i32,
            Err(error) => describe(error).status,
        },
        _ => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Sets the readiness timeout in ticks; zero turns it off.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`.
#[no_mangle]
pub unsafe extern "C" fn ce_set_readiness_timeout(engine: *mut ce_engine, ticks: u64) -> ce_status {
    // SAFETY: per the contract.
    match unsafe { engine.as_mut() } {
        Some(engine) => {
            engine
                .0
                .set_readiness_timeout((ticks != 0).then_some(ticks));
            CE_OK
        }
        None => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Registers the readiness hooks of the C backend, or removes them when
/// `ops` is null. `ops_size` must be `sizeof(ce_readiness_ops)` of the
/// caller; `set_readiness` must not be null.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`. `ops` must be valid or null,
/// and its functions safe to call with the engine's `ctx` for as long as the
/// engine is used.
#[no_mangle]
pub unsafe extern "C" fn ce_set_readiness_ops(
    engine: *mut ce_engine,
    ops: *const ce_readiness_ops,
    ops_size: usize,
) -> ce_status {
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    // The size first: a caller with a different layout must not be read.
    if !ops.is_null() && ops_size != size_of::<ce_readiness_ops>() {
        return CE_ERR_INVALID_ARGUMENT;
    }
    // SAFETY: per the contract `ops` is valid when not null, and the
    // caller's structure has this library's size.
    let readiness = match unsafe { ops.as_ref() } {
        None => None,
        Some(ops) if ops.set_readiness.is_some() => Some(*ops),
        Some(_) => return CE_ERR_INVALID_ARGUMENT,
    };
    engine.0.backend_mut().readiness = readiness;
    CE_OK
}

/// Registers the release-fence hook of the C backend, or removes it when
/// `ops` is null. `ops_size` must be `sizeof(ce_release_fence_ops)` of the
/// caller; `take_release_fd` must not be null. A refused call changes
/// nothing. Pending-release marks are kept either way.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`. `ops` must be valid or null,
/// and its function safe to call with the engine's `ctx` for as long as the
/// engine is used.
#[no_mangle]
pub unsafe extern "C" fn ce_set_release_fence_ops(
    engine: *mut ce_engine,
    ops: *const ce_release_fence_ops,
    ops_size: usize,
) -> ce_status {
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    // The size first: a caller with a different layout must not be read.
    if !ops.is_null() && ops_size != size_of::<ce_release_fence_ops>() {
        return CE_ERR_INVALID_ARGUMENT;
    }
    // SAFETY: per the contract `ops` is valid when not null, and the
    // caller's structure has this library's size.
    let release_fence = match unsafe { ops.as_ref() } {
        None => None,
        Some(ops) if ops.take_release_fd.is_some() => Some(*ops),
        Some(_) => return CE_ERR_INVALID_ARGUMENT,
    };
    engine.0.backend_mut().release_fence = release_fence;
    CE_OK
}

/// Registers the blend hooks of the C backend, or removes them when `ops` is
/// null. `ops_size` must be `sizeof(ce_blend_ops)` of the caller; neither
/// function may be null. A refused call changes nothing.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`. `ops` must be valid or null,
/// and its functions safe to call with the engine's `ctx` for as long as the
/// engine is used.
#[no_mangle]
pub unsafe extern "C" fn ce_set_blend_ops(
    engine: *mut ce_engine,
    ops: *const ce_blend_ops,
    ops_size: usize,
) -> ce_status {
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    // The size first: a caller with a different layout must not be read.
    if !ops.is_null() && ops_size != size_of::<ce_blend_ops>() {
        return CE_ERR_INVALID_ARGUMENT;
    }
    // SAFETY: per the contract `ops` is valid when not null, and the
    // caller's structure has this library's size.
    let blend = match unsafe { ops.as_ref() } {
        None => None,
        Some(ops) if ops.can_blend.is_some() && ops.blend.is_some() => Some(*ops),
        Some(_) => return CE_ERR_INVALID_ARGUMENT,
    };
    engine.0.backend_mut().blend = blend;
    CE_OK
}

/// Takes the release fence of `buffer`, at most once per `CE_EVENT_RELEASED`
/// delivered by `ce_poll_event`. On `CE_OK` `*fd_out` holds a descriptor
/// (>= 0) the caller now owns; on any error `*fd_out` (if not null) is -1
/// and nothing is transferred.
///
/// Returns `CE_ERR_INVALID_ARGUMENT` for a null `engine` or `fd_out`,
/// `CE_ERR_UNKNOWN_BUFFER` for an unregistered buffer, and
/// `CE_ERR_NO_RELEASE_FENCE` without calling the hook when no hook is
/// registered or no Released event is pending for the buffer. Otherwise the
/// hook is called once and the pending mark is cleared whatever it returns:
/// its `CE_ERR_NO_RELEASE_FENCE` or other negative status is returned as
/// is; `CE_OK` with a negative descriptor, or a positive value, becomes
/// `CE_ERR_BACKEND_PLATFORM`.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`; `fd_out` must be valid for
/// writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_buffer_release_fd(
    engine: *mut ce_engine,
    buffer: u32,
    fd_out: *mut i32,
) -> ce_status {
    // SAFETY: per the contract both are valid when not null.
    let (engine, fd_out) = (unsafe { engine.as_mut() }, unsafe { fd_out.as_mut() });
    let Some(fd_out) = fd_out else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    *fd_out = -1;
    let Some(engine) = engine else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    if engine.0.buffer_state(BufferId(buffer)).is_none() {
        return CE_ERR_UNKNOWN_BUFFER;
    }
    match engine.0.backend_mut().take_release_fd(buffer) {
        Ok(fd) => {
            *fd_out = fd;
            CE_OK
        }
        Err(code) => code,
    }
}

/// The caller's buffer table of `ce_advise`; the first entry of an id wins.
struct CBuffers<'a>(&'a [ce_buffer_entry]);

impl BufferLookup for CBuffers<'_> {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0
            .iter()
            .find(|entry| entry.buffer == buffer.0)
            .map(|entry| buffer_info_from(&entry.info))
    }
}

fn buffer_info_from(info: &ce_buffer_info) -> BufferInfo {
    BufferInfo {
        size: Size::new(info.width, info.height),
        format: PixelFormat(info.format),
        modifier: Modifier(info.modifier),
    }
}

/// Status and details of an advisory error. `fatal` is what the check
/// callback returned when it stopped the search, if it did.
fn describe_advice(error: AdviceError, fatal: Option<i32>, first_buffer: u32) -> ce_error_info {
    let mut info = ce_error_info::default();
    info.status = match error {
        AdviceError::UnknownOutput(_) => CE_ERR_UNKNOWN_OUTPUT,
        AdviceError::TooManyLayers { .. } => CE_ERR_TOO_MANY_LAYERS,
        AdviceError::UnknownBuffer { layer, buffer } => {
            info.layer = layer as u32;
            info.buffer = buffer.0;
            CE_ERR_UNKNOWN_BUFFER
        }
        AdviceError::InvalidSource { layer } => {
            info.layer = layer as u32;
            CE_ERR_INVALID_SOURCE
        }
        AdviceError::InvalidDestination { layer } => {
            info.layer = layer as u32;
            CE_ERR_INVALID_DESTINATION
        }
        AdviceError::NoComposePlane { reasons } => {
            info.reasons = reasons.bits();
            CE_ERR_NO_COMPOSE_PLANE
        }
        AdviceError::LimitExceeded => CE_ERR_SEARCH_LIMIT,
        AdviceError::Aborted => match fatal {
            // As `ce_present` reports a backend check that stopped the search.
            Some(CE_ERR_BACKEND_UNKNOWN_BUFFER) => {
                return describe(Error::Backend(BackendError::UnknownBuffer(BufferId(
                    first_buffer,
                ))))
            }
            Some(code) => return describe(Error::Backend(backend_error(code))),
            None => CE_ERR_BACKEND_REJECTED,
        },
    };
    info
}

fn placement_to(placement: &Placement) -> (u8, ce_assignment) {
    match placement {
        Placement::Plane(assignment) => (CE_PLACE_PLANE, assignment_to(assignment)),
        Placement::Compose => (CE_PLACE_COMPOSE, ce_assignment::default()),
        Placement::Hidden => (CE_PLACE_HIDDEN, ce_assignment::default()),
    }
}

fn blocker_to(blocker: Blocker) -> u8 {
    match blocker {
        Blocker::None => CE_BLOCKER_NONE,
        Blocker::Static => CE_BLOCKER_STATIC,
        Blocker::Combination => CE_BLOCKER_COMBINATION,
        Blocker::Backend => CE_BLOCKER_BACKEND,
        Blocker::Clip => CE_BLOCKER_CLIP,
        Blocker::Budget => CE_BLOCKER_BUDGET,
    }
}

/// Stateless advisory planning: which layers of `frame` go on which planes
/// of `caps`, and which contiguous run the caller composes into one buffer.
///
/// `check`, if not null, is called like `ce_backend_ops.check` with `ctx`,
/// `frame` as given, and each assignment the planner finds legal; the
/// composition target's assignment has `layer == CE_COMPOSE_LAYER`. It
/// returns `CE_OK` to accept, `CE_ERR_BACKEND_REJECTED` to try another
/// assignment, and anything else stops the call with that error.
///
/// On success `*advice` is written in full. On failure `*advice` is not
/// written, and `*info` (if not null) says why. Nothing is remembered
/// between calls.
///
/// Contract (as pinned by crates/composition-ffi/tests/advise_edge_cases.rs):
///
/// Required pointers: caps, frame, options and advice must not be NULL; a NULL
/// one returns CE_ERR_INVALID_ARGUMENT (info->layer 0) and writes nothing to
/// *advice. info may always be NULL, on success and on failure. When info is
/// given, info->status equals the return value.
///
/// Buffer table: buffers may be NULL only with buffer_count == 0, which is an
/// empty table; NULL with buffer_count > 0, or a count too large for the address
/// space (more than SIZE_MAX / 2 bytes of entries), is CE_ERR_INVALID_ARGUMENT.
/// With an empty table a layer's buffer is unknown: CE_ERR_UNKNOWN_BUFFER, with
/// info->layer and info->buffer set. Zero layers need no table.
///
/// Layers: at most CE_MAX_LAYERS (16) layers per call. frame->layer_count above
/// that returns CE_ERR_TOO_MANY_LAYERS; nothing is truncated and no layer is
/// read. This count is checked before frame->layers is tested for NULL, so a
/// count over the limit gives CE_ERR_TOO_MANY_LAYERS even with NULL layers.
/// frame->layers may be NULL only with layer_count == 0; NULL with a
/// non-zero count is CE_ERR_INVALID_ARGUMENT. Exactly 16 layers is accepted and
/// fills advice->layers completely. Zero layers succeeds: layer_count 0,
/// has_compose 0, everything else zero.
///
/// Output buffer: advice must point to a whole ce_advice (sizeof(ce_advice)
/// bytes, CE_MAX_LAYERS layer entries). There is no output-length parameter and
/// the library cannot detect a smaller buffer; a caller that passes less has
/// undefined behaviour. On CE_OK all of *advice is written: entries from
/// layer_count on are zero. On any other status *advice is not written.
///
/// Unknown output: frame->output must be the id of one of the first
/// caps->output_count entries of caps->outputs. Otherwise the result is
/// CE_ERR_UNKNOWN_OUTPUT, also with zero layers and also with output_count 0.
/// Counts in caps above the array sizes (CE_MAX_PLANES, CE_MAX_OUTPUTS,
/// CE_MAX_RESOURCE_GROUPS) are clamped to them.
///
/// Other invalid input: an options->compose.blend that is not a CE_BLEND_*
/// value is CE_ERR_INVALID_ARGUMENT, but only if compose.enabled is non-zero. A
/// layer with an invalid blend or transform is CE_ERR_INVALID_ARGUMENT with
/// info->layer set to its index. An empty source or destination rectangle is
/// CE_ERR_INVALID_SOURCE or CE_ERR_INVALID_DESTINATION with info->layer set.
/// A layer whose buffer id is not in the table is CE_ERR_UNKNOWN_BUFFER.
/// With no plane to take the composition target, CE_ERR_NO_COMPOSE_PLANE.
///
/// Return codes seen in the tests: CE_OK, CE_ERR_INVALID_ARGUMENT,
/// CE_ERR_UNKNOWN_OUTPUT, CE_ERR_TOO_MANY_LAYERS, CE_ERR_UNKNOWN_BUFFER,
/// CE_ERR_INVALID_SOURCE, CE_ERR_INVALID_DESTINATION, CE_ERR_NO_COMPOSE_PLANE.
/// The other negative statuses come from the planner limits and the check
/// callback; see their definitions.
///
/// Thread-safety: not specified.
///
/// # Safety
///
/// `caps`, `frame`, `options` and `advice` must be valid or null. `buffers`
/// must point to `buffer_count` entries (it may be null if the count is
/// zero). `frame.layers` must point to `layer_count` layers (it may be null
/// if the count is zero). `info` must be valid for writes or null. `check`
/// must be safe to call with `ctx` for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ce_advise(
    caps: *const ce_capabilities,
    buffers: *const ce_buffer_entry,
    buffer_count: usize,
    frame: *const ce_frame,
    options: *const ce_advise_options,
    check: Option<CheckFn>,
    ctx: *mut c_void,
    advice: *mut ce_advice,
    info: *mut ce_error_info,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    let invalid = ce_error_info {
        status: CE_ERR_INVALID_ARGUMENT,
        ..ce_error_info::default()
    };
    // SAFETY: per the contract each is valid when not null.
    let (Some(raw_caps), Some(raw_frame), Some(raw_options), Some(out)) = (
        unsafe { caps.as_ref() },
        unsafe { frame.as_ref() },
        unsafe { options.as_ref() },
        unsafe { advice.as_mut() },
    ) else {
        return report(invalid);
    };
    if (buffers.is_null() && buffer_count > 0)
        || buffer_count > isize::MAX as usize / size_of::<ce_buffer_entry>()
    {
        return report(invalid);
    }
    if raw_frame.layer_count > MAX_LAYERS {
        return report(ce_error_info {
            status: CE_ERR_TOO_MANY_LAYERS,
            ..ce_error_info::default()
        });
    }
    if raw_frame.layer_count > 0 && raw_frame.layers.is_null() {
        return report(invalid);
    }
    let compose = if raw_options.compose.enabled != 0 {
        let Some(blend) = blend_from(raw_options.compose.blend) else {
            return report(invalid);
        };
        Some(ComposeTarget {
            format: PixelFormat(raw_options.compose.format),
            modifier: Modifier(raw_options.compose.modifier),
            blend,
        })
    } else {
        None
    };
    let defaults = SearchLimits::default();
    let or_default = |value: u32, default: u32| if value == 0 { default } else { value };
    let options = AdviseOptions {
        limits: SearchLimits {
            steps: or_default(raw_options.max_steps, defaults.steps),
            backend_checks: or_default(raw_options.max_backend_checks, defaults.backend_checks),
        },
        max_candidates: or_default(raw_options.max_candidates, MAX_CANDIDATES),
        compose,
    };

    let mut layers = [Layer::new(BufferId(0), Rect::default(), Rect::default(), 0); MAX_LAYERS];
    for (index, slot) in layers.iter_mut().enumerate().take(raw_frame.layer_count) {
        // SAFETY: `layers` points to `layer_count` layers per the contract.
        let Some(layer) = layer_from(unsafe { *raw_frame.layers.add(index) }) else {
            return report(ce_error_info {
                layer: index as u32,
                ..invalid
            });
        };
        *slot = layer;
    }
    let count = raw_frame.layer_count;
    let rust_frame = Frame {
        output: OutputId(raw_frame.output),
        layers: &layers[..count],
    };
    let table = if buffer_count == 0 {
        &[][..]
    } else {
        // SAFETY: `buffers` is not null and points to `buffer_count`
        // entries per the contract; the size was checked above.
        unsafe { core::slice::from_raw_parts(buffers, buffer_count) }
    };
    let mut converted = Capabilities::default();
    capabilities_from(raw_caps, &mut converted);

    let mut fatal = None;
    let result = composition_core::advise(
        &rust_frame,
        &converted,
        &CBuffers(table),
        &options,
        |plan: &Plan, target: Option<usize>| {
            let Some(check) = check else {
                return Verdict::Accept;
            };
            let mut assignments = [ce_assignment::default(); MAX_LAYERS];
            let assigned = plan.assignments();
            let n = assigned.len().min(MAX_LAYERS);
            for (index, (slot, assignment)) in assignments.iter_mut().zip(assigned).enumerate() {
                *slot = assignment_to(assignment);
                if Some(index) == target {
                    slot.layer = CE_COMPOSE_LAYER;
                }
            }
            // SAFETY: `frame` is the caller's, valid for the call; the
            // assignments are a live local. See the contract for `check`.
            match unsafe { check(ctx, frame, assignments.as_ptr(), n) } {
                CE_OK => Verdict::Accept,
                CE_ERR_BACKEND_REJECTED => Verdict::TryNext,
                code => {
                    fatal = Some(code);
                    Verdict::GiveUp
                }
            }
        },
    );
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            let first = layers[..count].first().map_or(0, |l| l.buffer.0);
            return report(describe_advice(error, fatal, first));
        }
    };

    let mut written = ce_advice {
        layers: [ce_layer_advice::default(); MAX_LAYERS],
        compose: ce_assignment::default(),
        layer_count: 0,
        compose_low: 0,
        compose_high: 0,
        has_compose: 0,
    };
    for (slot, entry) in written.layers.iter_mut().zip(result.layers()) {
        let (placement, assignment) = placement_to(&entry.placement);
        *slot = ce_layer_advice {
            assignment,
            reasons: entry.reasons.bits(),
            placement,
            blocker: blocker_to(entry.blocker),
        };
    }
    written.layer_count = result.layers().len().min(MAX_LAYERS) as u32;
    if let Some(assignment) = result.compose() {
        written.compose = assignment_to(assignment);
        written.compose.layer = CE_COMPOSE_LAYER;
        written.has_compose = 1;
    }
    if let Some((low, high)) = result.compose_run() {
        written.compose_low = low as u32;
        written.compose_high = high as u32;
    }
    *out = written;
    report(ce_error_info::default())
}

/// Per-plane static reasons of one layer, without a search.
///
/// # Safety
///
/// `caps`, `layer` and `buffer` must be valid or null. `reasons` must be
/// valid for writes of `CE_MAX_PLANES` values or null. `info` must be valid
/// for writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_explain_layer(
    caps: *const ce_capabilities,
    output: u32,
    layer: *const ce_layer,
    buffer: *const ce_buffer_info,
    reasons: *mut u32,
    info: *mut ce_error_info,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    let invalid = ce_error_info {
        status: CE_ERR_INVALID_ARGUMENT,
        ..ce_error_info::default()
    };
    // SAFETY: per the contract each is valid when not null.
    let (Some(raw_caps), Some(raw_layer), Some(buffer)) = (
        unsafe { caps.as_ref() },
        unsafe { layer.as_ref() },
        unsafe { buffer.as_ref() },
    ) else {
        return report(invalid);
    };
    if reasons.is_null() {
        return report(invalid);
    }
    let Some(layer) = layer_from(*raw_layer) else {
        return report(invalid);
    };
    let mut converted = Capabilities::default();
    capabilities_from(raw_caps, &mut converted);
    let mut out = [RejectReasons::NONE; MAX_PLANES];
    if let Err(error) = composition_core::explain_layer(
        &layer,
        &buffer_info_from(buffer),
        &converted,
        OutputId(output),
        &mut out,
    ) {
        return report(describe_advice(error, None, 0));
    }
    for (index, value) in out.iter().enumerate() {
        // SAFETY: `reasons` holds `CE_MAX_PLANES` values per the contract.
        unsafe { reasons.add(index).write(value.bits()) };
    }
    report(ce_error_info::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The header's storage size should cover the engine without being
    /// wasteful; this fails when the engine grows or shrinks a lot.
    #[test]
    fn engine_storage_constant_is_reasonable() {
        let actual = size_of::<ce_engine>();
        assert!(actual <= CE_ENGINE_SIZE, "engine needs {actual} bytes");
        assert!(
            actual * 2 > CE_ENGINE_SIZE,
            "engine needs only {actual} bytes, shrink CE_ENGINE_SIZE"
        );
    }
}
