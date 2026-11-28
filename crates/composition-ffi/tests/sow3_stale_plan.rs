//! Stale plan and device loss through the C ABI (SoW 3.3: a Plan is
//! invalidated when backend resources or capabilities change; the API defines
//! device loss. SoW 3.2: the C ABI).
//!
//! gap: the C ABI has no separate plan handle; owner decision. `ce_present`
//! validates and commits in one call, so a C caller never holds a plan that
//! could go stale between two calls. `Error::StalePlan` maps to
//! `CE_ERR_INVALID_ARGUMENT` (`describe` in `src/lib.rs`), a code it shares
//! with null pointers and malformed frames. The one way a stale plan can occur
//! through the ABI is a capability change that the backend reports between
//! the engine's validation and its commit, for example from its `check`
//! function; the first test does that. A change reported before `ce_present`
//! is taken by the engine first and the frame is planned against the new
//! capabilities (second test).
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

/// A capability change that lands between validation and commit makes the
/// plan stale: the frame is refused with the code `Error::StalePlan` maps to,
/// nothing reaches the backend's commit, the buffer stays idle, and the caller
/// sees the change as an event. Presenting again re-validates and commits.
#[test]
fn stale_plan_is_refused_then_revalidation_commits() {
    let mut f = Fixture::new();
    f.ready(1);
    let probes = f.ctx.probes;
    f.ctx.change_during_check = true;

    let (status, _) = f.present(1);
    // Open point: StalePlan shares CE_ERR_INVALID_ARGUMENT with null
    // pointers and malformed frames; there is no code of its own.
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
    assert!(
        f.ctx.commits.is_empty(),
        "the stale plan never reached commit"
    );
    assert_eq!(f.state(1), READY, "a refused frame leaves the buffer idle");
    assert_eq!(f.ctx.probes, probes + 1, "the engine re-probed");
    assert_eq!(f.drain(), [(EV_CAPABILITIES_CHANGED, 0, 0, 0)]);

    let (status, sub) = f.present(1);
    assert_eq!(status, CE_OK, "re-validation against the new state commits");
    assert_eq!(f.ctx.commits, [sub]);
    assert_eq!(f.state(1), SUBMITTED);
    f.backend(BACKEND_LATCHED, sub);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, sub, 0)]);
}

/// A capability change reported before `ce_present` is not a stale plan: the
/// engine takes it first and plans against the new capabilities. Losing the
/// only plane then gives a planning error, not a commit.
#[test]
fn capability_change_before_present_is_planned_against() {
    let mut f = Fixture::new();
    f.ready(1);
    f.ctx.planes = 0;
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);

    let (status, _) = f.present(1);
    assert!(
        status == CE_ERR_NO_PLANE || status == CE_ERR_NO_COMPOSE_PLANE,
        "status {status}"
    );
    assert!(f.ctx.commits.is_empty());
    assert_eq!(f.state(1), READY);
    assert_eq!(f.drain(), [(EV_CAPABILITIES_CHANGED, 0, 0, 0)]);

    f.ctx.planes = 1;
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    let (status, sub) = f.present(1);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [sub]);
}

/// A device loss queued before `ce_present` is taken by the engine first,
/// which forgets its submissions and re-probes; the frame is then planned and
/// committed on the reset engine. The caller sees the loss as a DeviceLost
/// event, not as a status. Open point (observed, not specified in the header):
/// `Engine::present` ignores the lost flag of its first collection, so a loss
/// seen there does not fail the call, unlike one seen by `commit`.
#[test]
fn device_loss_before_present_is_an_event() {
    let mut f = Fixture::new();
    f.ready(1);
    let probes = f.ctx.probes;
    f.backend(BACKEND_DEVICE_LOST, 0);

    let (status, sub) = f.present(1);
    assert_eq!(status, CE_OK);
    assert_eq!(
        f.ctx.probes,
        probes + 1,
        "the engine re-probed after the loss"
    );
    assert_eq!(f.ctx.commits, [sub]);
    let events = f.drain();
    assert!(events.contains(&(EV_DEVICE_LOST, 0, 0, 0)), "{events:?}");
}

/// A loss the backend reports while committing fails `ce_present` with
/// `CE_ERR_DEVICE_LOST` and shows up as a DeviceLost event; nothing is
/// reported as presented. After re-validation the commit works.
#[test]
fn device_loss_during_commit_is_error_and_event() {
    let mut f = Fixture::new();
    f.ready(1);
    f.ctx.lose_in_commit = true;

    let (status, _) = f.present(1);
    assert_eq!(status, CE_ERR_DEVICE_LOST);
    let events = f.drain();
    assert!(events.contains(&(EV_DEVICE_LOST, 0, 0, 0)), "{events:?}");
    assert!(
        events.iter().all(|e| e.0 != EV_PRESENTED),
        "a lost frame is never presented: {events:?}"
    );

    let (status, sub) = f.present(1);
    assert_eq!(status, CE_OK, "after the loss the caller may present again");
    assert_eq!(f.ctx.commits.last(), Some(&sub));
}

/// A commit function that answers `CE_ERR_DEVICE_LOST` gives the C caller the
/// same code and leaves the buffer idle; no event is invented.
#[test]
fn commit_status_device_lost_is_returned() {
    let mut f = Fixture::new();
    f.ready(1);
    f.ctx.commit_status = CE_ERR_DEVICE_LOST;

    let (status, _) = f.present(1);
    assert_eq!(status, CE_ERR_DEVICE_LOST);
    assert_eq!(f.state(1), READY);
    assert!(f.drain().is_empty());

    f.ctx.commit_status = CE_OK;
    let (status, _) = f.present(1);
    assert_eq!(status, CE_OK);
}
