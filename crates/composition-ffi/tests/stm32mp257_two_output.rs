//! Two outputs through the C API on a modelled STM32MP257 (DSI plus LVDS).
//!
//! HYPOTHETICAL / INFERRED MODEL. Not board evidence, and not evidence for
//! WP5-07 or for M1, M2 or M3. The recorded topology
//! (`docs/platform-capabilities.md` (STM32MP257 section)) has ONE CRTC with planes 34, 42
//! and 49. This file mirrors `crates/composition-fake/tests/
//! stm32mp257_two_output.rs`: an invented second output, with planes 34 and
//! 42 on output 0 (DSI) and planes 49 and an invented plane 50 on output 1
//! (LVDS). Linear XRGB8888/ARGB8888 only, premultiplied blend, no scalers.
//!
//! Checks through the C API: (1) planes are never shared across outputs,
//! (2) a frame on one output does not disturb the other, (3) every buffer
//! handle is released. The API has no engine destroy call, so "released" is
//! `ce_unregister_buffer` for every buffer, which only succeeds once the
//! engine no longer holds it.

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
const KIND_PRIMARY: u8 = 0;
const KIND_OVERLAY: u8 = 1;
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
const RGB: [u32; 2] = [XR24, AR24];

// ---- the modelled backend --------------------------------------------------

struct Ctx {
    /// Every commit: submission and its assignments.
    commits: Vec<(u64, Vec<Assignment>)>,
    /// A commit callback result other than `CE_OK`, when set.
    commit_result: i32,
    events: Vec<BackendEvent>,
}

fn plane(id: u32, kind: u8, outputs: u32) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut p: PlaneCaps = unsafe { core::mem::zeroed() };
    p.id = id;
    p.outputs = outputs;
    p.kind = kind;
    p.plane_alpha = 1;
    p.blend_modes = BLEND_MASK_PREMULTIPLIED;
    p.zpos_mutable = 1;
    p.zpos_min = 0;
    p.zpos_max = 2;
    for &code in &RGB {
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
    out.output_count = 2;
    for id in 0..2u32 {
        out.outputs[id as usize] = OutputCaps {
            id,
            width: SCREEN_W,
            height: SCREEN_H,
            refresh_mhz: 60_000,
        };
    }
    out.plane_count = 4;
    out.planes[0] = plane(34, KIND_PRIMARY, 0b01);
    out.planes[1] = plane(42, KIND_OVERLAY, 0b01);
    out.planes[2] = plane(49, KIND_PRIMARY, 0b10);
    out.planes[3] = plane(50, KIND_OVERLAY, 0b10);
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

    fn latch(&mut self, output: u32, submission: u64) {
        self.ctx.events.push(BackendEvent {
            submission,
            output,
            kind: BACKEND_LATCHED,
        });
    }

    /// (kind, output, submission, buffer) of every pending event.
    fn drain(&mut self) -> Vec<(u8, u32, u64, u32)> {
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
            seen.push((event.kind, event.output, event.submission, event.buffer));
        }
        panic!("poll never ran dry");
    }

    fn unregister(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_unregister_buffer(self.engine, id) }
    }
}

/// Output 0 carries a full-screen layer and a window; output 1 carries two
/// other layers. Buffers are never shared between the outputs.
fn setup(f: &mut Fixture) -> ([Layer; 2], [Layer; 2]) {
    for id in [1, 3] {
        f.ready(id, SCREEN_W, SCREEN_H, XR24);
    }
    for id in [2, 4] {
        f.ready(id, 384, 540, AR24);
    }
    let win = |buffer, x| {
        let mut l = layer(buffer, rect(384, 540), rect(384, 540), 1);
        l.destination.x = x;
        l.destination.y = 100;
        l
    };
    let full = |buffer| {
        layer(
            buffer,
            rect(SCREEN_W, SCREEN_H),
            rect(SCREEN_W, SCREEN_H),
            0,
        )
    };
    ([full(1), win(2, 960)], [full(3), win(4, 100)])
}

fn planes(list: &[(u32, u32, i32)]) -> Vec<u32> {
    let mut p: Vec<u32> = list.iter().map(|t| t.1).collect();
    p.sort_unstable();
    p
}

// ---- tests (hypothetical model, no hardware claim) --------------------------

#[test]
fn each_output_gets_its_own_planes_and_none_is_shared() {
    let mut f = Fixture::new();
    let (l0, l1) = setup(&mut f);
    let (s0, _, sub0) = f.present_on(0, &l0);
    assert_eq!(s0, CE_OK);
    let p0 = planes(&f.last_placement());
    let (s1, _, sub1) = f.present_on(1, &l1);
    assert_eq!(s1, CE_OK);
    let p1 = planes(&f.last_placement());
    assert_eq!(p0, [34, 42]);
    assert_eq!(p1, [49, 50]);
    assert!(p0.iter().all(|p| !p1.contains(p)));
    assert_ne!(sub0, sub1);
    assert_eq!(f.ctx.commits.len(), 2);
}

#[test]
fn a_third_layer_never_borrows_the_other_outputs_plane() {
    let mut f = Fixture::new();
    let (l0, _) = setup(&mut f);
    f.ready(5, 256, 256, XR24);
    let three = [l0[0], l0[1], layer(5, rect(256, 256), rect(256, 256), 2)];
    // Output 1 is idle with two free planes, but output 0 has only two.
    let (status, info, sub) = f.present_on(0, &three);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_ne!(info.reasons, 0);
    assert_eq!(sub, u64::MAX);
    assert!(f.ctx.commits.is_empty(), "nothing reached the backend");
    assert_eq!(f.state(5), READY);
}

#[test]
fn a_frame_on_one_output_does_not_disturb_the_other() {
    let mut f = Fixture::new();
    let (l0, l1) = setup(&mut f);
    let (_, _, sub0) = f.present_on(0, &l0);
    f.latch(0, sub0);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, sub0, 0)]);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, SCANNING));
    assert_eq!(
        (f.state(3), f.state(4)),
        (READY, READY),
        "output 1 untouched"
    );

    // Output 1 starts: output 0's buffers keep scanning.
    let (_, _, sub1) = f.present_on(1, &l1);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, SCANNING));
    assert_eq!((f.state(3), f.state(4)), (SUBMITTED, SUBMITTED));
    f.latch(1, sub1);
    assert_eq!(f.drain(), [(EV_PRESENTED, 1, sub1, 0)]);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, SCANNING));

    // A refused commit on output 1 leaves output 0 as it was.
    f.ready(5, 64, 64, XR24);
    f.ctx.commit_result = CE_ERR_BACKEND_REJECTED;
    let (status, _, _) = f.present_on(1, &[layer(5, rect(64, 64), rect(64, 64), 0)]);
    assert_eq!(status, CE_ERR_BACKEND_REJECTED);
    assert_eq!(f.state(5), READY);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, SCANNING));
    f.ctx.commit_result = CE_OK;
    assert_eq!(f.unregister(5), CE_OK);
}

#[test]
fn a_second_frame_on_one_output_releases_only_its_own_buffers() {
    let mut f = Fixture::new();
    let (l0, l1) = setup(&mut f);
    let (_, _, a0) = f.present_on(0, &l0);
    f.latch(0, a0);
    let (_, _, a1) = f.present_on(1, &l1);
    f.latch(1, a1);
    f.drain();

    f.ready(5, SCREEN_W, SCREEN_H, XR24);
    let next = [layer(
        5,
        rect(SCREEN_W, SCREEN_H),
        rect(SCREEN_W, SCREEN_H),
        0,
    )];
    let (status, _, b0) = f.present_on(0, &next);
    assert_eq!(status, CE_OK);
    assert_eq!(planes(&f.last_placement()), [34]);
    f.latch(0, b0);
    let events = f.drain();
    assert!(events.contains(&(EV_PRESENTED, 0, b0, 0)), "{events:?}");
    for buffer in [1, 2] {
        assert!(
            events.iter().any(|e| e.0 == EV_RELEASED && e.3 == buffer),
            "{events:?}"
        );
        assert_eq!(f.state(buffer), READY);
    }
    assert!(events.iter().all(|e| e.3 != 3 && e.3 != 4));
    assert_eq!((f.state(3), f.state(4)), (SCANNING, SCANNING));
}

#[test]
fn every_handle_is_released() {
    let mut f = Fixture::new();
    let (l0, l1) = setup(&mut f);
    let (_, _, a0) = f.present_on(0, &l0);
    let (_, _, a1) = f.present_on(1, &l1);
    // Submitted or scanning buffers cannot be unregistered.
    for id in 1..=4 {
        assert_eq!(f.unregister(id), CE_ERR_BUFFER_IN_USE);
    }
    f.latch(0, a0);
    f.latch(1, a1);
    f.drain();
    for id in 1..=4 {
        assert_eq!(f.unregister(id), CE_ERR_BUFFER_IN_USE);
    }
    // New content on both outputs: the second latch of each releases that
    // output's earlier frame.
    f.ready(5, 64, 64, XR24);
    f.ready(6, 64, 64, XR24);
    let (_, _, b0) = f.present_on(0, &[layer(5, rect(64, 64), rect(64, 64), 0)]);
    let (_, _, b1) = f.present_on(1, &[layer(6, rect(64, 64), rect(64, 64), 0)]);
    f.latch(0, b0);
    f.latch(1, b1);
    let events = f.drain();
    let released = events.iter().filter(|e| e.0 == EV_RELEASED).count();
    assert_eq!(released, 4, "{events:?}");
    for id in 1..=4 {
        assert_eq!(f.unregister(id), CE_OK);
        assert_eq!(f.state(id), -1);
    }
    // 5 and 6 are the last frames of each output and still scan.
    assert_eq!(f.unregister(5), CE_ERR_BUFFER_IN_USE);
    assert_eq!(f.unregister(6), CE_ERR_BUFFER_IN_USE);
}
