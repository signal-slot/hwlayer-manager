//! Device loss and capability change through the C ABI (SoW 3.3: the API
//! defines device loss and reconfiguration; a Plan is invalidated when
//! backend resources or capabilities change. SoW 3.2: the C ABI).
//!
//! The header (`CE_EVENT_DEVICE_LOST`, `CE_EVENT_CAPABILITIES_CHANGED`)
//! documents what a C caller sees: a loss reports Dropped for the pending
//! submission, Released for its buffers, Released for the buffer on screen,
//! and DeviceLost last; every buffer ends READY. A capability change leaves a
//! pending submission valid.
//!
//! gap: the C ABI has no plan handle (`ce_present` validates and commits in
//! one call), so "an old plan handle is rejected after a capability change"
//! cannot be written from C; the ignored test records it, owner decision.
//! The nearest observable is `sow3_stale_plan.rs`.
//! gap: the header does not say what calls do after a loss; the tests below
//! record current behaviour (the engine re-probes and carries on), they do
//! not assert a documented code.
//!
//! Host test with a scripted backend, as a C program would write it. It is
//! not evidence for a milestone.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;

use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------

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
#[derive(Clone, Copy)]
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

type CheckFn = unsafe extern "C" fn(*mut c_void, *const Frame, *const c_void, usize) -> i32;
type CommitFn = unsafe extern "C" fn(*mut c_void, u64, *const Frame, *const c_void, usize) -> i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut Capabilities)>,
    check: Option<CheckFn>,
    commit: Option<CommitFn>,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut BackendEvent) -> bool>,
}

// ---- header constants ------------------------------------------------------

const XRGB8888: u32 = 0x3432_5258; // 'X' 'R' '2' '4'
const EV_PRESENTED: u8 = 0;
const EV_DEVICE_LOST: u8 = 3;
const EV_CAPABILITIES_CHANGED: u8 = 4;
const BACKEND_LATCHED: u8 = 0;
const BACKEND_DEVICE_LOST: u8 = 1;
const BACKEND_CAPABILITIES_CHANGED: u8 = 2;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;

// ---- scripted backend ------------------------------------------------------

struct Ctx {
    /// Number of planes `capabilities` reports (0 or 1).
    planes: u32,
    /// `check` queues a capabilities-changed event, once, and clears this.
    change_during_check: bool,
    /// `commit` queues a device-lost event, once, and clears this.
    lose_in_commit: bool,
    /// What `commit` answers.
    commit_status: i32,
    events: Vec<BackendEvent>,
    commits: Vec<u64>,
    probes: u32,
}

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is the engine's
    // description area, valid for writes.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    ctx.probes += 1;
    out.output_count = 1;
    out.outputs[0] = OutputCaps {
        id: 0,
        width: 1920,
        height: 1080,
        refresh_mhz: 60_000,
    };
    out.plane_count = ctx.planes;
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
    plane.id = 10;
    plane.outputs = 1;
    plane.format_count = 1;
    plane.formats[0] = Format {
        modifier: 0,
        format: XRGB8888,
    };
    plane.blend_modes = 1;
    plane.transforms = 1;
    out.planes[0] = plane;
}

unsafe extern "C" fn be_check(
    ctx: *mut c_void,
    _frame: *const Frame,
    _assignments: *const c_void,
    _count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to init.
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    if ctx.change_during_check {
        ctx.change_during_check = false;
        ctx.events.push(BackendEvent {
            submission: 0,
            output: 0,
            kind: BACKEND_CAPABILITIES_CHANGED,
        });
    }
    CE_OK
}

unsafe extern "C" fn be_commit(
    ctx: *mut c_void,
    submission: u64,
    _frame: *const Frame,
    _assignments: *const c_void,
    _count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to init.
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    ctx.commits.push(submission);
    if ctx.lose_in_commit {
        ctx.lose_in_commit = false;
        ctx.events.push(BackendEvent {
            submission: 0,
            output: 0,
            kind: BACKEND_DEVICE_LOST,
        });
    }
    ctx.commit_status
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

// ---- fixture -------------------------------------------------------------

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

struct Fixture {
    // Boxed: the engine keeps pointers into both.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    engine: *mut ce_engine,
}

impl Fixture {
    fn new() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
            planes: 1,
            change_during_check: false,
            lose_in_commit: false,
            commit_status: CE_OK,
            events: Vec::new(),
            commits: Vec::new(),
            probes: 0,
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

    /// A registered 64x64 buffer, complete and idle.
    fn ready(&mut self, id: u32) {
        let info = BufferInfo {
            modifier: 0,
            width: 64,
            height: 64,
            format: XRGB8888,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        unsafe {
            let status = ce_register_buffer(self.engine, id, (&raw const info).cast());
            assert_eq!(status, CE_OK);
            assert_eq!(ce_finish_write(self.engine, id), CE_OK);
        }
        assert_eq!(self.state(id), READY);
    }

    fn state(&self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, id) }
    }

    /// Shows `buffer` full-size at the top left; returns the status and the
    /// submission identifier.
    fn present(&mut self, buffer: u32) -> (i32, u64) {
        let rect = Rect {
            x: 0,
            y: 0,
            width: 64,
            height: 64,
        };
        let layer = Layer {
            buffer,
            source: rect,
            destination: rect,
            z_order: 0,
            alpha: 0xFFFF,
            blend: 0,
            transform: 0,
        };
        let frame = Frame {
            layers: &layer,
            layer_count: 1,
            output: 0,
        };
        let mut submission = u64::MAX;
        // SAFETY: the engine is live; the frame and its layer are valid for
        // the call; `submission` is a valid local; a null `info` is allowed.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                core::ptr::null_mut(),
            )
        };
        (status, submission)
    }

    fn backend(&mut self, kind: u8, submission: u64) {
        self.ctx.events.push(BackendEvent {
            submission,
            output: 0,
            kind,
        });
    }

    /// Drains the queue: (kind, output, submission, buffer) per event.
    fn drain(&mut self) -> Vec<(u8, u32, u64, u32)> {
        let mut seen = Vec::new();
        for _ in 0..64 {
            let mut event = Event {
                submission: 0xDEAD,
                output: 0xDEAD,
                buffer: 0xDEAD,
                kind: 0xDE,
            };
            // SAFETY: the engine is live; `event` is a valid local.
            let rc = unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) };
            if rc != 1 {
                assert_eq!(rc, 0, "a poll on a healthy engine returns 1 or 0");
                return seen;
            }
            seen.push((event.kind, event.output, event.submission, event.buffer));
        }
        panic!("poll never ran dry");
    }
}

// ---- tests ---------------------------------------------------------------

const EV_DROPPED: u8 = 1;
const EV_RELEASED: u8 = 2;

/// Loss with one frame on screen and one pending: the documented order, no
/// Presented, DeviceLost last, every buffer READY again.
#[test]
fn loss_reports_pending_as_dropped_in_documented_order() {
    let mut f = Fixture::new();
    f.ready(1);
    f.ready(2);
    let (status, first) = f.present(1);
    assert_eq!(status, CE_OK);
    f.backend(BACKEND_LATCHED, first);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, first, 0)]);
    let (status, second) = f.present(2);
    assert_eq!(status, CE_OK);
    assert_eq!(f.state(2), SUBMITTED);

    f.backend(BACKEND_DEVICE_LOST, 0);
    let events = f.drain();
    assert_eq!(
        events,
        [
            (EV_DROPPED, 0, second, 0),
            (EV_RELEASED, 0, 0, 2),
            (EV_RELEASED, 0, 0, 1),
            (EV_DEVICE_LOST, 0, 0, 0),
        ]
    );
    assert_eq!(f.state(1), READY);
    assert_eq!(f.state(2), READY);
}

/// Loss with nothing pending reports only DeviceLost.
#[test]
fn loss_when_idle_reports_only_device_lost() {
    let mut f = Fixture::new();
    f.ready(1);
    f.backend(BACKEND_DEVICE_LOST, 0);
    assert_eq!(f.drain(), [(EV_DEVICE_LOST, 0, 0, 0)]);
    assert_eq!(f.state(1), READY);
}

/// After a loss the caller can present again: the engine re-probed the
/// backend and a new submission is committed and presented. Recorded
/// behaviour, not a documented code (see the file head).
#[test]
fn calls_after_loss_work_on_the_reset_engine() {
    let mut f = Fixture::new();
    f.ready(1);
    let (status, sub) = f.present(1);
    assert_eq!(status, CE_OK);
    f.backend(BACKEND_DEVICE_LOST, 0);
    let _ = f.drain();

    let (status, again) = f.present(1);
    assert_eq!(status, CE_OK);
    assert_ne!(again, sub);
    f.backend(BACKEND_LATCHED, again);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, again, 0)]);
}

/// A late latch for a submission dropped by the loss is inconsistent and
/// fails the poll with `CE_ERR_UNEXPECTED_LATCH`; it is never Presented.
#[test]
fn late_latch_after_loss_is_not_presented() {
    let mut f = Fixture::new();
    f.ready(1);
    let (_, sub) = f.present(1);
    f.backend(BACKEND_DEVICE_LOST, 0);
    let _ = f.drain();

    f.backend(BACKEND_LATCHED, sub);
    let mut event = Event {
        submission: 0,
        output: 0,
        buffer: 0,
        kind: 0xDE,
    };
    // SAFETY: the engine is live; `event` is a valid local.
    let rc = unsafe { ce_poll_event(f.engine, (&raw mut event).cast()) };
    assert_eq!(rc, CE_ERR_UNEXPECTED_LATCH);
    assert_eq!(f.state(1), READY);
}

/// A capability change leaves a pending submission valid: it still latches
/// and is reported as Presented after the CapabilitiesChanged event.
#[test]
fn capability_change_keeps_pending_submission_valid() {
    let mut f = Fixture::new();
    f.ready(1);
    let (status, sub) = f.present(1);
    assert_eq!(status, CE_OK);
    f.ctx.planes = 0;
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    f.backend(BACKEND_LATCHED, sub);
    assert_eq!(
        f.drain(),
        [
            (EV_CAPABILITIES_CHANGED, 0, 0, 0),
            (EV_PRESENTED, 0, sub, 0)
        ]
    );
}

/// After a capability change that removes the plane, a frame is planned
/// against the new capabilities and refused; restoring them lets it commit.
#[test]
fn capability_change_applies_to_later_frames() {
    let mut f = Fixture::new();
    f.ready(1);
    f.ctx.planes = 0;
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    let (status, _) = f.present(1);
    assert!(status == CE_ERR_NO_PLANE || status == CE_ERR_NO_COMPOSE_PLANE);
    assert!(f.ctx.commits.is_empty());
    let _ = f.drain();
    f.ctx.planes = 1;
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    assert_eq!(f.present(1).0, CE_OK);
}

/// A plan handle held across a capability change and rejected afterwards.
#[test]
#[ignore = "gap: the C ABI has no plan handle (ce_present validates and commits in one call); owner decision"]
fn old_plan_handle_is_rejected_after_capability_change() {
    unreachable!("no plan handle exists in the C ABI");
}
