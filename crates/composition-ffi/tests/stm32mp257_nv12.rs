//! An NV12 layer on the modelled STM32MP257 three-plane topology, through the
//! C API.
//!
//! MODELLED / INFERRED: no hardware claim. The topology is the same model as
//! `stm32mp257_ffi.rs` (plane 34 primary with scaler, plane 42 overlay with
//! NV12 and scaler, plane 49 cursor-class without scaler; the scaling limits
//! are a test stand-in: upscale up to 8x, no downscale), repeated here as the
//! other tests of this crate repeat their helpers. Pinned: where an NV12
//! layer lands next to an ARGB layer, what the engine does with an NV12 layer
//! that needs scaling, and the result codes. These are what the engine does
//! now over the modelled capabilities, not what the board does.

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

// ---- tests (inferred: modelled topology, no hardware claim) ----------------

/// NV12 next to an ARGB layer: NV12 can only use plane 42, so it takes it
/// whatever its z order, and the ARGB layer goes to another plane.
#[test]
fn nv12_beside_argb_lands_on_plane_42() {
    for (nv12_z, argb_z) in [(0, 1), (1, 0)] {
        let mut f = Fixture::new();
        f.ready(1, 640, 360, NV12);
        f.ready(2, 256, 256, AR24);
        let layers = [
            layer(1, rect(640, 360), rect(640, 360), nv12_z),
            layer(2, rect(256, 256), rect(256, 256), argb_z),
        ];
        let (status, _, sub) = f.present(&layers);
        assert_eq!(status, CE_OK);
        assert_eq!(f.ctx.commits[0].0, sub);
        let placement = f.last_placement();
        assert_eq!(placement.len(), 2);
        let nv12 = placement.iter().find(|p| p.0 == 0).unwrap();
        let argb = placement.iter().find(|p| p.0 == 1).unwrap();
        assert_eq!(nv12.1, 42, "NV12 only on plane 42 (z {nv12_z})");
        assert_ne!(argb.1, 42);
        assert_eq!(f.state(1), SUBMITTED);
        assert_eq!(f.state(2), SUBMITTED);
    }
}

/// An upscaled NV12 layer is accepted: plane 42 has a scaler, so the scale
/// does not move the layer, and the assignment keeps source and destination.
#[test]
fn upscaled_nv12_stays_on_plane_42_with_its_rects() {
    let mut f = Fixture::new();
    f.ready(1, 640, 360, NV12);
    f.ready(2, 256, 256, AR24);
    let layers = [
        layer(1, rect(640, 360), rect(1280, 720), 0),
        layer(2, rect(256, 256), rect(256, 256), 1),
    ];
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_OK);
    let (_, list) = f.ctx.commits.last().unwrap();
    let nv12 = list.iter().find(|a| a.layer == 0).unwrap();
    assert_eq!(nv12.plane, 42);
    assert_eq!(nv12.source, rect(640, 360));
    assert_eq!(nv12.destination, rect(1280, 720));
    let argb = list.iter().find(|a| a.layer == 1).unwrap();
    assert_ne!(argb.plane, 42);
}

/// A scaled NV12 layer and a scaled ARGB layer: the NV12 one takes plane 42
/// and the ARGB one the other scaler, plane 34 (plane 49 has none).
#[test]
fn scaled_nv12_and_scaled_argb_share_the_two_scalers() {
    let mut f = Fixture::new();
    f.ready(1, 640, 360, NV12);
    f.ready(2, 480, 270, AR24);
    let layers = [
        layer(1, rect(640, 360), rect(1280, 720), 0),
        layer(2, rect(480, 270), rect(960, 540), 1),
    ];
    let (status, _, _) = f.present(&layers);
    assert_eq!(status, CE_OK);
    assert_eq!(f.last_placement(), [(0, 42, 0), (1, 34, 1)]);
}

/// An NV12 layer that needs downscaling does not fit: the model gives no
/// plane a downscale, so the result is `CE_ERR_NO_PLANE` with the reasons
/// set, nothing sent to the backend and the buffers left ready. The same
/// buffer at 1:1 is then placed.
#[test]
fn downscaled_nv12_has_no_plane() {
    let mut f = Fixture::new();
    f.ready(1, 1280, 720, NV12);
    f.ready(2, 256, 256, AR24);
    let layers = [
        layer(1, rect(1280, 720), rect(640, 360), 0),
        layer(2, rect(256, 256), rect(256, 256), 1),
    ];
    let (status, info, sub) = f.present(&layers);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_eq!(info.layer, 0, "the NV12 layer is the one without a plane");
    assert_ne!(info.reasons, 0);
    assert_eq!(sub, u64::MAX);
    assert!(f.ctx.commits.is_empty());
    assert_eq!(f.state(1), READY);
    assert_eq!(f.state(2), READY);

    let ok = [
        layer(1, rect(1280, 720), rect(1280, 720), 0),
        layer(2, rect(256, 256), rect(256, 256), 1),
    ];
    let (status, _, _) = f.present(&ok);
    assert_eq!(status, CE_OK);
    assert_eq!(f.last_placement()[0], (0, 42, 0));
}

/// An NV12 layer holds plane 42, one of the two scalers, so two further
/// scaled layers cannot both keep a scaler: `CE_ERR_NO_PLANE`.
#[test]
fn nv12_on_42_leaves_one_scaler_for_two_scaled_layers() {
    let mut f = Fixture::new();
    f.ready(1, 640, 360, NV12);
    f.ready(2, 480, 270, AR24);
    f.ready(3, 480, 270, XR24);
    let layers = [
        layer(1, rect(640, 360), rect(640, 360), 0),
        layer(2, rect(480, 270), rect(960, 540), 1),
        layer(3, rect(480, 270), rect(960, 540), 2),
    ];
    let (status, info, _) = f.present(&layers);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_ne!(info.reasons, 0);
    assert!(f.ctx.commits.is_empty());
}

/// After a latch the NV12 buffer is scanning and cannot be unregistered; a
/// frame without it releases the buffer.
#[test]
fn nv12_buffer_is_released_when_the_layer_goes() {
    let mut f = Fixture::new();
    f.ready(1, 640, 360, NV12);
    f.ready(2, 256, 256, AR24);
    let (_, _, a) = f.present(&[
        layer(1, rect(640, 360), rect(640, 360), 0),
        layer(2, rect(256, 256), rect(256, 256), 1),
    ]);
    f.latch(a);
    assert_eq!(f.drain(), [(EV_PRESENTED, a, 0)]);
    assert_eq!(f.state(1), SCANNING);
    assert_eq!(f.unregister(1), CE_ERR_BUFFER_IN_USE);

    let (status, _, b) = f.present(&[layer(2, rect(256, 256), rect(256, 256), 0)]);
    assert_eq!(status, CE_OK);
    f.latch(b);
    let events = f.drain();
    assert!(events.contains(&(EV_RELEASED, 0, 1)), "{events:?}");
    assert_eq!(f.state(1), READY);
    assert_eq!(f.unregister(1), CE_OK);
}
