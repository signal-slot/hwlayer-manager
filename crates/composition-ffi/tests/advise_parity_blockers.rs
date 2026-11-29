//! Parity of the C entry point `ce_advise` with `composition_core::advise` on
//! the paths `advise_parity.rs` leaves out: the give-up paths (a check
//! callback that stops the search, an exhausted search or check budget) and
//! the scenes where a layer's blocker is `Clip` or `Budget`.
//!
//! Each scene is described once, as plain data. The test builds the C-layout
//! input from it and calls `ce_advise` through the crate's `extern "C"`
//! function, builds the Rust input from the same data directly (not through
//! the crate's conversion code) and calls `composition_core::advise`, then
//! compares status, error details and every field of the advice, and the
//! number of calls of the check callback.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

use composition_core as core_api;
use composition_core::{
    AdviceError, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    FormatModifier, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, ResourceGroup, ScaleLimits, SearchLimits, Size, Transform, Verdict, Zpos,
};
use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CRect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CBufferInfo {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CLayer {
    buffer: u32,
    source: CRect,
    destination: CRect,
    z_order: i32,
    alpha: u16,
    blend: u8,
    transform: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CFrame {
    layers: *const CLayer,
    layer_count: usize,
    output: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CAssignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: CRect,
    destination: CRect,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CFormat {
    modifier: u64,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CPlaneCaps {
    formats: [CFormat; 32],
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
struct COutputCaps {
    id: u32,
    width: u32,
    height: u32,
    refresh_mhz: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CResourceGroup {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CCapabilities {
    planes: [CPlaneCaps; 16],
    outputs: [COutputCaps; 4],
    groups: [CResourceGroup; 8],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CComposeTarget {
    modifier: u64,
    format: u32,
    blend: u8,
    enabled: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CAdviseOptions {
    max_steps: u32,
    max_backend_checks: u32,
    max_candidates: u32,
    compose: CComposeTarget,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CLayerAdvice {
    assignment: CAssignment,
    reasons: u32,
    placement: u8,
    blocker: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CAdvice {
    layers: [CLayerAdvice; 16],
    compose: CAssignment,
    layer_count: u32,
    compose_low: u32,
    compose_high: u32,
    has_compose: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CBufferEntry {
    buffer: u32,
    info: CBufferInfo,
}

type CCheck = unsafe extern "C" fn(*mut c_void, *const CFrame, *const CAssignment, usize) -> i32;
type LibCheck =
    unsafe extern "C" fn(*mut c_void, *const ce_frame, *const ce_assignment, usize) -> i32;

// ---- header constants ------------------------------------------------------

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');
const ARGB8888: u32 = fourcc(b'A', b'R', b'2', b'4');
const NV12: u32 = fourcc(b'N', b'V', b'1', b'2');

const OUT: u32 = 7;
const PRIMARY: u32 = 31;
const OVERLAY: u32 = 41;

const OPAQUE: u8 = 1 << 0;
const PREMUL: u8 = 1 << 1;

// ---- scene description -----------------------------------------------------

/// One plane, as plain data.
#[derive(Clone)]
struct PlaneSpec {
    id: u32,
    /// 0 primary, 1 overlay, 2 cursor.
    kind: u8,
    formats: Vec<u32>,
    zpos_min: i32,
    zpos_max: i32,
    zpos_mutable: bool,
    blend_modes: u8,
    transforms: u8,
    /// `(max_upscale, max_downscale)` if the plane scales.
    scale: Option<(u32, u32)>,
    max_source: Option<(u32, u32)>,
    plane_alpha: bool,
    full_output_only: bool,
}

fn spec(id: u32, kind: u8, formats: &[u32], zpos: i32, blend_modes: u8) -> PlaneSpec {
    PlaneSpec {
        id,
        kind,
        formats: formats.to_vec(),
        zpos_min: zpos,
        zpos_max: zpos,
        zpos_mutable: false,
        blend_modes,
        transforms: 1,
        scale: None,
        max_source: None,
        plane_alpha: false,
        full_output_only: false,
    }
}

#[derive(Clone)]
struct Scene {
    name: &'static str,
    planes: Vec<PlaneSpec>,
    /// `(consumers, planes mask, capacity)`.
    groups: Vec<(u8, u32, u8)>,
    /// `(id, width, height, format)`.
    buffers: Vec<(u32, u32, u32, u32)>,
    layers: Vec<core_api::Layer>,
    output: u32,
    /// Format and blend of the composition target, if composition is on.
    compose: Option<(u32, BlendMode)>,
    max_steps: u32,
    max_checks: u32,
    check: Check,
}

/// The check callback, as one rule that both sides apply.
#[derive(Clone, Copy)]
enum Check {
    /// No callback (`ce_advise` gets none; `advise` accepts everything).
    Absent,
    /// Refuse every assignment set that uses this plane, otherwise accept.
    Reject(u32),
    /// Refuse sets using `reject`, and stop the search with `code` on the
    /// `at`-th call (counted from 1).
    GiveUp { reject: u32, at: usize, code: i32 },
}

fn base_planes() -> Vec<PlaneSpec> {
    vec![
        spec(PRIMARY, 0, &[XRGB8888], 0, OPAQUE),
        spec(OVERLAY, 1, &[ARGB8888], 1, OPAQUE | PREMUL),
    ]
}

fn base_buffers() -> Vec<(u32, u32, u32, u32)> {
    vec![
        (1, 640, 480, XRGB8888),
        (2, 100, 100, ARGB8888),
        (3, 100, 100, ARGB8888),
        (4, 64, 64, NV12),
    ]
}

fn lyr(buffer: u32, size: u32, x: i32, z: i32, blend: BlendMode) -> core_api::Layer {
    let mut layer = core_api::Layer::new(
        BufferId(buffer),
        Rect::new(0, 0, size, size),
        Rect::new(x, 0, size, size),
        z,
    );
    layer.blend = blend;
    layer
}

fn background() -> core_api::Layer {
    core_api::Layer::new(
        BufferId(1),
        Rect::new(0, 0, 640, 480),
        Rect::new(0, 0, 640, 480),
        0,
    )
}

fn sprite(buffer: u32, z: i32) -> core_api::Layer {
    lyr(buffer, 100, 10, z, BlendMode::Premultiplied)
}

fn scene(name: &'static str, layers: Vec<core_api::Layer>) -> Scene {
    Scene {
        name,
        planes: base_planes(),
        groups: Vec::new(),
        buffers: base_buffers(),
        layers,
        output: OUT,
        compose: Some((XRGB8888, BlendMode::Opaque)),
        max_steps: 0,
        max_checks: 0,
        check: Check::Absent,
    }
}

// ---- the scenes ------------------------------------------------------------

/// Both planes of `base_planes` take a 90 degree rotation, so a rotated layer
/// that reaches beyond the output is refused by `plan` with `CannotClip` and
/// `advise` composes it with `Blocker::Clip`.
fn rotating_planes() -> Vec<PlaneSpec> {
    let mut planes = base_planes();
    for plane in &mut planes {
        plane.transforms = 1 | Transform::Rotate90.mask();
    }
    planes
}

/// Three planes that each take any full-screen layer at zpos 0 to 2.
fn three_planes() -> Vec<PlaneSpec> {
    (0..3)
        .map(|index| {
            let mut plane = spec(PRIMARY + index, u8::from(index > 0), &[XRGB8888], 0, OPAQUE);
            plane.zpos_max = 2;
            plane.zpos_mutable = true;
            plane
        })
        .collect()
}

fn full_layer(z: i32) -> core_api::Layer {
    let mut layer = background();
    layer.z_order = z;
    layer
}

/// A 100x100 layer, rotated by 90 degrees, hanging over the left edge.
fn rotated_over_the_edge(z: i32) -> core_api::Layer {
    let mut layer = core_api::Layer::new(
        BufferId(2),
        Rect::new(0, 0, 100, 100),
        Rect::new(-10, 0, 100, 100),
        z,
    );
    layer.blend = BlendMode::Premultiplied;
    layer.transform = Transform::Rotate90;
    layer
}

fn scenes() -> Vec<Scene> {
    let three = || vec![background(), sprite(2, 1), sprite(3, 2)];
    let mut all = Vec::new();

    // A check callback that stops the search with each kind of error code.
    for (name, code) in [
        ("give up: busy", CE_ERR_BACKEND_BUSY),
        ("give up: device lost", CE_ERR_DEVICE_LOST),
        ("give up: unknown buffer", CE_ERR_BACKEND_UNKNOWN_BUFFER),
        ("give up: platform code", -77),
        ("give up: unlisted negative code", CE_ERR_INVALID_ARGUMENT),
    ] {
        let mut s = scene(name, vec![background(), sprite(2, 1)]);
        s.check = Check::GiveUp {
            reject: 0,
            at: 1,
            code,
        };
        all.push(s);
    }
    // After refusals, on later calls.
    for at in [2, 3, 4] {
        let mut s = scene("give up after refusals", three());
        s.check = Check::GiveUp {
            reject: OVERLAY,
            at,
            code: CE_ERR_BACKEND_BUSY,
        };
        all.push(s);
    }
    let mut s = scene("give up without composition", three());
    s.compose = None;
    s.check = Check::GiveUp {
        reject: OVERLAY,
        at: 1,
        code: CE_ERR_DEVICE_LOST,
    };
    all.push(s);
    // Never reached: the callback would give up on call 100.
    let mut s = scene("give up never reached", three());
    s.check = Check::GiveUp {
        reject: OVERLAY,
        at: 100,
        code: CE_ERR_BACKEND_BUSY,
    };
    all.push(s);

    // An exhausted search or check budget with nothing found.
    let mut s = scene("steps exhausted, no composition", three());
    s.compose = None;
    s.max_steps = 1;
    all.push(s);
    let mut s = scene("steps exhausted, composition on", three());
    s.max_steps = 1;
    all.push(s);
    let mut s = scene("checks exhausted", three());
    s.max_checks = 1;
    s.check = Check::Reject(OVERLAY);
    all.push(s);
    let mut s = scene("checks exhausted, no composition", three());
    s.compose = None;
    s.max_checks = 1;
    s.check = Check::Reject(OVERLAY);
    all.push(s);

    // Blocker::Clip.
    let clip_scene = |name, layers| {
        let mut s = scene(name, layers);
        s.planes = rotating_planes();
        s.compose = Some((ARGB8888, BlendMode::Premultiplied));
        s
    };
    all.push(clip_scene(
        "clip: rotated layer over the edge",
        vec![background(), rotated_over_the_edge(1)],
    ));
    let mut s = clip_scene(
        "clip: no composition target",
        vec![background(), rotated_over_the_edge(1)],
    );
    s.compose = None;
    all.push(s);
    all.push(clip_scene(
        "clip: lowest layer",
        vec![rotated_over_the_edge(0), sprite(2, 1)],
    ));
    all.push(clip_scene(
        "clip: with a hidden layer",
        vec![
            background(),
            rotated_over_the_edge(1),
            lyr(3, 100, 5000, 2, BlendMode::Premultiplied),
        ],
    ));
    let mut s = clip_scene(
        "clip: refused composed candidate",
        vec![background(), rotated_over_the_edge(1)],
    );
    s.check = Check::Reject(OVERLAY);
    all.push(s);

    // Blocker::Budget: three layers need 6 steps, two need 3.
    let layers = || vec![full_layer(0), full_layer(1), full_layer(2)];
    let budget_scene = |name, steps| {
        let mut s = scene(name, layers());
        s.planes = three_planes();
        s.max_steps = steps;
        s
    };
    all.push(budget_scene("budget: steps 3", 3));
    let mut s = budget_scene("budget: steps 3 with a check", 3);
    s.check = Check::Reject(PRIMARY + 2);
    all.push(s);
    all.push(budget_scene("budget: steps 1", 1));
    all.push(budget_scene("budget: steps 6 (fits)", 6));
    all
}

// ---- the two inputs --------------------------------------------------------

fn c_blend(blend: BlendMode) -> u8 {
    match blend {
        BlendMode::Opaque => 0,
        BlendMode::Premultiplied => 1,
        BlendMode::Coverage => 2,
    }
}

fn c_caps(scene: &Scene) -> Box<CCapabilities> {
    // SAFETY: every field of `CCapabilities` is a plain integer.
    let mut caps: Box<CCapabilities> = Box::new(unsafe { core::mem::zeroed() });
    caps.output_count = 1;
    caps.outputs[0] = COutputCaps {
        id: OUT,
        width: 640,
        height: 480,
        refresh_mhz: 60_000,
    };
    caps.plane_count = scene.planes.len() as u32;
    for (slot, plane) in caps.planes.iter_mut().zip(&scene.planes) {
        slot.id = plane.id;
        slot.kind = plane.kind;
        slot.outputs = 1;
        slot.format_count = plane.formats.len() as u32;
        for (entry, format) in slot.formats.iter_mut().zip(&plane.formats) {
            *entry = CFormat {
                modifier: 0,
                format: *format,
            };
        }
        if let Some((up, down)) = plane.scale {
            slot.can_scale = 1;
            slot.max_upscale = up;
            slot.max_downscale = down;
        }
        if let Some((w, h)) = plane.max_source {
            slot.max_source_width = w;
            slot.max_source_height = h;
        }
        slot.plane_alpha = plane.plane_alpha as u8;
        slot.blend_modes = plane.blend_modes;
        slot.transforms = plane.transforms;
        slot.zpos_min = plane.zpos_min;
        slot.zpos_max = plane.zpos_max;
        slot.zpos_mutable = plane.zpos_mutable as u8;
        slot.full_output_only = plane.full_output_only as u8;
    }
    caps.group_count = scene.groups.len() as u32;
    for (slot, (consumers, planes, capacity)) in caps.groups.iter_mut().zip(&scene.groups) {
        *slot = CResourceGroup {
            planes: *planes,
            consumers: *consumers,
            capacity: *capacity,
        };
    }
    caps
}

fn rust_caps(scene: &Scene) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(OUT),
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for plane in &scene.planes {
        let mut converted = PlaneCaps {
            id: PlaneId(plane.id),
            kind: match plane.kind {
                0 => PlaneKind::Primary,
                1 => PlaneKind::Overlay,
                _ => PlaneKind::Cursor,
            },
            outputs: 1,
            scaling: plane.scale.map(|(max_upscale, max_downscale)| ScaleLimits {
                max_upscale,
                max_downscale,
            }),
            max_source: plane.max_source.map(|(w, h)| Size::new(w, h)),
            plane_alpha: plane.plane_alpha,
            blend_modes: plane.blend_modes,
            transforms: plane.transforms,
            zpos: if plane.zpos_mutable {
                Zpos::Range {
                    min: plane.zpos_min,
                    max: plane.zpos_max,
                }
            } else {
                Zpos::Fixed(plane.zpos_min)
            },
            full_output_only: plane.full_output_only,
            ..PlaneCaps::default()
        };
        for format in &plane.formats {
            converted
                .formats
                .push(FormatModifier {
                    format: PixelFormat(*format),
                    modifier: Modifier(0),
                })
                .unwrap();
        }
        caps.planes.push(converted).unwrap();
    }
    for (consumers, planes, capacity) in &scene.groups {
        caps.resource_groups
            .push(ResourceGroup {
                consumers: LayerTraits(*consumers),
                planes: *planes,
                capacity: *capacity,
            })
            .unwrap();
    }
    caps
}

fn c_layers(scene: &Scene) -> Vec<CLayer> {
    let rect = |r: Rect| CRect {
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height,
    };
    scene
        .layers
        .iter()
        .map(|l| CLayer {
            buffer: l.buffer.0,
            source: rect(l.source),
            destination: rect(l.destination),
            z_order: l.z_order,
            alpha: l.alpha,
            blend: c_blend(l.blend),
            transform: match l.transform {
                Transform::Normal => 0,
                Transform::Rotate90 => 1,
                Transform::Rotate180 => 2,
                Transform::Rotate270 => 3,
                Transform::FlipH => 4,
                Transform::FlipV => 5,
            },
        })
        .collect()
}

fn c_buffers(scene: &Scene) -> Vec<CBufferEntry> {
    scene
        .buffers
        .iter()
        .map(|(buffer, width, height, format)| CBufferEntry {
            buffer: *buffer,
            info: CBufferInfo {
                modifier: 0,
                width: *width,
                height: *height,
                format: *format,
            },
        })
        .collect()
}

struct RustBuffers(Vec<(u32, u32, u32, u32)>);

impl BufferLookup for RustBuffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0
            .iter()
            .find(|(id, ..)| *id == buffer.0)
            .map(|(_, w, h, format)| BufferInfo {
                size: Size::new(*w, *h),
                format: PixelFormat(*format),
                modifier: Modifier(0),
            })
    }
}

// ---- the check callback, the same rule on both sides -----------------------

struct CheckState {
    reject: u32,
    /// The call that stops the search, or 0 for none.
    give_up_at: usize,
    code: i32,
    calls: usize,
}

unsafe extern "C" fn rule_check(
    ctx: *mut c_void,
    _frame: *const CFrame,
    assignments: *const CAssignment,
    count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `CheckState` the test passed and the library hands
    // over `count` valid assignments.
    let (state, assignments) = unsafe {
        (
            &mut *ctx.cast::<CheckState>(),
            core::slice::from_raw_parts(assignments, count),
        )
    };
    state.calls += 1;
    if state.calls == state.give_up_at {
        state.code
    } else if assignments.iter().any(|a| a.plane == state.reject) {
        CE_ERR_BACKEND_REJECTED
    } else {
        CE_OK
    }
}

fn state_of(check: Check) -> CheckState {
    let (reject, give_up_at, code) = match check {
        Check::Absent => (0, 0, 0),
        Check::Reject(reject) => (reject, 0, 0),
        Check::GiveUp { reject, at, code } => (reject, at, code),
    };
    CheckState {
        reject,
        give_up_at,
        code,
        calls: 0,
    }
}

/// The status `ce_advise` reports for a check that stopped with `code`.
fn give_up_status(code: i32) -> i32 {
    match code {
        CE_ERR_BACKEND_BUSY => CE_ERR_BACKEND_BUSY,
        CE_ERR_DEVICE_LOST => CE_ERR_DEVICE_LOST,
        CE_ERR_BACKEND_UNKNOWN_BUFFER => CE_ERR_BACKEND_UNKNOWN_BUFFER,
        _ => CE_ERR_BACKEND_PLATFORM,
    }
}

// ---- the two calls ---------------------------------------------------------

struct CResult {
    status: i32,
    info: CErrorInfo,
    advice: Box<CAdvice>,
    calls: usize,
}

fn call_c(scene: &Scene) -> CResult {
    let caps = c_caps(scene);
    let layers = c_layers(scene);
    let buffers = c_buffers(scene);
    let frame = CFrame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: scene.output,
    };
    let options = CAdviseOptions {
        max_steps: scene.max_steps,
        max_backend_checks: scene.max_checks,
        max_candidates: 0,
        compose: match scene.compose {
            Some((format, blend)) => CComposeTarget {
                modifier: 0,
                format,
                blend: c_blend(blend),
                enabled: 1,
            },
            None => CComposeTarget::default(),
        },
    };
    let mut state = state_of(scene.check);
    let (check, ctx): (Option<CCheck>, *mut c_void) = match scene.check {
        Check::Absent => (None, null_mut()),
        _ => (Some(rule_check), (&raw mut state).cast()),
    };
    // SAFETY: the two function-pointer types differ only in the pointee
    // types of pointer arguments, which have the header's layout.
    let check = unsafe { core::mem::transmute::<Option<CCheck>, Option<LibCheck>>(check) };
    // SAFETY: every field of `CAdvice` is a plain integer.
    let mut advice: Box<CAdvice> = Box::new(unsafe { core::mem::zeroed() });
    let mut info = CErrorInfo {
        status: 12345,
        ..CErrorInfo::default()
    };
    // SAFETY: the mirrors have the header's layout; `layers` and `buffers`
    // outlive the call and match their counts; the other pointers are valid
    // for the call; `ctx` is a live `CheckState` or the check is absent.
    let status = unsafe {
        ce_advise(
            (&raw const *caps).cast(),
            buffers.as_ptr().cast(),
            buffers.len(),
            (&raw const frame).cast(),
            (&raw const options).cast(),
            check,
            ctx,
            (&raw mut *advice).cast(),
            (&raw mut info).cast(),
        )
    };
    CResult {
        status,
        info,
        advice,
        calls: state.calls,
    }
}

fn call_rust(scene: &Scene) -> (Result<core_api::Advice, AdviceError>, usize) {
    let caps = rust_caps(scene);
    let defaults = SearchLimits::default();
    let or_default = |value: u32, default: u32| if value == 0 { default } else { value };
    let options = AdviseOptions {
        limits: SearchLimits {
            steps: or_default(scene.max_steps, defaults.steps),
            backend_checks: or_default(scene.max_checks, defaults.backend_checks),
        },
        max_candidates: core_api::MAX_CANDIDATES,
        compose: scene
            .compose
            .map(|(format, blend)| core_api::ComposeTarget {
                format: PixelFormat(format),
                modifier: Modifier(0),
                blend,
            }),
    };
    let frame = core_api::Frame {
        output: OutputId(scene.output),
        layers: &scene.layers,
    };
    let mut state = state_of(scene.check);
    let present = !matches!(scene.check, Check::Absent);
    let result = core_api::advise(
        &frame,
        &caps,
        &RustBuffers(scene.buffers.clone()),
        &options,
        |plan, _target| {
            if !present {
                return Verdict::Accept;
            }
            state.calls += 1;
            if state.calls == state.give_up_at {
                Verdict::GiveUp
            } else if plan
                .assignments()
                .iter()
                .any(|a| a.plane == PlaneId(state.reject))
            {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        },
    );
    (result, state.calls)
}

// ---- comparison ------------------------------------------------------------

fn tuple(r: Rect) -> (i32, i32, u32, u32) {
    (r.x, r.y, r.width, r.height)
}

fn c_tuple(r: CRect) -> (i32, i32, u32, u32) {
    (r.x, r.y, r.width, r.height)
}

fn assert_assignment(name: &str, what: &str, c: &CAssignment, rust: &core_api::Assignment) {
    let expected_layer = u32::try_from(rust.layer).unwrap_or(CE_COMPOSE_LAYER);
    assert_eq!(c.layer, expected_layer, "{name}: {what}.layer");
    assert_eq!(c.plane, rust.plane.0, "{name}: {what}.plane");
    assert_eq!(
        c.plane_index, rust.plane_index as u32,
        "{name}: {what}.plane_index"
    );
    assert_eq!(c.zpos, rust.zpos, "{name}: {what}.zpos");
    assert_eq!(
        c_tuple(c.source),
        tuple(rust.source),
        "{name}: {what}.source"
    );
    assert_eq!(
        c_tuple(c.destination),
        tuple(rust.destination),
        "{name}: {what}.destination"
    );
}

fn assert_zero(name: &str, what: &str, c: &CAssignment) {
    assert_eq!(
        (c.layer, c.plane, c.plane_index, c.zpos),
        (0, 0, 0, 0),
        "{name}: {what}"
    );
    assert_eq!(c_tuple(c.source), (0, 0, 0, 0), "{name}: {what}.source");
    assert_eq!(
        c_tuple(c.destination),
        (0, 0, 0, 0),
        "{name}: {what}.destination"
    );
}

fn blocker_code(blocker: core_api::Blocker) -> u8 {
    match blocker {
        core_api::Blocker::None => CE_BLOCKER_NONE,
        core_api::Blocker::Static => CE_BLOCKER_STATIC,
        core_api::Blocker::Combination => CE_BLOCKER_COMBINATION,
        core_api::Blocker::Backend => CE_BLOCKER_BACKEND,
        core_api::Blocker::Clip => CE_BLOCKER_CLIP,
        core_api::Blocker::Budget => CE_BLOCKER_BUDGET,
    }
}

/// Compares one scene; returns the Rust result for the coverage checks.
fn compare(scene: &Scene) -> Result<core_api::Advice, AdviceError> {
    let name = scene.name;
    let c = call_c(scene);
    let (rust, rust_calls) = call_rust(scene);
    assert_eq!(c.calls, rust_calls, "{name}: calls of the check callback");
    assert_eq!(c.info.status, c.status, "{name}: info.status");
    let advice = match &rust {
        Err(AdviceError::Aborted) => {
            let Check::GiveUp { code, .. } = scene.check else {
                panic!("{name}: aborted without a give-up check");
            };
            assert_eq!(c.status, give_up_status(code), "{name}: status");
            match code {
                CE_ERR_BACKEND_UNKNOWN_BUFFER => {
                    // The buffer reported is the first layer's.
                    assert_eq!(c.info.buffer, scene.layers[0].buffer.0, "{name}: buffer");
                }
                CE_ERR_BACKEND_BUSY | CE_ERR_DEVICE_LOST => {}
                other => assert_eq!(c.info.platform, other, "{name}: platform code"),
            }
            return rust;
        }
        Err(AdviceError::LimitExceeded) => {
            assert_eq!(c.status, CE_ERR_SEARCH_LIMIT, "{name}: status");
            return rust;
        }
        Err(AdviceError::NoComposePlane { reasons }) => {
            assert_eq!(c.status, CE_ERR_NO_COMPOSE_PLANE, "{name}: status");
            assert_eq!(c.info.reasons, reasons.bits(), "{name}: info.reasons");
            return rust;
        }
        Err(error) => panic!("{name}: unexpected error {error:?}"),
        Ok(advice) => advice,
    };
    assert_eq!(c.status, CE_OK, "{name}: status");
    let layers = advice.layers();
    assert_eq!(
        c.advice.layer_count as usize,
        layers.len(),
        "{name}: layer_count"
    );
    for (index, (c_layer, rust_layer)) in c.advice.layers.iter().zip(layers).enumerate() {
        let what = format!("layers[{index}]");
        let (placement, assignment) = match &rust_layer.placement {
            core_api::Placement::Plane(a) => (CE_PLACE_PLANE, Some(a)),
            core_api::Placement::Compose => (CE_PLACE_COMPOSE, None),
            core_api::Placement::Hidden => (CE_PLACE_HIDDEN, None),
        };
        assert_eq!(c_layer.placement, placement, "{name}: {what}.placement");
        assert_eq!(
            c_layer.blocker,
            blocker_code(rust_layer.blocker),
            "{name}: {what}.blocker"
        );
        assert_eq!(
            c_layer.reasons,
            rust_layer.reasons.bits(),
            "{name}: {what}.reasons"
        );
        match assignment {
            Some(a) => assert_assignment(name, &what, &c_layer.assignment, a),
            None => assert_zero(name, &what, &c_layer.assignment),
        }
    }
    for (index, extra) in c.advice.layers.iter().enumerate().skip(layers.len()) {
        assert_eq!(
            (extra.placement, extra.blocker, extra.reasons),
            (0, 0, 0),
            "{name}: unused slot {index}"
        );
        assert_zero(name, &format!("unused slot {index}"), &extra.assignment);
    }
    match advice.compose() {
        Some(a) => {
            assert_eq!(c.advice.has_compose, 1, "{name}: has_compose");
            assert_eq!(
                c.advice.compose.layer, CE_COMPOSE_LAYER,
                "{name}: compose.layer"
            );
            assert_assignment(name, "compose", &c.advice.compose, a);
        }
        None => {
            assert_eq!(c.advice.has_compose, 0, "{name}: has_compose");
            assert_zero(name, "compose", &c.advice.compose);
        }
    }
    let run = advice
        .compose_run()
        .map_or((0, 0), |(l, h)| (l as u32, h as u32));
    assert_eq!(
        (c.advice.compose_low, c.advice.compose_high),
        run,
        "{name}: compose run"
    );
    rust
}

#[test]
fn mirrors_have_the_libraries_sizes() {
    assert!(ce_abi_check_advise(
        size_of::<CComposeTarget>(),
        size_of::<CAdviseOptions>(),
        size_of::<CLayerAdvice>(),
        size_of::<CAdvice>(),
        size_of::<CBufferEntry>(),
    ));
}

#[test]
fn ce_advise_matches_advise_on_give_up_clip_and_budget_scenes() {
    for scene in scenes() {
        compare(&scene).ok();
    }
}

#[test]
fn the_scenes_reach_the_give_up_paths_and_the_clip_and_budget_blockers() {
    let (mut aborted, mut limit) = (0, 0);
    let (mut clip, mut budget) = (0, 0);
    for scene in scenes() {
        match compare(&scene) {
            Err(AdviceError::Aborted) => aborted += 1,
            Err(AdviceError::LimitExceeded) => limit += 1,
            Err(AdviceError::NoComposePlane { .. }) => {}
            Err(error) => panic!("{}: {error:?}", scene.name),
            Ok(advice) => {
                for layer in advice.layers() {
                    clip += usize::from(layer.blocker == core_api::Blocker::Clip);
                    budget += usize::from(layer.blocker == core_api::Blocker::Budget);
                }
            }
        }
    }
    assert!(aborted >= 5, "{aborted} aborted scenes");
    assert!(limit >= 1, "{limit} scenes out of budget");
    assert!(clip >= 4, "{clip} clipped layers");
    assert!(budget >= 2, "{budget} layers blocked by the budget");
}
