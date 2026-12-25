//! Layout of the `repr(C)` types that `ce_advise` and its inputs and outputs
//! use, and the constants of the header, checked against
//! `include/composition_engine.h`.
//!
//! Every expected value is written out from the header (the line is cited
//! next to the assert), not computed from the Rust types, so a change on
//! either side fails here. The crate's own structures have private fields,
//! so `offset_of!` cannot name them from an integration test. Each type is
//! therefore mirrored here field by field as the header declares it: the
//! mirror's size, alignment and field offsets are asserted, and so are the
//! size and alignment of the real type, which must equal the mirror's.
//! Field offsets of the real types are thus implied by the mirror, not
//! measured on them.
//!
//! The expected values hold where `u64` is 8-byte aligned and pointers are
//! as wide as `usize` (every 64-bit target and `thumbv7em`); pointer-sized
//! members are expressed through `size_of::<usize>()`. Safe code only.
//! `offset_of!` is stable since Rust 1.77; the workspace MSRV is 1.83
//! (`docs/msrv.md`).

// The mirror fields are only named by `offset_of!`.
#![allow(dead_code)]

use core::mem::{align_of, offset_of, size_of};

use composition_core::limits::{
    MAX_FORMATS, MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES, MAX_RESOURCE_GROUPS,
};
use composition_ffi as ffi;

const P: usize = size_of::<usize>();

// ---- Mirrors, in the field order of the header ---------------------------

#[repr(C)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
struct BufferInfo {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

#[repr(C)]
struct Layer {
    buffer: u32,
    source: Rect,
    destination: Rect,
    z_order: i32,
    alpha: u16,
    blend: u8,
    transform: u8,
}

#[repr(C)]
struct Frame {
    layers: *const Layer,
    layer_count: usize,
    output: u32,
}

#[repr(C)]
struct Assignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: Rect,
    destination: Rect,
}

#[repr(C)]
struct Format {
    modifier: u64,
    format: u32,
}

#[repr(C)]
struct PlaneCaps {
    formats: [Format; 32],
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

#[repr(C)]
struct OutputCaps {
    id: u32,
    width: u32,
    height: u32,
    refresh_mhz: u32,
}

#[repr(C)]
struct ResourceGroup {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

#[repr(C)]
struct Capabilities {
    planes: [PlaneCaps; 16],
    outputs: [OutputCaps; 4],
    groups: [ResourceGroup; 8],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
}

#[repr(C)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
struct ComposeTarget {
    modifier: u64,
    format: u32,
    blend: u8,
    enabled: u8,
}

#[repr(C)]
struct AdviseOptions {
    max_steps: u32,
    max_backend_checks: u32,
    max_candidates: u32,
    compose: ComposeTarget,
}

#[repr(C)]
struct LayerAdvice {
    assignment: Assignment,
    reasons: u32,
    placement: u8,
    blocker: u8,
}

#[repr(C)]
struct Advice {
    layers: [LayerAdvice; 16],
    compose: Assignment,
    layer_count: u32,
    compose_low: u32,
    compose_high: u32,
    has_compose: u8,
}

#[repr(C)]
struct BufferEntry {
    buffer: u32,
    info: BufferInfo,
}

#[repr(C)]
struct BlendSource {
    layer: u32,
    source: Rect,
    destination: Rect,
}

#[repr(C)]
struct Composition {
    sources: [BlendSource; 15],
    destination_layer: u32,
    source_count: u32,
    blended: u32,
    has_composition: u8,
}

#[repr(C)]
struct BlendOp {
    src: u32,
    src_rect: Rect,
    dst_rect: Rect,
    alpha: u16,
    blend: u8,
}

#[repr(C)]
struct Blender {
    user: *mut u8,
    blend: Option<unsafe extern "C" fn(*mut u8, u32, *const BlendOp, usize) -> i64>,
}

/// Asserts the offset of one field of a mirror.
macro_rules! offset {
    ($ty:ty, $field:ident, $expected:expr) => {
        assert_eq!(
            offset_of!($ty, $field),
            $expected,
            concat!(stringify!($ty), ".", stringify!($field))
        )
    };
}

/// Asserts size and alignment of a mirror and of the real type.
fn size_align<M, R>(name: &str, size: usize, align: usize) {
    assert_eq!(size_of::<M>(), size, "{name}: mirror size");
    assert_eq!(align_of::<M>(), align, "{name}: mirror align");
    assert_eq!(size_of::<R>(), size, "{name}: size of the real type");
    assert_eq!(align_of::<R>(), align, "{name}: align of the real type");
}

// ---- Limits and sizes ------------------------------------------------------

#[test]
fn limits_match_the_header() {
    assert_eq!(MAX_OUTPUTS, 4); // header line 26
    assert_eq!(MAX_PLANES, 16); // header line 27
    assert_eq!(MAX_LAYERS, 16); // header line 28
    assert_eq!(MAX_FORMATS, 32); // header line 29
    assert_eq!(MAX_RESOURCE_GROUPS, 8); // header line 31
}

#[test]
fn engine_storage_constants_match_the_header() {
    assert_eq!(ffi::CE_ENGINE_SIZE, 28672); // header line 34
    assert_eq!(ffi::CE_ENGINE_ALIGN, 8); // header line 35
}

#[test]
fn rect_layout() {
    size_align::<Rect, ffi::ce_rect>("ce_rect", 16, 4); // header lines 111-116
    offset!(Rect, x, 0); // header line 112
    offset!(Rect, y, 4); // header line 113
    offset!(Rect, width, 8); // header line 114
    offset!(Rect, height, 12); // header line 115
}

#[test]
fn buffer_info_layout() {
    size_align::<BufferInfo, ffi::ce_buffer_info>("ce_buffer_info", 24, 8); // header lines 119-124
    offset!(BufferInfo, modifier, 0); // header line 120
    offset!(BufferInfo, width, 8); // header line 121
    offset!(BufferInfo, height, 12); // header line 122
    offset!(BufferInfo, format, 16); // header line 123
}

#[test]
fn layer_layout() {
    size_align::<Layer, ffi::ce_layer>("ce_layer", 44, 4); // header lines 126-134
    offset!(Layer, buffer, 0); // header line 127
    offset!(Layer, source, 4); // header line 128
    offset!(Layer, destination, 20); // header line 129
    offset!(Layer, z_order, 36); // header line 130
    offset!(Layer, alpha, 40); // header line 131
    offset!(Layer, blend, 42); // header line 132
    offset!(Layer, transform, 43); // header line 133
}

#[test]
fn frame_layout() {
    // Pointer, size_t, uint32_t: header lines 137-141.
    size_align::<Frame, ffi::ce_frame>("ce_frame", 3 * P, P);
    offset!(Frame, layers, 0); // header line 138
    offset!(Frame, layer_count, P); // header line 139
    offset!(Frame, output, 2 * P); // header line 140
}

#[test]
fn assignment_layout() {
    size_align::<Assignment, ffi::ce_assignment>("ce_assignment", 48, 4); // header lines 150-157
    offset!(Assignment, layer, 0); // header line 151
    offset!(Assignment, plane, 4); // header line 152
    offset!(Assignment, plane_index, 8); // header line 153
    offset!(Assignment, zpos, 12); // header line 154
    offset!(Assignment, source, 16); // header line 155
    offset!(Assignment, destination, 32); // header line 156
}

#[test]
fn format_layout() {
    size_align::<Format, ffi::ce_format>("ce_format", 16, 8); // header lines 159-162
    offset!(Format, modifier, 0); // header line 160
    offset!(Format, format, 8); // header line 161
}

#[test]
fn plane_caps_layout() {
    size_align::<PlaneCaps, ffi::ce_plane_caps>("ce_plane_caps", 560, 8); // header lines 164-182
    offset!(PlaneCaps, formats, 0); // header line 165
    offset!(PlaneCaps, format_count, 512); // header line 166
    offset!(PlaneCaps, id, 516); // header line 167
    offset!(PlaneCaps, outputs, 520); // header line 168
    offset!(PlaneCaps, max_upscale, 524); // header line 169
    offset!(PlaneCaps, max_downscale, 528); // header line 170
    offset!(PlaneCaps, max_source_width, 532); // header line 171
    offset!(PlaneCaps, max_source_height, 536); // header line 172
    offset!(PlaneCaps, zpos_min, 540); // header line 173
    offset!(PlaneCaps, zpos_max, 544); // header line 174
    offset!(PlaneCaps, kind, 548); // header line 175
    offset!(PlaneCaps, can_scale, 549); // header line 176
    offset!(PlaneCaps, plane_alpha, 550); // header line 177
    offset!(PlaneCaps, blend_modes, 551); // header line 178
    offset!(PlaneCaps, transforms, 552); // header line 179
    offset!(PlaneCaps, zpos_mutable, 553); // header line 180
    offset!(PlaneCaps, full_output_only, 554); // header line 181
}

#[test]
fn output_caps_layout() {
    size_align::<OutputCaps, ffi::ce_output_caps>("ce_output_caps", 16, 4); // header lines 184-189
    offset!(OutputCaps, id, 0); // header line 185
    offset!(OutputCaps, width, 4); // header line 186
    offset!(OutputCaps, height, 8); // header line 187
    offset!(OutputCaps, refresh_mhz, 12); // header line 188
}

#[test]
fn resource_group_layout() {
    size_align::<ResourceGroup, ffi::ce_resource_group>("ce_resource_group", 8, 4); // header lines 192-196
    offset!(ResourceGroup, planes, 0); // header line 193
    offset!(ResourceGroup, consumers, 4); // header line 194
    offset!(ResourceGroup, capacity, 5); // header line 195
}

#[test]
fn capabilities_layout() {
    size_align::<Capabilities, ffi::ce_capabilities>("ce_capabilities", 9104, 8); // header lines 199-208
    offset!(Capabilities, planes, 0); // header line 200
    offset!(Capabilities, outputs, 8960); // header line 201
    offset!(Capabilities, groups, 9024); // header line 202
    offset!(Capabilities, plane_count, 9088); // header line 203
    offset!(Capabilities, output_count, 9092); // header line 204
    offset!(Capabilities, group_count, 9096); // header line 205
    offset!(Capabilities, replace_pending, 9100); // header line 207
}

#[test]
fn error_info_layout() {
    size_align::<ErrorInfo, ffi::ce_error_info>("ce_error_info", 20, 4); // header lines 283-289
    offset!(ErrorInfo, status, 0); // header line 284
    offset!(ErrorInfo, layer, 4); // header line 285
    offset!(ErrorInfo, reasons, 8); // header line 286
    offset!(ErrorInfo, buffer, 12); // header line 287
    offset!(ErrorInfo, platform, 16); // header line 288
}

#[test]
fn compose_target_layout() {
    size_align::<ComposeTarget, ffi::ce_compose_target>("ce_compose_target", 16, 8); // header lines 379-384
    offset!(ComposeTarget, modifier, 0); // header line 380
    offset!(ComposeTarget, format, 8); // header line 381
    offset!(ComposeTarget, blend, 12); // header line 382
    offset!(ComposeTarget, enabled, 13); // header line 383
}

#[test]
fn advise_options_layout() {
    size_align::<AdviseOptions, ffi::ce_advise_options>("ce_advise_options", 32, 8); // header lines 386-391
    offset!(AdviseOptions, max_steps, 0); // header line 387
    offset!(AdviseOptions, max_backend_checks, 4); // header line 388
    offset!(AdviseOptions, max_candidates, 8); // header line 389
    offset!(AdviseOptions, compose, 16); // header line 390
}

#[test]
fn layer_advice_layout() {
    size_align::<LayerAdvice, ffi::ce_layer_advice>("ce_layer_advice", 56, 4); // header lines 393-398
    offset!(LayerAdvice, assignment, 0); // header line 394
    offset!(LayerAdvice, reasons, 48); // header line 395
    offset!(LayerAdvice, placement, 52); // header line 396
    offset!(LayerAdvice, blocker, 53); // header line 397
}

#[test]
fn advice_layout() {
    size_align::<Advice, ffi::ce_advice>("ce_advice", 960, 4); // header lines 400-412
    offset!(Advice, layers, 0); // header line 401
    offset!(Advice, compose, 896); // header line 402
    offset!(Advice, layer_count, 944); // header line 403
    offset!(Advice, compose_low, 948); // header line 409
    offset!(Advice, compose_high, 952); // header line 410
    offset!(Advice, has_compose, 956); // header line 411
}

#[test]
fn buffer_entry_layout() {
    size_align::<BufferEntry, ffi::ce_buffer_entry>("ce_buffer_entry", 32, 8); // header lines 415-418
    offset!(BufferEntry, buffer, 0); // header line 416
    offset!(BufferEntry, info, 8); // header line 417
}

#[test]
fn blend_source_layout() {
    size_align::<BlendSource, ffi::ce_blend_source>("ce_blend_source", 36, 4); // header lines 811-815
    offset!(BlendSource, layer, 0); // header line 812
    offset!(BlendSource, source, 4); // header line 813
    offset!(BlendSource, destination, 20); // header line 814
}

#[test]
fn composition_layout() {
    size_align::<Composition, ffi::ce_composition>("ce_composition", 556, 4); // header lines 821-827
    offset!(Composition, sources, 0); // header line 822
    offset!(Composition, destination_layer, 540); // header line 823
    offset!(Composition, source_count, 544); // header line 824
    offset!(Composition, blended, 548); // header line 825
    offset!(Composition, has_composition, 552); // header line 826
}

#[test]
fn blend_op_layout() {
    size_align::<BlendOp, ffi::ce_blend_op>("ce_blend_op", 40, 4); // header lines 830-836
    offset!(BlendOp, src, 0); // header line 831
    offset!(BlendOp, src_rect, 4); // header line 832
    offset!(BlendOp, dst_rect, 20); // header line 833
    offset!(BlendOp, alpha, 36); // header line 834
    offset!(BlendOp, blend, 38); // header line 835
}

#[test]
fn blender_layout() {
    size_align::<Blender, ffi::ce_blender>("ce_blender", 2 * P, P); // header lines 842-858
    offset!(Blender, user, 0); // header line 843
    offset!(Blender, blend, P); // header line 857
}

// ---- Constants and enum discriminants ---------------------------------------

#[test]
fn status_codes_match_the_header() {
    assert_eq!(ffi::CE_OK, 0); // header line 50
    assert_eq!(ffi::CE_ERR_INVALID_ARGUMENT, -1); // header line 51
    assert_eq!(ffi::CE_ERR_UNKNOWN_OUTPUT, -10); // header line 53
    assert_eq!(ffi::CE_ERR_TOO_MANY_LAYERS, -11); // header line 54
    assert_eq!(ffi::CE_ERR_UNKNOWN_BUFFER, -12); // header line 55
    assert_eq!(ffi::CE_ERR_INVALID_SOURCE, -13); // header line 56
    assert_eq!(ffi::CE_ERR_INVALID_DESTINATION, -14); // header line 57
    assert_eq!(ffi::CE_ERR_NO_PLANE, -15); // header line 58
    assert_eq!(ffi::CE_ERR_BACKEND_REJECTED, -16); // header line 59
    assert_eq!(ffi::CE_ERR_SEARCH_LIMIT, -17); // header line 60
    assert_eq!(ffi::CE_ERR_CANNOT_CLIP, -18); // header line 61
    assert_eq!(ffi::CE_ERR_NO_COMPOSE_PLANE, -19); // header line 63
    assert_eq!(ffi::CE_ERR_DUPLICATE_BUFFER, -30); // header line 65
    assert_eq!(ffi::CE_ERR_BUFFER_TABLE_FULL, -31); // header line 66
    assert_eq!(ffi::CE_ERR_BUFFER_IN_USE, -32); // header line 67
    assert_eq!(ffi::CE_ERR_BUFFER_NOT_READY, -33); // header line 68
    assert_eq!(ffi::CE_ERR_BUFFER_NOT_WRITABLE, -34); // header line 69
    assert_eq!(ffi::CE_ERR_BUSY, -35); // header line 70
    assert_eq!(ffi::CE_ERR_TOO_MANY_OUTPUTS, -36); // header line 71
    assert_eq!(ffi::CE_ERR_TOO_MANY_BUFFERS, -37); // header line 72
    assert_eq!(ffi::CE_ERR_EVENT_QUEUE_FULL, -38); // header line 73
    assert_eq!(ffi::CE_ERR_UNEXPECTED_LATCH, -39); // header line 74
    assert_eq!(ffi::CE_ERR_NO_RELEASE_FENCE, -40); // header line 75
    assert_eq!(ffi::CE_ERR_BACKEND_BUSY, -50); // header line 76
    assert_eq!(ffi::CE_ERR_DEVICE_LOST, -51); // header line 77
    assert_eq!(ffi::CE_ERR_BACKEND_PLATFORM, -52); // header line 78
    assert_eq!(ffi::CE_ERR_BACKEND_UNKNOWN_BUFFER, -53); // header line 79
    assert_eq!(ffi::CE_ERR_ALREADY_BLENDED, -41); // header line 779
    assert_eq!(ffi::CE_ERR_NO_BLENDER, -60); // header line 780
    assert_eq!(ffi::CE_ERR_BLEND_UNKNOWN_BUFFER, -61); // header line 781
    assert_eq!(ffi::CE_ERR_BLEND_UNSUPPORTED, -62); // header line 782
    assert_eq!(ffi::CE_ERR_BLEND_PLATFORM, -63); // header line 783
}

#[test]
fn precompose_constants_match_the_header() {
    assert_eq!(ffi::CE_BUFFER_FLAG_ENGINE_WRITABLE, 1); // header line 802
    assert_eq!(ffi::CE_COMPOSE_MASK_ALL, 0xFFFF); // header line 805
    assert_eq!(ffi::CE_MAX_BLEND_SOURCES, 15); // header line 808
    assert_eq!(ffi::CE_MAX_BLEND_SOURCES, MAX_LAYERS - 1);
}

#[test]
fn multi_composition_constants_match_the_header() {
    assert_eq!(ffi::CE_MAX_COMPOSITIONS, 2); // header line 945
    assert_eq!(
        ffi::CE_MAX_COMPOSITIONS,
        composition_core::limits::MAX_COMPOSITIONS
    );
    assert_eq!(ffi::CE_REJECT_COMPOSE_BELOW, 1 << 17); // header line 953
    assert_eq!(
        ffi::CE_REJECT_COMPOSE_BELOW,
        composition_core::RejectReasons::COMPOSE_BELOW.bits()
    );
}

#[test]
fn placement_discriminants_match_the_header() {
    assert_eq!(ffi::CE_PLACE_PLANE, 0); // header line 360
    assert_eq!(ffi::CE_PLACE_COMPOSE, 1); // header line 361
    assert_eq!(ffi::CE_PLACE_HIDDEN, 2); // header line 362
}

#[test]
fn blocker_discriminants_match_the_header() {
    assert_eq!(ffi::CE_BLOCKER_NONE, 0); // header line 367
    assert_eq!(ffi::CE_BLOCKER_STATIC, 1); // header line 368
    assert_eq!(ffi::CE_BLOCKER_COMBINATION, 2); // header line 369
    assert_eq!(ffi::CE_BLOCKER_BACKEND, 3); // header line 370
    assert_eq!(ffi::CE_BLOCKER_CLIP, 4); // header line 371
    assert_eq!(ffi::CE_BLOCKER_BUDGET, 5); // header line 372
}

#[test]
fn compose_layer_matches_the_header() {
    assert_eq!(ffi::CE_COMPOSE_LAYER, 0xFFFF_FFFF_u32); // header line 376
}
