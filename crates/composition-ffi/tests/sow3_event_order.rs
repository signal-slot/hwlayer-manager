//! Event ordering as a C caller sees it through `ce_poll_event` (SoW §3.3,
//! event ordering): over successive frames on one output, each buffer is
//! reported presented (latched) before it is released, frames are reported in
//! commit order, no event is lost or duplicated, and an empty queue answers 0.
//!
//! Only one output is used. The order between outputs is not specified by the
//! code; that is an owner decision recorded by
//! `composition-fake/tests/sow3_event_order.rs` and not asserted here.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`.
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
const EV_RELEASED: u8 = 2;
const BACKEND_LATCHED: u8 = 0;
const READY: i32 = 1;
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

/// Six frames on one output, three buffers in rotation. Every frame is
/// presented and latched; the log is checked as a whole.
#[test]
fn successive_frames_report_in_commit_order_without_loss() {
    const FRAMES: usize = 6;
    let mut f = Fixture::new(false);
    for id in 1..=3 {
        f.ready(id);
    }
    let mut subs = Vec::new();
    let mut bufs = Vec::new();
    let mut log = Vec::new();
    for i in 0..FRAMES {
        let buffer = (i % 3) as u32 + 1;
        // A buffer is reusable only once released: it is READY again here.
        assert_eq!(f.state(buffer), READY, "frame {i}: buffer is idle");
        let (status, sub) = f.present(buffer);
        assert_eq!(status, CE_OK);
        subs.push(sub);
        bufs.push(buffer);
        f.backend(BACKEND_LATCHED, sub);
        let events = f.drain();
        // The new frame is reported first; the previous buffer follows it.
        let mut want = vec![(EV_PRESENTED, 0, sub, 0)];
        if i > 0 {
            want.push((EV_RELEASED, 0, 0, bufs[i - 1]));
        }
        assert_eq!(events, want, "frame {i}");
        log.extend(events);
        assert!(f.drain().is_empty(), "frame {i}: nothing left over");
    }

    // Frames are reported in the order they were committed.
    assert_eq!(f.ctx.commits, subs);
    let presented: Vec<u64> = log
        .iter()
        .filter(|e| e.0 == EV_PRESENTED)
        .map(|e| e.2)
        .collect();
    assert_eq!(presented, subs, "presented in commit order, none lost");
    let mut unique = subs.clone();
    unique.dedup();
    assert_eq!(unique.len(), FRAMES, "submissions are distinct");

    // Each released buffer was presented earlier in the log, exactly once,
    // and the last buffer is still on screen.
    let released: Vec<u32> = log
        .iter()
        .filter(|e| e.0 == EV_RELEASED)
        .map(|e| e.3)
        .collect();
    assert_eq!(
        released,
        bufs[..FRAMES - 1],
        "one release per replaced frame"
    );
    for (n, event) in log.iter().enumerate() {
        if event.0 == EV_RELEASED {
            let buffer = event.3;
            let latched_at = log.iter().position(|e| {
                e.0 == EV_PRESENTED
                    && subs.iter().position(|s| *s == e.2).map(|k| bufs[k]) == Some(buffer)
            });
            assert!(
                latched_at.is_some_and(|at| at < n),
                "buffer {buffer} released before it was latched"
            );
        }
    }
    assert_eq!(f.state(bufs[FRAMES - 1]), SCANNING);
}

/// An empty queue returns 0 each time, however often it is polled, and leaves
/// the event untouched.
#[test]
fn empty_queue_reports_no_event() {
    let mut f = Fixture::new(false);
    let mut event = Event {
        submission: 0xDEAD,
        output: 0xDEAD,
        buffer: 0xDEAD,
        kind: 0xDE,
    };
    for _ in 0..3 {
        // SAFETY: the engine is live; `event` is a valid local.
        let rc = unsafe { ce_poll_event(f.engine, (&raw mut event).cast()) };
        assert_eq!(rc, 0);
    }
    assert_eq!(event.kind, 0xDE, "no event written");

    // Also empty again after everything was consumed.
    f.ready(1);
    let (_, sub) = f.present(1);
    f.backend(BACKEND_LATCHED, sub);
    assert_eq!(f.drain().len(), 1);
    // SAFETY: as above.
    assert_eq!(
        unsafe { ce_poll_event(f.engine, (&raw mut event).cast()) },
        0
    );
}
