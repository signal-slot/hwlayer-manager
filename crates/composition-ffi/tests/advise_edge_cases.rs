//! Edge cases of `ce_advise` through the public extern API: null pointers,
//! zero layers, more layers than the limit or than any plane count, an
//! unknown output (the nearest thing `ce_advise` has to a profile id: the
//! capabilities come from the caller), counts beyond the table sizes, bad
//! enum values, and the output structure.
//!
//! `ce_advise` has no output-buffer length: `ce_advice` is a fixed-size
//! structure with `CE_MAX_LAYERS` entries, so there is no undersized-output
//! case; `fixed_size_advice_*` below checks what that means instead.
//!
//! Where the header does not say what happens, the test asserts what the
//! code does and says so with "undocumented".

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{null, null_mut};

use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct BufferInfo {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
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
#[derive(Clone, Copy)]
struct Frame {
    layers: *const Layer,
    layer_count: usize,
    output: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Assignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: Rect,
    destination: Rect,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Format {
    modifier: u64,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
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
#[derive(Clone, Copy)]
struct OutputCaps {
    id: u32,
    width: u32,
    height: u32,
    refresh_mhz: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ResourceGroup {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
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
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ComposeTarget {
    modifier: u64,
    format: u32,
    blend: u8,
    enabled: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AdviseOptions {
    max_steps: u32,
    max_backend_checks: u32,
    max_candidates: u32,
    compose: ComposeTarget,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct LayerAdvice {
    assignment: Assignment,
    reasons: u32,
    placement: u8,
    blocker: u8,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
struct Advice {
    layers: [LayerAdvice; 16],
    compose: Assignment,
    layer_count: u32,
    compose_low: u32,
    compose_high: u32,
    has_compose: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferEntry {
    buffer: u32,
    info: BufferInfo,
}

const MAX_LAYERS: usize = 16;

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');
const ARGB8888: u32 = fourcc(b'A', b'R', b'2', b'4');
const ALPHA_OPAQUE: u16 = 0xFFFF;
const BLEND_OPAQUE: u8 = 0;
const BLEND_PREMULTIPLIED: u8 = 1;

const OUT: u32 = 7;
const PRIMARY: u32 = 31;
const OVERLAY: u32 = 41;

// ---- fixtures --------------------------------------------------------------

fn zeroed<T: Copy>() -> Box<T> {
    // SAFETY: only used for the plain-integer mirrors above, for which the
    // all-zero pattern is valid.
    Box::new(unsafe { core::mem::zeroed() })
}

fn plane(id: u32, kind: u8, format: u32, zpos: i32, blend_modes: u8) -> PlaneCaps {
    let mut plane: PlaneCaps = *zeroed();
    plane.id = id;
    plane.kind = kind;
    plane.outputs = 1;
    plane.format_count = 1;
    plane.formats[0] = Format {
        modifier: 0,
        format,
    };
    plane.zpos_min = zpos;
    plane.blend_modes = blend_modes;
    plane.transforms = 1;
    plane
}

/// One 640x480 output, an XRGB8888 primary and an ARGB8888 overlay.
fn caps() -> Box<Capabilities> {
    let mut caps: Box<Capabilities> = zeroed();
    caps.output_count = 1;
    caps.outputs[0] = OutputCaps {
        id: OUT,
        width: 640,
        height: 480,
        refresh_mhz: 60_000,
    };
    caps.plane_count = 2;
    caps.planes[0] = plane(PRIMARY, 0, XRGB8888, 0, 1 << BLEND_OPAQUE);
    caps.planes[1] = plane(
        OVERLAY,
        1,
        ARGB8888,
        1,
        (1 << BLEND_OPAQUE) | (1 << BLEND_PREMULTIPLIED),
    );
    caps
}

fn entry(buffer: u32, width: u32, height: u32, format: u32) -> BufferEntry {
    BufferEntry {
        buffer,
        info: BufferInfo {
            modifier: 0,
            width,
            height,
            format,
        },
    }
}

/// Buffer 1: XRGB8888 640x480; 2: ARGB8888 100x100.
fn buffers() -> Vec<BufferEntry> {
    vec![entry(1, 640, 480, XRGB8888), entry(2, 100, 100, ARGB8888)]
}

fn layer(buffer: u32, width: u32, height: u32, x: i32, z_order: i32, blend: u8) -> Layer {
    Layer {
        buffer,
        source: Rect {
            x: 0,
            y: 0,
            width,
            height,
        },
        destination: Rect {
            x,
            y: 0,
            width,
            height,
        },
        z_order,
        alpha: ALPHA_OPAQUE,
        blend,
        transform: 0,
    }
}

fn background() -> Layer {
    layer(1, 640, 480, 0, 0, BLEND_OPAQUE)
}

fn sprite(z_order: i32) -> Layer {
    layer(2, 100, 100, 10, z_order, BLEND_PREMULTIPLIED)
}

fn frame_of(layers: &[Layer]) -> Frame {
    Frame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: OUT,
    }
}

fn options(compose: bool) -> AdviseOptions {
    AdviseOptions {
        compose: ComposeTarget {
            modifier: 0,
            format: XRGB8888,
            blend: BLEND_OPAQUE,
            enabled: compose as u8,
        },
        ..AdviseOptions::default()
    }
}

/// An advice every byte of which is 0xA5: a write shows.
fn sentinel() -> Box<Advice> {
    // SAFETY: every field of `Advice` is a plain integer.
    Box::new(unsafe {
        core::mem::transmute::<[u8; size_of::<Advice>()], Advice>([0xA5; size_of::<Advice>()])
    })
}

fn is_sentinel(advice: &Advice) -> bool {
    *advice == *sentinel()
}

/// The pointer arguments of one `ce_advise` call.
#[derive(Clone, Copy)]
struct Call {
    caps: *const Capabilities,
    buffers: *const BufferEntry,
    buffer_count: usize,
    frame: *const Frame,
    options: *const AdviseOptions,
}

impl Call {
    fn new(
        caps: &Capabilities,
        buffers: &[BufferEntry],
        frame: &Frame,
        options: &AdviseOptions,
    ) -> Self {
        Call {
            caps,
            buffers: buffers.as_ptr(),
            buffer_count: buffers.len(),
            frame,
            options,
        }
    }
}

/// Calls `ce_advise` without a check callback. Returns the status, the
/// advice (a sentinel if not written) and `info`. A failed call must not
/// write the advice and must report the same status in `info`.
fn advise(call: &Call) -> (i32, Box<Advice>, ErrorInfo) {
    let mut advice = sentinel();
    let mut info = ErrorInfo {
        status: 12345,
        ..ErrorInfo::default()
    };
    // SAFETY: the mirrors have the header's layout; each pointer is valid
    // or null as the test intends, and null is documented as invalid
    // argument.
    let status = unsafe {
        ce_advise(
            call.caps.cast(),
            call.buffers.cast(),
            call.buffer_count,
            call.frame.cast(),
            call.options.cast(),
            None,
            null_mut::<c_void>(),
            (&raw mut *advice).cast(),
            (&raw mut info).cast(),
        )
    };
    assert_eq!(info.status, status, "info.status differs from the result");
    if status != CE_OK {
        assert!(is_sentinel(&advice), "failed call ({status}) wrote advice");
    }
    (status, advice, info)
}

// ---- null pointers ---------------------------------------------------------

#[test]
fn each_null_required_pointer_is_invalid_argument() {
    let caps = caps();
    let bufs = buffers();
    let layers = [background()];
    let frame = frame_of(&layers);
    let opts = options(false);
    let ok = Call::new(&caps, &bufs, &frame, &opts);
    assert_eq!(advise(&ok).0, CE_OK, "the base call must succeed");

    let cases = [
        ("caps", Call { caps: null(), ..ok }),
        (
            "frame",
            Call {
                frame: null(),
                ..ok
            },
        ),
        (
            "options",
            Call {
                options: null(),
                ..ok
            },
        ),
    ];
    for (name, call) in &cases {
        let (status, _, info) = advise(call);
        assert_eq!(status, CE_ERR_INVALID_ARGUMENT, "null {name}");
        assert_eq!(info.layer, 0, "null {name}: info.layer");
    }
}

#[test]
fn null_advice_pointer_is_invalid_argument() {
    let caps = caps();
    let bufs = buffers();
    let layers = [background()];
    let frame = frame_of(&layers);
    let opts = options(false);
    let mut info = ErrorInfo::default();
    // SAFETY: a null `advice` is the case under test; the rest is valid.
    let status = unsafe {
        ce_advise(
            (&raw const *caps).cast(),
            bufs.as_ptr().cast(),
            bufs.len(),
            (&raw const frame).cast(),
            (&raw const opts).cast(),
            None,
            null_mut(),
            null_mut(),
            (&raw mut info).cast(),
        )
    };
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
    assert_eq!(info.status, CE_ERR_INVALID_ARGUMENT);
}

#[test]
fn all_pointers_null_returns_invalid_argument() {
    // SAFETY: every pointer is null, which is documented as invalid
    // argument; a null `info` is allowed.
    let status = unsafe {
        ce_advise(
            null(),
            null(),
            0,
            null(),
            null(),
            None,
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
}

#[test]
fn null_info_is_allowed_on_success_and_on_failure() {
    let caps = caps();
    let bufs = buffers();
    let layers = [background()];
    let frame = frame_of(&layers);
    let opts = options(false);
    for (frame_ptr, want) in [
        ((&raw const frame).cast::<c_void>(), CE_OK),
        (null::<c_void>(), CE_ERR_INVALID_ARGUMENT),
    ] {
        let mut advice = sentinel();
        // SAFETY: valid pointers, except the null ones under test.
        let status = unsafe {
            ce_advise(
                (&raw const *caps).cast(),
                bufs.as_ptr().cast(),
                bufs.len(),
                frame_ptr.cast(),
                (&raw const opts).cast(),
                None,
                null_mut(),
                (&raw mut *advice).cast(),
                null_mut(),
            )
        };
        assert_eq!(status, want);
    }
}

#[test]
fn null_buffer_table_with_a_count_is_invalid_and_without_is_empty() {
    let caps = caps();
    let layers = [background()];
    let frame = frame_of(&layers);
    let opts = options(false);
    let bufs = buffers();

    let mut call = Call::new(&caps, &bufs, &frame, &opts);
    call.buffers = null();
    call.buffer_count = 1;
    assert_eq!(advise(&call).0, CE_ERR_INVALID_ARGUMENT);

    // A count too large for the address space is rejected before any read.
    call.buffer_count = usize::MAX;
    assert_eq!(advise(&call).0, CE_ERR_INVALID_ARGUMENT);

    // A null table with a zero count is an empty table: the layer's buffer
    // is then unknown, which is a distinct, reported error.
    call.buffer_count = 0;
    let (status, _, info) = advise(&call);
    assert_eq!(status, CE_ERR_UNKNOWN_BUFFER);
    assert_eq!((info.layer, info.buffer), (0, 1));
}

#[test]
fn null_layers_with_a_count_is_invalid_argument() {
    let caps = caps();
    let bufs = buffers();
    let opts = options(false);
    let frame = Frame {
        layers: null(),
        layer_count: 1,
        output: OUT,
    };
    let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
    assert_eq!(info.status, CE_ERR_INVALID_ARGUMENT);
}

// ---- zero layers -----------------------------------------------------------

#[test]
fn zero_layers_with_null_layers_succeeds_with_empty_advice() {
    let caps = caps();
    let bufs = buffers();
    let opts = options(true);
    let frame = Frame {
        layers: null(),
        layer_count: 0,
        output: OUT,
    };
    let (status, advice, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_OK);
    assert_eq!(info, ErrorInfo::default());
    assert_eq!(advice.layer_count, 0);
    assert_eq!(advice.has_compose, 0);
    assert_eq!((advice.compose_low, advice.compose_high), (0, 0));
    // `*advice` is "written in full": unused entries are zero, not the
    // caller's previous bytes.
    assert!(advice.layers.iter().all(|l| *l == LayerAdvice::default()));
    assert_eq!(advice.compose, Assignment::default());
}

#[test]
fn zero_layers_with_empty_buffer_table_succeeds() {
    let caps = caps();
    let opts = options(false);
    let layers: [Layer; 0] = [];
    let frame = frame_of(&layers);
    let mut call = Call::new(&caps, &[], &frame, &opts);
    call.buffers = null();
    let (status, advice, _) = advise(&call);
    assert_eq!(status, CE_OK);
    assert_eq!(advice.layer_count, 0);
}

#[test]
fn zero_layers_on_an_unknown_output_is_still_unknown_output() {
    // Undocumented order of checks: the output is validated even when there
    // is nothing to place.
    let caps = caps();
    let bufs = buffers();
    let opts = options(false);
    let frame = Frame {
        layers: null(),
        layer_count: 0,
        output: OUT + 1,
    };
    let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_UNKNOWN_OUTPUT);
    assert_eq!(info.status, CE_ERR_UNKNOWN_OUTPUT);
}

// ---- too many layers -------------------------------------------------------

#[test]
fn layer_count_over_the_limit_is_too_many_layers() {
    let caps = caps();
    let bufs = buffers();
    let opts = options(true);
    // The check is on the count, before the layers are read: a dangling
    // non-null pointer is never dereferenced.
    for count in [MAX_LAYERS + 1, 1000, usize::MAX] {
        let frame = Frame {
            layers: core::ptr::NonNull::<Layer>::dangling().as_ptr(),
            layer_count: count,
            output: OUT,
        };
        let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
        assert_eq!(status, CE_ERR_TOO_MANY_LAYERS, "count {count}");
        assert_eq!(info.status, CE_ERR_TOO_MANY_LAYERS);
    }
    // Undocumented: the count is checked before the layers pointer is
    // tested for null.
    let frame = Frame {
        layers: null(),
        layer_count: MAX_LAYERS + 1,
        output: OUT,
    };
    let (status, _, _) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_TOO_MANY_LAYERS);
}

#[test]
fn exactly_the_maximum_layer_count_is_accepted_and_advises_every_layer() {
    let caps = caps();
    let bufs = buffers();
    let opts = options(true);
    let layers: Vec<Layer> = (0..MAX_LAYERS as i32).map(sprite).collect();
    let frame = frame_of(&layers);
    let (status, advice, _) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_OK);
    assert_eq!(advice.layer_count as usize, MAX_LAYERS);
}

#[test]
fn more_layers_than_planes_composes_the_excess() {
    // Two planes, six layers: not all can have a plane. With composition
    // enabled the call succeeds and at least one layer is composed; no
    // layer is lost.
    let caps = caps();
    let bufs = buffers();
    let mut layers = vec![background()];
    layers.extend((1..6).map(sprite));
    let frame = frame_of(&layers);
    let opts = options(true);
    let (status, advice, _) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_OK);
    assert_eq!(advice.layer_count as usize, layers.len());
    let placed = &advice.layers[..layers.len()];
    let on_plane = placed
        .iter()
        .filter(|l| l.placement == CE_PLACE_PLANE)
        .count();
    let composed = placed
        .iter()
        .filter(|l| l.placement == CE_PLACE_COMPOSE)
        .count();
    assert!(on_plane <= 2, "{on_plane} layers on two planes");
    assert!(composed >= 1, "nothing composed");
    assert_eq!(on_plane + composed, layers.len());
    // Entries past `layer_count` stay zeroed.
    assert!(advice.layers[layers.len()..]
        .iter()
        .all(|l| *l == LayerAdvice::default()));
}

#[test]
fn more_layers_than_planes_without_composition_has_no_compose_run() {
    // Undocumented: with composition disabled the call still succeeds and
    // reports no composition target.
    let caps = caps();
    let bufs = buffers();
    let mut layers = vec![background()];
    layers.extend((1..6).map(sprite));
    let frame = frame_of(&layers);
    let opts = options(false);
    let (status, advice, _) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_OK);
    assert_eq!(advice.has_compose, 0);
    let on_plane = advice.layers[..layers.len()]
        .iter()
        .filter(|l| l.placement == CE_PLACE_PLANE)
        .count();
    assert!(on_plane <= 2);
}

// ---- unknown output / profile ---------------------------------------------

#[test]
fn unknown_output_id_is_reported_and_writes_no_advice() {
    let caps = caps();
    let bufs = buffers();
    let layers = [background()];
    let opts = options(false);
    for output in [OUT + 1, 0, u32::MAX] {
        let frame = Frame {
            output,
            ..frame_of(&layers)
        };
        let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
        assert_eq!(status, CE_ERR_UNKNOWN_OUTPUT, "output {output}");
        assert_eq!(info.status, CE_ERR_UNKNOWN_OUTPUT);
    }
}

#[test]
fn empty_capabilities_have_no_known_output() {
    let mut caps = caps();
    caps.output_count = 0;
    let bufs = buffers();
    let layers = [background()];
    let frame = frame_of(&layers);
    let opts = options(false);
    let (status, _, _) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_UNKNOWN_OUTPUT);
}

#[test]
fn zero_planes_with_composition_enabled_has_no_compose_plane() {
    let mut caps = caps();
    caps.plane_count = 0;
    let bufs = buffers();
    let layers = [background()];
    let frame = frame_of(&layers);
    let opts = options(true);
    let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_NO_COMPOSE_PLANE);
    assert_eq!(info.status, CE_ERR_NO_COMPOSE_PLANE);
}

#[test]
fn counts_beyond_the_table_sizes_do_not_read_past_the_arrays() {
    // Undocumented: counts above the array sizes (16 planes, 4 outputs, 8
    // groups) are clamped by the conversion. The test passes if the call
    // returns without crashing and with a documented status.
    let bufs = buffers();
    let layers = [background(), sprite(1)];
    let frame = frame_of(&layers);
    let opts = options(true);

    let mut big = caps();
    big.plane_count = u32::MAX;
    big.output_count = u32::MAX;
    big.group_count = u32::MAX;
    let (status, _, _) = advise(&Call::new(&big, &bufs, &frame, &opts));
    assert!(
        status == CE_OK || status == CE_ERR_NO_COMPOSE_PLANE || status == CE_ERR_UNKNOWN_OUTPUT,
        "status {status}"
    );
}

#[test]
fn unknown_plane_kind_keeps_the_slot_but_the_plane_takes_nothing() {
    let mut caps = caps();
    caps.planes[1].kind = 9;
    let bufs = buffers();
    let layers = [background(), sprite(1)];
    let frame = frame_of(&layers);
    let opts = options(true);
    let (status, advice, _) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_OK);
    assert!(advice.layers[..2]
        .iter()
        .all(|l| l.placement != CE_PLACE_PLANE || l.assignment.plane != OVERLAY));
}

// ---- invalid enum values and rectangles -----------------------------------

#[test]
fn invalid_compose_blend_is_invalid_argument_only_when_enabled() {
    let caps = caps();
    let bufs = buffers();
    let layers = [background()];
    let frame = frame_of(&layers);

    let mut opts = options(true);
    opts.compose.blend = 3;
    assert_eq!(
        advise(&Call::new(&caps, &bufs, &frame, &opts)).0,
        CE_ERR_INVALID_ARGUMENT
    );
    // Undocumented: the compose target is not looked at when disabled.
    opts.compose.enabled = 0;
    assert_eq!(advise(&Call::new(&caps, &bufs, &frame, &opts)).0, CE_OK);
}

#[test]
fn invalid_layer_blend_and_transform_name_the_layer() {
    let caps = caps();
    let bufs = buffers();
    let opts = options(false);
    let mut bad_blend = sprite(1);
    bad_blend.blend = 200;
    let mut bad_transform = sprite(1);
    bad_transform.transform = 200;
    for bad in [bad_blend, bad_transform] {
        let layers = [background(), bad];
        let frame = frame_of(&layers);
        let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
        assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
        assert_eq!(info.layer, 1, "the offending layer index");
    }
}

#[test]
fn empty_source_and_destination_are_reported_with_the_layer() {
    let caps = caps();
    let bufs = buffers();
    let opts = options(false);

    let mut empty_src = sprite(1);
    empty_src.source.width = 0;
    let layers = [background(), empty_src];
    let frame = frame_of(&layers);
    let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_INVALID_SOURCE);
    assert_eq!(info.layer, 1);

    let mut empty_dst = sprite(1);
    empty_dst.destination.height = 0;
    let layers = [background(), empty_dst];
    let frame = frame_of(&layers);
    let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_INVALID_DESTINATION);
    assert_eq!(info.layer, 1);
}

#[test]
fn unknown_buffer_reports_layer_and_buffer() {
    let caps = caps();
    let bufs = buffers();
    let opts = options(false);
    let layers = [background(), layer(99, 100, 100, 0, 1, BLEND_PREMULTIPLIED)];
    let frame = frame_of(&layers);
    let (status, _, info) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_UNKNOWN_BUFFER);
    assert_eq!((info.layer, info.buffer), (1, 99));
}

#[test]
fn duplicate_buffer_ids_use_the_first_entry() {
    // The source documents "the first entry of an id wins".
    let caps = caps();
    let opts = options(false);
    let layers = [background()];
    let frame = frame_of(&layers);

    let bufs = vec![entry(1, 640, 480, XRGB8888), entry(1, 1, 1, XRGB8888)];
    assert_eq!(advise(&Call::new(&caps, &bufs, &frame, &opts)).0, CE_OK);

    let bufs = vec![entry(1, 1, 1, XRGB8888), entry(1, 640, 480, XRGB8888)];
    let (status, _, _) = advise(&Call::new(&caps, &bufs, &frame, &opts));
    assert_eq!(status, CE_ERR_INVALID_SOURCE);
}

// ---- output structure -------------------------------------------------------

#[test]
fn fixed_size_advice_has_room_for_the_maximum_layer_count() {
    // `ce_advise` takes no output length: `ce_advice` is a fixed structure
    // with MAX_LAYERS entries, so an undersized output cannot be described
    // through the API. A full-size frame fills it exactly and writes
    // nothing beyond the structure.
    assert_eq!(size_of::<Advice>(), size_of::<ce_advice>());
    let caps = caps();
    let bufs = buffers();
    let layers: Vec<Layer> = (0..MAX_LAYERS as i32).map(sprite).collect();
    let frame = frame_of(&layers);
    let opts = options(true);

    #[repr(C)]
    struct Guarded {
        advice: Advice,
        guard: [u8; 64],
    }
    let mut out: Box<Guarded> = Box::new(Guarded {
        advice: *sentinel(),
        guard: [0x5A; 64],
    });
    let mut info = ErrorInfo::default();
    // SAFETY: valid arguments; `advice` points to a whole `Advice`.
    let status = unsafe {
        ce_advise(
            (&raw const *caps).cast(),
            bufs.as_ptr().cast(),
            bufs.len(),
            (&raw const frame).cast(),
            (&raw const opts).cast(),
            None,
            null_mut(),
            (&raw mut out.advice).cast(),
            (&raw mut info).cast(),
        )
    };
    assert_eq!(status, CE_OK);
    assert_eq!(out.advice.layer_count as usize, MAX_LAYERS);
    assert!(
        out.guard.iter().all(|b| *b == 0x5A),
        "write past the advice"
    );
}
