//! Event reporting of the C ABI on a device loss and on a latch for a
//! submission the engine never issued, through `ce_poll_event`. The five
//! cases of `events.rs` are not repeated; the scripted backend below is a
//! copy of that file's, as each test file here is self-contained.
//!
//! The assertions record what the code does now. Where the header leaves a
//! point open, a comment says so.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]
// Reason: the mirrors and constants are copied whole from `events.rs`; this
// file uses only some of them.
#![allow(dead_code)]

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
const EV_DROPPED: u8 = 1;
const EV_RELEASED: u8 = 2;
const EV_DEVICE_LOST: u8 = 3;
const EV_LATCH_TIMEOUT: u8 = 5;
const BACKEND_LATCHED: u8 = 0;
const BACKEND_DEVICE_LOST: u8 = 1;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;
const SCANNING: i32 = 3;

// ---- scripted backend ------------------------------------------------------

struct Ctx {
    replace_pending: bool,
    events: Vec<BackendEvent>,
    commits: Vec<u64>,
}

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is the engine's
    // description area, valid for writes.
    let (ctx, out) = unsafe { (&*ctx.cast::<Ctx>(), &mut *out) };
    out.output_count = 1;
    out.outputs[0] = OutputCaps {
        id: 0,
        width: 1920,
        height: 1080,
        refresh_mhz: 60_000,
    };
    out.plane_count = 1;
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
    out.replace_pending = u8::from(ctx.replace_pending);
}

unsafe extern "C" fn be_check(
    _ctx: *mut c_void,
    _frame: *const Frame,
    _assignments: *const c_void,
    _count: usize,
) -> i32 {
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
    unsafe { &mut *ctx.cast::<Ctx>() }.commits.push(submission);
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
    fn new(replace_pending: bool) -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
            replace_pending,
            events: Vec::new(),
            commits: Vec::new(),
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

    fn time(&mut self, now: u64) {
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_advance_time(self.engine, now) }, CE_OK);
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

    /// The backend reports an event of `kind` for `submission`.
    fn backend(&mut self, kind: u8, submission: u64) {
        self.ctx.events.push(BackendEvent {
            submission,
            output: 0,
            kind,
        });
    }

    /// Drains the queue: (kind, output, submission, buffer) per event. The
    /// fields are poisoned first, so one the call leaves alone would show.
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

/// One poll without the fixture's status check: (status, event).
fn raw_poll(f: &mut Fixture) -> (i32, Event) {
    let mut event = Event {
        submission: 0xDEAD,
        output: 0xDEAD,
        buffer: 0xDEAD,
        kind: 0xDE,
    };
    // SAFETY: the engine is live; `event` is a valid local.
    let rc = unsafe { ce_poll_event(f.engine, (&raw mut event).cast()) };
    (rc, event)
}

/// A device loss while a frame is pending (no earlier frame on screen).
///
/// Recorded: the pending submission yields Dropped, then Released for its
/// buffer, then DeviceLost last. The header's doc comments for
/// CE_EVENT_DROPPED ("never shown") and CE_EVENT_RELEASED ("may be reused")
/// fit this; they do not say a device loss produces them, so the order and
/// the presence of both events are current behaviour, not documented.
#[test]
fn device_loss_with_a_pending_frame() {
    let mut f = Fixture::new(false);
    f.ready(1);
    let (status, a) = f.present(1);
    assert_eq!(status, CE_OK);
    assert_eq!(f.state(1), SUBMITTED);

    f.backend(BACKEND_DEVICE_LOST, 0);
    assert_eq!(
        f.drain(),
        [
            (EV_DROPPED, 0, a, 0),
            (EV_RELEASED, 0, 0, 1),
            (EV_DEVICE_LOST, 0, 0, 0),
        ]
    );
    assert_eq!(f.state(1), READY, "the lost frame's buffer is reusable");
    assert!(f.drain().is_empty(), "reported once");

    // Current behaviour: the engine stays usable after the loss. A present
    // is accepted and reaches the backend; the header does not say what a
    // caller may do after DeviceLost. Not a documented contract.
    f.ready(2);
    let (status, b) = f.present(2);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [a, b]);
    assert!(f.drain().is_empty());
}

/// A device loss with one frame on screen and a second one pending.
///
/// Recorded: Dropped for the pending submission, Released for its buffer,
/// Released for the buffer that was on screen, then DeviceLost. Nothing is
/// reported as Presented. Both buffers end READY. The header does not say
/// the on-screen buffer is released by a loss; this is current behaviour.
#[test]
fn device_loss_with_a_frame_on_screen_and_one_pending() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    let (_, a) = f.present(1);
    f.backend(BACKEND_LATCHED, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, a, 0)]);
    let (status, b) = f.present(2);
    assert_eq!(status, CE_OK);

    f.backend(BACKEND_DEVICE_LOST, 0);
    assert_eq!(
        f.drain(),
        [
            (EV_DROPPED, 0, b, 0),
            (EV_RELEASED, 0, 0, 2),
            (EV_RELEASED, 0, 0, 1),
            (EV_DEVICE_LOST, 0, 0, 0),
        ]
    );
    assert_eq!(f.state(1), READY);
    assert_eq!(f.state(2), READY);
}

/// A device loss with nothing pending yields DeviceLost alone.
#[test]
fn device_loss_while_idle() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.backend(BACKEND_DEVICE_LOST, 0);
    assert_eq!(f.drain(), [(EV_DEVICE_LOST, 0, 0, 0)]);
    assert_eq!(f.state(1), READY);
}

/// A latch for a submission the engine never issued.
///
/// The header (ce_poll_event): "a negative status if the backend reported
/// something inconsistent"; CE_ERR_UNEXPECTED_LATCH is -39. The code
/// matches: the poll fails with -39 and leaves the event untouched. The bad
/// report is consumed (the next poll returns 0), the real pending
/// submission is not disturbed, and its own latch is still accepted.
#[test]
fn latch_for_an_unknown_submission() {
    let mut f = Fixture::new(false);
    f.ready(1);
    let (_, a) = f.present(1);
    let unknown = a + 1000;

    f.backend(BACKEND_LATCHED, unknown);
    let (rc, event) = raw_poll(&mut f);
    assert_eq!(rc, CE_ERR_UNEXPECTED_LATCH);
    assert_eq!(
        (event.kind, event.output, event.submission, event.buffer),
        (0xDE, 0xDEAD, 0xDEAD, 0xDEAD),
        "no event is filled in on an error"
    );
    assert_eq!(raw_poll(&mut f).0, 0, "the report was consumed");
    assert_eq!(f.state(1), SUBMITTED, "the pending frame is untouched");

    f.backend(BACKEND_LATCHED, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, a, 0)]);
    assert_eq!(f.state(1), SCANNING);
}

/// An unknown latch with no submission pending at all fails the same way.
#[test]
fn latch_with_nothing_pending() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.backend(BACKEND_LATCHED, 5);
    assert_eq!(raw_poll(&mut f).0, CE_ERR_UNEXPECTED_LATCH);
    assert_eq!(raw_poll(&mut f).0, 0);
    assert_eq!(f.state(1), READY);
}
