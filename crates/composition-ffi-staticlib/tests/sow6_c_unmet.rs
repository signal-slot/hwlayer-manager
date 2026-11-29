//! SoW §6.6 through the C ABI: when no legal plane assignment exists, a C
//! caller of `ce_present` gets `CE_ERR_NO_PLANE` and a `ce_error_info` whose
//! `layer` and `reasons` (`CE_REJECT_*`, the `RejectReasons` bits of
//! composition-core) name the unmet constraint. Nothing is submitted.
//!
//! The functions are the `extern "C"` ones of `composition-ffi`, which the
//! static library exports; this file calls them from Rust with `repr(C)`
//! mirrors of the header's structures (the real ones have private fields), so
//! it needs no C compiler. Host test: it claims nothing about hardware.
//!
//! ABI gaps:
//! - ABI gap: `ce_error_info` names one layer and one reason set; a C caller
//!   cannot learn about a second impossible layer, nor which plane rejected
//!   the layer for which bit. `ce_explain_layer` gives per-plane reasons of
//!   one layer, but in a separate call.
//! - ABI gap: for "more layers than planes" the reason is `CE_REJECT_IN_USE`,
//!   not a dedicated "too many layers" bit, and the layer is the one the
//!   planner could not seat in its own order, not necessarily the last.
//! - ABI gap: a backend `check` that refuses every candidate is reported as
//!   `CE_ERR_BACKEND_REJECTED` without layer or reasons (§6.5, not covered
//!   here).

// The C ABI is unsafe to call, and this file is its caller.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::mem::size_of;

use composition_ffi as ffi;

const MAX_FORMATS: usize = 32;
const MAX_PLANES: usize = 16;
const MAX_OUTPUTS: usize = 4;
const MAX_GROUPS: usize = 8;

const XRGB8888: u32 = u32::from_le_bytes(*b"XR24");
const NV12: u32 = u32::from_le_bytes(*b"NV12");

const REJECT_FORMAT: u32 = 1 << 1;
const REJECT_SCALING: u32 = 1 << 2;
const REJECT_IN_USE: u32 = 1 << 10;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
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
struct Frame {
    layers: *const Layer,
    layer_count: usize,
    output: u32,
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
    formats: [Format; MAX_FORMATS],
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
struct Group {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Capabilities {
    planes: [PlaneCaps; MAX_PLANES],
    outputs: [OutputCaps; MAX_OUTPUTS],
    groups: [Group; MAX_GROUPS],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
}

#[repr(C)]
struct BackendEvent {
    submission: u64,
    output: u32,
    kind: u8,
}

#[repr(C)]
struct BackendOps {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut Capabilities)>,
    check: Option<unsafe extern "C" fn(*mut c_void, *const Frame, *const c_void, usize) -> i32>,
    commit:
        Option<unsafe extern "C" fn(*mut c_void, u64, *const Frame, *const c_void, usize) -> i32>,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut BackendEvent) -> bool>,
}

#[repr(C)]
#[derive(Default)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
struct Event {
    submission: u64,
    output: u32,
    buffer: u32,
    kind: u8,
}

/// The hardware of the test: two planes on one 1920x1080 output, both
/// XRGB8888 only, upscaling up to 2x, no downscaling.
struct Hardware {
    scalable: bool,
}

unsafe extern "C" fn capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    let hardware = unsafe { &*(ctx as *const Hardware) };
    let caps = unsafe { &mut *out };
    for (index, plane) in caps.planes.iter_mut().take(2).enumerate() {
        plane.formats[0] = Format {
            modifier: 0,
            format: XRGB8888,
        };
        plane.format_count = 1;
        plane.id = 10 + index as u32;
        plane.outputs = 1;
        plane.max_upscale = 2 << 16;
        plane.max_downscale = 1 << 16;
        plane.zpos_min = index as i32;
        plane.zpos_max = index as i32;
        plane.kind = index as u8;
        plane.can_scale = hardware.scalable as u8;
        plane.blend_modes = 1;
        plane.transforms = 1;
    }
    caps.plane_count = 2;
    caps.outputs[0] = OutputCaps {
        id: 1,
        width: 1920,
        height: 1080,
        refresh_mhz: 60_000,
    };
    caps.output_count = 1;
}

unsafe extern "C" fn accept(_: *mut c_void, _: *const Frame, _: *const c_void, _: usize) -> i32 {
    0
}

unsafe extern "C" fn commit(
    _: *mut c_void,
    _: u64,
    _: *const Frame,
    _: *const c_void,
    _: usize,
) -> i32 {
    0
}

unsafe extern "C" fn no_event(_: *mut c_void, _: *mut BackendEvent) -> bool {
    false
}

struct Setup {
    engine: *mut ffi::ce_engine,
    // Kept alive for the engine, which points into both.
    _storage: Vec<u64>,
    _hardware: Box<Hardware>,
}

fn setup(scalable: bool, buffers: &[(u32, u32, u32)]) -> Setup {
    assert_eq!(size_of::<Capabilities>(), size_of::<ffi::ce_capabilities>());
    assert_eq!(size_of::<Frame>(), size_of::<ffi::ce_frame>());
    assert_eq!(size_of::<ErrorInfo>(), size_of::<ffi::ce_error_info>());
    let mut hardware = Box::new(Hardware { scalable });
    let mut storage = vec![0u64; ffi::CE_ENGINE_SIZE / 8];
    let ops = BackendOps {
        capabilities: Some(capabilities),
        check: Some(accept),
        commit: Some(commit),
        poll_event: Some(no_event),
    };
    let engine = unsafe {
        ffi::ce_engine_init(
            storage.as_mut_ptr().cast(),
            ffi::CE_ENGINE_SIZE,
            (&ops as *const BackendOps).cast(),
            (&mut *hardware as *mut Hardware).cast(),
        )
    };
    assert!(!engine.is_null());
    for &(id, format, width) in buffers {
        let info = BufferInfo {
            modifier: 0,
            width,
            height: 1080,
            format,
        };
        let register =
            unsafe { ffi::ce_register_buffer(engine, id, (&info as *const BufferInfo).cast()) };
        assert_eq!(register, ffi::CE_OK);
        assert_eq!(unsafe { ffi::ce_finish_write(engine, id) }, ffi::CE_OK);
    }
    Setup {
        engine,
        _storage: storage,
        _hardware: hardware,
    }
}

fn layer(buffer: u32, source_width: u32, destination_width: u32, z_order: i32) -> Layer {
    Layer {
        buffer,
        source: Rect {
            x: 0,
            y: 0,
            width: source_width,
            height: 1080,
        },
        destination: Rect {
            x: 0,
            y: 0,
            width: destination_width,
            height: 1080,
        },
        z_order,
        alpha: 0xFFFF,
        blend: 0,
        transform: 0,
    }
}

/// Presents the layers; returns the status and the error details.
fn present(setup: &Setup, layers: &[Layer]) -> (i32, ErrorInfo) {
    let frame = Frame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: 1,
    };
    let mut info = ErrorInfo::default();
    let mut submission = 0u64;
    let status = unsafe {
        ffi::ce_present(
            setup.engine,
            (&frame as *const Frame).cast(),
            &mut submission,
            (&mut info as *mut ErrorInfo).cast(),
        )
    };
    (status, info)
}

/// Nothing was submitted: the buffers are still idle and no event is queued.
fn assert_nothing_changed(setup: &Setup, buffers: &[u32]) {
    for &buffer in buffers {
        let state = unsafe { ffi::ce_buffer_state(setup.engine, buffer) };
        assert_eq!(state, 1, "buffer {buffer} must still be CE_BUFFER_READY");
    }
    let mut event = Event {
        submission: 0,
        output: 0,
        buffer: 0,
        kind: 0,
    };
    let polled = unsafe { ffi::ce_poll_event(setup.engine, (&mut event as *mut Event).cast()) };
    assert_eq!(polled, 0);
}

#[test]
fn unsupported_format_is_named() {
    let setup = setup(false, &[(1, NV12, 1920)]);
    let (status, info) = present(&setup, &[layer(1, 1920, 1920, 0)]);
    assert_eq!(status, ffi::CE_ERR_NO_PLANE);
    assert_eq!(info.status, ffi::CE_ERR_NO_PLANE);
    assert_eq!((info.layer, info.reasons), (0, REJECT_FORMAT));
    assert_nothing_changed(&setup, &[1]);
}

#[test]
fn scale_beyond_the_limits_is_named() {
    // Upscaling is limited to 2x: a 4x layer cannot be placed.
    let setup = setup(true, &[(1, XRGB8888, 480)]);
    let (status, info) = present(&setup, &[layer(1, 480, 1920, 0)]);
    assert_eq!(status, ffi::CE_ERR_NO_PLANE);
    assert_eq!((info.layer, info.reasons), (0, REJECT_SCALING));
    assert_nothing_changed(&setup, &[1]);
}

#[test]
fn more_layers_than_planes_is_reported() {
    // ABI gap: see the module comment; the reason is IN_USE, the layer is the
    // one the planner could not seat.
    let buffers = [
        (1, XRGB8888, 1920),
        (2, XRGB8888, 1920),
        (3, XRGB8888, 1920),
    ];
    let setup = setup(false, &buffers);
    let layers = [
        layer(1, 1920, 1920, 0),
        layer(2, 1920, 1920, 1),
        layer(3, 1920, 1920, 2),
    ];
    let (status, info) = present(&setup, &layers);
    assert_eq!(status, ffi::CE_ERR_NO_PLANE);
    assert_eq!(info.reasons, REJECT_IN_USE);
    assert!(info.layer < 3);
    assert_nothing_changed(&setup, &[1, 2, 3]);
}

#[test]
fn only_the_impossible_layer_is_named_in_a_multi_layer_frame() {
    let buffers = [(1, XRGB8888, 1920), (2, NV12, 1920)];
    let setup = setup(false, &buffers);
    let layers = [layer(1, 1920, 1920, 0), layer(2, 1920, 1920, 1)];
    let (status, info) = present(&setup, &layers);
    assert_eq!(status, ffi::CE_ERR_NO_PLANE);
    assert_eq!((info.layer, info.reasons), (1, REJECT_FORMAT));
    assert_nothing_changed(&setup, &[1, 2]);
}

#[test]
fn a_rejected_frame_leaves_the_engine_usable() {
    let buffers = [(1, XRGB8888, 1920), (2, NV12, 1920)];
    let setup = setup(false, &buffers);
    let (status, _) = present(&setup, &[layer(2, 1920, 1920, 0)]);
    assert_eq!(status, ffi::CE_ERR_NO_PLANE);
    let (status, info) = present(&setup, &[layer(1, 1920, 1920, 0)]);
    assert_eq!(status, ffi::CE_OK);
    assert_eq!(info.reasons, 0);
}
