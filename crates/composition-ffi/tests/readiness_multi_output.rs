//! Readiness tokens across several outputs through the C ABI: two outputs
//! of one engine, a buffer with a pending token on one and a plain buffer on
//! the other, driven by `ce_present`, `ce_readiness_signalled`,
//! `ce_readiness_failed`, `ce_set_readiness_timeout` and `ce_poll_event`.
//!
//! Host evidence only: a scripted C-style backend in this process. Nothing
//! here ran on a device, vkms or a display driver.
//!
//! What the ABI supports and these tests use: several outputs in one engine
//! (the backend lists them in `ce_capabilities`), one token per buffer,
//! tokens shared between buffers, and two kinds of backend. Without readiness
//! hooks a pending buffer is refused with `CE_ERR_BUFFER_NOT_READY` and never
//! reaches the backend. With `ce_set_readiness_ops` the backend waits itself:
//! a pending buffer is accepted, its token goes to the hook, and a failed
//! token drops the submission that holds it.
//!
//! Missing from the ABI: the readiness timeout is one value for the whole
//! engine (`ce_set_readiness_timeout` has no per-output form), so case (c) is
//! shown with a token only A uses, while B's buffer has no token.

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
const READY: i32 = 1;
const SUBMITTED: i32 = 2;
const SCANNING: i32 = 3;

/// Output ids: A and B.
const A: u32 = 0;
const B: u32 = 1;

const TOKEN_A: u64 = 100;

// ---- scripted backend ------------------------------------------------------

struct Ctx {
    events: Vec<BackendEvent>,
    /// (submission, output) per commit.
    commits: Vec<(u64, u32)>,
    /// Tokens handed to the readiness hook: (buffer, token).
    set: Vec<(u32, u64)>,
    cleared: Vec<u32>,
    failed: Vec<u64>,
}

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `out` is the engine's description area, valid for writes.
    let out = unsafe { &mut *out };
    // Two outputs with one plane each: plane 10 on A, plane 11 on B.
    out.output_count = 2;
    out.plane_count = 2;
    for (index, id) in [A, B].into_iter().enumerate() {
        out.outputs[index] = OutputCaps {
            id,
            width: 1920,
            height: 1080,
            refresh_mhz: 60_000,
        };
        // SAFETY: every field of `PlaneCaps` is a plain integer.
        let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
        plane.id = 10 + index as u32;
        plane.outputs = 1 << index;
        plane.format_count = 1;
        plane.formats[0] = Format {
            modifier: 0,
            format: XRGB8888,
        };
        plane.blend_modes = 1;
        plane.transforms = 1;
        out.planes[index] = plane;
    }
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
    // SAFETY: `ctx` is the `Ctx` given to init; `frame` is valid for the call.
    let (ctx, output) = unsafe { (&mut *ctx.cast::<Ctx>(), (*frame).output) };
    ctx.commits.push((submission, output));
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
    unsafe { &mut *ctx.cast::<Ctx>() }.set.push((buffer, token));
    CE_OK
}

unsafe extern "C" fn be_clear_readiness(ctx: *mut c_void, buffer: u32) {
    // SAFETY: `ctx` is the `Ctx` given to init.
    unsafe { &mut *ctx.cast::<Ctx>() }.cleared.push(buffer);
}

unsafe extern "C" fn be_readiness_failed(ctx: *mut c_void, token: u64) {
    // SAFETY: `ctx` is the `Ctx` given to init.
    unsafe { &mut *ctx.cast::<Ctx>() }.failed.push(token);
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
    /// With `waiting`, the backend registers the readiness hooks and so
    /// waits for tokens itself.
    fn new(waiting: bool) -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
            events: Vec::new(),
            commits: Vec::new(),
            set: Vec::new(),
            cleared: Vec::new(),
            failed: Vec::new(),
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
        if waiting {
            // SAFETY: the engine is live; the table is valid and its
            // functions accept `ctx`.
            let status = unsafe {
                ce_set_readiness_ops(
                    engine,
                    (&READINESS_OPS as *const ReadinessOps).cast(),
                    size_of::<ReadinessOps>(),
                )
            };
            assert_eq!(status, CE_OK);
        }
        Fixture {
            _storage: storage,
            ctx,
            engine,
        }
    }

    /// A registered 64x64 buffer, finished with `token` (0: complete).
    fn buffer(&mut self, id: u32, token: u64) {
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
            if token == 0 {
                assert_eq!(ce_finish_write(self.engine, id), CE_OK);
            } else {
                assert_eq!(ce_finish_write_ready(self.engine, id, token), CE_OK);
            }
        }
    }

    /// The distinct (buffer, token) pairs given to the hook. The engine
    /// gives a token at the check and again at the commit, so the raw list
    /// repeats each pair.
    fn given(&self) -> Vec<(u32, u64)> {
        let mut pairs = self.ctx.set.clone();
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }

    fn state(&self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, id) }
    }

    /// (`CE_READINESS_*`, token) of a buffer.
    fn readiness(&self, id: u32) -> (i32, u64) {
        let mut token = 0;
        // SAFETY: the engine is live; `token` is a valid local.
        let state = unsafe { ce_buffer_readiness(self.engine, id, &mut token) };
        (state, token)
    }

    fn signalled(&mut self, token: u64) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_readiness_signalled(self.engine, token) }
    }

    fn failed(&mut self, token: u64) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_readiness_failed(self.engine, token) }
    }

    fn time(&mut self, now: u64) {
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_advance_time(self.engine, now) }, CE_OK);
    }

    /// Shows `buffer` full-size at the top left of `output`; returns the
    /// status and the submission identifier.
    fn present(&mut self, output: u32, buffer: u32) -> (i32, u64) {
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

    /// The backend reports a latch on `output` for `submission`.
    fn latch(&mut self, output: u32, submission: u64) {
        self.ctx.events.push(BackendEvent {
            submission,
            output,
            kind: BACKEND_LATCHED,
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

/// (a) and (b), backend without hooks: B shows while A is refused; after A's
/// token signals, A shows too and B is unaffected.
#[test]
fn pending_on_a_is_refused_b_presents_then_a_follows() {
    let mut f = Fixture::new(false);
    f.buffer(1, TOKEN_A);
    f.buffer(2, 0);
    assert_eq!(f.readiness(1), (CE_READINESS_PENDING, TOKEN_A));
    assert_eq!(f.readiness(2).0, CE_READINESS_NONE);

    assert_eq!(f.present(A, 1).0, CE_ERR_BUFFER_NOT_READY);
    let (status, sub_b) = f.present(B, 2);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [(sub_b, B)], "A never reached the backend");
    assert!(f.ctx.set.is_empty(), "no hooks, no tokens given");
    assert_eq!(f.state(1), READY, "A's buffer is not shown");
    assert_eq!(f.state(2), SUBMITTED);

    f.latch(B, sub_b);
    assert_eq!(f.drain(), [(EV_PRESENTED, B, sub_b, 0)]);

    // (b) The token of A signals: one buffer was pending on it.
    assert_eq!(f.signalled(TOKEN_A), 1);
    assert_eq!(f.readiness(1).0, CE_READINESS_NONE);
    assert_eq!(f.state(2), SCANNING, "B is unaffected");
    let (status, sub_a) = f.present(A, 1);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [(sub_b, B), (sub_a, A)]);
    f.latch(A, sub_a);
    assert_eq!(f.drain(), [(EV_PRESENTED, A, sub_a, 0)]);
    assert_eq!(f.state(2), SCANNING);
    assert_eq!(f.signalled(TOKEN_A), 0, "a second signal changes nothing");
}

/// (c), backend without hooks: the failed token of A leaves A refused until
/// the buffer is written again; B's frames, events and results do not change.
#[test]
fn failure_on_a_is_a_refusal_on_a_only() {
    let mut f = Fixture::new(false);
    f.buffer(1, TOKEN_A);
    f.buffer(2, 0);
    f.buffer(3, 0);
    let (_, sub_b) = f.present(B, 2);
    f.latch(B, sub_b);
    assert_eq!(f.drain(), [(EV_PRESENTED, B, sub_b, 0)]);

    assert_eq!(f.failed(TOKEN_A), 1);
    assert_eq!(f.readiness(1), (CE_READINESS_FAILED, TOKEN_A));
    assert_eq!(f.present(A, 1).0, CE_ERR_BUFFER_NOT_READY);
    assert!(f.drain().is_empty(), "a refusal is a status, not an event");
    // A late signal after the failure changes nothing.
    assert_eq!(f.signalled(TOKEN_A), 0);
    assert_eq!(f.readiness(1).0, CE_READINESS_FAILED);
    assert_eq!(f.present(A, 1).0, CE_ERR_BUFFER_NOT_READY);

    // B still presents and latches as before, and its old buffer is released.
    assert_eq!(f.state(2), SCANNING);
    let (status, sub_b2) = f.present(B, 3);
    assert_eq!(status, CE_OK);
    f.latch(B, sub_b2);
    assert_eq!(
        f.drain(),
        [(EV_PRESENTED, B, sub_b2, 0), (EV_RELEASED, 0, 0, 2)]
    );
}

/// (c), the timeout: A's token does not signal within the readiness timeout;
/// B's buffer has no token and is untouched.
#[test]
fn timeout_on_a_is_a_refusal_on_a_only() {
    let mut f = Fixture::new(false);
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_set_readiness_timeout(f.engine, 100) }, CE_OK);
    f.time(1000);
    f.buffer(1, TOKEN_A);
    f.buffer(2, 0);
    let (status, sub_b) = f.present(B, 2);
    assert_eq!(status, CE_OK);
    f.time(1099);
    assert_eq!(f.readiness(1).0, CE_READINESS_PENDING);
    f.time(1100);
    assert_eq!(f.readiness(1), (CE_READINESS_TIMED_OUT, TOKEN_A));
    assert_eq!(f.readiness(2).0, CE_READINESS_NONE);
    assert_eq!(f.present(A, 1).0, CE_ERR_BUFFER_NOT_READY);
    assert!(f.drain().is_empty());
    assert_eq!(f.signalled(TOKEN_A), 0, "a late signal changes nothing");
    assert_eq!(f.readiness(1).0, CE_READINESS_TIMED_OUT);

    f.latch(B, sub_b);
    assert_eq!(f.drain(), [(EV_PRESENTED, B, sub_b, 0)]);
    assert_eq!(f.state(2), SCANNING);
}

/// (a) and (c), backend that waits: A's pending buffer is accepted and the
/// token goes to the hook; a failure drops A's submission and releases its
/// buffer, while B's submission is unaffected.
#[test]
fn waiting_backend_failure_drops_a_only() {
    let mut f = Fixture::new(true);
    f.buffer(1, TOKEN_A);
    f.buffer(2, 0);
    let (status, sub_a) = f.present(A, 1);
    assert_eq!(status, CE_OK, "a waiting backend accepts a pending buffer");
    let (status, sub_b) = f.present(B, 2);
    assert_eq!(status, CE_OK);
    assert_eq!(f.given(), [(1, TOKEN_A)], "only A's buffer has a token");
    assert_eq!(f.ctx.commits, [(sub_a, A), (sub_b, B)]);

    assert_eq!(f.failed(TOKEN_A), 1);
    assert_eq!(f.ctx.failed, [TOKEN_A], "the backend is told once");
    assert_eq!(f.readiness(1), (CE_READINESS_FAILED, TOKEN_A));
    assert_eq!(
        f.drain(),
        [(EV_DROPPED, A, sub_a, 0), (EV_RELEASED, 0, 0, 1)]
    );
    assert_eq!(f.state(2), SUBMITTED, "B's submission is still pending");

    f.latch(B, sub_b);
    assert_eq!(f.drain(), [(EV_PRESENTED, B, sub_b, 0)]);
    assert_eq!(f.present(A, 1).0, CE_ERR_BUFFER_NOT_READY);
}

/// (b), backend that waits: signalling A's token clears the hook for A's
/// buffer only; both submissions then latch normally.
#[test]
fn waiting_backend_signal_on_a_leaves_b_alone() {
    const TOKEN_B: u64 = 200;
    let mut f = Fixture::new(true);
    f.buffer(1, TOKEN_A);
    f.buffer(2, TOKEN_B);
    let (_, sub_a) = f.present(A, 1);
    let (_, sub_b) = f.present(B, 2);
    assert_eq!(f.given(), [(1, TOKEN_A), (2, TOKEN_B)]);

    assert_eq!(f.signalled(TOKEN_A), 1);
    assert_eq!(f.ctx.cleared, [1]);
    assert_eq!(f.readiness(1).0, CE_READINESS_NONE);
    assert_eq!(f.readiness(2), (CE_READINESS_PENDING, TOKEN_B));
    assert!(f.drain().is_empty());

    f.latch(A, sub_a);
    f.latch(B, sub_b);
    assert_eq!(
        f.drain(),
        [(EV_PRESENTED, A, sub_a, 0), (EV_PRESENTED, B, sub_b, 0)]
    );
}

/// (d) One token shared by buffers on both outputs, backend without hooks:
/// both are refused; one signal releases both.
#[test]
fn shared_token_signal_releases_both_outputs() {
    let mut f = Fixture::new(false);
    f.buffer(1, TOKEN_A);
    f.buffer(2, TOKEN_A);
    assert_eq!(f.present(A, 1).0, CE_ERR_BUFFER_NOT_READY);
    assert_eq!(f.present(B, 2).0, CE_ERR_BUFFER_NOT_READY);
    assert!(f.ctx.commits.is_empty());

    assert_eq!(f.signalled(TOKEN_A), 2, "both buffers were pending on it");
    assert_eq!(f.readiness(1).0, CE_READINESS_NONE);
    assert_eq!(f.readiness(2).0, CE_READINESS_NONE);
    let (status_a, sub_a) = f.present(A, 1);
    let (status_b, sub_b) = f.present(B, 2);
    assert_eq!((status_a, status_b), (CE_OK, CE_OK));
    f.latch(A, sub_a);
    f.latch(B, sub_b);
    assert_eq!(
        f.drain(),
        [(EV_PRESENTED, A, sub_a, 0), (EV_PRESENTED, B, sub_b, 0)]
    );
}

/// (d) The shared token fails, backend that waits: both outputs'
/// submissions are dropped, each reported on its own output.
#[test]
fn shared_token_failure_drops_both_outputs() {
    let mut f = Fixture::new(true);
    f.buffer(1, TOKEN_A);
    f.buffer(2, TOKEN_A);
    let (_, sub_a) = f.present(A, 1);
    let (_, sub_b) = f.present(B, 2);
    assert_eq!(f.failed(TOKEN_A), 2);
    assert_eq!(f.ctx.failed, [TOKEN_A]);
    let events = f.drain();
    assert_eq!(events.len(), 4, "{events:?}");
    for expected in [
        (EV_DROPPED, A, sub_a, 0),
        (EV_DROPPED, B, sub_b, 0),
        (EV_RELEASED, 0, 0, 1),
        (EV_RELEASED, 0, 0, 2),
    ] {
        assert!(events.contains(&expected), "{expected:?} in {events:?}");
    }
    assert_eq!(f.readiness(1).0, CE_READINESS_FAILED);
    assert_eq!(f.readiness(2).0, CE_READINESS_FAILED);
}
