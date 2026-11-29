//! The eight board scenes of `tests/board/am62p_r5f` (the MCU R5F board
//! test), advised through the C API's `ce_advise` on a two-plane AM62P-like
//! topology.
//!
//! The layer sets are hard-coded from `tests/board/am62p_r5f/src/scenes.c`
//! (the `scene()` calls in `scenes_run` and `full_layer`): a safety layer
//! (ARGB8888, premultiplied, z 10) and an optional application layer
//! (RGB565, opaque, z 0), both full-panel.
//!
//! Expectations through the C API: a scene the board test presents (1-5)
//! is advised with every layer on a plane and no composition. The refusals
//! of scenes 6-8 are decided by the two-plane backend, not by the planner,
//! so they are expressed through the check callback standing in for the
//! backend's rules (a safety layer is needed; the safety buffer must be one
//! of the driver's two). Not expressible: the commit counts, latched counts
//! and releases the scenes also judge, which need the engine and backend.
//! Scene 7 (no layer) is not a refusal of `ce_advise`: an empty frame is
//! valid there, and the test pins that; the backend's refusal of it is
//! outside the advice. No `ce_engine_init` is called.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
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
type LibCheck =
    unsafe extern "C" fn(*mut c_void, *const ce_frame, *const ce_assignment, usize) -> i32;

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const ARGB8888: u32 = fourcc(b'A', b'R', b'2', b'4');
const RGB565: u32 = fourcc(b'R', b'G', b'1', b'6');
const BLEND_OPAQUE: u8 = 0;
const BLEND_PREMULTIPLIED: u8 = 1;

const OUT: u32 = 7;
const APP_PLANE: u32 = 31;
const SAFETY_PLANE: u32 = 41;
const W: u32 = 800;
const H: u32 = 480;

// Engine buffer ids of scenes.c.
const SAFETY_A: u32 = 10;
const SAFETY_B: u32 = 11;
const APP_1: u32 = 1;
const APP_2: u32 = 2;
const FOREIGN: u32 = 12;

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
    plane.zpos_max = zpos;
    plane.blend_modes = blend_modes;
    plane.transforms = 1;
    plane
}

/// Two planes: an RGB565 application plane below, an ARGB8888 safety plane
/// above, one output.
fn caps() -> Box<Capabilities> {
    // SAFETY: every field of `Capabilities` is a plain integer.
    let mut caps: Box<Capabilities> = Box::new(unsafe { core::mem::zeroed() });
    caps.output_count = 1;
    caps.outputs[0] = OutputCaps {
        id: OUT,
        width: W,
        height: H,
        refresh_mhz: 60_000,
    };
    caps.plane_count = 2;
    caps.planes[0] = plane(APP_PLANE, 0, RGB565, 0, 1 << BLEND_OPAQUE);
    caps.planes[1] = plane(
        SAFETY_PLANE,
        1,
        ARGB8888,
        1,
        (1 << BLEND_OPAQUE) | (1 << BLEND_PREMULTIPLIED),
    );
    caps
}

fn entry(buffer: u32, format: u32) -> BufferEntry {
    BufferEntry {
        buffer,
        info: BufferInfo {
            modifier: 0,
            width: W,
            height: H,
            format,
        },
    }
}

fn buffers() -> Vec<BufferEntry> {
    vec![
        entry(SAFETY_A, ARGB8888),
        entry(SAFETY_B, ARGB8888),
        entry(APP_1, RGB565),
        entry(APP_2, RGB565),
        entry(FOREIGN, ARGB8888),
    ]
}

/// scenes.c `full_layer`.
fn full_layer(id: u32, safety: bool) -> Layer {
    let rect = Rect {
        x: 0,
        y: 0,
        width: W,
        height: H,
    };
    Layer {
        buffer: id,
        source: rect,
        destination: rect,
        z_order: if safety { 10 } else { 0 },
        alpha: 0xFFFF,
        blend: if safety {
            BLEND_PREMULTIPLIED
        } else {
            BLEND_OPAQUE
        },
        transform: 0,
    }
}

/// The eight scenes: (name, layers, presented by the board test).
fn scenes() -> Vec<(&'static str, Vec<Layer>, bool)> {
    vec![
        ("safety-only", vec![full_layer(SAFETY_B, true)], true),
        (
            "app-under-safety",
            vec![full_layer(SAFETY_A, true), full_layer(APP_1, false)],
            true,
        ),
        (
            "app-replaced",
            vec![full_layer(SAFETY_A, true), full_layer(APP_2, false)],
            true,
        ),
        (
            "safety-flipped",
            vec![full_layer(SAFETY_B, true), full_layer(APP_2, false)],
            true,
        ),
        ("app-off", vec![full_layer(SAFETY_B, true)], true),
        ("refused-no-safety", vec![full_layer(APP_1, false)], false),
        ("refused-blank", vec![], false),
        (
            "refused-foreign-safety",
            vec![full_layer(FOREIGN, true)],
            false,
        ),
    ]
}

/// The two-plane backend's first rule as a check callback: the safety plane
/// must be driven.
unsafe extern "C" fn backend_check(
    _ctx: *mut c_void,
    _frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    // SAFETY: the library hands over `count` valid assignments.
    let a = unsafe { core::slice::from_raw_parts(assignments, count) };
    if a.iter().any(|x| x.plane == SAFETY_PLANE) {
        CE_OK
    } else {
        CE_ERR_BACKEND_REJECTED
    }
}

/// The backend's second rule: only the driver's two safety buffers may be
/// scanned by the safety plane.
unsafe extern "C" fn refuse_foreign(
    _ctx: *mut c_void,
    frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    // SAFETY: the library hands over a valid frame and `count` assignments.
    let (frame, a) = unsafe { (&*frame, core::slice::from_raw_parts(assignments, count)) };
    // SAFETY: the frame holds `layer_count` layers.
    let layers = unsafe { core::slice::from_raw_parts(frame.layers, frame.layer_count) };
    let foreign = a
        .iter()
        .any(|x| x.layer != CE_COMPOSE_LAYER && layers[x.layer as usize].buffer == FOREIGN);
    if foreign {
        CE_ERR_BACKEND_REJECTED
    } else {
        CE_OK
    }
}

fn advise(layers: &[Layer], check: Option<Check>) -> (i32, Box<Advice>) {
    let caps = caps();
    let buffers = buffers();
    let frame = Frame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: OUT,
    };
    // Composition off: a layer set either fits the planes or it does not.
    let options = AdviseOptions::default();
    // SAFETY: every field of `Advice` is a plain integer.
    let mut advice: Box<Advice> = Box::new(unsafe { core::mem::zeroed() });
    let mut info = ErrorInfo::default();
    // SAFETY: the mirrors have the header's layout; pointers are valid.
    let status = unsafe {
        ce_advise(
            (&raw const *caps).cast(),
            buffers.as_ptr().cast(),
            buffers.len(),
            (&raw const frame).cast(),
            (&raw const options).cast(),
            core::mem::transmute::<Option<Check>, Option<LibCheck>>(check),
            null_mut(),
            (&raw mut *advice).cast(),
            (&raw mut info).cast(),
        )
    };
    (status, advice)
}

fn fits(advice: &Advice, n: usize) -> bool {
    advice.layer_count as usize == n
        && advice.has_compose == 0
        && advice.layers[..n]
            .iter()
            .all(|l| l.placement == CE_PLACE_PLANE && l.blocker == CE_BLOCKER_NONE)
}

#[test]
fn static_planner_fits_every_scene_that_has_layers() {
    for (name, layers, _) in scenes() {
        let (status, advice) = advise(&layers, None);
        assert_eq!(status, CE_OK, "{name}");
        assert!(fits(&advice, layers.len()), "{name}");
    }
}

#[test]
fn presented_scenes_fit_the_planes_with_the_backend_rules() {
    for (name, layers, presented) in scenes() {
        if !presented {
            continue;
        }
        let (status, advice) = advise(&layers, Some(backend_check));
        assert_eq!(status, CE_OK, "{name}");
        assert!(fits(&advice, layers.len()), "{name}");
        // The safety layer sits on the safety plane, the application layer
        // below it on the application plane.
        assert_eq!(advice.layers[0].assignment.plane, SAFETY_PLANE, "{name}");
        if layers.len() == 2 {
            assert_eq!(advice.layers[1].assignment.plane, APP_PLANE, "{name}");
        }
    }
}

#[test]
fn scene_without_safety_layer_is_not_advised_as_fitting() {
    let (_, layers, presented) = scenes().remove(5);
    assert!(!presented);
    let (status, advice) = advise(&layers, Some(backend_check));
    assert!(
        status != CE_OK || !fits(&advice, layers.len()),
        "status {status}: advised as fitting"
    );
}

#[test]
fn foreign_safety_buffer_is_only_refused_by_the_backend_rule() {
    let (_, layers, presented) = scenes().remove(7);
    assert!(!presented);
    // The foreign buffer is ARGB8888 like the driver's, so the planner alone
    // places it on the safety plane: only the backend knows the driver's ids.
    let (status, advice) = advise(&layers, None);
    assert_eq!(status, CE_OK);
    assert!(fits(&advice, 1));
    let (status, advice) = advise(&layers, Some(refuse_foreign));
    assert!(
        status != CE_OK || !fits(&advice, 1),
        "status {status}: advised as fitting"
    );
}

#[test]
fn blank_scene_is_valid_to_advise_and_places_nothing() {
    let (status, advice) = advise(&[], Some(backend_check));
    assert_eq!(status, CE_OK);
    assert_eq!(advice.layer_count, 0);
    assert_eq!(advice.has_compose, 0);
}
