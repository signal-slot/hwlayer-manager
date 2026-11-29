//! Engine lifecycle through the C ABI: init, use, "deinit", init again on the
//! same storage, two engines side by side, and many init loops.
//!
//! The header says "There is nothing to destroy": the C API has no deinit
//! call. "Deinit" in these tests therefore means the caller stops using the
//! engine; re-init means calling `ce_engine_init` again on the same storage.
//! There is also no call that reads the engine's counters, so state is
//! observed through `ce_buffer_state`, the submission identifiers, the events
//! and the backend's own call counts. The assertions record current
//! behaviour.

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
const BACKEND_LATCHED: u8 = 0;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;
const SCANNING: i32 = 3;
const UNREGISTERED: i32 = -1;

// ---- scripted backend ------------------------------------------------------

struct Ctx {
    cap_calls: u32,
    events: Vec<BackendEvent>,
    commits: Vec<u64>,
}

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is the engine's
    // description area, valid for writes.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    ctx.cap_calls += 1;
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

fn new_storage() -> Box<Storage> {
    Box::new(Storage([0; CE_ENGINE_SIZE]))
}

/// One engine living in storage the test owns. Several sessions may use the
/// same storage one after another; the storage must outlive each of them.
struct Session {
    // Boxed: the engine keeps a pointer to it.
    ctx: Box<Ctx>,
    engine: *mut ce_engine,
}

impl Session {
    fn init(storage: &mut Storage) -> Self {
        let mut ctx = Box::new(Ctx {
            cap_calls: 0,
            events: Vec::new(),
            commits: Vec::new(),
        });
        // SAFETY: the storage is large and aligned enough and outlives the
        // session; `OPS` is a valid table whose functions accept `ctx`, which
        // is boxed and lives as long as the session.
        let engine = unsafe {
            ce_engine_init(
                storage.0.as_mut_ptr().cast(),
                CE_ENGINE_SIZE,
                (&OPS as *const Ops).cast(),
                (&raw mut *ctx).cast(),
            )
        };
        assert!(!engine.is_null());
        Session { ctx, engine }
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

    /// Shows `buffer` full-size at the top left of output 0.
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

    fn latch(&mut self, submission: u64) {
        self.ctx.events.push(BackendEvent {
            submission,
            output: 0,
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

    /// One full cycle on a fresh engine: register, present, commit, latch,
    /// Presented. Returns the submission identifier.
    fn cycle(&mut self, buffer: u32) -> u64 {
        assert_eq!(self.state(buffer), UNREGISTERED, "no buffer carried over");
        assert_eq!(self.ctx.cap_calls, 1, "capabilities read once at init");
        assert!(self.drain().is_empty(), "no event carried over");
        self.ready(buffer);
        let (status, sub) = self.present(buffer);
        assert_eq!(status, CE_OK);
        assert_eq!(self.ctx.commits, [sub]);
        assert_eq!(self.state(buffer), SUBMITTED);
        assert!(self.drain().is_empty(), "no latch yet, no event");
        self.latch(sub);
        assert_eq!(self.drain(), [(EV_PRESENTED, 0, sub, 0)]);
        assert_eq!(self.state(buffer), SCANNING);
        assert!(self.drain().is_empty());
        sub
    }
}

// ---- tests ---------------------------------------------------------------

/// (1) init, one submit and present cycle. There is no deinit call: the
/// session just ends.
#[test]
fn init_use_deinit() {
    let mut storage = new_storage();
    let mut s = Session::init(&mut storage);
    s.cycle(1);
}

/// (2) init, use, abandon with work in flight, init again on the same
/// storage: the new engine starts clean and a full cycle works. The first
/// submission id repeats, which is current behaviour.
#[test]
fn reinit_on_same_storage() {
    let mut storage = new_storage();
    let first = {
        let mut s = Session::init(&mut storage);
        let first = s.cycle(1);
        // Leave a second buffer submitted and not latched at "deinit".
        s.ready(2);
        let (status, _) = s.present(2);
        assert_eq!(status, CE_OK);
        first
    };
    let mut s = Session::init(&mut storage);
    assert_eq!(s.state(2), UNREGISTERED, "old buffer is gone");
    assert_eq!(s.cycle(1), first);
}

/// (3) two engines in two storages, used alternately, then ended in reverse
/// order. They share nothing: a latch for one is not seen by the other.
#[test]
fn two_engines_alternate() {
    let mut storage_a = new_storage();
    let mut storage_b = new_storage();
    let mut a = Session::init(&mut storage_a);
    let mut b = Session::init(&mut storage_b);
    a.ready(1);
    b.ready(1);
    let (status, sa) = a.present(1);
    assert_eq!(status, CE_OK);
    let (status, sb) = b.present(1);
    assert_eq!(status, CE_OK);
    assert_eq!(a.state(1), SUBMITTED);
    assert_eq!(b.state(1), SUBMITTED);

    a.latch(sa);
    assert_eq!(a.drain(), [(EV_PRESENTED, 0, sa, 0)]);
    assert!(b.drain().is_empty(), "b saw nothing of a's latch");
    assert_eq!(b.state(1), SUBMITTED);
    b.latch(sb);
    assert_eq!(b.drain(), [(EV_PRESENTED, 0, sb, 0)]);
    assert_eq!(a.ctx.commits, [sa]);
    assert_eq!(b.ctx.commits, [sb]);
    assert_eq!((a.ctx.cap_calls, b.ctx.cap_calls), (1, 1));

    // Reverse order: b first, then a. Dropping the sessions frees only the
    // test's own contexts; the storages go last.
    drop(b);
    drop(a);
}

/// (4) 100 init loops on one storage. Every round starts clean and shows the
/// same observable results as the first. Odd rounds leave a submission
/// pending at the end.
#[test]
fn hundred_init_loops() {
    let mut storage = new_storage();
    let mut expected = None;
    for round in 0..100 {
        let mut s = Session::init(&mut storage);
        let sub = s.cycle(1);
        assert_eq!(*expected.get_or_insert(sub), sub, "round {round}");
        if round % 2 == 1 {
            s.ready(2);
            let (status, _) = s.present(2);
            assert_eq!(status, CE_OK, "round {round}");
        }
    }
}
