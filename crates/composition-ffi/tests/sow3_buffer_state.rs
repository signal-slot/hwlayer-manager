//! Buffer state through the C ABI (SoW §1 Objective 4, §3.1 bullets 4-5):
//! two buffers driven through three frames with `ce_buffer_state` asserted at
//! every step. Host evidence only (scripted extern "C" backend).
//!
//! State codes of `ce_buffer_state`: 0 writable, 1 ready (complete, idle),
//! 2 submitted, 3 scanning, -1 unknown. The ABI has no code named "latched":
//! "scanning" is the state after the latch. No code distinguishes "latched"
//! from "scanning"; see the ignored test at the end (gap, owner decision).
//!
//! Observed behaviour recorded here: a released buffer returns to *ready*,
//! not *writable*; the caller needs `ce_begin_write` to get it back, and the
//! engine changes state only when `ce_poll_event` hands out the event.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]
// Reason: the C-layout fixture mirrors events.rs; not all of it is used here.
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

// ---- tests ---------------------------------------------------------------

const WRITABLE: i32 = 0;

impl Fixture {
    fn begin(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_begin_write(self.engine, id) }
    }
    fn finish(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_finish_write(self.engine, id) }
    }
}

/// Registered buffers start writable, finish_write makes them ready.
#[test]
fn write_cycle_before_any_present() {
    let mut f = Fixture::new(false);
    let info = BufferInfo {
        modifier: 0,
        width: 64,
        height: 64,
        format: XRGB8888,
    };
    // SAFETY: the engine is live and `info` is a valid local.
    let status = unsafe { ce_register_buffer(f.engine, 1, (&raw const info).cast()) };
    assert_eq!(status, CE_OK);
    assert_eq!(f.state(1), WRITABLE);
    assert_eq!(f.finish(1), CE_OK);
    assert_eq!(f.state(1), READY);
    assert_eq!(f.begin(1), CE_OK);
    assert_eq!(f.state(1), WRITABLE);
    assert_eq!(f.state(77), -1, "unregistered");
}

/// Two buffers, three frames, every state asserted; no overwrite of a buffer
/// that is submitted or scanning; the old buffer is writable again only
/// after its release event and a new begin_write.
#[test]
fn two_frames_two_buffers() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    assert_eq!((f.state(1), f.state(2)), (READY, READY));

    // Frame A shows buffer 1.
    let (status, a) = f.present(1);
    assert_eq!(status, CE_OK);
    assert_eq!((f.state(1), f.state(2)), (SUBMITTED, READY));
    assert_eq!(f.begin(1), CE_ERR_BUFFER_IN_USE, "submitted");
    assert_eq!(f.state(1), SUBMITTED, "a refusal changes nothing");

    // Latch: nothing is visible until the event is polled.
    f.backend(BACKEND_LATCHED, a);
    assert_eq!(f.state(1), SUBMITTED);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, a, 0)]);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, READY));
    assert_eq!(f.begin(1), CE_ERR_BUFFER_IN_USE, "scanning");
    assert_ne!(f.finish(1), CE_OK);
    assert_eq!(f.state(1), SCANNING);

    // Frame B shows buffer 2; a successful present alone does not free 1.
    let (status, b) = f.present(2);
    assert_eq!(status, CE_OK);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, SUBMITTED));
    assert_eq!(f.begin(1), CE_ERR_BUFFER_IN_USE);
    assert_eq!(f.begin(2), CE_ERR_BUFFER_IN_USE);
    assert!(f.drain().is_empty());

    // The backend latches B: still nothing until the events are polled.
    f.backend(BACKEND_LATCHED, b);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, SUBMITTED));
    assert_eq!(f.begin(1), CE_ERR_BUFFER_IN_USE, "no release yet");
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, b, 0), (EV_RELEASED, 0, 0, 1)]);
    // Released: ready, not writable, until begin_write.
    assert_eq!((f.state(1), f.state(2)), (READY, SCANNING));
    assert_eq!(f.begin(2), CE_ERR_BUFFER_IN_USE);
    assert_eq!(f.begin(1), CE_OK);
    assert_eq!(f.state(1), WRITABLE);
    assert_ne!(
        f.present(1).0,
        CE_OK,
        "a writable buffer is not presentable"
    );
    assert_eq!(f.state(1), WRITABLE);
    assert_eq!(f.finish(1), CE_OK);
    assert_eq!(f.state(1), READY);

    // Frame C shows buffer 1 again; buffer 2 is released after its latch.
    let (status, c) = f.present(1);
    assert_eq!(status, CE_OK);
    assert_eq!((f.state(1), f.state(2)), (SUBMITTED, SCANNING));
    assert_eq!(f.begin(2), CE_ERR_BUFFER_IN_USE);
    f.backend(BACKEND_LATCHED, c);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, c, 0), (EV_RELEASED, 0, 0, 2)]);
    assert_eq!((f.state(1), f.state(2)), (SCANNING, READY));
    assert_eq!(f.begin(2), CE_OK);
    assert_eq!(f.state(2), WRITABLE);
}

/// A refused present (backend busy) leaves the buffers where they were.
#[test]
fn refused_present_changes_no_state() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    let (_, _a) = f.present(1);
    assert_eq!(f.present(2).0, CE_ERR_BUSY);
    assert_eq!((f.state(1), f.state(2)), (SUBMITTED, READY));
}

/// Gap: the ABI has no distinct "latched" state code.
#[test]
#[ignore = "gap: ce_buffer_state has no latched state distinct from scanning (codes 0..3); owner decision"]
fn latched_state_is_distinct() {
    panic!("no distinct latched code in the ABI");
}
