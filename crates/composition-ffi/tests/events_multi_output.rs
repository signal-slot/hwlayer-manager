//! Event reporting of the C ABI when the backend describes several outputs:
//! which output a latch, a drop and a latch timeout belong to, that one
//! output never moves another output's state, and how a frame for an output
//! the backend does not describe is refused. One output is the domain of
//! `events.rs`; null arguments and the ABI version belong to other test
//! files.
//!
//! The C API supports several outputs, up to `CE_MAX_OUTPUTS`:
//! `ce_capabilities.outputs` describes them, `ce_frame.output` names one by
//! its id (not by its index in that array), `ce_backend_event.output` names
//! one the same way, and `ce_event.output` repeats the id. A `Released`
//! event is about a buffer, so it carries no output; its output fields are
//! zero. The assertions record what the code does now.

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

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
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
const WRITABLE: i32 = 0;

// Output ids, deliberately different from their index in
// `Capabilities::outputs`: an event that carried the index instead of the id
// would then show up as a mismatch.
const OUT_A: u32 = 100; // index 0, 64x64
const OUT_B: u32 = 200; // index 1, 128x64

// ---- scripted backend ------------------------------------------------------

struct Ctx {
    replace_pending: bool,
    events: Vec<BackendEvent>,
    /// What the backend was asked to commit: (submission, frame.output).
    commits: Vec<(u64, u32)>,
}

/// A plane that takes XRGB8888 on the outputs selected by `outputs`, a bit
/// mask over the indices of `Capabilities::outputs`.
fn plane_caps(id: u32, outputs: u32) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
    plane.id = id;
    plane.outputs = outputs;
    plane.format_count = 1;
    plane.formats[0] = Format {
        modifier: 0,
        format: XRGB8888,
    };
    plane.blend_modes = 1;
    plane.transforms = 1;
    plane
}

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is the engine's
    // description area, valid for writes.
    let (ctx, out) = unsafe { (&*ctx.cast::<Ctx>(), &mut *out) };
    out.output_count = 2;
    out.outputs[0] = OutputCaps {
        id: OUT_A,
        width: 64,
        height: 64,
        refresh_mhz: 60_000,
    };
    out.outputs[1] = OutputCaps {
        id: OUT_B,
        width: 128,
        height: 64,
        refresh_mhz: 60_000,
    };
    out.plane_count = 2;
    // Each output has its own plane: the mask in `outputs` decides which
    // frame can be planned where.
    out.planes[0] = plane_caps(10, 0b01);
    out.planes[1] = plane_caps(11, 0b10);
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
    frame: *const Frame,
    _assignments: *const c_void,
    _count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to init; `frame` is valid for the
    // call.
    unsafe { &mut *ctx.cast::<Ctx>() }
        .commits
        .push((submission, (*frame).output));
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

    fn set_latch_timeout(&mut self, ticks: u64) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_set_latch_timeout(self.engine, ticks) }
    }

    fn write(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_begin_write(self.engine, id) }
    }

    /// Presents `buffer` full-size on output `output`. Returns the status,
    /// the submission identifier and the `ce_error_info` the call filled.
    /// The identifier is poisoned first, so a refusal that left it alone
    /// would show.
    fn present(&mut self, buffer: u32, output: u32) -> (i32, u64, ErrorInfo) {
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
            output,
        };
        let mut submission = u64::MAX;
        let mut info = ErrorInfo {
            status: 0x5A5A,
            layer: 0x5A5A,
            reasons: 0x5A5A,
            buffer: 0x5A5A,
            platform: 0x5A5A,
        };
        // SAFETY: the engine is live; the frame and its layer are valid for
        // the call; `submission` and `info` are valid locals.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                (&raw mut info).cast(),
            )
        };
        (status, submission, info)
    }

    /// The backend reports a latch on output `output` for `submission`.
    fn latch(&mut self, output: u32, submission: u64) {
        self.ctx.events.push(BackendEvent {
            submission,
            output,
            kind: BACKEND_LATCHED,
        });
    }

    /// The backend reports that it lost the display.
    fn backend_lost(&mut self) {
        self.ctx.events.push(BackendEvent {
            submission: 0,
            output: 0,
            kind: BACKEND_DEVICE_LOST,
        });
    }

    /// One `ce_poll_event` as a C caller would call it: the status and
    /// (kind, output, submission, buffer), poisoned first so fields the
    /// call left alone would show.
    fn poll(&mut self) -> (i32, (u8, u32, u64, u32)) {
        let mut event = Event {
            submission: 0xDEAD,
            output: 0xDEAD,
            buffer: 0xDEAD,
            kind: 0xDE,
        };
        // SAFETY: the engine is live; `event` is a valid local.
        let rc = unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) };
        (
            rc,
            (event.kind, event.output, event.submission, event.buffer),
        )
    }

    /// Drains the queue on a healthy engine: (kind, output, submission,
    /// buffer) per event. A negative status is a backend inconsistency the
    /// test does not expect there, so it fails the test.
    fn drain(&mut self) -> Vec<(u8, u32, u64, u32)> {
        let mut seen = Vec::new();
        loop {
            let (rc, fields) = self.poll();
            match rc {
                0 => return seen,
                1 => seen.push(fields),
                other => panic!("a poll on a healthy engine returned {other}"),
            }
        }
    }
}

// ---- tests ---------------------------------------------------------------

/// The id from `ce_capabilities.outputs` is what the engine plans on and
/// what the event repeats: not the array index, not the other output's id.
#[test]
fn latch_on_each_output_reports_that_output() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    assert!(f.drain().is_empty(), "nothing is reported before a present");

    let (status, a, _) = f.present(1, OUT_A);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [(a, OUT_A)], "the backend saw output 100");
    f.latch(OUT_A, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_A, a, 0)]);
    assert_eq!(f.state(1), SCANNING);

    let (status, b, _) = f.present(2, OUT_B);
    assert_eq!(status, CE_OK);
    assert_ne!(a, b, "submission identifiers are distinct");
    assert_eq!(f.ctx.commits, [(a, OUT_A), (b, OUT_B)], "then output 200");
    f.latch(OUT_B, b);
    // The latch of output 200 moves nothing on output 100: buffer 1 is
    // still on screen there, so no Released follows.
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_B, b, 0)]);
    assert_eq!(f.state(1), SCANNING);
    assert_eq!(f.state(2), SCANNING);
}

/// "Busy" is per output: a submission waiting for its latch on one output
/// does not stop a present on another, and a latch on one output leaves the
/// other output's pending submission alone.
#[test]
fn pending_on_one_output_does_not_busy_the_other() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    f.ready(3);
    let (_, a, _) = f.present(1, OUT_A);
    let (status, b, _) = f.present(2, OUT_B);
    assert_eq!(status, CE_OK, "output 200 is free while 100 is pending");
    assert_eq!(f.present(3, OUT_A).0, CE_ERR_BUSY);
    assert_eq!(f.present(3, OUT_B).0, CE_ERR_BUSY);
    assert!(f.drain().is_empty(), "a refusal is a status, not an event");
    assert_eq!(
        f.ctx.commits,
        [(a, OUT_A), (b, OUT_B)],
        "refused frames never reached commit"
    );

    f.latch(OUT_B, b);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_B, b, 0)], "only 200 moved");
    assert_eq!(f.state(1), SUBMITTED, "output 100 is untouched");
    assert_eq!(f.state(2), SCANNING);
}

/// A buffer shown on both outputs is released when the last output stops
/// showing it, not when the first one does.
#[test]
fn shared_buffer_releases_when_no_output_shows_it() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    f.ready(3);
    let (_, a, _) = f.present(1, OUT_A);
    f.latch(OUT_A, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_A, a, 0)]);
    let (_, b, _) = f.present(1, OUT_B);
    f.latch(OUT_B, b);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_B, b, 0)]);
    assert_eq!(f.state(1), SCANNING);

    // Output 100 changes to buffer 2. The latch releases the old frame of
    // 100, but buffer 1 is still shown on 200, so it is not released.
    let (_, c, _) = f.present(2, OUT_A);
    f.latch(OUT_A, c);
    assert_eq!(
        f.drain(),
        [(EV_PRESENTED, OUT_A, c, 0)],
        "no Released while 200 shows buffer 1"
    );
    assert_eq!(f.state(1), SCANNING);

    // Output 200 changes to buffer 3. Only now does the last output let go
    // of buffer 1, and it is released exactly once.
    let (_, d, _) = f.present(3, OUT_B);
    f.latch(OUT_B, d);
    assert_eq!(
        f.drain(),
        [(EV_PRESENTED, OUT_B, d, 0), (EV_RELEASED, 0, 0, 1)]
    );
    assert_eq!(f.state(1), READY);
    assert_eq!(f.write(1), CE_OK);
    assert_eq!(f.state(1), WRITABLE);
}

/// With `replace_pending`, replacing a pending submission on one output is
/// a Dropped naming that output; the other output still holds the replaced
/// buffer, so it is not released, and the replaced submission can no longer
/// latch.
#[test]
fn replacing_a_pending_submission_drops_only_its_output() {
    let mut f = Fixture::new(true);
    f.ready(1);
    f.ready(2);
    let (_, a, _) = f.present(1, OUT_A);
    let (_, b, _) = f.present(1, OUT_B);
    let (status, c, _) = f.present(2, OUT_A);
    assert_eq!(status, CE_OK, "100 replaced its own pending submission");
    assert_eq!(
        f.ctx.commits,
        [(a, OUT_A), (b, OUT_B), (c, OUT_A)],
        "the replacement went to 100"
    );
    // Dropped names output 100. No Released for buffer 1 follows: output
    // 200 still has it pending.
    assert_eq!(f.drain(), [(EV_DROPPED, OUT_A, a, 0)]);
    assert_eq!(f.state(1), SUBMITTED, "still pending on output 200");

    // A latch the backend still reports for the dropped submission is a
    // fault, named by its output: nothing changes.
    f.latch(OUT_A, a);
    let (rc, _) = f.poll();
    assert_eq!(rc, CE_ERR_UNEXPECTED_LATCH);
    assert_eq!(f.state(1), SUBMITTED);
    assert_eq!(f.state(2), SUBMITTED);

    // The submission that survived on 200 latches as normal.
    f.latch(OUT_B, b);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_B, b, 0)]);
    assert_eq!(f.state(1), SCANNING, "now on screen on 200");
    assert_eq!(f.state(2), SUBMITTED);

    // 100's own new frame latches; buffer 1 stays on 200, unreleased.
    f.latch(OUT_A, c);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_A, c, 0)]);
    assert_eq!(f.state(1), SCANNING);
    assert_eq!(f.state(2), SCANNING);
}

/// Each pending submission times out with its own output and its own
/// identifier, once each.
#[test]
fn latch_timeouts_are_reported_per_output() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    f.ready(3);
    assert_eq!(f.set_latch_timeout(100), CE_OK);
    f.time(1000);
    let (_, a, _) = f.present(1, OUT_A);
    let (_, b, _) = f.present(2, OUT_B);
    f.time(1050);
    assert!(f.drain().is_empty(), "not overdue yet");
    f.time(1100);
    assert_eq!(
        f.drain(),
        [
            (EV_LATCH_TIMEOUT, OUT_A, a, 0),
            (EV_LATCH_TIMEOUT, OUT_B, b, 0),
        ],
        "each overdue submission reports its own output"
    );
    assert_eq!(f.state(1), SUBMITTED);
    assert_eq!(f.state(2), SUBMITTED);
    f.time(5000);
    assert!(f.drain().is_empty(), "each timeout is reported once");

    // A late latch on output 100 is still a latch; 200 stays pending, its
    // timeout already reported.
    f.latch(OUT_A, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_A, a, 0)]);
    assert_eq!(f.state(1), SCANNING);
    assert_eq!(f.state(2), SUBMITTED);
    assert_eq!(f.present(3, OUT_B).0, CE_ERR_BUSY, "200 is still blocked");
    f.time(6000);
    assert!(f.drain().is_empty(), "200 does not time out a second time");
    assert_eq!(f.present(3, OUT_A).0, CE_OK, "100 is free again");
}

/// A latch reported for a submission that is pending on a different output
/// is refused as a backend inconsistency, and it changes nothing on either
/// output.
#[test]
fn latch_reported_for_another_output_is_refused() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    let (_, a, _) = f.present(1, OUT_A);
    let (_, b, _) = f.present(2, OUT_B);

    // The backend names 200 for a submission pending on 100 (and 100 for
    // one pending on 200): each poll reports the fault.
    f.latch(OUT_B, a);
    assert_eq!(f.poll().0, CE_ERR_UNEXPECTED_LATCH);
    f.latch(OUT_A, b);
    assert_eq!(f.poll().0, CE_ERR_UNEXPECTED_LATCH);
    assert!(
        f.drain().is_empty(),
        "a refused latch reports no display event"
    );
    assert_eq!(f.state(1), SUBMITTED);
    assert_eq!(f.state(2), SUBMITTED);

    // Both outputs are as they were: the right latches still work.
    f.latch(OUT_A, a);
    f.latch(OUT_B, b);
    assert_eq!(
        f.drain(),
        [(EV_PRESENTED, OUT_A, a, 0), (EV_PRESENTED, OUT_B, b, 0)]
    );
    assert_eq!(f.state(1), SCANNING);
    assert_eq!(f.state(2), SCANNING);
}

/// A frame for an output the backend does not describe is refused before
/// anything reaches the backend: a status, not an event; the frame's buffer
/// is not taken; the submission identifier is left alone.
#[test]
fn frame_for_an_output_the_backend_does_not_describe_is_refused() {
    let mut f = Fixture::new(false);
    f.ready(1);
    let (status, submission, info) = f.present(1, 300);
    assert_eq!(status, CE_ERR_UNKNOWN_OUTPUT);
    assert_eq!(info.status, CE_ERR_UNKNOWN_OUTPUT);
    assert_eq!(submission, u64::MAX, "the identifier is left alone");
    assert!(
        f.ctx.commits.is_empty(),
        "the frame never reached the backend"
    );
    assert_eq!(f.state(1), READY, "the buffer is not in use");
    assert!(f.drain().is_empty());
    // The described outputs still work.
    let (status, _, _) = f.present(1, OUT_B);
    assert_eq!(status, CE_OK);
}

/// A device loss clears every output: the pending submission of each is
/// dropped with its output named, every buffer in use on any output is
/// released once, then the loss itself. Both outputs are usable again.
#[test]
fn device_loss_clears_every_output() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    f.ready(3);
    let (_, a, _) = f.present(1, OUT_A);
    f.latch(OUT_A, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_A, a, 0)]);
    let (_, b, _) = f.present(2, OUT_B);
    f.latch(OUT_B, b);
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT_B, b, 0)]);
    let (_, c, _) = f.present(3, OUT_A); // pending, never latched
    assert!(f.drain().is_empty());

    f.backend_lost();
    // Order as `Presentation::reset` emits it: the drop of output 100's
    // pending submission, then the buffers of 100 (pending, then on screen)
    // and 200 (on screen), then the loss itself.
    assert_eq!(
        f.drain(),
        [
            (EV_DROPPED, OUT_A, c, 0),
            (EV_RELEASED, 0, 0, 3),
            (EV_RELEASED, 0, 0, 1),
            (EV_RELEASED, 0, 0, 2),
            (EV_DEVICE_LOST, 0, 0, 0),
        ]
    );
    assert_eq!(f.state(1), READY);
    assert_eq!(f.state(2), READY);
    assert_eq!(f.state(3), READY);

    // Both outputs are usable again, and old identifiers are not reused.
    let (status, d, _) = f.present(1, OUT_B);
    assert_eq!(status, CE_OK);
    assert!(d > c);
    assert!(f.drain().is_empty());
}
