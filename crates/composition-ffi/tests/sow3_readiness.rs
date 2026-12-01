//! SoW §3.3 "input readiness synchronization" through the C ABI (host only).
//!
//! A C caller supplies readiness with `ce_finish_write_ready(engine, buffer,
//! token)` and signals it with `ce_readiness_signalled(engine, token)` or
//! `ce_readiness_failed(engine, token)` (include/composition_engine.h:372-431,
//! crates/composition-ffi/src/lib.rs:1105); a backend that waits itself
//! registers `ce_set_readiness_ops`. Read from source, not from a board.
//!
//! Asserted here: a buffer gated by a token does not latch before the signal
//! and latches after it (with and without backend hooks), and token 0, an
//! unknown buffer and an unknown token give the documented status. Broader
//! coverage is in readiness.rs; this file is the SoW §3.3 view of it.
//! Never milestone evidence. Fences are owned by plan #474.

//! it leaves a point open, only what is certain is asserted.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]
// Reason: the fixture is a trimmed copy of readiness.rs; some helpers go unused here.
#![allow(dead_code)]

use core::ffi::c_void;
use core::mem::size_of;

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

const TOKEN: u64 = 7;

/// Backend with readiness hooks: committed at once, but no latch (so no
/// Presented event) before the signal; latched after it.
#[test]
fn hooked_backend_does_not_latch_before_signal_and_latches_after() {
    let mut f = Fixture::new(true);
    assert_eq!(f.finish_ready(BUF_A, TOKEN), CE_OK);
    let (status, sub, _) = f.present(BUF_A);
    assert_eq!(status, CE_OK);
    f.ctx.vsync();
    assert!(f.drain().is_empty(), "no latch before the signal");
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, TOKEN));

    assert_eq!(f.signalled(TOKEN), 1);
    f.ctx.vsync();
    assert_eq!(f.drain(), [(EV_PRESENTED, OUT, sub, 0)]);
    assert_eq!(f.state(BUF_A), SCANNING);
}

/// Backend without hooks: the frame is refused (nothing committed, so
/// nothing latches) before the signal, and goes through and latches after.
#[test]
fn unhooked_backend_refuses_before_signal_and_latches_after() {
    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_A, TOKEN), CE_OK);
    let (status, _, info) = f.present(BUF_A);
    assert_eq!(status, CE_ERR_BUFFER_NOT_READY);
    assert_eq!(info.buffer, BUF_A);
    f.ctx.vsync();
    assert!(f.ctx.commits.is_empty());
    assert!(f.drain().is_empty());

    assert_eq!(f.signalled(TOKEN), 1);
    let sub = f.show(BUF_A);
    assert_eq!(f.ctx.commits, [sub]);
    assert_eq!(f.state(BUF_A), SCANNING);
}

/// Token 0 and unknown tokens/buffers give the documented statuses and
/// change nothing.
#[test]
fn invalid_and_unknown_tokens_give_documented_errors() {
    let mut f = Fixture::new(false);
    assert_eq!(f.finish_ready(BUF_A, 0), CE_ERR_INVALID_ARGUMENT);
    assert_eq!(f.state(BUF_A), WRITABLE);
    assert_eq!(f.signalled(0), CE_ERR_INVALID_ARGUMENT);
    assert_eq!(f.failed(0), CE_ERR_INVALID_ARGUMENT);
    assert_eq!(f.finish_ready(UNKNOWN, TOKEN), CE_ERR_UNKNOWN_BUFFER);

    assert_eq!(f.finish_ready(BUF_A, TOKEN), CE_OK);
    // An unknown nonzero token: 0 buffers, nothing changes.
    assert_eq!(f.signalled(TOKEN + 1), 0);
    assert_eq!(f.failed(TOKEN + 1), 0);
    assert_eq!(f.readiness(BUF_A), (CE_READINESS_PENDING, TOKEN));
    assert_eq!(f.present(BUF_A).0, CE_ERR_BUFFER_NOT_READY);
}
