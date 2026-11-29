//! Readiness tokens through the C ABI, called from Rust: `ce_finish_write_ready`,
//! `ce_buffer_readiness`, `ce_readiness_signalled`, `ce_readiness_failed`,
//! `ce_set_readiness_timeout` and `ce_set_readiness_ops`, as declared in
//! `include/composition_engine.h`.
//!
//! Two kinds of C backend are modelled: one without readiness hooks (the
//! engine refuses a frame with a pending buffer) and one that registers
//! `ce_readiness_ops` and waits for the token itself (the engine commits and
//! the backend holds the latch back). Host only: nothing here talks to a
//! device or says how a real driver treats a fence.
//!
//! The backend is a table of `extern "C"` functions over a scripted context,
//! as in `events.rs`. The assertions record what the header documents; where
//! it leaves a point open, only what is certain is asserted.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{null, null_mut};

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
#[derive(Clone, Copy)]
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

/// Mirror of `ce_readiness_ops`.
#[repr(C)]
#[derive(Clone, Copy)]
struct ReadinessOps {
    set_readiness: Option<unsafe extern "C" fn(*mut c_void, u32, u64) -> i32>,
    clear_readiness: Option<unsafe extern "C" fn(*mut c_void, u32)>,
    readiness_failed: Option<unsafe extern "C" fn(*mut c_void, u64)>,
}

// ---- header constants ------------------------------------------------------

const XRGB8888: u32 = 0x3432_5258; // 'X' 'R' '2' '4'
const EV_PRESENTED: u8 = 0;
const EV_DROPPED: u8 = 1;
const EV_RELEASED: u8 = 2;
const BACKEND_LATCHED: u8 = 0;
const WRITABLE: i32 = 0;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;
const SCANNING: i32 = 3;

const OUT: u32 = 0;
const BUF_A: u32 = 1;
const BUF_B: u32 = 2;
const UNKNOWN: u32 = 99;

// ---- scripted backend ------------------------------------------------------

/// A display controller model with shadow registers: commit writes them, a
/// vertical blank latches them unless the shown buffer waits for a token.
#[derive(Default)]
struct Ctx {
    commits: Vec<u64>,
    events: Vec<BackendEvent>,
    /// The commit not yet latched, and the buffer it shows.
    pending: Option<(u64, u32)>,
    /// (buffer, token) the backend waits for, from `set_readiness`.
    tokens: Vec<(u32, u64)>,
    set_calls: Vec<(u32, u64)>,
    clear_calls: Vec<u32>,
    failed_calls: Vec<u64>,
    /// `set_readiness` refuses this token with CE_ERR_BACKEND_REJECTED.
    refuse_token: u64,
}

impl Ctx {
    /// A vertical blank: the pending commit latches unless it waits.
    fn vsync(&mut self) {
        if let Some((submission, buffer)) = self.pending {
            if self.tokens.iter().all(|&(b, _)| b != buffer) {
                self.pending = None;
                self.events.push(BackendEvent {
                    submission,
                    output: OUT,
                    kind: BACKEND_LATCHED,
                });
            }
        }
    }
}

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `out` is the engine's description area, valid for writes.
    let out = unsafe { &mut *out };
    out.output_count = 1;
    out.outputs[0] = OutputCaps {
        id: OUT,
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
    out.replace_pending = 0;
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
    // SAFETY: `ctx` is the `Ctx` given to init; `frame` and its layers are
    // valid for the call. Every frame in this file has exactly one layer.
    let (ctx, buffer) = unsafe { (&mut *ctx.cast::<Ctx>(), (*(*frame).layers).buffer) };
    ctx.commits.push(submission);
    ctx.pending = Some((submission, buffer));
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

unsafe extern "C" fn be_set_readiness(ctx: *mut c_void, buffer: u32, token: u64) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to init.
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    ctx.set_calls.push((buffer, token));
    if token == ctx.refuse_token {
        return CE_ERR_BACKEND_REJECTED;
    }
    ctx.tokens.retain(|&(b, _)| b != buffer);
    ctx.tokens.push((buffer, token));
    CE_OK
}

unsafe extern "C" fn be_clear_readiness(ctx: *mut c_void, buffer: u32) {
    // SAFETY: `ctx` is the `Ctx` given to init.
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    ctx.clear_calls.push(buffer);
    ctx.tokens.retain(|&(b, _)| b != buffer);
}

unsafe extern "C" fn be_readiness_failed(ctx: *mut c_void, token: u64) {
    // SAFETY: `ctx` is the `Ctx` given to init.
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    ctx.failed_calls.push(token);
    // Header: forget the token and never report a latch for a commit that
    // waits on it.
    if let Some((_, buffer)) = ctx.pending {
        if ctx.tokens.contains(&(buffer, token)) {
            ctx.pending = None;
        }
    }
    ctx.tokens.retain(|&(_, t)| t != token);
}

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

const READINESS_OPS: ReadinessOps = ReadinessOps {
    set_readiness: Some(be_set_readiness),
    clear_readiness: Some(be_clear_readiness),
    readiness_failed: Some(be_readiness_failed),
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
    /// An engine over the scripted backend, with the readiness hooks
    /// registered when `waits` is set, and buffers A and B registered and
    /// writable.
    fn new(waits: bool) -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::<Ctx>::default();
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
        let mut f = Fixture {
            _storage: storage,
            ctx,
            engine,
        };
        if waits {
            assert_eq!(f.set_ops(&READINESS_OPS), CE_OK);
        }
        f.register(BUF_A);
        f.register(BUF_B);
        f
    }

    /// `ce_set_readiness_ops` with the size of the mirror.
    fn set_ops(&mut self, ops: &ReadinessOps) -> i32 {
        // SAFETY: the engine is live; `ops` is a valid table whose functions
        // accept the fixture's `ctx`.
        unsafe {
            ce_set_readiness_ops(
                self.engine,
                (ops as *const ReadinessOps).cast(),
                size_of::<ReadinessOps>(),
            )
        }
    }

    fn register(&mut self, id: u32) {
        let info = BufferInfo {
            modifier: 0,
            width: 64,
            height: 64,
            format: XRGB8888,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        let status = unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) };
        assert_eq!(status, CE_OK);
        assert_eq!(self.state(id), WRITABLE);
    }

    fn finish(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_finish_write(self.engine, id) }
    }

    fn finish_ready(&mut self, id: u32, token: u64) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_finish_write_ready(self.engine, id, token) }
    }

    fn begin(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_begin_write(self.engine, id) }
    }

    fn state(&self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, id) }
    }

    /// `ce_buffer_readiness`: (value, token written). The token is poisoned
    /// first, so a call that leaves it alone shows.
    fn readiness(&self, id: u32) -> (i32, u64) {
        let mut token = 0xDEAD_BEEF;
        // SAFETY: the engine is live; `token` is a valid local.
        let value = unsafe { ce_buffer_readiness(self.engine, id, &mut token) };
        (value, token)
    }

    fn signalled(&mut self, token: u64) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_readiness_signalled(self.engine, token) }
    }

    fn failed(&mut self, token: u64) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_readiness_failed(self.engine, token) }
    }

    fn timeout(&mut self, ticks: u64) {
        // SAFETY: the engine is live.
        assert_eq!(
            unsafe { ce_set_readiness_timeout(self.engine, ticks) },
            CE_OK
        );
    }

    fn time(&mut self, now: u64) {
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_advance_time(self.engine, now) }, CE_OK);
    }

    /// Shows `buffer` full-size at the top left; returns the status, the
    /// submission identifier and the error details.
    fn present(&mut self, buffer: u32) -> (i32, u64, ErrorInfo) {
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
            output: OUT,
        };
        let mut submission = u64::MAX;
        let mut info = ErrorInfo {
            status: 0x7EAD,
            layer: 0xDEAD,
            reasons: 0xDEAD,
            buffer: 0xDEAD,
            platform: 0x7EAD,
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

    /// Present `buffer`, vsync, and check the frame was presented.
    fn show(&mut self, buffer: u32) -> u64 {
        let (status, sub, _) = self.present(buffer);
        assert_eq!(status, CE_OK);
        self.ctx.vsync();
        let events = self.drain();
        assert_eq!(events.first(), Some(&(EV_PRESENTED, OUT, sub, 0)));
        sub
    }
}

// ---- backend without readiness hooks ---------------------------------------

/// A pending buffer reads as CE_BUFFER_READY but CE_READINESS_PENDING, and
/// ce_present refuses it with CE_ERR_BUFFER_NOT_READY naming the buffer.
/// Nothing reaches the backend and nothing is reported as an event.
#[test]
fn pending_refuses_present() {
    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_A, 7), CE_OK);
    assert_eq!(f.state(BUF_A), READY);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, 7));

    let (status, _, info) = f.present(BUF_A);
    assert_eq!(status, CE_ERR_BUFFER_NOT_READY);
    assert_eq!(info.status, CE_ERR_BUFFER_NOT_READY);
    assert_eq!(info.buffer, BUF_A);
    assert!(f.ctx.commits.is_empty());
    assert!(f.drain().is_empty(), "a refusal is a status, not an event");
    assert_eq!(f.state(BUF_A), READY, "the refusal changes nothing");
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, 7));
}

/// An unrelated token changes nothing; the right one makes the buffer ready
/// and the frame goes through to Presented. A second signal counts 0.
#[test]
fn signalled_allows_present() {
    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_A, 7), CE_OK);
    assert_eq!(f.signalled(8), 0);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, 7));
    assert_eq!(f.signalled(7), 1);
    let (value, _) = f.readiness(BUF_A);
    assert_eq!(value, CE_READINESS_NONE);
    assert_eq!(f.signalled(7), 0, "already signalled: nothing changes");

    let (status, sub, _) = f.present(BUF_A);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [sub]);
    assert_eq!(f.state(BUF_A), SUBMITTED);
    f.ctx.vsync();
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT, sub, 0)]);
    assert_eq!(f.state(BUF_A), SCANNING);
}

/// Several buffers may share one token: one signal makes all of them ready
/// and its count says how many there were.
#[test]
fn shared_token_counts_every_buffer() {
    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_A, 5), CE_OK);
    assert_eq!(f.finish_ready(BUF_B, 5), CE_OK);
    assert_eq!(f.signalled(5), 2);
    assert_eq!(f.readiness(BUF_A).0, CE_READINESS_NONE);
    assert_eq!(f.readiness(BUF_B).0, CE_READINESS_NONE);

    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_A, 5), CE_OK);
    assert_eq!(f.finish_ready(BUF_B, 5), CE_OK);
    assert_eq!(f.failed(5), 2);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_FAILED, 5));
    assert_eq!(f.readiness(BUF_B), (CE_READINESS_FAILED, 5));
}

/// A failed token: the buffer is refused until written again, a second
/// failure and a late signal count 0 and change nothing, and since nothing
/// was submitted nothing is dropped.
#[test]
fn failed_refuses_until_rewritten() {
    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_B, 9), CE_OK);
    assert_eq!(f.failed(9), 1);
    assert_eq!(f.readiness(BUF_B), (CE_READINESS_FAILED, 9));
    assert_eq!(f.failed(9), 0);
    assert_eq!(
        f.signalled(9),
        0,
        "a signal after a failure changes nothing"
    );
    assert_eq!(f.readiness(BUF_B), (CE_READINESS_FAILED, 9));

    let (status, _, info) = f.present(BUF_B);
    assert_eq!(status, CE_ERR_BUFFER_NOT_READY);
    assert_eq!(info.buffer, BUF_B);
    assert!(f.ctx.commits.is_empty());
    assert!(
        f.drain().is_empty(),
        "nothing was submitted, nothing dropped"
    );

    // Written again: the failure is gone and the old calls work.
    assert_eq!(f.begin(BUF_B), CE_OK);
    assert_eq!(f.readiness(BUF_B).0, CE_READINESS_NONE);
    assert_eq!(f.finish(BUF_B), CE_OK);
    f.show(BUF_B);
}

/// The readiness timeout counts from the time the buffer was finished; at
/// the limit the buffer is CE_READINESS_TIMED_OUT and refused, a late signal
/// changes nothing, and nothing was submitted so nothing is dropped.
#[test]
fn timeout_refuses_without_hooks() {
    let mut f = Fixture::new(false);
    f.timeout(50);
    f.time(100);
    assert_eq!(f.finish_ready(BUF_A, 10), CE_OK);
    f.time(149);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, 10));
    f.time(150);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_TIMED_OUT, 10));
    assert_eq!(f.signalled(10), 0);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_TIMED_OUT, 10));
    assert_eq!(f.present(BUF_A).0, CE_ERR_BUFFER_NOT_READY);
    assert!(f.ctx.commits.is_empty());
    assert!(f.drain().is_empty());
}

/// The default timeout, 0, waits forever; setting 0 again turns a timeout
/// off.
#[test]
fn zero_timeout_waits_forever() {
    let mut f = Fixture::new(false);
    f.time(10);
    assert_eq!(f.finish_ready(BUF_A, 3), CE_OK);
    f.time(u64::MAX / 2);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, 3));

    let mut f = Fixture::new(false);
    f.timeout(5);
    f.timeout(0);
    f.time(10);
    assert_eq!(f.finish_ready(BUF_A, 3), CE_OK);
    f.time(1_000_000);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, 3));
}

/// Writing a pending buffer again ends the pending state.
#[test]
fn rewrite_clears_a_pending_token() {
    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_A, 4), CE_OK);
    assert_eq!(f.begin(BUF_A), CE_OK);
    assert_eq!(f.state(BUF_A), WRITABLE);
    assert_eq!(f.readiness(BUF_A).0, CE_READINESS_NONE);
    assert_eq!(f.signalled(4), 0, "the token no longer names a buffer");
}

// ---- backend with readiness hooks ------------------------------------------

/// With hooks the frame is committed; the backend gets the token and holds
/// the latch. The signal clears the backend's token and the next vsync
/// latches: Presented, then Released for what was on screen.
#[test]
fn waiting_backend_gets_the_token_and_latches_after_signal() {
    let mut f = Fixture::new(true);
    assert_eq!(f.finish(BUF_B), CE_OK);
    f.show(BUF_B);
    assert!(f.ctx.set_calls.is_empty(), "no token, no set_readiness");

    assert_eq!(f.finish_ready(BUF_A, 11), CE_OK);
    let (status, second, _) = f.present(BUF_A);
    assert_eq!(status, CE_OK);
    assert!(!f.ctx.set_calls.is_empty());
    assert!(f.ctx.set_calls.iter().all(|&c| c == (BUF_A, 11)));
    assert_eq!(f.state(BUF_A), SUBMITTED);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, 11));
    f.ctx.vsync();
    assert!(f.drain().is_empty(), "the backend waits: no latch");

    assert_eq!(f.signalled(11), 1);
    assert_eq!(f.ctx.clear_calls, [BUF_A]);
    f.ctx.vsync();
    assert_eq!(
        f.drain(),
        [(EV_PRESENTED, OUT, second, 0), (EV_RELEASED, OUT, 0, BUF_B)]
    );
    assert_eq!(f.state(BUF_A), SCANNING);
    assert_eq!(f.readiness(BUF_A).0, CE_READINESS_NONE);
}

/// Failure with a waiting backend: readiness_failed is called, the held
/// submission is reported Dropped and its buffer Released; what was on
/// screen stays, and the failed buffer is refused afterwards.
#[test]
fn waiting_backend_failure_is_an_observable_drop() {
    let mut f = Fixture::new(true);
    assert_eq!(f.finish(BUF_A), CE_OK);
    f.show(BUF_A);

    assert_eq!(f.finish_ready(BUF_B, 12), CE_OK);
    let (status, third, _) = f.present(BUF_B);
    assert_eq!(status, CE_OK);
    assert_eq!(f.failed(12), 1);
    assert_eq!(f.ctx.failed_calls, [12]);
    assert_eq!(
        f.drain(),
        [(EV_DROPPED, OUT, third, 0), (EV_RELEASED, OUT, 0, BUF_B)]
    );
    f.ctx.vsync();
    assert!(f.drain().is_empty(), "a dropped submission never latches");
    assert_eq!(f.state(BUF_A), SCANNING, "what was on screen stays");
    assert_eq!(f.readiness(BUF_B), (CE_READINESS_FAILED, 12));

    let (status, _, info) = f.present(BUF_B);
    assert_eq!(status, CE_ERR_BUFFER_NOT_READY, "refused even with hooks");
    assert_eq!(info.buffer, BUF_B);
}

/// Timeout with a waiting backend: at the limit the backend is told the
/// token failed and the held submission is reported Dropped.
#[test]
fn waiting_backend_timeout_is_an_observable_drop() {
    let mut f = Fixture::new(true);
    assert_eq!(f.finish(BUF_A), CE_OK);
    f.show(BUF_A);

    f.timeout(30);
    f.time(1000);
    assert_eq!(f.finish_ready(BUF_B, 13), CE_OK);
    let (status, fourth, _) = f.present(BUF_B);
    assert_eq!(status, CE_OK);
    f.ctx.vsync();
    f.time(1029);
    assert!(f.drain().is_empty(), "not yet");
    assert!(f.ctx.failed_calls.is_empty());
    f.time(1030);
    assert_eq!(f.ctx.failed_calls, [13]);
    assert_eq!(
        f.drain(),
        [(EV_DROPPED, OUT, fourth, 0), (EV_RELEASED, OUT, 0, BUF_B)]
    );
    assert_eq!(f.readiness(BUF_B), (CE_READINESS_TIMED_OUT, 13));
    assert_eq!(f.state(BUF_A), SCANNING);
}

/// A token the backend refuses fails ce_present with the backend's code;
/// nothing is committed and the buffer stays pending.
#[test]
fn waiting_backend_refusal_fails_present() {
    let mut f = Fixture::new(true);
    f.ctx.refuse_token = 14;
    assert_eq!(f.finish_ready(BUF_B, 14), CE_OK);
    let (status, _, info) = f.present(BUF_B);
    assert_eq!(status, CE_ERR_BACKEND_REJECTED);
    assert_eq!(info.status, CE_ERR_BACKEND_REJECTED);
    assert!(f.ctx.commits.is_empty());
    assert_eq!(f.state(BUF_B), READY);
    assert_eq!(f.readiness(BUF_B), (CE_READINESS_PENDING, 14));
    assert!(f.drain().is_empty());

    // Rewriting the buffer clears the token on the backend too.
    let clears = f.ctx.clear_calls.len();
    assert_eq!(f.begin(BUF_B), CE_OK);
    assert_eq!(f.ctx.clear_calls.len(), clears + 1);
    assert_eq!(f.ctx.clear_calls.last(), Some(&BUF_B));
    assert_eq!(f.readiness(BUF_B).0, CE_READINESS_NONE);
}

/// Removing the hooks with a null `ops` brings back the refusal of a
/// pending buffer.
#[test]
fn removing_hooks_restores_the_refusal() {
    let mut f = Fixture::new(true);
    // SAFETY: the engine is live; a null `ops` removes the hooks.
    assert_eq!(unsafe { ce_set_readiness_ops(f.engine, null(), 0) }, CE_OK);
    assert_eq!(f.finish_ready(BUF_A, 15), CE_OK);
    assert_eq!(f.present(BUF_A).0, CE_ERR_BUFFER_NOT_READY);
    assert!(f.ctx.set_calls.is_empty());
    assert!(f.ctx.commits.is_empty());
}

/// Only set_readiness is required: a table without the optional hooks is
/// accepted and the engine still commits and waits.
#[test]
fn optional_hooks_may_be_null() {
    let mut f = Fixture::new(false);
    let ops = ReadinessOps {
        set_readiness: Some(be_set_readiness),
        clear_readiness: None,
        readiness_failed: None,
    };
    assert_eq!(f.set_ops(&ops), CE_OK);
    assert_eq!(f.finish(BUF_A), CE_OK);
    f.show(BUF_A);

    assert_eq!(f.finish_ready(BUF_B, 16), CE_OK);
    let (status, sub, _) = f.present(BUF_B);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.set_calls.last(), Some(&(BUF_B, 16)));
    // Failure without a readiness_failed hook is still reported as a drop.
    assert_eq!(f.failed(16), 1);
    assert_eq!(
        f.drain(),
        [(EV_DROPPED, OUT, sub, 0), (EV_RELEASED, OUT, 0, BUF_B)]
    );
    assert!(f.ctx.clear_calls.is_empty() && f.ctx.failed_calls.is_empty());
}

// ---- null and invalid arguments --------------------------------------------

/// Every readiness function with a null engine or token 0 returns the code
/// the header documents, and changes nothing.
#[test]
fn null_and_invalid_arguments() {
    let mut f = Fixture::new(false);
    let mut token = 0xDEAD_BEEF_u64;
    // SAFETY: null engines are allowed and refused; the live engine and the
    // local `token` are valid.
    unsafe {
        assert_eq!(
            ce_finish_write_ready(null_mut(), BUF_A, 7),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(ce_buffer_readiness(null(), BUF_A, &mut token), -1);
        assert_eq!(ce_buffer_readiness(null(), BUF_A, null_mut()), -1);
        assert_eq!(
            ce_readiness_signalled(null_mut(), 7),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(ce_readiness_failed(null_mut(), 7), CE_ERR_INVALID_ARGUMENT);
        assert_eq!(
            ce_set_readiness_timeout(null_mut(), 5),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_set_readiness_ops(
                null_mut(),
                (&READINESS_OPS as *const ReadinessOps).cast(),
                size_of::<ReadinessOps>()
            ),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_set_readiness_ops(null_mut(), null(), 0),
            CE_ERR_INVALID_ARGUMENT
        );
    }
    assert_eq!(token, 0xDEAD_BEEF, "a refused call writes no token");

    // Token 0 is refused everywhere, and the buffer stays writable.
    assert_eq!(f.finish_ready(BUF_A, 0), CE_ERR_INVALID_ARGUMENT);
    assert_eq!(f.state(BUF_A), WRITABLE);
    assert_eq!(f.signalled(0), CE_ERR_INVALID_ARGUMENT);
    assert_eq!(f.failed(0), CE_ERR_INVALID_ARGUMENT);

    // An unknown buffer.
    assert_eq!(f.finish_ready(UNKNOWN, 7), CE_ERR_UNKNOWN_BUFFER);
    assert_eq!(f.readiness(UNKNOWN), (-1, 0xDEAD_BEEF));

    // A null token pointer is allowed.
    assert_eq!(f.finish_ready(BUF_A, 7), CE_OK);
    // SAFETY: the engine is live; a null `token` is allowed.
    let value = unsafe { ce_buffer_readiness(f.engine, BUF_A, null_mut()) };
    assert_eq!(value, CE_READINESS_PENDING);

    // CE_READINESS_NONE writes no token.
    assert_eq!(f.finish(BUF_B), CE_OK);
    assert_eq!(f.readiness(BUF_B), (CE_READINESS_NONE, 0xDEAD_BEEF));
}

/// `ce_set_readiness_ops` checks the size before it reads the table, and
/// refuses a table without set_readiness; a refusal leaves the previous
/// registration (here: none) in place.
#[test]
fn set_readiness_ops_validates_the_table() {
    let mut f = Fixture::new(false);
    let ops = (&READINESS_OPS as *const ReadinessOps).cast::<ce_readiness_ops>();
    let size = size_of::<ReadinessOps>();
    // SAFETY: the engine is live; `ops` is a valid table; with a wrong size
    // the library must not read it.
    unsafe {
        assert_eq!(size, size_of::<ce_readiness_ops>(), "mirror matches");
        assert_eq!(
            ce_set_readiness_ops(f.engine, ops, size - 1),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_set_readiness_ops(f.engine, ops, size + 8),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_set_readiness_ops(f.engine, ops, 0),
            CE_ERR_INVALID_ARGUMENT
        );
    }
    let no_set = ReadinessOps {
        set_readiness: None,
        clear_readiness: Some(be_clear_readiness),
        readiness_failed: Some(be_readiness_failed),
    };
    assert_eq!(f.set_ops(&no_set), CE_ERR_INVALID_ARGUMENT);

    // None of the refusals registered hooks: a pending buffer is refused.
    assert_eq!(f.finish_ready(BUF_A, 7), CE_OK);
    assert_eq!(f.present(BUF_A).0, CE_ERR_BUFFER_NOT_READY);

    // A null `ops` with any size is a removal and is accepted.
    // SAFETY: the engine is live; a null `ops` is never read.
    assert_eq!(
        unsafe { ce_set_readiness_ops(f.engine, null(), 123) },
        CE_OK
    );

    // A refusal also keeps registered hooks in place.
    assert_eq!(f.set_ops(&READINESS_OPS), CE_OK);
    assert_eq!(f.set_ops(&no_set), CE_ERR_INVALID_ARGUMENT);
    let (status, _, _) = f.present(BUF_A);
    assert_eq!(status, CE_OK, "the hooks registered before stay");
    assert_eq!(f.ctx.set_calls.last(), Some(&(BUF_A, 7)));
}

// ---- callers that use no tokens --------------------------------------------

/// The same sequence of old calls gives the same statuses, states and
/// events with or without hooks registered, every buffer reads
/// CE_READINESS_NONE, and no hook is ever called.
#[test]
fn callers_without_tokens_see_no_change() {
    /// Buffer states seen, events seen, and the backend's record.
    type Run = (Vec<i32>, Vec<(u8, u32, u64, u32)>, Box<Ctx>);

    fn run(waits: bool) -> Run {
        let mut f = Fixture::new(waits);
        let mut states = Vec::new();
        let mut events = Vec::new();
        assert_eq!(f.finish(BUF_A), CE_OK);
        assert_eq!(f.readiness(BUF_A), (CE_READINESS_NONE, 0xDEAD_BEEF));
        let (status, a, _) = f.present(BUF_A);
        assert_eq!(status, CE_OK);
        states.push(f.state(BUF_A));
        f.ctx.vsync();
        events.extend(f.drain());
        states.push(f.state(BUF_A));

        assert_eq!(f.finish(BUF_B), CE_OK);
        let (status, b, _) = f.present(BUF_B);
        assert_eq!(status, CE_OK);
        assert_ne!(a, b);
        f.ctx.vsync();
        events.extend(f.drain());
        states.push(f.state(BUF_A));
        states.push(f.state(BUF_B));

        // Rewriting and re-showing A still works the old way.
        assert_eq!(f.begin(BUF_A), CE_OK);
        assert_eq!(f.finish(BUF_A), CE_OK);
        f.show(BUF_A);
        assert_eq!(f.readiness(BUF_A).0, CE_READINESS_NONE);
        assert_eq!(f.readiness(BUF_B).0, CE_READINESS_NONE);
        (states, events, f.ctx)
    }

    let (plain_states, plain_events, plain_ctx) = run(false);
    let (hook_states, hook_events, hook_ctx) = run(true);
    assert_eq!(plain_states, [SUBMITTED, SCANNING, READY, SCANNING]);
    assert_eq!(plain_states, hook_states);
    assert_eq!(plain_events, hook_events);
    assert_eq!(plain_events.len(), 3, "{plain_events:?}");
    assert_eq!(plain_events[2], (EV_RELEASED, OUT, 0, BUF_A));
    assert_eq!(plain_ctx.commits.len(), hook_ctx.commits.len());
    for ctx in [&plain_ctx, &hook_ctx] {
        assert!(ctx.set_calls.is_empty());
        assert!(ctx.clear_calls.is_empty());
        assert!(ctx.failed_calls.is_empty());
    }
}
