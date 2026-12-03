//! Latch timeout through the C ABI (SoW §3.3, timeout/cancellation):
//! `ce_set_latch_timeout`, `ce_advance_time`, `ce_present`, `ce_poll_event`
//! and `ce_buffer_state`, with a backend that never reports a latch.
//!
//! Documented behaviour (header, `ce_set_latch_timeout`): the timeout is in
//! caller ticks, 0 turns it off, one CE_EVENT_LATCH_TIMEOUT is reported per
//! submission, the submission stays pending and its buffers stay in use.
//! The engine reports once a submission has waited AT LEAST the timeout, so
//! time == submission time + timeout fires and one tick less does not.
//! Time going backwards is forbidden by the header ("must not go backwards");
//! the code does not reject it (CE_OK), counts the elapsed time as zero and
//! reports nothing. That is asserted as current behaviour only.
//!
//! Readiness timeout: `ce_set_readiness_timeout` with `ce_finish_write_ready`
//! and `ce_buffer_readiness` (header: CE_READINESS_TIMED_OUT, 0 waits forever).
//!
//! Gap (owner decision on ABI shape, recorded as an ignored test below):
//! * cancellation: neither the header nor the ABI can cancel a pending
//!   submission.
//!
//! The backend and fixture are copied from events.rs: a table of
//! `extern "C"` functions over a scripted context, as a C program would
//! write it.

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
const EV_LATCH_TIMEOUT: u8 = 5;
const BACKEND_LATCHED: u8 = 0;
const READY: i32 = 1;
const CE_READINESS_PENDING: i32 = 1;
const CE_READINESS_TIMED_OUT: i32 = 3;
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

// ---- tests ---------------------------------------------------------------

fn set_timeout(f: &Fixture, ticks: u64) {
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_set_latch_timeout(f.engine, ticks) }, CE_OK);
}

/// No latch from the backend: the timeout event arrives once, carries the
/// submission, and the buffer stays Submitted.
#[test]
fn timeout_past_the_limit_is_reported_in_order() {
    let mut f = Fixture::new(false);
    f.ready(1);
    set_timeout(&f, 100);
    f.time(1000);
    let (status, a) = f.present(1);
    assert_eq!(status, CE_OK);
    f.time(1101);
    assert_eq!(f.drain(), [(EV_LATCH_TIMEOUT, 0, a, 0)]);
    assert_eq!(f.state(1), SUBMITTED, "buffer stays in use");
    f.time(9000);
    assert!(f.drain().is_empty(), "reported once");
    // A late latch still completes the submission after the timeout.
    f.backend(BACKEND_LATCHED, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, a, 0)]);
    assert_eq!(f.state(1), SCANNING);
}

/// One tick before the timeout nothing fires; at exactly submission time plus
/// timeout it does ("waited at least the timeout").
#[test]
fn timeout_boundary() {
    let mut f = Fixture::new(false);
    f.ready(1);
    set_timeout(&f, 100);
    f.time(1000);
    let (_, a) = f.present(1);
    f.time(1099);
    assert!(f.drain().is_empty(), "one tick early");
    f.time(1100);
    assert_eq!(f.drain(), [(EV_LATCH_TIMEOUT, 0, a, 0)]);
}

/// A latch that arrives before the timeout means no timeout event.
#[test]
fn latch_in_time_means_no_timeout() {
    let mut f = Fixture::new(false);
    f.ready(1);
    set_timeout(&f, 100);
    f.time(1000);
    let (_, a) = f.present(1);
    f.backend(BACKEND_LATCHED, a);
    f.time(1050);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, a, 0)]);
    f.time(5000);
    assert!(f.drain().is_empty());
}

/// Zero disables the timeout; so does setting it to 0 after a nonzero value.
#[test]
fn disabled_timeout_reports_nothing() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.time(1000);
    let (_, a) = f.present(1);
    f.time(1_000_000);
    assert!(f.drain().is_empty(), "never enabled");

    set_timeout(&f, 100);
    set_timeout(&f, 0);
    f.time(2_000_000);
    assert!(f.drain().is_empty(), "enabled then disabled");
    assert_eq!(f.state(1), SUBMITTED);
    f.backend(BACKEND_LATCHED, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, a, 0)]);
}

/// Time going backwards is against the header. Current behaviour: accepted,
/// no event, and the timeout is still measured from the submission time.
#[test]
fn time_going_backwards_current_behaviour() {
    let mut f = Fixture::new(false);
    f.ready(1);
    set_timeout(&f, 100);
    f.time(1000);
    let (_, a) = f.present(1);
    f.time(500); // backwards: CE_OK (asserted by `time`), nothing reported
    assert!(f.drain().is_empty());
    f.time(1099);
    assert!(f.drain().is_empty());
    f.time(1100);
    assert_eq!(f.drain(), [(EV_LATCH_TIMEOUT, 0, a, 0)]);
}

/// A null engine is rejected, not a crash.
#[test]
fn null_engine_is_invalid_argument() {
    // SAFETY: null is the documented invalid-argument case.
    unsafe {
        assert_eq!(
            ce_set_latch_timeout(core::ptr::null_mut(), 1),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_advance_time(core::ptr::null_mut(), 1),
            CE_ERR_INVALID_ARGUMENT
        );
    }
}

/// `ce_set_readiness_timeout` (header: a token still pending this many ticks
/// after the buffer was finished counts as failed, CE_READINESS_TIMED_OUT;
/// 0 waits forever). No readiness hooks: the buffer is refused, nothing was
/// submitted so no event is reported, and a late signal changes nothing.
#[test]
fn readiness_timeout_through_the_abi() {
    const TOKEN: u64 = 10;
    let mut f = Fixture::new(false);
    let e = f.engine;
    // SAFETY (all calls below): the engine is live; `token_out` is a valid local.
    unsafe {
        assert_eq!(ce_set_readiness_timeout(e, 50), CE_OK);
        f.time(100);
        let info = BufferInfo {
            modifier: 0,
            width: 64,
            height: 64,
            format: XRGB8888,
        };
        assert_eq!(ce_register_buffer(e, 1, (&raw const info).cast()), CE_OK);
        assert_eq!(ce_finish_write_ready(e, 1, TOKEN), CE_OK);
        let mut token_out = 0u64;
        f.time(149);
        assert_eq!(
            ce_buffer_readiness(e, 1, &mut token_out),
            CE_READINESS_PENDING
        );
        f.time(150); // finished at 100, timeout 50: exactly at the limit
        token_out = 0;
        assert_eq!(
            ce_buffer_readiness(e, 1, &mut token_out),
            CE_READINESS_TIMED_OUT
        );
        assert_eq!(token_out, TOKEN);
        assert_eq!(
            ce_readiness_signalled(e, TOKEN),
            0,
            "late signal: no change"
        );
        assert_eq!(
            ce_buffer_readiness(e, 1, core::ptr::null_mut()),
            CE_READINESS_TIMED_OUT
        );
    }
    assert_eq!(f.present(1).0, CE_ERR_BUFFER_NOT_READY);
    assert!(f.ctx.commits.is_empty());
    assert!(
        f.drain().is_empty(),
        "nothing was submitted, nothing dropped"
    );

    // 0 waits forever, also after a nonzero value; a null engine is refused.
    let mut g = Fixture::new(false);
    // SAFETY: the engine is live; null is the documented invalid case.
    unsafe {
        assert_eq!(ce_set_readiness_timeout(g.engine, 5), CE_OK);
        assert_eq!(ce_set_readiness_timeout(g.engine, 0), CE_OK);
        g.time(10);
        assert_eq!(ce_finish_write_ready(g.engine, 1, 3), CE_ERR_UNKNOWN_BUFFER);
        let info = BufferInfo {
            modifier: 0,
            width: 64,
            height: 64,
            format: XRGB8888,
        };
        assert_eq!(
            ce_register_buffer(g.engine, 1, (&raw const info).cast()),
            CE_OK
        );
        assert_eq!(ce_finish_write_ready(g.engine, 1, 3), CE_OK);
        g.time(1_000_000);
        assert_eq!(
            ce_buffer_readiness(g.engine, 1, core::ptr::null_mut()),
            CE_READINESS_PENDING
        );
        assert_eq!(
            ce_set_readiness_timeout(core::ptr::null_mut(), 1),
            CE_ERR_INVALID_ARGUMENT
        );
    }
}

#[test]
#[ignore = "gap: the C ABI has no cancellation of a pending submission; owner decision on ABI shape"]
fn cancellation_through_the_abi() {
    unimplemented!("no ce_* entry point to cancel a submission");
}
