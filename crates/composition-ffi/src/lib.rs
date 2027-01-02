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
    BlendOp, Blender, Blocker, BufferFlags, BufferId, BufferInfo, BufferLookup, BufferState,
    Capabilities, ComposeTarget, Composition, DisplayBackend, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, LayerMask, LayerTraits, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadinessState, ReadyToken, Rect, RejectReasons, ResourceGroup, ScaleLimits, SearchLimits,
    Size, SubmissionId, Transform, Verdict, Zpos, MAX_BLEND_SOURCES, MAX_CANDIDATES,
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
/// The destination buffer of a pre-composition was already blended into and
/// not redrawn since (`ce_begin_write`), and that blend cannot be reused: it
/// was for another frame, it failed, or a blended layer's buffer was redrawn
/// since. The buffer is in `ce_error_info.buffer`.
pub const CE_ERR_ALREADY_BLENDED: ce_status = -41;
/// The backend cannot take a commit yet.
pub const CE_ERR_BACKEND_BUSY: ce_status = -50;
/// The display resources are gone.
pub const CE_ERR_DEVICE_LOST: ce_status = -51;
/// A platform error; the code is in `ce_error_info.platform`.
pub const CE_ERR_BACKEND_PLATFORM: ce_status = -52;
/// The backend does not know the buffer.
pub const CE_ERR_BACKEND_UNKNOWN_BUFFER: ce_status = -53;
/// The plan has a pre-composition and no blender is set
/// (`ce_set_blender`); nothing was written.
pub const CE_ERR_NO_BLENDER: ce_status = -60;
/// The blender cannot access a buffer of the blend; `ce_error_info.buffer`
/// is the destination.
pub const CE_ERR_BLEND_UNKNOWN_BUFFER: ce_status = -61;
/// The blender does not implement a format or blend mode of the blend.
pub const CE_ERR_BLEND_UNSUPPORTED: ce_status = -62;
/// Another blender failure; its code is in `ce_error_info.platform`.
pub const CE_ERR_BLEND_PLATFORM: ce_status = -63;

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
/// `ce_error_info.reasons` bit 11: the buffer beneath a run is not
/// engine-writable.
pub const CE_REJECT_COMPOSE_WRITABLE: u32 = 1 << 11;
/// `ce_error_info.reasons` bit 12: a layer of a run is not in the mask.
pub const CE_REJECT_COMPOSE_MASK: u32 = 1 << 12;
/// `ce_error_info.reasons` bit 13: a layer of a run, or the one beneath it,
/// is scaled or transformed.
pub const CE_REJECT_COMPOSE_GEOMETRY: u32 = 1 << 13;
/// `ce_error_info.reasons` bit 14: a layer of a run reaches beyond the one
/// beneath it.
pub const CE_REJECT_COMPOSE_BOUNDS: u32 = 1 << 14;
/// `ce_error_info.reasons` bit 15: a format, modifier or blend mode the
/// blender does not implement.
pub const CE_REJECT_COMPOSE_FORMAT: u32 = 1 << 15;
/// `ce_error_info.reasons` bit 16: the buffer beneath a run is shown by
/// another layer too.
pub const CE_REJECT_COMPOSE_ALIAS: u32 = 1 << 16;
/// `ce_error_info.reasons` bit 17, with more than one composition allowed
/// (`ce_set_max_compositions`): a run failed only because the buffer beneath
/// it is not engine-writable while a layer of the run is; blending under a
/// layer of the run is refused (`docs/precomposition-q10-multi.md`, §2).
pub const CE_REJECT_COMPOSE_BELOW: u32 = 1 << 17;
/// `ce_register_buffer_flags` flag: the engine may blend layers into the
/// buffer (`docs/precomposition-design.md`, §3.1).
pub const CE_BUFFER_FLAG_ENGINE_WRITABLE: u32 = 1 << 0;
/// Compose mask of every layer a frame can have.
pub const CE_COMPOSE_MASK_ALL: u32 = 0xFFFF;
/// Header `CE_MAX_BLEND_SOURCES`: blended layers of one composition.
pub const CE_MAX_BLEND_SOURCES: usize = 15;
/// Header `CE_MAX_COMPOSITIONS`: pre-compositions one frame may have, the
/// most `ce_set_max_compositions` accepts.
pub const CE_MAX_COMPOSITIONS: usize = 2;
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
    assert!(CE_REJECT_COMPOSE_WRITABLE == RejectReasons::COMPOSE_WRITABLE.bits());
    assert!(CE_REJECT_COMPOSE_MASK == RejectReasons::COMPOSE_MASK.bits());
    assert!(CE_REJECT_COMPOSE_GEOMETRY == RejectReasons::COMPOSE_GEOMETRY.bits());
    assert!(CE_REJECT_COMPOSE_BOUNDS == RejectReasons::COMPOSE_BOUNDS.bits());
    assert!(CE_REJECT_COMPOSE_FORMAT == RejectReasons::COMPOSE_FORMAT.bits());
    assert!(CE_REJECT_COMPOSE_ALIAS == RejectReasons::COMPOSE_ALIAS.bits());
    assert!(CE_REJECT_COMPOSE_BELOW == RejectReasons::COMPOSE_BELOW.bits());
    assert!(CE_BUFFER_FLAG_ENGINE_WRITABLE == BufferFlags::ENGINE_WRITABLE.bits());
    assert!(CE_COMPOSE_MASK_ALL == LayerMask::ALL.bits());
    assert!(CE_MAX_BLEND_SOURCES == MAX_BLEND_SOURCES);
    assert!(CE_MAX_COMPOSITIONS == composition_core::limits::MAX_COMPOSITIONS);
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

/// An event from `ce_poll_event`; the fields a kind does not use are zero.
/// `kind` 0 presented, 1 dropped, 2 released, 3 device lost, 4 capabilities
/// changed, 5 latch timeout. `kind` 3 (device lost) comes last, after
/// the Dropped and Released events of a pending frame and the Released
/// events of the buffers on screen; `kind` 4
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

/// See `ce_blend_source` in the header.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ce_blend_source {
    layer: u32,
    source: ce_rect,
    destination: ce_rect,
}

/// See `ce_composition` in the header. Written in full by
/// `ce_validate_mask` and `ce_present_mask` on `CE_OK`, and as an array by
/// `ce_validate_multi` and `ce_present_multi`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_composition {
    sources: [ce_blend_source; MAX_BLEND_SOURCES],
    destination_layer: u32,
    source_count: u32,
    blended: u32,
    has_composition: u8,
}

/// See `ce_blend_op` in the header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_blend_op {
    src: u32,
    src_rect: ce_rect,
    dst_rect: ce_rect,
    alpha: u16,
    blend: u8,
}

/// The blend callback of [`ce_blender`].
type BlendFn = unsafe extern "C" fn(*mut c_void, u32, *const ce_blend_op, usize) -> i64;

/// See `ce_blender` in the header. Registered by [`ce_set_blender`],
/// separately from [`ce_backend_ops`], whose layout stays as it was.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_blender {
    user: *mut c_void,
    blend: Option<BlendFn>,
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
    /// Buffers for which `ce_poll_event` delivered a `CE_EVENT_RELEASED`
    /// that `ce_buffer_release_fd` has not consumed yet.
    released: ReleaseMarks,
    /// The blender of pre-compositions, if registered with
    /// `ce_set_blender`.
    blender: Option<ce_blender>,
}

/// A blender implemented by a C function table, for one commit.
struct CBlender(ce_blender);

impl Blender for CBlender {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        // `ce_set_blender` refuses a table without a function.
        let Some(blend) = self.0.blend else {
            return Err(BlendError::NoBlender);
        };
        let mut raw = [MaybeUninit::<ce_blend_op>::uninit(); MAX_BLEND_SOURCES];
        let count = ops.len().min(MAX_BLEND_SOURCES);
        for (slot, op) in raw.iter_mut().zip(ops) {
            slot.write(ce_blend_op {
                src: op.src.0,
                src_rect: rect_to(op.src_rect),
                dst_rect: rect_to(op.dst_rect),
                alpha: op.alpha,
                blend: op.mode as u8,
            });
        }
        // SAFETY: the first `count` entries of `raw` are initialised and
        // live for the call; the function and `user` were supplied together
        // through `ce_set_blender`, whose caller vouches for them.
        let result = unsafe { blend(self.0.user, dst.0, raw.as_ptr().cast(), count) };
        blend_result(result, dst)
    }
}

/// What a C blend callback returned, as the core's result.
fn blend_result(result: i64, dst: BufferId) -> Result<u32, BlendError> {
    if result >= 0 {
        // More pixels than a u32 holds is no count this blender can mean.
        return u32::try_from(result).map_err(|_| BlendError::Platform(0));
    }
    Err(match result {
        r if r == i64::from(CE_ERR_BLEND_UNKNOWN_BUFFER) => BlendError::UnknownBuffer(dst),
        r if r == i64::from(CE_ERR_BLEND_UNSUPPORTED) => BlendError::Unsupported,
        r => BlendError::Platform(i32::try_from(r).unwrap_or(i32::MIN)),
    })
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
            PresentError::Busy(_) => CE_ERR_BUSY,
            PresentError::TooManyOutputs => CE_ERR_TOO_MANY_OUTPUTS,
            PresentError::TooManyBuffers => CE_ERR_TOO_MANY_BUFFERS,
            PresentError::EventQueueFull => CE_ERR_EVENT_QUEUE_FULL,
            PresentError::UnexpectedLatch { .. } => CE_ERR_UNEXPECTED_LATCH,
            PresentError::AlreadyBlended(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_ALREADY_BLENDED
            }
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
        // `ce_present` and `ce_present_mask` plan and commit in one step,
        // so these cannot occur.
        Error::StalePlan | Error::PlanMismatch => CE_ERR_INVALID_ARGUMENT,
        Error::Blend(blend) => match blend {
            BlendError::NoBlender => CE_ERR_NO_BLENDER,
            BlendError::UnknownBuffer(buffer) => {
                info.buffer = buffer.0;
                CE_ERR_BLEND_UNKNOWN_BUFFER
            }
            BlendError::Unsupported => CE_ERR_BLEND_UNSUPPORTED,
            BlendError::Platform(code) => {
                info.platform = code;
                CE_ERR_BLEND_PLATFORM
            }
        },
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

/// Returns true if the caller's sizes of the pre-composition structures
/// match this library. A third function, so that `ce_abi_check` and
/// `ce_abi_check_advise` keep their signatures and their callers.
#[no_mangle]
pub extern "C" fn ce_abi_check_precompose(
    blend_source: usize,
    composition: usize,
    blend_op: usize,
    blender: usize,
) -> bool {
    blend_source == size_of::<ce_blend_source>()
        && composition == size_of::<ce_composition>()
        && blend_op == size_of::<ce_blend_op>()
        && blender == size_of::<ce_blender>()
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
            released: ReleaseMarks::new(),
            blender: None,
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
    status(engine.0.register_buffer(
        BufferId(buffer),
        BufferInfo {
            size: Size::new(info.width, info.height),
            format: PixelFormat(info.format),
            modifier: Modifier(info.modifier),
        },
    ))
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
/// While a frame is pending on the output (accepted, its latch not yet
/// reported by the backend) and the backend cannot replace it
/// (`replace_pending` is 0), it fails with `CE_ERR_BUSY`; a buffer the frame
/// shows that is being drawn gives `CE_ERR_BUFFER_NOT_READY` all the same.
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
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    // SAFETY: per the contract both are valid when not null.
    let (Some(engine), Some(frame)) = (unsafe { engine.as_mut() }, unsafe { frame.as_ref() })
    else {
        return report(INVALID);
    };
    let mut layers = [Layer::new(BufferId(0), Rect::default(), Rect::default(), 0); MAX_LAYERS];
    // SAFETY: `layers` points to `layer_count` layers per the contract.
    let count = match unsafe { read_layers(frame, &mut layers) } {
        Ok(count) => count,
        Err(details) => return report(details),
    };
    let frame = Frame {
        output: OutputId(frame.output),
        layers: &layers[..count],
    };
    match engine.0.present(&frame) {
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
/// On a device loss the events come in this order: Dropped (each pending
/// submission, if any); then, output by output, Released for the buffers of
/// that output's pending submission, then for those it had on screen, whether
/// or not a frame was pending (a buffer in more than one of these is released
/// once); DeviceLost last. Every buffer that was pending or on screen ends
/// READY; one being drawn stays WRITABLE.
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

/// The details of `CE_ERR_INVALID_ARGUMENT` with no layer named.
const INVALID: ce_error_info = ce_error_info {
    status: CE_ERR_INVALID_ARGUMENT,
    layer: 0,
    reasons: 0,
    buffer: 0,
    platform: 0,
};

/// Reads the layers of a C frame into `layers` and returns their count, or
/// the details of the error to report: `CE_ERR_TOO_MANY_LAYERS` (checked
/// first, nothing read), `CE_ERR_INVALID_ARGUMENT` for null layers with a
/// non-zero count, or for a layer with an unknown blend or transform (its
/// index in `layer`).
///
/// # Safety
///
/// `frame.layers` must point to `frame.layer_count` layers unless it is null.
unsafe fn read_layers(
    frame: &ce_frame,
    layers: &mut [Layer; MAX_LAYERS],
) -> Result<usize, ce_error_info> {
    if frame.layer_count > MAX_LAYERS {
        return Err(ce_error_info {
            status: CE_ERR_TOO_MANY_LAYERS,
            ..ce_error_info::default()
        });
    }
    if frame.layer_count > 0 && frame.layers.is_null() {
        return Err(INVALID);
    }
    for (index, slot) in layers.iter_mut().enumerate().take(frame.layer_count) {
        // SAFETY: `layers` points to `layer_count` layers per the contract.
        let Some(layer) = layer_from(unsafe { *frame.layers.add(index) }) else {
            return Err(ce_error_info {
                layer: index as u32,
                ..INVALID
            });
        };
        *slot = layer;
    }
    Ok(frame.layer_count)
}

/// The C form of a plan's composition; `has_composition` 0 and everything
/// else zero without one.
fn composition_to(composition: Option<&Composition>) -> ce_composition {
    let mut out = ce_composition {
        sources: [ce_blend_source::default(); MAX_BLEND_SOURCES],
        destination_layer: 0,
        source_count: 0,
        blended: 0,
        has_composition: 0,
    };
    let Some(composition) = composition else {
        return out;
    };
    for (slot, source) in out.sources.iter_mut().zip(composition.sources()) {
        *slot = ce_blend_source {
            layer: source.layer as u32,
            source: rect_to(source.source),
            destination: rect_to(source.destination),
        };
        out.blended |= 1 << source.layer;
    }
    out.destination_layer = composition.destination_layer() as u32;
    out.source_count = composition.sources().len().min(MAX_BLEND_SOURCES) as u32;
    out.has_composition = 1;
    out
}

/// Registers a buffer with `flags`, a set of `CE_BUFFER_FLAG_*` bits. Flags
/// this library does not know are refused with `CE_ERR_INVALID_ARGUMENT`,
/// and nothing is registered. `ce_register_buffer` is this with no flags.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`; `info` must be valid or null.
#[no_mangle]
pub unsafe extern "C" fn ce_register_buffer_flags(
    engine: *mut ce_engine,
    buffer: u32,
    info: *const ce_buffer_info,
    flags: u32,
) -> ce_status {
    // SAFETY: per the contract both are valid when not null.
    let (Some(engine), Some(info)) = (unsafe { engine.as_mut() }, unsafe { info.as_ref() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    let Some(flags) = BufferFlags::from_bits(flags) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    status(
        engine
            .0
            .register_buffer_with_flags(BufferId(buffer), buffer_info_from(info), flags),
    )
}

/// Reads the arguments common to `ce_validate_mask` and `ce_present_mask`:
/// the engine, the layers (into `layers`, returning their count) and the
/// compose mask, which may name layers `0 .. CE_MAX_LAYERS` only.
///
/// # Safety
///
/// As for `ce_present`.
unsafe fn masked_frame<'e>(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    compose_mask: u32,
    layers: &mut [Layer; MAX_LAYERS],
) -> Result<(&'e mut ce_engine, OutputId, usize, LayerMask), ce_error_info> {
    // SAFETY: per the contract both are valid when not null.
    let (Some(engine), Some(frame)) = (unsafe { engine.as_mut() }, unsafe { frame.as_ref() })
    else {
        return Err(INVALID);
    };
    // SAFETY: as for `ce_present`.
    let count = unsafe { read_layers(frame, layers) }?;
    if compose_mask & !CE_COMPOSE_MASK_ALL != 0 {
        return Err(INVALID);
    }
    Ok((
        engine,
        OutputId(frame.output),
        count,
        LayerMask::from_bits(compose_mask),
    ))
}

/// Plans a frame without submitting it, allowing the layers in
/// `compose_mask` (bit `i` for layer `i`) to be pre-composed: blended into
/// the buffer of the layer beneath them, if that buffer was registered with
/// `CE_BUFFER_FLAG_ENGINE_WRITABLE`, when the frame does not fit the planes
/// as it is. With a mask of 0 this plans as `ce_present` does.
///
/// On `CE_OK` `*composition` (if not null) is written in full: whether the
/// plan has a composition, and which layers it blends into which. With
/// `ce_set_max_compositions` above 1 the plan may have more than one: this
/// reports the first (the bottom one), `ce_validate_multi` all of them. On
/// failure it is not written, and `*info` (if not null) says why. Nothing on
/// the display changes; a backend with readiness hooks may be given the
/// frame's pending tokens, as by `ce_present`.
///
/// # Safety
///
/// As for `ce_present`; `composition` must be valid for writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_validate_mask(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    compose_mask: u32,
    composition: *mut ce_composition,
    info: *mut ce_error_info,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    let mut layers = [Layer::new(BufferId(0), Rect::default(), Rect::default(), 0); MAX_LAYERS];
    // SAFETY: per the contract.
    let (engine, output, count, mask) =
        match unsafe { masked_frame(engine, frame, compose_mask, &mut layers) } {
            Ok(read) => read,
            Err(details) => return report(details),
        };
    let frame = Frame {
        output,
        layers: &layers[..count],
    };
    match engine.0.validate_with(&frame, mask) {
        Ok(plan) => {
            // SAFETY: valid for writes or null per the contract.
            if let Some(out) = unsafe { composition.as_mut() } {
                *out = composition_to(plan.composition());
            }
            report(ce_error_info::default())
        }
        Err(error) => report(describe(error)),
    }
}

/// `ce_present` allowing the layers in `compose_mask` to be pre-composed,
/// as `ce_validate_mask` plans them. A plan with a composition is blended
/// by the blender of `ce_set_blender` before the backend commits:
/// `CE_ERR_NO_BLENDER` without one (nothing written). The blended layers'
/// buffers are reported `CE_EVENT_RELEASED` when the blend returns; the
/// destination is refused with `CE_ERR_ALREADY_BLENDED` in another frame
/// until its producer redraws it (`ce_begin_write`). A failed blend fails
/// the call with `CE_ERR_BLEND_*`, and the destination counts as blended
/// all the same. The same frame again after a failed commit is not blended
/// twice; it is refused with `CE_ERR_ALREADY_BLENDED` if the blend had failed
/// or a blended layer's buffer was redrawn since.
///
/// A pending frame gives `CE_ERR_BUSY` as by `ce_present`. A destination or a
/// blended layer's buffer that is being drawn or waits for a readiness token
/// is refused with `CE_ERR_BUFFER_NOT_READY`, also when the same frame is
/// retried and the layer would not be read again. A destination that is
/// submitted or on screen and was not blended since its producer drew it is
/// refused with `CE_ERR_BUFFER_IN_USE`, unless `CE_ERR_BUSY` applies.
/// `ce_error_info.buffer` names the buffer.
///
/// While a frame is pending and cannot be replaced, a buffer the frame shows
/// (the destination is one) that is being drawn still gives
/// `CE_ERR_BUFFER_NOT_READY`, but a buffer that is only a blended layer and
/// is being drawn gives `CE_ERR_BUSY` first. A pending readiness token
/// likewise gives `CE_ERR_BUSY` first on a blended layer, and on the
/// destination if the backend waits for tokens (`ce_set_readiness_ops`).
///
/// On `CE_OK` `*submission` and `*composition` (each if not null) are
/// written; on failure neither is, and `*info` (if not null) says why. With
/// `ce_set_max_compositions` above 1 it may blend more compositions than the
/// one it reports (the bottom one); `ce_present_multi` reports all of them.
///
/// # Safety
///
/// As for `ce_validate_mask`; `submission` must be valid for writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_present_mask(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    compose_mask: u32,
    submission: *mut u64,
    composition: *mut ce_composition,
    info: *mut ce_error_info,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    let mut layers = [Layer::new(BufferId(0), Rect::default(), Rect::default(), 0); MAX_LAYERS];
    // SAFETY: per the contract.
    let (engine, output, count, mask) =
        match unsafe { masked_frame(engine, frame, compose_mask, &mut layers) } {
            Ok(read) => read,
            Err(details) => return report(details),
        };
    let frame = Frame {
        output,
        layers: &layers[..count],
    };
    let result = present_masked(engine, &frame, mask, |id, plan| {
        // SAFETY: each is valid for writes or null per the contract.
        if let Some(out) = unsafe { submission.as_mut() } {
            *out = id.0;
        }
        // SAFETY: as above.
        if let Some(out) = unsafe { composition.as_mut() } {
            *out = composition_to(plan.composition());
        }
    });
    report(result)
}

/// Plans `frame` with `mask` and commits it with the blender of
/// `ce_set_blender`, calling `written` with the submission and the plan on
/// success; the details of the outcome are returned.
///
/// The commit takes the backend's queued events first; if they changed the
/// capabilities the plan is stale, nothing has changed, and the frame is
/// planned once more against the new ones, as `ce_present` would have
/// planned it after taking them.
fn present_masked(
    engine: &mut ce_engine,
    frame: &Frame<'_>,
    mask: LayerMask,
    written: impl FnOnce(SubmissionId, &Plan),
) -> ce_error_info {
    let mut blender = engine.0.backend().blender.map(CBlender);
    let mut attempts = 2;
    loop {
        attempts -= 1;
        let plan = match engine.0.validate_with(frame, mask) {
            Ok(plan) => plan,
            Err(error) => return describe(error),
        };
        let used = blender.as_mut().map(|b| b as &mut dyn Blender);
        match engine.0.commit_with_blender(frame, &plan, used) {
            Ok(id) => {
                written(id, &plan);
                return ce_error_info::default();
            }
            Err(Error::StalePlan) if attempts > 0 => continue,
            Err(error) => return describe(error),
        }
    }
}

/// Sets how many pre-compositions one frame may have: 1 (the default, the
/// behaviour of callers that never call this) to `CE_MAX_COMPOSITIONS`.
/// Another value is refused with `CE_ERR_INVALID_ARGUMENT` and nothing
/// changes. With 2, a frame that no single composition places may be planned
/// with two disjoint ones; a frame one composition places is planned as with
/// 1 (`docs/precomposition-q10-multi.md`).
///
/// # Safety
///
/// `engine` must come from `ce_engine_init` or be null.
#[no_mangle]
pub unsafe extern "C" fn ce_set_max_compositions(engine: *mut ce_engine, n: u32) -> ce_status {
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    // The engine clamps silently; the C call refuses instead.
    match usize::try_from(n) {
        Ok(n) if (1..=CE_MAX_COMPOSITIONS).contains(&n) => {
            engine.0.set_max_compositions(n);
            CE_OK
        }
        _ => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Whether `out_count` entries at `out` can hold every composition the
/// engine may plan now; checked before planning, so that a result is never
/// cut short after a commit.
fn multi_room(engine: &ce_engine, out: *mut ce_composition, out_count: usize) -> bool {
    !out.is_null() && out_count >= engine.0.max_compositions()
}

/// Writes the compositions of `plan` to `out[0 .. out_count]`, bottom first,
/// and zeroes the entries after them (`has_composition` 0); returns how many
/// were written. Each entry is written in place, through the pointer.
///
/// # Safety
///
/// `out` must be valid for `out_count` writes of `ce_composition`.
unsafe fn compositions_to(plan: &Plan, out: *mut ce_composition, out_count: usize) -> u32 {
    let compositions = plan.compositions();
    for index in 0..out_count {
        // SAFETY: `index < out_count`, and `out` is valid for `out_count`
        // writes per the contract; `write` reads nothing of the old value.
        unsafe {
            out.add(index)
                .write(composition_to(compositions.get(index)))
        };
    }
    // At most `CE_MAX_COMPOSITIONS`: it fits.
    compositions.len().min(out_count) as u32
}

/// `ce_validate_mask` reporting every composition of the plan: on `CE_OK`
/// `out[0 .. *written]` hold them, bottom first, and the rest of
/// `out[0 .. out_count]` is zeroed. `out_count` must be at least the
/// maximum of `ce_set_max_compositions` (1 by default) and `out` not null,
/// otherwise `CE_ERR_INVALID_ARGUMENT` before planning. On failure neither
/// `out` nor `*written` is written, and `*info` (if not null) says why.
///
/// # Safety
///
/// As for `ce_validate_mask`; `out` must be valid for `out_count` writes,
/// `written` valid for writes or null.
#[no_mangle]
pub unsafe extern "C" fn ce_validate_multi(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    compose_mask: u32,
    out: *mut ce_composition,
    out_count: usize,
    written: *mut u32,
    info: *mut ce_error_info,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    let mut layers = [Layer::new(BufferId(0), Rect::default(), Rect::default(), 0); MAX_LAYERS];
    // SAFETY: per the contract.
    let (engine, output, count, mask) =
        match unsafe { masked_frame(engine, frame, compose_mask, &mut layers) } {
            Ok(read) => read,
            Err(details) => return report(details),
        };
    if !multi_room(engine, out, out_count) {
        return report(INVALID);
    }
    let frame = Frame {
        output,
        layers: &layers[..count],
    };
    match engine.0.validate_with(&frame, mask) {
        Ok(plan) => {
            // SAFETY: `out` is valid for `out_count` writes per the contract.
            let count = unsafe { compositions_to(&plan, out, out_count) };
            // SAFETY: valid for writes or null per the contract.
            if let Some(written) = unsafe { written.as_mut() } {
                *written = count;
            }
            report(ce_error_info::default())
        }
        Err(error) => report(describe(error)),
    }
}

/// `ce_present_mask` reporting every composition, as `ce_validate_multi`
/// does: each is blended by the blender of `ce_set_blender`, bottom first,
/// before the backend commits. On `CE_OK` `*submission` (if not null), `out`
/// and `*written` (if not null) are written; on failure none of them is,
/// and `*info` (if not null) says why. A failed blend stops at that
/// composition: the destinations blended before it, and its own, count as
/// blended, the ones after it are untouched. A pending frame, and a
/// destination or a blended layer's buffer that is not ready, give the codes
/// of `ce_present_mask` (`CE_ERR_BUSY`, `CE_ERR_BUFFER_NOT_READY` or
/// `CE_ERR_BUFFER_IN_USE`), with the same precedence between them.
///
/// # Safety
///
/// As for `ce_validate_multi`; `submission` must be valid for writes or null.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn ce_present_multi(
    engine: *mut ce_engine,
    frame: *const ce_frame,
    compose_mask: u32,
    submission: *mut u64,
    out: *mut ce_composition,
    out_count: usize,
    written: *mut u32,
    info: *mut ce_error_info,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    let mut layers = [Layer::new(BufferId(0), Rect::default(), Rect::default(), 0); MAX_LAYERS];
    // SAFETY: per the contract.
    let (engine, output, count, mask) =
        match unsafe { masked_frame(engine, frame, compose_mask, &mut layers) } {
            Ok(read) => read,
            Err(details) => return report(details),
        };
    if !multi_room(engine, out, out_count) {
        return report(INVALID);
    }
    let frame = Frame {
        output,
        layers: &layers[..count],
    };
    let result = present_masked(engine, &frame, mask, |id, plan| {
        // SAFETY: valid for writes or null per the contract.
        if let Some(submission) = unsafe { submission.as_mut() } {
            *submission = id.0;
        }
        // SAFETY: `out` is valid for `out_count` writes per the contract.
        let count = unsafe { compositions_to(plan, out, out_count) };
        // SAFETY: valid for writes or null per the contract.
        if let Some(written) = unsafe { written.as_mut() } {
            *written = count;
        }
    });
    report(result)
}

/// Registers the blender of pre-compositions (`*blender` is copied), or
/// removes it when `blender` is null. `blender_size` must be
/// `sizeof(ce_blender)` of the caller; `blend` must not be null; `user` may
/// be anything. A refused call changes nothing.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init`. `blender` must be valid or
/// null, and its function safe to call with its `user` for as long as the
/// engine is used.
#[no_mangle]
pub unsafe extern "C" fn ce_set_blender(
    engine: *mut ce_engine,
    blender: *const ce_blender,
    blender_size: usize,
) -> ce_status {
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return CE_ERR_INVALID_ARGUMENT;
    };
    // The size first: a caller with a different layout must not be read.
    if !blender.is_null() && blender_size != size_of::<ce_blender>() {
        return CE_ERR_INVALID_ARGUMENT;
    }
    // SAFETY: per the contract `blender` is valid when not null, and the
    // caller's structure has this library's size.
    let table = match unsafe { blender.as_ref() } {
        None => None,
        Some(table) if table.blend.is_some() => Some(*table),
        Some(_) => return CE_ERR_INVALID_ARGUMENT,
    };
    engine.0.backend_mut().blender = table;
    CE_OK
}

/// Fills `spare` with the whole of `background` through `*blender`, so that
/// `spare` can be the destination of a composition while the producer of
/// the usual destination has stopped (`Engine::fill_buffer`;
/// `docs/precomposition-q10-stopped-producer.md`, §5). The blender is
/// called once, with one opaque op copying all of `background` into
/// `spare`; it is this call's table, not the one of `ce_set_blender`. The
/// blender decides the alpha bytes: with `ce_blend` the colour channels are
/// copied exactly and every alpha byte becomes 0xFF, so a translucent ARGB8888
/// background comes out opaque.
///
/// Refused with nothing changed (the spare keeps its state and the blender
/// is not called), in this order:
/// - `CE_ERR_INVALID_ARGUMENT`: `engine` or `pixels` null, or a `blender`
///   whose `blend` is null;
/// - the buffer checks, `ce_error_info.buffer` naming the buffer:
///   `CE_ERR_UNKNOWN_BUFFER` (either not registered),
///   `CE_ERR_DUPLICATE_BUFFER` (`spare == background`),
///   `CE_ERR_BUFFER_NOT_WRITABLE` (`spare` not registered
///   `CE_BUFFER_FLAG_ENGINE_WRITABLE`), `CE_ERR_BUFFER_IN_USE` (`spare`
///   submitted or on screen), `CE_ERR_BUFFER_NOT_READY` (either being drawn
///   or waiting for a readiness token);
/// - `CE_ERR_BLEND_UNSUPPORTED`: the two buffers differ in size;
/// - `CE_ERR_NO_BLENDER`: `blender` null.
///
/// Otherwise the blender runs. On success `*pixels` is the count it
/// returned and the spare is a fresh frame: ready, not blended. If it fails
/// the call returns its `CE_ERR_BLEND_*` (as for `ce_present_mask`) and the
/// spare is spoiled: refused as the destination of a composition with
/// `CE_ERR_ALREADY_BLENDED` until it is filled again or redrawn. `*pixels`
/// is written on `CE_OK` only; `*info` (if not null) always.
///
/// # Safety
///
/// `engine` must come from `ce_engine_init` or be null. `blender` must be
/// valid or null, with this library's layout (`CE_ABI_CHECK_PRECOMPOSE`),
/// and its function safe to call with its `user` during this call.
/// `pixels` must be valid for writes or null, `info` valid for writes or
/// null.
#[no_mangle]
pub unsafe extern "C" fn ce_fill_buffer(
    engine: *mut ce_engine,
    spare: u32,
    background: u32,
    blender: *const ce_blender,
    pixels: *mut u32,
    info: *mut ce_error_info,
) -> ce_status {
    let report = |details: ce_error_info| {
        // SAFETY: `info` is valid for writes or null per the contract.
        if let Some(info) = unsafe { info.as_mut() } {
            *info = details;
        }
        details.status
    };
    // SAFETY: per the contract.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return report(INVALID);
    };
    if pixels.is_null() {
        return report(INVALID);
    }
    // SAFETY: per the contract `blender` is valid when not null.
    let mut table = match unsafe { blender.as_ref() } {
        None => None,
        Some(table) if table.blend.is_some() => Some(CBlender(*table)),
        // As `ce_set_blender` refuses it; checked before anything changes,
        // because `CBlender` would report it as a failed blend.
        Some(_) => return report(INVALID),
    };
    let used = table.as_mut().map(|b| b as &mut dyn Blender);
    match engine
        .0
        .fill_buffer(BufferId(spare), BufferId(background), used)
    {
        Ok(count) => {
            // SAFETY: not null, and valid for writes per the contract.
            unsafe { pixels.write(count) };
            report(ce_error_info::default())
        }
        Err(error) => report(describe(error)),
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

// ---- The reference blend (composition-blend) for C callers ----------------

/// `ce_blend`: a surface is refused: its stride is below its width, its
/// memory holds fewer than `(height - 1) * stride + width` words, or the
/// sizes overflow.
pub const CE_ERR_BLEND_BAD_SURFACE: ce_status = -64;
/// `ce_blend`: the coverage-map buffer holds fewer words than
/// `ce_blend_map_words` gives for the source.
pub const CE_ERR_BLEND_BAD_MAP: ce_status = -65;

/// See `ce_blend_surface` in the header: 32-bit pixels, sizes in pixels,
/// and `len`, the number of words of memory at `pixels`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_blend_surface {
    pixels: *mut u32,
    len: usize,
    width: u32,
    height: u32,
    stride: u32,
}

/// See `ce_blend_params` in the header; mirrors `composition_blend::Params`
/// with the source rectangle and the destination position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_blend_params {
    dst_format: u32,
    src_x: u32,
    src_y: u32,
    src_width: u32,
    src_height: u32,
    dst_x: u32,
    dst_y: u32,
    alpha: u16,
    blend: u8,
}

/// Returns true if the caller's sizes of the `ce_blend` structures match
/// this library. A fourth function, so that the other checks keep their
/// signatures.
#[no_mangle]
pub extern "C" fn ce_abi_check_blend(surface: usize, params: usize) -> bool {
    surface == size_of::<ce_blend_surface>() && params == size_of::<ce_blend_params>()
}

/// Number of `uint32_t` words of the coverage map of a `width` x `height`
/// source (`composition_blend::CoverageMap::words_needed`), or `SIZE_MAX`
/// if it does not fit a `size_t`.
#[no_mangle]
pub extern "C" fn ce_blend_map_words(width: u32, height: u32) -> usize {
    composition_blend::CoverageMap::words_needed(width, height).unwrap_or(usize::MAX)
}

/// Byte span `[start, end)` of `words` words at `ptr`, if the words fit the
/// address space and a slice (at most `isize::MAX` bytes).
fn byte_span(ptr: usize, words: usize) -> Option<(usize, usize)> {
    let bytes = words.checked_mul(4).filter(|&b| b <= isize::MAX as usize)?;
    Some((ptr, ptr.checked_add(bytes)?))
}

/// Whether two byte spans share a byte (empty spans share none).
fn spans_overlap(a: (usize, usize), b: (usize, usize)) -> bool {
    a.0 < a.1 && b.0 < b.1 && a.0 < b.1 && b.0 < a.1
}

/// The memory span of a surface, if its pointer is usable for a slice of
/// `len` words: null only with `len` 0, aligned to 4 bytes.
fn surface_span(surface: &ce_blend_surface) -> Option<(usize, usize)> {
    if surface.pixels.is_null() {
        return (surface.len == 0).then_some((0, 0));
    }
    if (surface.pixels as usize) % align_of::<u32>() != 0 {
        return None;
    }
    byte_span(surface.pixels as usize, surface.len)
}

fn blend_status(error: composition_blend::Error) -> ce_status {
    match error {
        composition_blend::Error::BadSurface => CE_ERR_BLEND_BAD_SURFACE,
        composition_blend::Error::BadMap => CE_ERR_BLEND_BAD_MAP,
        // Only `touched_ranges` reports it: `ce_blend_touched_ranges` without
        // room for any range. `ce_blend` does not call it.
        composition_blend::Error::NoRoom => CE_ERR_INVALID_ARGUMENT,
    }
}

/// Blends the source rectangle of `src` over `dst` at the destination
/// position with the reference blender of `composition-blend` (integer,
/// within 1 LSB; `docs/precomposition-design.md` §4.2), and returns the
/// number of destination pixels written (0 to `UINT32_MAX`) or a negative
/// `ce_status`. Parts outside either surface are clipped away.
///
/// At plane alpha `CE_ALPHA_OPAQUE` an opaque source pixel (any pixel with
/// `CE_BLEND_OPAQUE`, else one with alpha 0xFF) has its colour channels copied
/// exactly, and 0xFF is written to the destination's alpha byte in either
/// format. In every mode but `CE_BLEND_OPAQUE` a source pixel with alpha 0
/// leaves its destination pixel as it was, alpha byte included, even where the
/// return value counts it. Every other source pixel inside the clipped
/// rectangle leaves 0xFF in the alpha byte of an XRGB8888 destination.
///
/// With `map_words` not null the coverage map of `src` is rebuilt there
/// first (`map_word_count` must be at least `ce_blend_map_words` of the
/// source) and only its covered runs of 16 pixels are visited; the result
/// is the same as without a map. The map is neither built nor read for
/// `CE_BLEND_OPAQUE`. `map_words` null with a count of 0 blends without a
/// map.
///
/// The map words are scratch: on return, even after a refusal, their
/// content is unspecified. Refusals leave the destination pixels as they
/// were: `CE_ERR_INVALID_ARGUMENT` for a null `dst`,
/// `src` or `params`, a null pointer with a non-zero length, a pointer not
/// aligned to 4 bytes, a length above what a slice can hold, or memory of
/// `dst`, `src` and the map that overlaps; `CE_ERR_BLEND_UNSUPPORTED` for a
/// `dst_format` other than `CE_FORMAT_XRGB8888`/`CE_FORMAT_ARGB8888` or a
/// `blend` other than `CE_BLEND_*`; `CE_ERR_BLEND_BAD_SURFACE` and
/// `CE_ERR_BLEND_BAD_MAP` as their documentation says.
///
/// # Safety
///
/// `dst`, `src` and `params` must be valid for reads or null. When not
/// null, `dst->pixels` must be valid for reads and writes of `dst->len`
/// words, `src->pixels` for reads of `src->len` words and `map_words` for
/// reads and writes of `map_word_count` words, and no other thread may
/// access that memory during the call. `src` is only read.
#[no_mangle]
pub unsafe extern "C" fn ce_blend(
    dst: *const ce_blend_surface,
    src: *const ce_blend_surface,
    params: *const ce_blend_params,
    map_words: *mut u32,
    map_word_count: usize,
) -> i64 {
    // SAFETY: per the contract each is valid for reads when not null.
    let (Some(&dst), Some(&src), Some(&params)) =
        (unsafe { dst.as_ref() }, unsafe { src.as_ref() }, unsafe {
            params.as_ref()
        })
    else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    let dst_format = match params.dst_format {
        CE_FORMAT_XRGB8888 => composition_blend::DstFormat::Xrgb8888,
        CE_FORMAT_ARGB8888 => composition_blend::DstFormat::Argb8888,
        _ => return CE_ERR_BLEND_UNSUPPORTED.into(),
    };
    let mode = match params.blend {
        CE_BLEND_OPAQUE => composition_blend::SrcMode::Opaque,
        CE_BLEND_PREMULTIPLIED => composition_blend::SrcMode::Premultiplied,
        CE_BLEND_COVERAGE => composition_blend::SrcMode::Coverage,
        _ => return CE_ERR_BLEND_UNSUPPORTED.into(),
    };
    // Every pointer is checked before a slice is made of it: Rust slices
    // must be aligned, within `isize::MAX` bytes, and a mutable one must not
    // overlap any other slice.
    let (Some(dst_span), Some(src_span)) = (surface_span(&dst), surface_span(&src)) else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    let use_map = !map_words.is_null() && mode != composition_blend::SrcMode::Opaque;
    let map_span = if map_words.is_null() {
        if map_word_count != 0 {
            return CE_ERR_INVALID_ARGUMENT.into();
        }
        (0, 0)
    } else if (map_words as usize) % align_of::<u32>() != 0 {
        return CE_ERR_INVALID_ARGUMENT.into();
    } else {
        match byte_span(map_words as usize, map_word_count) {
            Some(span) => span,
            None => return CE_ERR_INVALID_ARGUMENT.into(),
        }
    };
    if spans_overlap(dst_span, src_span)
        || (use_map && (spans_overlap(map_span, dst_span) || spans_overlap(map_span, src_span)))
    {
        return CE_ERR_INVALID_ARGUMENT.into();
    }
    let dst_pixels: &mut [u32] = if dst.len == 0 {
        &mut []
    } else {
        // SAFETY: not null, aligned and within `isize::MAX` bytes as checked
        // above; valid for reads and writes of `len` words, not accessed by
        // anyone else during the call, per the contract; overlaps no other
        // slice made here, as checked above.
        unsafe { core::slice::from_raw_parts_mut(dst.pixels, dst.len) }
    };
    let src_pixels: &[u32] = if src.len == 0 {
        &[]
    } else {
        // SAFETY: not null, aligned and within `isize::MAX` bytes as checked
        // above; valid for reads of `len` words per the contract, and not
        // written during the call: it overlaps neither mutable slice.
        unsafe { core::slice::from_raw_parts(src.pixels, src.len) }
    };
    let mut target = composition_blend::SurfaceMut {
        pixels: dst_pixels,
        width: dst.width,
        height: dst.height,
        stride: dst.stride,
    };
    let source = composition_blend::Surface {
        pixels: src_pixels,
        width: src.width,
        height: src.height,
        stride: src.stride,
    };
    let src_rect = composition_blend::Rect {
        x: params.src_x,
        y: params.src_y,
        w: params.src_width,
        h: params.src_height,
    };
    let blend_params = composition_blend::Params {
        dst_format,
        mode,
        plane_alpha: params.alpha,
    };
    let dst_pos = (params.dst_x, params.dst_y);
    let result = if use_map {
        let words: &mut [u32] = if map_word_count == 0 {
            &mut []
        } else {
            // SAFETY: not null, aligned and within `isize::MAX` bytes as
            // checked above; valid for reads and writes of `map_word_count`
            // words, not accessed by anyone else during the call, per the
            // contract; overlaps neither surface, as checked above.
            unsafe { core::slice::from_raw_parts_mut(map_words, map_word_count) }
        };
        blend_with_map(
            &mut target,
            dst_pos,
            &source,
            src_rect,
            &blend_params,
            words,
        )
    } else {
        composition_blend::blend(&mut target, dst_pos, &source, src_rect, &blend_params, None)
    };
    match result {
        Ok(written) => written.into(),
        Err(error) => blend_status(error).into(),
    }
}

/// Rebuilds the coverage map of `src` in `words`, then blends through it.
/// `blend` validates `dst` before writing, so a refusal leaves it as it was;
/// the map words are scratch either way.
fn blend_with_map(
    dst: &mut composition_blend::SurfaceMut,
    dst_pos: (u32, u32),
    src: &composition_blend::Surface,
    src_rect: composition_blend::Rect,
    params: &composition_blend::Params,
    words: &mut [u32],
) -> Result<u32, composition_blend::Error> {
    let mut map = composition_blend::CoverageMap::new(words, src.width, src.height)?;
    map.rebuild_all(src)?;
    composition_blend::blend(dst, dst_pos, src, src_rect, params, Some(&map))
}

/// See `ce_blend_range` in the header: `length` bytes from byte `offset` of
/// the destination surface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ce_blend_range {
    offset: usize,
    length: usize,
}

/// Returns true if the caller's size of `ce_blend_range` matches this
/// library. Apart from `ce_abi_check_blend`, which keeps its signature.
#[no_mangle]
pub extern "C" fn ce_abi_check_blend_range(range: usize) -> bool {
    range == size_of::<ce_blend_range>()
}

/// Whether `ce_blend` accepts the sizes of the surface: an empty one, or
/// `stride >= width` and `(height - 1) * stride + width` words within `len`
/// (as `composition_blend` checks the surfaces of a blend).
fn surface_fits(surface: &ce_blend_surface) -> bool {
    if surface.width == 0 || surface.height == 0 {
        return true;
    }
    let need =
        (u64::from(surface.height) - 1) * u64::from(surface.stride) + u64::from(surface.width);
    surface.stride >= surface.width && need <= surface.len as u64
}

/// Reports the destination byte ranges that `ce_blend` with the same
/// `dst`, `src`, `params` and map writes
/// (`composition_blend::touched_ranges`), for cache maintenance, and returns
/// the number of entries of `ranges` used or a negative `ce_status`. Pixel
/// memory is neither read nor written: the surfaces' pointers are only
/// checked.
///
/// Offsets are bytes from the start of the destination surface
/// (`dst->pixels`), ascending; adjacent spans are merged. When `ranges` is
/// too small its last entry is widened to bound the rest. The caller rounds
/// the ranges to cache lines.
///
/// `map_words` not null is the map as a `ce_blend` of the same source that
/// returned 0 or more left it there; it is only read, and not at all for
/// `CE_BLEND_OPAQUE`. Null with a count of 0 gives the ranges of a blend
/// without a map.
///
/// Refuses what `ce_blend` refuses, with the same codes, and with
/// `CE_ERR_INVALID_ARGUMENT` a `ranges` that is null with a non-zero
/// capacity, misaligned, too long for a slice, overlapping the pixels or the
/// map (when it is used), or without room for any entry (capacity 0) while
/// the clipped rectangle is not empty. A refusal writes nothing.
///
/// # Safety
///
/// `dst`, `src` and `params` must be valid for reads or null. When not null,
/// `map_words` must be valid for reads of `map_word_count` initialised words
/// and `ranges` for writes of `range_capacity` entries, and no other thread
/// may write the map or access `ranges` during the call.
#[no_mangle]
pub unsafe extern "C" fn ce_blend_touched_ranges(
    dst: *const ce_blend_surface,
    src: *const ce_blend_surface,
    params: *const ce_blend_params,
    map_words: *const u32,
    map_word_count: usize,
    ranges: *mut ce_blend_range,
    range_capacity: usize,
) -> i64 {
    // SAFETY: per the contract each is valid for reads when not null.
    let (Some(&dst), Some(&src), Some(&params)) =
        (unsafe { dst.as_ref() }, unsafe { src.as_ref() }, unsafe {
            params.as_ref()
        })
    else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    // The checks of `ce_blend`, in its order, so that both give one answer.
    if !matches!(params.dst_format, CE_FORMAT_XRGB8888 | CE_FORMAT_ARGB8888) {
        return CE_ERR_BLEND_UNSUPPORTED.into();
    }
    let opaque = match params.blend {
        CE_BLEND_OPAQUE => true,
        CE_BLEND_PREMULTIPLIED | CE_BLEND_COVERAGE => false,
        _ => return CE_ERR_BLEND_UNSUPPORTED.into(),
    };
    let (Some(dst_span), Some(src_span)) = (surface_span(&dst), surface_span(&src)) else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    let Some(map_span) = array_span(map_words, map_word_count) else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    let Some(range_span) = array_span(ranges, range_capacity) else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    let use_map = !map_words.is_null() && !opaque;
    if spans_overlap(dst_span, src_span)
        || spans_overlap(range_span, dst_span)
        || spans_overlap(range_span, src_span)
        || (use_map
            && (spans_overlap(map_span, dst_span)
                || spans_overlap(map_span, src_span)
                || spans_overlap(map_span, range_span)))
    {
        return CE_ERR_INVALID_ARGUMENT.into();
    }
    let map: Option<&[u32]> = if use_map {
        let need = ce_blend_map_words(src.width, src.height);
        if map_word_count < need {
            return CE_ERR_BLEND_BAD_MAP.into();
        }
        // SAFETY: not null, aligned and within `isize::MAX` bytes as checked
        // above; valid for reads of `map_word_count >= need` words and not
        // written during the call per the contract: it does not overlap
        // `ranges`, as checked above.
        Some(unsafe { core::slice::from_raw_parts(map_words, need) })
    } else {
        None
    };
    if !surface_fits(&dst) || !surface_fits(&src) {
        return CE_ERR_BLEND_BAD_SURFACE.into();
    }
    let out: &mut [MaybeUninit<ce_blend_range>] = if range_capacity == 0 {
        &mut []
    } else {
        // SAFETY: not null, aligned and within `isize::MAX` bytes as checked
        // above; valid for writes of `range_capacity` entries, not accessed
        // by anyone else during the call, per the contract; overlaps no
        // other slice made here. The entries need not be initialised.
        unsafe { core::slice::from_raw_parts_mut(ranges.cast(), range_capacity) }
    };
    match write_ranges(&dst, &src, &params, map, out) {
        Ok(used) => used as i64,
        Err(error) => blend_status(error).into(),
    }
}

/// The memory span of a caller's array of `count` entries, if its pointer is
/// usable for a slice: null only with `count` 0, aligned, and within
/// `isize::MAX` bytes and the address space.
fn array_span<T>(ptr: *const T, count: usize) -> Option<(usize, usize)> {
    if ptr.is_null() {
        return (count == 0).then_some((0, 0));
    }
    if (ptr as usize) % align_of::<T>() != 0 {
        return None;
    }
    byte_span(ptr as usize, count.checked_mul(size_of::<T>() / 4)?)
}

/// `composition_blend::touched_ranges` into the caller's entries, which are
/// not its `ByteRange`s, with a map that is already built, which a
/// `CoverageMap` cannot take (`CoverageMap::new` clears its words). So the
/// spans are walked here, each is clipped and placed by `touched_ranges`,
/// and they are merged and widened by its rule. The surfaces must fit
/// ([`surface_fits`]) and `map` hold the words of the whole source.
fn write_ranges(
    dst: &ce_blend_surface,
    src: &ce_blend_surface,
    params: &ce_blend_params,
    map: Option<&[u32]>,
    out: &mut [MaybeUninit<ce_blend_range>],
) -> Result<usize, composition_blend::Error> {
    // The ranges of `rect` of the source placed at `pos`. The mode only says
    // whether a map is used, and none is passed.
    let touched = |rect, pos, found: &mut [composition_blend::ByteRange]| {
        composition_blend::touched_ranges(
            (dst.width, dst.height, dst.stride),
            pos,
            (src.width, src.height),
            rect,
            composition_blend::SrcMode::Opaque,
            None,
            found,
        )
    };
    if out.is_empty() {
        let rect = composition_blend::Rect {
            x: params.src_x,
            y: params.src_y,
            w: params.src_width,
            h: params.src_height,
        };
        return touched(rect, (params.dst_x, params.dst_y), &mut []);
    }
    let x_end = params.src_x.saturating_add(params.src_width).min(src.width);
    let y_end = params
        .src_y
        .saturating_add(params.src_height)
        .min(src.height);
    if params.src_x >= x_end {
        return Ok(0);
    }
    let run = composition_blend::RUN;
    let words_per_row = ce_blend_map_words(src.width, 1);
    let covered = |x: u32, y: u32| {
        map.is_none_or(|words| {
            let bit = x / run;
            let word = words[y as usize * words_per_row + (bit / 32) as usize];
            word >> (bit % 32) & 1 != 0
        })
    };
    let mut used = 0usize;
    // The last entry written, as `[start, end)`.
    let mut last = composition_blend::ByteRange::default();
    for y in params.src_y..y_end {
        // A position past `u32::MAX` is past every destination.
        let Some(dst_y) = params.dst_y.checked_add(y - params.src_y) else {
            break;
        };
        if dst_y >= dst.height {
            break;
        }
        let mut x = params.src_x;
        while x < x_end {
            // Without a map the whole row is one span; with one, a run.
            let end = match map {
                None => x_end,
                Some(_) => (x / run + 1).saturating_mul(run).min(x_end),
            };
            let start = core::mem::replace(&mut x, end);
            if !covered(start, y) {
                continue;
            }
            let Some(dst_x) = params.dst_x.checked_add(start - params.src_x) else {
                break;
            };
            let rect = composition_blend::Rect {
                x: start,
                y,
                w: end - start,
                h: 1,
            };
            let mut found = [composition_blend::ByteRange::default()];
            if touched(rect, (dst_x, dst_y), &mut found)? == 0 {
                break; // Right of the destination, as is the rest of the row.
            }
            let [span] = found;
            if used > 0 && (last.end == span.start || used == out.len()) {
                last.end = span.end;
            } else {
                last = span;
                used += 1;
            }
            out[used - 1].write(ce_blend_range {
                offset: last.start,
                length: last.end - last.start,
            });
        }
    }
    Ok(used)
}

/// Copies the source rectangle of `src` to the destination position with
/// `composition_blend::copy_opaque`, which never reads a destination pixel,
/// and returns the number of destination pixels written (0 to `UINT32_MAX`)
/// or a negative `ce_status`. Parts outside either surface are clipped away.
///
/// Only for what `composition_blend::reads_destination` is false for:
/// `params->blend` `CE_BLEND_OPAQUE` at `params->alpha` `CE_ALPHA_OPAQUE`.
/// The return value and the destination pixels are then those of `ce_blend`
/// with the same arguments: the source's colour channels, and 0xFF in the
/// alpha byte in either format. Anything else is refused, not blended.
///
/// Refusals leave the destination as it was. They are those of `ce_blend`
/// without a map, with the same codes, and besides
/// `CE_ERR_BLEND_UNSUPPORTED` for another `blend` or `alpha`.
///
/// # Safety
///
/// `dst`, `src` and `params` must be valid for reads or null. When not
/// null, `dst->pixels` must be valid for reads and writes of `dst->len`
/// words and `src->pixels` for reads of `src->len` words, and no other
/// thread may access that memory during the call. `src` is only read.
#[no_mangle]
pub unsafe extern "C" fn ce_blend_copy_opaque(
    dst: *const ce_blend_surface,
    src: *const ce_blend_surface,
    params: *const ce_blend_params,
) -> i64 {
    // SAFETY: per the contract each is valid for reads when not null.
    let (Some(&dst), Some(&src), Some(&params)) =
        (unsafe { dst.as_ref() }, unsafe { src.as_ref() }, unsafe {
            params.as_ref()
        })
    else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    // The checks of `ce_blend`, in its order, so that both give one answer.
    if !matches!(params.dst_format, CE_FORMAT_XRGB8888 | CE_FORMAT_ARGB8888)
        || params.blend != CE_BLEND_OPAQUE
        || composition_blend::reads_destination(composition_blend::SrcMode::Opaque, params.alpha)
    {
        return CE_ERR_BLEND_UNSUPPORTED.into();
    }
    let (Some(dst_span), Some(src_span)) = (surface_span(&dst), surface_span(&src)) else {
        return CE_ERR_INVALID_ARGUMENT.into();
    };
    if spans_overlap(dst_span, src_span) {
        return CE_ERR_INVALID_ARGUMENT.into();
    }
    let dst_pixels: &mut [u32] = if dst.len == 0 {
        &mut []
    } else {
        // SAFETY: not null, aligned and within `isize::MAX` bytes as checked
        // above; valid for reads and writes of `len` words, not accessed by
        // anyone else during the call, per the contract; does not overlap
        // the source slice, as checked above.
        unsafe { core::slice::from_raw_parts_mut(dst.pixels, dst.len) }
    };
    let src_pixels: &[u32] = if src.len == 0 {
        &[]
    } else {
        // SAFETY: not null, aligned and within `isize::MAX` bytes as checked
        // above; valid for reads of `len` words per the contract, and not
        // written during the call: it does not overlap the mutable slice.
        unsafe { core::slice::from_raw_parts(src.pixels, src.len) }
    };
    let result = composition_blend::copy_opaque(
        &mut composition_blend::SurfaceMut {
            pixels: dst_pixels,
            width: dst.width,
            height: dst.height,
            stride: dst.stride,
        },
        (params.dst_x, params.dst_y),
        &composition_blend::Surface {
            pixels: src_pixels,
            width: src.width,
            height: src.height,
            stride: src.stride,
        },
        composition_blend::Rect {
            x: params.src_x,
            y: params.src_y,
            w: params.src_width,
            h: params.src_height,
        },
    );
    match result {
        Ok(written) => written.into(),
        Err(error) => blend_status(error).into(),
    }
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
