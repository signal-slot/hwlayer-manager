//! The C API driven against a modelled STM32MP257 (LTDC) topology.
//!
//! MODELLED / INFERRED: no hardware claim. The topology is typed in from
//! `crates/composition-fake/tests/topology_stm32mp257.rs` (itself a model of
//! `docs/platform-capabilities.md` (STM32MP257 section)) and repeated here, as the other
//! tests of this crate repeat their helpers: one 1920x1080@60 Hz output and
//! three planes, with plane 34 the primary with a scaler, plane 42 an overlay
//! with NV12 and a scaler, and plane 49 a cursor-class plane without a
//! scaler. Linear modifiers only, premultiplied blend, plane alpha, mutable
//! zpos 0..=2, no transforms. The scaling limits are a test stand-in (the
//! board's per-plane TEST_ONLY results are not mirrored here), and plane 49
//! is declared cursor-class as this item asks, where the recorded board
//! lists it as an overlay. The format list is a subset of the observed one.
//!
//! Reachability: the FFI backend is a table of C callbacks that describes its
//! own capabilities, so the modelled topology reaches the engine without any
//! change to `composition-ffi/src` or the header. What this file checks is
//! the C API's own behaviour over that topology: buffer registration, the
//! layer-to-plane placement the backend's commit callback receives, the error
//! codes and `ce_error_info` for placements the topology cannot take, a
//! backend refusal, and release of the buffers. There is no `ce_engine`
//! destroy call in the API: "destroy" here is `ce_unregister_buffer` for each
//! buffer and dropping the caller-owned storage. Nothing reaches the board's
//! kernel verdicts.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;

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
#[derive(Clone, Copy)]
struct Frame {
    layers: *const Layer,
    layer_count: usize,
    output: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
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
struct BackendEvent {
    submission: u64,
    output: u32,
    kind: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Event {
    submission: u64,
    output: u32,
    buffer: u32,
    kind: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

type CheckFn = unsafe extern "C" fn(*mut c_void, *const Frame, *const Assignment, usize) -> i32;
type CommitFn =
    unsafe extern "C" fn(*mut c_void, u64, *const Frame, *const Assignment, usize) -> i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut Capabilities)>,
    check: Option<CheckFn>,
    commit: Option<CommitFn>,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut BackendEvent) -> bool>,
}

// ---- header constants ------------------------------------------------------

const fn fourcc(code: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*code)
}

const XR24: u32 = fourcc(b"XR24");
const AR24: u32 = fourcc(b"AR24");
const NV12: u32 = fourcc(b"NV12");
const HWL0: u32 = fourcc(b"HWL0");
const KIND_PRIMARY: u8 = 0;
const KIND_OVERLAY: u8 = 1;
const KIND_CURSOR: u8 = 2;
/// The blend-mode bit mask of the plane caps: bit `n` is blend value `n`.
const BLEND_MASK_PREMULTIPLIED: u8 = 1 << 1;
/// The blend value of a layer.
const BLEND_PREMULTIPLIED: u8 = 1;
const BACKEND_LATCHED: u8 = 0;
const EV_PRESENTED: u8 = 0;
const EV_RELEASED: u8 = 2;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;
const SCANNING: i32 = 3;
const SCREEN_W: u32 = 1920;
const SCREEN_H: u32 = 1080;

/// Formats on all three planes (a subset of the observed RGB rows).
const RGB: [u32; 4] = [XR24, AR24, fourcc(b"RG16"), fourcc(b"RG24")];

// ---- the modelled backend --------------------------------------------------

struct Ctx {
    /// Every commit: submission and its assignments.
    commits: Vec<(u64, Vec<Assignment>)>,
    /// A commit callback result other than `CE_OK`, when set.
    commit_result: i32,
    events: Vec<BackendEvent>,
}

fn plane(id: u32, kind: u8, extra: &[u32], scaler: bool) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut p: PlaneCaps = unsafe { core::mem::zeroed() };
    p.id = id;
    p.outputs = 1;
    p.kind = kind;
    p.plane_alpha = 1;
    p.blend_modes = BLEND_MASK_PREMULTIPLIED;
    p.zpos_mutable = 1;
    p.zpos_min = 0;
    p.zpos_max = 2;
    if scaler {
        p.can_scale = 1;
        p.max_upscale = 8 << 16;
        p.max_downscale = 1 << 16;
    }
    for &code in RGB.iter().chain(extra) {
        p.formats[p.format_count as usize] = Format {
            modifier: 0,
            format: code,
        };
        p.format_count += 1;
    }
    p
}

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `out` is the engine's description area, valid for writes.
    let out = unsafe { &mut *out };
    out.output_count = 1;
    out.outputs[0] = OutputCaps {
        id: 0,
        width: SCREEN_W,
        height: SCREEN_H,
        refresh_mhz: 60_000,
    };
    out.plane_count = 3;
    out.planes[0] = plane(34, KIND_PRIMARY, &[], true);
    out.planes[1] = plane(42, KIND_OVERLAY, &[NV12], true);
    out.planes[2] = plane(49, KIND_CURSOR, &[], false);
}

unsafe extern "C" fn be_check(
    _ctx: *mut c_void,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
    CE_OK
}

unsafe extern "C" fn be_commit(
    ctx: *mut c_void,
    submission: u64,
    _frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to init; the assignments are valid
    // for `count` reads (a zero count may come with a null pointer).
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    if ctx.commit_result != CE_OK {
        return ctx.commit_result;
    }
    let list = if count == 0 {
        Vec::new()
    } else {
        // SAFETY: as above.
        unsafe { core::slice::from_raw_parts(assignments, count) }.to_vec()
    };
    ctx.commits.push((submission, list));
    CE_OK
}

unsafe extern "C" fn be_poll(ctx: *mut c_void, out: *mut BackendEvent) -> bool {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is valid for writes.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    if ctx.events.is_empty() {
        return false;
    }
    *out = ctx.events.remove(0);
    true
}

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

// ---- fixture ---------------------------------------------------------------

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

struct Fixture {
    // Boxed: the engine keeps pointers into both.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    engine: *mut ce_engine,
}

fn rect(width: u32, height: u32) -> Rect {
    Rect {
        x: 0,
        y: 0,
        width,
        height,
    }
}

fn layer(buffer: u32, source: Rect, destination: Rect, z_order: i32) -> Layer {
    Layer {
        buffer,
        source,
        destination,
        z_order,
        alpha: 0xFFFF,
        blend: BLEND_PREMULTIPLIED,
        transform: 0,
    }
}

impl Fixture {
    fn new() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
            commits: Vec::new(),
            commit_result: CE_OK,
            events: Vec::new(),
        });
        // SAFETY: the storage is large and aligned enough and outlives the
        // engine; `OPS` is a valid table whose functions accept `ctx`, which
        // is boxed and lives as long as the fixture.
        let engine = unsafe {
            ce_engine_init(
                storage.0.as_mut_ptr().cast(),
                CE_ENGINE_SIZE,
                (&OPS as *const Ops).cast(),
                (&raw mut *ctx).cast(),
            )
        };
        assert!(!engine.is_null());
        Fixture {
            _storage: storage,
            ctx,
            engine,
        }
    }

    /// Registers a complete, idle buffer.
    fn ready(&mut self, id: u32, width: u32, height: u32, format: u32) {
        let info = BufferInfo {
            modifier: 0,
            width,
            height,
            format,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        unsafe {
            assert_eq!(
                ce_register_buffer(self.engine, id, (&raw const info).cast()),
                CE_OK
            );
            assert_eq!(ce_finish_write(self.engine, id), CE_OK);
        }
        assert_eq!(self.state(id), READY);
    }

    fn state(&self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, id) }
    }

    fn present(&mut self, layers: &[Layer]) -> (i32, ErrorInfo, u64) {
        self.present_on(0, layers)
    }

    fn present_on(&mut self, output: u32, layers: &[Layer]) -> (i32, ErrorInfo, u64) {
        let frame = Frame {
            layers: layers.as_ptr(),
            layer_count: layers.len(),
            output,
        };
        let mut info = ErrorInfo {
            status: 0x7777,
            layer: 0x7777,
            reasons: 0x7777,
            buffer: 0x7777,
            platform: 0x7777,
        };
        let mut submission = u64::MAX;
        // SAFETY: the engine is live; the frame and its layers are valid for
        // the call; `info` and `submission` are valid locals.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status, "info.status mirrors the return value");
        (status, info, submission)
    }

    /// The (layer, plane, zpos) triples of the last commit, by layer.
    fn last_placement(&self) -> Vec<(u32, u32, i32)> {
        let (_, list) = self.ctx.commits.last().expect("a commit happened");
        let mut out: Vec<_> = list.iter().map(|a| (a.layer, a.plane, a.zpos)).collect();
        out.sort_unstable();
        out
    }

    fn latch(&mut self, submission: u64) {
        self.ctx.events.push(BackendEvent {
            submission,
            output: 0,
            kind: BACKEND_LATCHED,
        });
    }

    /// (kind, submission, buffer) of every pending event.
    fn drain(&mut self) -> Vec<(u8, u64, u32)> {
        let mut seen = Vec::new();
        for _ in 0..64 {
            let mut event = Event {
                submission: 0,
                output: 0,
                buffer: 0,
                kind: 0xDE,
            };
            // SAFETY: the engine is live; `event` is a valid local.
            let rc = unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) };
            if rc != 1 {
                assert_eq!(rc, 0);
                return seen;
            }
            seen.push((event.kind, event.submission, event.buffer));
        }
        panic!("poll never ran dry");
    }

    fn unregister(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_unregister_buffer(self.engine, id) }
    }
}

/// The harness scene: a full-screen XR24 background and an AR24 window
/// 384x540 at 960,270.
fn scene(f: &mut Fixture) -> [Layer; 2] {
    f.ready(1, SCREEN_W, SCREEN_H, XR24);
    f.ready(2, 384, 540, AR24);
    let mut window = layer(2, rect(384, 540), rect(384, 540), 1);
    window.destination.x = 960;
    window.destination.y = 270;
    [
        layer(1, rect(SCREEN_W, SCREEN_H), rect(SCREEN_W, SCREEN_H), 0),
        window,
    ]
}

// ---- tests (inferred: modelled topology, no hardware claim) ----------------

/// Create, configure, commit, latch, destroy: the two-layer scene lands on
/// planes 34 and 42 and plane 49 stays off.
#[test]
fn two_layer_scene_uses_primary_and_first_overlay() {
    let mut f = Fixture::new();
    let layers = scene(&mut f);
    let (status, _, sub) = f.present(&layers);
    assert_eq!(status, CE_OK);
    assert_eq!(f.last_placement(), [(0, 34, 0), (1, 42, 1)]);
    assert_eq!(f.ctx.commits[0].0, sub);
    assert_eq!(f.state(1), SUBMITTED);

    f.latch(sub);
    assert_eq!(f.drain(), [(EV_PRESENTED, sub, 0)]);
    assert_eq!(f.state(1), SCANNING);
    assert_eq!(f.state(2), SCANNING);

    // Destroy: a scanning buffer cannot be removed.
    assert_eq!(f.unregister(1), CE_ERR_BUFFER_IN_USE);
}

/// Three RGB layers fill all three planes, each once, in zpos order.
#[test]
fn three_rgb_layers_take_all_three_planes() {
    let mut f = Fixture::new();
    for id in 1..=3 {
        f.ready(id, 256, 256, XR24);
    }
    let layers = [
        layer(1, rect(256, 256), rect(256, 256), 0),
        layer(2, rect(256, 256), rect(256, 256), 1),
        layer(3, rect(256, 256), rect(256, 256), 2),
    ];
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_OK);
    let placement = f.last_placement();
    assert_eq!(placement.len(), 3);
    let mut planes: Vec<u32> = placement.iter().map(|p| p.1).collect();
    planes.sort_unstable();
    assert_eq!(planes, [34, 42, 49], "each plane is used exactly once");
    let zpos: Vec<i32> = placement.iter().map(|p| p.2).collect();
    assert_eq!(zpos, [0, 1, 2], "zpos follows the layer order");
}

/// NV12 is only on plane 42: a lone NV12 layer lands there.
#[test]
fn nv12_layer_lands_on_plane_42() {
    let mut f = Fixture::new();
    f.ready(1, 640, 360, NV12);
    let layers = [layer(1, rect(640, 360), rect(640, 360), 0)];
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_OK);
    let placement = f.last_placement();
    assert_eq!(placement.len(), 1);
    assert_eq!(placement[0].1, 42);
}

/// A scaled layer needs a scaler, and plane 49 has none: wherever the
/// planner puts the scaled layer, it is not plane 49.
#[test]
fn scaled_layer_never_lands_on_plane_49() {
    let mut f = Fixture::new();
    f.ready(1, 256, 256, XR24);
    f.ready(2, 256, 256, XR24);
    f.ready(3, 480, 270, XR24);
    let layers = [
        layer(1, rect(256, 256), rect(256, 256), 0),
        layer(2, rect(256, 256), rect(256, 256), 1),
        layer(3, rect(480, 270), rect(960, 540), 2), // 2x upscale
    ];
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_OK);
    let placement = f.last_placement();
    assert_eq!(placement.len(), 3);
    let scaled = placement.iter().find(|p| p.0 == 2).unwrap();
    assert_ne!(scaled.1, 49);
}

/// Three scaled layers do not fit two scalers: `CE_ERR_NO_PLANE`, with the
/// reasons set, nothing sent to the backend and the buffers left ready.
#[test]
fn three_scaled_layers_do_not_fit_two_scalers() {
    let mut f = Fixture::new();
    for id in 1..=3 {
        f.ready(id, 480, 270, XR24);
    }
    let layers = [
        layer(1, rect(480, 270), rect(960, 540), 0),
        layer(2, rect(480, 270), rect(960, 540), 1),
        layer(3, rect(480, 270), rect(960, 540), 2),
    ];
    let (status, info, sub) = f.present(&layers);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_ne!(info.reasons, 0);
    assert!((info.layer as usize) < layers.len());
    assert_eq!(sub, u64::MAX, "no submission is written on failure");
    assert!(f.ctx.commits.is_empty(), "nothing reached the backend");
    assert_eq!(f.state(1), READY);
}

/// A second NV12 layer has no plane (only plane 42 lists NV12); the same
/// scaled NV12 layer alone is placed on plane 42.
#[test]
fn second_nv12_layer_has_no_plane() {
    let mut f = Fixture::new();
    f.ready(1, 640, 360, NV12);
    f.ready(2, 640, 360, NV12);
    let layers = [
        layer(1, rect(640, 360), rect(1280, 720), 0),
        layer(2, rect(640, 360), rect(640, 360), 1),
    ];
    let (status, info, _) = f.present(&layers);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_ne!(info.reasons, 0);
    assert!(f.ctx.commits.is_empty());

    let (status, _, _) = f.present(&layers[..1]);
    assert_eq!(status, CE_OK);
    assert_eq!(f.last_placement(), [(0, 42, 0)]);
}

/// A format no plane lists is refused with `CE_ERR_NO_PLANE` on layer 0.
#[test]
fn unlisted_format_is_refused() {
    let mut f = Fixture::new();
    f.ready(1, 64, 64, HWL0);
    let (status, info, _) = f.present(&[layer(1, rect(64, 64), rect(64, 64), 0)]);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_eq!(info.layer, 0);
    assert_ne!(info.reasons, 0);
}

/// Argument-level errors over the topology: unknown output, unknown buffer.
#[test]
fn unknown_output_and_unknown_buffer() {
    let mut f = Fixture::new();
    f.ready(1, 64, 64, XR24);
    let layers = [layer(1, rect(64, 64), rect(64, 64), 0)];
    let (status, _, _) = f.present_on(7, &layers);
    assert_eq!(status, CE_ERR_UNKNOWN_OUTPUT);

    let missing = [layer(99, rect(64, 64), rect(64, 64), 0)];
    let (status, info, _) = f.present(&missing);
    assert_eq!(status, CE_ERR_UNKNOWN_BUFFER);
    assert_eq!(info.buffer, 99);
    assert!(f.ctx.commits.is_empty());
}

/// A commit refused by the backend is reported as `CE_ERR_BACKEND_REJECTED`
/// and leaves the buffer ready; once the backend accepts, the frame goes out.
#[test]
fn backend_refusal_leaves_buffers_ready() {
    let mut f = Fixture::new();
    f.ready(1, 64, 64, XR24);
    let layers = [layer(1, rect(64, 64), rect(64, 64), 0)];
    f.ctx.commit_result = CE_ERR_BACKEND_REJECTED;
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_ERR_BACKEND_REJECTED);
    assert_eq!(f.state(1), READY);

    f.ctx.commit_result = CE_OK;
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_OK);
    assert_eq!(f.state(1), SUBMITTED);
}

/// Buffer rotation: the second latch releases the first frame's buffer,
/// which can then be unregistered ("destroy").
#[test]
fn rotation_releases_buffers_and_they_can_be_unregistered() {
    let mut f = Fixture::new();
    f.ready(1, 64, 64, XR24);
    f.ready(2, 64, 64, XR24);
    let (_, _, a) = f.present(&[layer(1, rect(64, 64), rect(64, 64), 0)]);
    f.latch(a);
    assert_eq!(f.drain(), [(EV_PRESENTED, a, 0)]);
    let (status, _, b) = f.present(&[layer(2, rect(64, 64), rect(64, 64), 0)]);
    assert_eq!(status, CE_OK);
    f.latch(b);
    assert_eq!(f.drain(), [(EV_PRESENTED, b, 0), (EV_RELEASED, 0, 1)]);
    assert_eq!(f.state(1), READY);
    assert_eq!(f.unregister(1), CE_OK);
    assert_eq!(f.state(1), -1);
    assert_eq!(f.unregister(2), CE_ERR_BUFFER_IN_USE);
}
