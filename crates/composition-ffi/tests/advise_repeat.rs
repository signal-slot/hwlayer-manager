//! `ce_advise` keeps no state between calls: the same input gives the same
//! status, advice and error details however often it is called, and calls on
//! different inputs, interleaved, do not affect each other.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

use composition_ffi::*;

// ---- C-layout mirrors of the header's structures (as tests/advise.rs) ------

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

type Check = unsafe extern "C" fn(*mut c_void, *const Frame, *const Assignment, usize) -> i32;
/// The same callback as the library declares it.
type LibCheck =
    unsafe extern "C" fn(*mut c_void, *const ce_frame, *const ce_assignment, usize) -> i32;

// ---- header constants ------------------------------------------------------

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

fn plane(id: u32, kind: u8, format: u32, zpos: i32, blend_modes: u8) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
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

/// One 640x480 output, an XRGB8888 primary at zpos 0 and an ARGB8888
/// overlay at zpos 1.
fn caps() -> Box<Capabilities> {
    // SAFETY: every field of `Capabilities` is a plain integer.
    let mut caps: Box<Capabilities> = Box::new(unsafe { core::mem::zeroed() });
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

/// Buffer 1: XRGB8888 640x480; 2 and 3: ARGB8888 100x100.
fn buffers() -> Vec<BufferEntry> {
    vec![
        entry(1, 640, 480, XRGB8888),
        entry(2, 100, 100, ARGB8888),
        entry(3, 100, 100, ARGB8888),
    ]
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

fn sprite(buffer: u32, z_order: i32) -> Layer {
    layer(buffer, 100, 100, 10, z_order, BLEND_PREMULTIPLIED)
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: ComposeTarget {
            modifier: 0,
            format: XRGB8888,
            blend: BLEND_OPAQUE,
            enabled: 1,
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

/// Everything one call returns.
#[derive(PartialEq, Debug)]
struct Outcome {
    status: i32,
    advice: Advice,
    info: ErrorInfo,
    check_calls: usize,
}

unsafe extern "C" fn counting_check(
    ctx: *mut c_void,
    _frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `usize` counter the test passed; the library hands
    // over `count` valid assignments.
    let (calls, assignments) = unsafe {
        (
            &mut *ctx.cast::<usize>(),
            core::slice::from_raw_parts(assignments, count),
        )
    };
    *calls += 1;
    if assignments.iter().any(|a| a.plane == OVERLAY) {
        CE_ERR_BACKEND_REJECTED
    } else {
        CE_OK
    }
}

/// One self-contained input to `ce_advise`.
struct Input {
    caps: Box<Capabilities>,
    buffers: Vec<BufferEntry>,
    layers: Vec<Layer>,
    options: AdviseOptions,
    use_check: bool,
}

impl Input {
    fn new(layers: Vec<Layer>, use_check: bool) -> Self {
        Input {
            caps: caps(),
            buffers: buffers(),
            layers,
            options: options(),
            use_check,
        }
    }

    fn call(&self) -> Outcome {
        let frame = Frame {
            layers: self.layers.as_ptr(),
            layer_count: self.layers.len(),
            output: OUT,
        };
        let mut advice = sentinel();
        let mut info = ErrorInfo {
            status: 12345,
            ..ErrorInfo::default()
        };
        let mut check_calls = 0usize;
        let check: Option<LibCheck> = if self.use_check {
            // SAFETY: `Check` and `LibCheck` differ only in the pointee types
            // of the pointer arguments, which have the same layout.
            Some(unsafe { core::mem::transmute::<Check, LibCheck>(counting_check) })
        } else {
            None
        };
        let ctx = if self.use_check {
            (&raw mut check_calls).cast()
        } else {
            null_mut()
        };
        // SAFETY: the mirrors have the header's layout; every pointer is valid
        // for the call, and `ctx` is the counter `counting_check` expects.
        let status = unsafe {
            ce_advise(
                (&raw const *self.caps).cast(),
                self.buffers.as_ptr().cast(),
                self.buffers.len(),
                (&raw const frame).cast(),
                (&raw const self.options).cast(),
                check,
                ctx,
                (&raw mut *advice).cast(),
                (&raw mut info).cast(),
            )
        };
        Outcome {
            status,
            advice: *advice,
            info,
            check_calls,
        }
    }
}

fn direct() -> Input {
    Input::new(vec![background(), sprite(2, 1)], false)
}

fn composed() -> Input {
    Input::new(vec![background(), sprite(2, 1), sprite(3, 2)], false)
}

/// The check refuses the overlay: the callback runs on every call.
fn checked() -> Input {
    Input::new(vec![background(), sprite(2, 1)], true)
}

/// Seventeen layers: a failed call, which leaves the advice untouched.
fn failing() -> Input {
    Input::new(vec![background(); 17], false)
}

const REPEATS: usize = 1000;

#[test]
fn repeated_calls_give_identical_results() {
    for (name, input, status) in [
        ("direct", direct(), CE_OK),
        ("composed", composed(), CE_OK),
        ("checked", checked(), CE_OK),
        ("failing", failing(), CE_ERR_TOO_MANY_LAYERS),
    ] {
        let first = input.call();
        assert_eq!(first.status, status, "{name}");
        assert_eq!(first.info.status, status, "{name}");
        if input.use_check {
            assert!(first.check_calls > 0, "{name}: the callback never ran");
        }
        for n in 1..REPEATS {
            assert_eq!(input.call(), first, "{name}: call {n} differs");
        }
    }
}

#[test]
fn interleaved_inputs_do_not_affect_each_other() {
    let inputs = [direct(), composed(), checked(), failing()];
    let alone: Vec<Outcome> = inputs.iter().map(Input::call).collect();
    // The inputs differ, so the test can tell them apart.
    assert_ne!(alone[0].advice, alone[1].advice);
    assert_ne!(alone[0].status, alone[3].status);
    for n in 0..REPEATS {
        // Vary the order every round.
        for k in 0..4 {
            let i = (n + k * (1 + 2 * (n / 4 % 2))) % 4;
            assert_eq!(inputs[i].call(), alone[i], "round {n}, input {i}");
        }
    }
}
