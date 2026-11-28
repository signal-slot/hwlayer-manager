//! `ce_advise` called from several threads at once: every worker runs the
//! same fixed scene many times and each result must equal a single-threaded
//! reference call. This shows only that the calls are re-entrant on the
//! host; it makes no timing claim and no hardware claim.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ptr::null_mut;
use std::sync::{Arc, Barrier};
use std::thread;

use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------
// The crate's own structures have private fields; `abi_check_advise_accepts
// _the_mirror_sizes` ties these to them.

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

// ---- header constants ------------------------------------------------------

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');
const ARGB8888: u32 = fourcc(b'A', b'R', b'2', b'4');
const NV12: u32 = fourcc(b'N', b'V', b'1', b'2');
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
/// overlay at zpos 1, as `tests/c/event_order.c` of the static library.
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

/// Buffer 1: XRGB8888 640x480; 2 and 3: ARGB8888 100x100; 4: NV12 64x64.
fn buffers() -> Vec<BufferEntry> {
    vec![
        entry(1, 640, 480, XRGB8888),
        entry(2, 100, 100, ARGB8888),
        entry(3, 100, 100, ARGB8888),
        entry(4, 64, 64, NV12),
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

fn frame(layers: &[Layer]) -> Frame {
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

/// One call of `ce_advise` on a scene the caller owns; returns the status
/// and the advice.
fn advise(caps: &Capabilities, buffers: &[BufferEntry], layers: &[Layer]) -> (i32, Advice) {
    let frame = frame(layers);
    let options = options(true);
    // SAFETY: every field of `Advice` is a plain integer.
    let mut advice: Advice = unsafe { core::mem::zeroed() };
    // SAFETY: the mirrors have the header's layout; every pointer is valid
    // for the call, and a null check callback is allowed.
    let status = unsafe {
        ce_advise(
            (caps as *const Capabilities).cast(),
            buffers.as_ptr().cast(),
            buffers.len(),
            (&raw const frame).cast(),
            (&raw const options).cast(),
            None,
            null_mut(),
            (&raw mut advice).cast(),
            null_mut(),
        )
    };
    (status, advice)
}

fn scene() -> [Layer; 4] {
    [
        background(),
        sprite(2, 1),
        layer(4, 64, 64, 0, 2, BLEND_OPAQUE),
        sprite(3, 3),
    ]
}

#[test]
fn concurrent_calls_equal_the_single_threaded_reference() {
    const ROUNDS: usize = 500;
    let (ref_status, reference) = advise(&caps(), &buffers(), &scene());
    assert_eq!(ref_status, CE_OK);

    for threads in [4usize, 8] {
        let barrier = Arc::new(Barrier::new(threads));
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    // Each worker owns its inputs; only the library is shared.
                    let caps = caps();
                    let buffers = buffers();
                    let layers = scene();
                    barrier.wait();
                    (0..ROUNDS)
                        .map(|_| advise(&caps, &buffers, &layers))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for worker in workers {
            for (status, advice) in worker.join().expect("worker panicked") {
                assert_eq!(status, CE_OK);
                assert_eq!(advice, reference);
            }
        }
    }
}
