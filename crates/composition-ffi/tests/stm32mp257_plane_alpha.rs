//! Layer opacity (plane alpha) through the C API on a modelled STM32MP257.
//!
//! MODELLED / INFERRED: no hardware claim. The topology and helpers are those
//! of `stm32mp257_ffi.rs` (a model of `docs/platform-capabilities.md` (STM32MP257 section)):
//! one 1920x1080 output, planes 34, 42 and 49, all declaring plane alpha, as
//! the `Stm32Ltdc` profile claims (read from source, not seen in a picture:
//! session C Q1 is "not run"). The C API exposes one opacity knob,
//! `ce_layer.alpha` (`CE_ALPHA_OPAQUE` = 0xFFFF). This file pins where
//! opaque, half (0x8000, the stand-in for plane alpha 32768 of session C Q1)
//! and zero alpha layers land, and what the API says when no plane declares
//! plane alpha. Nothing reaches the board.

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
const KIND_PRIMARY: u8 = 0;
const KIND_OVERLAY: u8 = 1;
const KIND_CURSOR: u8 = 2;
/// The blend-mode bit mask of the plane caps: bit `n` is blend value `n`.
const BLEND_MASK_PREMULTIPLIED: u8 = 1 << 1;
/// The blend value of a layer.
const BLEND_PREMULTIPLIED: u8 = 1;
const BACKEND_LATCHED: u8 = 0;
const EV_PRESENTED: u8 = 0;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;
const SCANNING: i32 = 3;
/// `CE_REJECT_ALPHA` of the header.
const REJECT_ALPHA: u32 = 1 << 4;
const OPAQUE: u16 = 0xFFFF;
const HALF: u16 = 0x8000;
const SCREEN_W: u32 = 1920;
const SCREEN_H: u32 = 1080;

/// Formats on all three planes (a subset of the observed RGB rows).
const RGB: [u32; 4] = [XR24, AR24, fourcc(b"RG16"), fourcc(b"RG24")];

// ---- the modelled backend --------------------------------------------------

struct Ctx {
    /// When set, the modelled planes declare no plane alpha.
    no_plane_alpha: bool,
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

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is the engine's
    // description area, valid for writes.
    let (ctx, out) = unsafe { (&*ctx.cast::<Ctx>(), &mut *out) };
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
    if ctx.no_plane_alpha {
        for p in &mut out.planes[..3] {
            p.plane_alpha = 0;
        }
    }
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
        Self::build(false)
    }

    /// A topology whose planes declare no plane alpha (capabilities are read
    /// at init, so the flag must be set before the engine is created).
    fn with_no_plane_alpha() -> Self {
        Self::build(true)
    }

    fn build(no_plane_alpha: bool) -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
            no_plane_alpha,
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

fn with_alpha(mut l: Layer, alpha: u16) -> Layer {
    l.alpha = alpha;
    l
}

// ---- tests (inferred: modelled topology, no hardware claim) ----------------

/// The session C Q1 shape: a full-screen background and a window. Opaque,
/// half and zero alpha on the window all keep planes 34 and 42.
#[test]
fn window_alpha_values_keep_the_two_plane_placement() {
    for alpha in [OPAQUE, HALF, 0] {
        let mut f = Fixture::new();
        let mut layers = scene(&mut f);
        layers[1].alpha = alpha;
        let (status, info, sub) = f.present(&layers);
        assert_eq!(status, CE_OK, "alpha {alpha:#x}");
        assert_eq!(info.reasons, 0);
        assert_eq!(f.ctx.commits[0].0, sub);
        assert_eq!(
            f.last_placement(),
            [(0, 34, 0), (1, 42, 1)],
            "alpha {alpha:#x}"
        );
        assert_eq!(f.state(2), SUBMITTED);
    }
}

/// A single full-screen layer with each alpha lands on the primary plane.
#[test]
fn single_layer_alpha_lands_on_primary() {
    for alpha in [OPAQUE, HALF, 0] {
        let mut f = Fixture::new();
        f.ready(1, SCREEN_W, SCREEN_H, XR24);
        let l = layer(1, rect(SCREEN_W, SCREEN_H), rect(SCREEN_W, SCREEN_H), 0);
        let (status, _, _) = f.present(&[with_alpha(l, alpha)]);
        assert_eq!(status, CE_OK, "alpha {alpha:#x}");
        assert_eq!(f.last_placement(), [(0, 34, 0)], "alpha {alpha:#x}");
    }
}

/// A zero-alpha layer is not dropped: it takes a plane and its buffer goes
/// Submitted, then Scanning (the engine does not special-case alpha 0).
#[test]
fn zero_alpha_layer_still_takes_a_plane() {
    let mut f = Fixture::new();
    let layers = scene(&mut f);
    let layers = [layers[0], with_alpha(layers[1], 0)];
    let (status, _, sub) = f.present(&layers);
    assert_eq!(status, CE_OK);
    assert_eq!(f.last_placement().len(), 2);
    f.latch(sub);
    assert_eq!(f.drain(), [(EV_PRESENTED, sub, 0)]);
    assert_eq!(f.state(2), SCANNING);
}

/// Mixed alphas on three layers: every plane declares plane alpha, so all
/// three are placed, each plane once, in zpos order.
#[test]
fn mixed_alphas_fill_three_planes() {
    let mut f = Fixture::new();
    for id in 1..=3 {
        f.ready(id, 256, 256, XR24);
    }
    let l = |b, z, a| with_alpha(layer(b, rect(256, 256), rect(256, 256), z), a);
    let (status, _, _) = f.present(&[l(1, 0, OPAQUE), l(2, 1, HALF), l(3, 2, 0)]);
    assert_eq!(status, CE_OK);
    let placement = f.last_placement();
    let mut planes: Vec<u32> = placement.iter().map(|p| p.1).collect();
    planes.sort_unstable();
    assert_eq!(planes, [34, 42, 49]);
    let zpos: Vec<i32> = placement.iter().map(|p| p.2).collect();
    assert_eq!(zpos, [0, 1, 2]);
}

/// Q1's swapped-z phase with half alpha: both layers are placed and the
/// half-alpha window keeps the lower zpos.
#[test]
fn swapped_z_with_half_alpha() {
    let mut f = Fixture::new();
    let mut layers = scene(&mut f);
    layers[0].z_order = 1;
    layers[1].z_order = 0;
    layers[1].alpha = HALF;
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_OK);
    let placement = f.last_placement();
    assert_eq!(placement.len(), 2);
    let z_of = |layer: u32| placement.iter().find(|p| p.0 == layer).unwrap().2;
    assert!(z_of(1) < z_of(0), "the window stays below the background");
}

/// If no plane declares plane alpha, a half or zero alpha layer is refused
/// with `CE_ERR_NO_PLANE`, `CE_REJECT_ALPHA` among the reasons and nothing
/// sent to the backend; an opaque layer is still placed.
#[test]
fn without_plane_alpha_non_opaque_is_refused() {
    for alpha in [HALF, 0] {
        let mut f = Fixture::with_no_plane_alpha();
        f.ready(1, 64, 64, XR24);
        let l = layer(1, rect(64, 64), rect(64, 64), 0);
        let (status, info, sub) = f.present(&[with_alpha(l, alpha)]);
        assert_eq!(status, CE_ERR_NO_PLANE, "alpha {alpha:#x}");
        assert_eq!(info.layer, 0);
        assert_ne!(info.reasons & REJECT_ALPHA, 0, "alpha {alpha:#x}");
        assert_eq!(sub, u64::MAX);
        assert!(f.ctx.commits.is_empty());
        assert_eq!(f.state(1), READY);

        let (status, _, _) = f.present(&[with_alpha(l, OPAQUE)]);
        assert_eq!(status, CE_OK);
        assert_eq!(f.last_placement(), [(0, 34, 0)]);
    }
}
