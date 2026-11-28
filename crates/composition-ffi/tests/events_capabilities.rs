//! `CE_EVENT_CAPABILITIES_CHANGED` through the C ABI: when a backend event of
//! kind `CE_BACKEND_CAPABILITIES_CHANGED` becomes an engine event, what the
//! event carries, and what the engine plans against afterwards.
//!
//! The C API has no call that returns the engine's current capabilities
//! (`ce_capabilities` is only an input of `ce_advise` and the backend's
//! output), so "a capability query after the event returns the new values" is
//! tested through its effects: the backend's `capabilities` callback is
//! called again, and `ce_present` behaves according to the new values
//! (`replace_pending`, the output size).
//!
//! The backend is a table of `extern "C"` functions over a scripted context,
//! as a C program would write it. The assertions record what the code does
//! now; where the header leaves a point open, a comment says so.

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
const EV_DROPPED: u8 = 1;
const EV_RELEASED: u8 = 2;
const EV_CAPABILITIES_CHANGED: u8 = 4;
const BACKEND_LATCHED: u8 = 0;
const BACKEND_CAPABILITIES_CHANGED: u8 = 2;
const READY: i32 = 1;
const SCANNING: i32 = 3;

// ---- scripted backend ------------------------------------------------------

struct Ctx {
    replace_pending: bool,
    /// Output identifier reported by the next `capabilities` call.
    output_id: u32,
    /// How often the engine has called `capabilities`.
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
        id: ctx.output_id,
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
            output_id: 0,
            cap_calls: 0,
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

    /// Shows `buffer` full-size at the top left of output 0; returns the
    /// status and the submission identifier.
    fn present(&mut self, buffer: u32) -> (i32, u64) {
        self.present_on(buffer, 0)
    }

    fn present_on(&mut self, buffer: u32, output: u32) -> (i32, u64) {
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

/// The engine asks for the capabilities once at init and reports nothing.
/// (The exact count is current behaviour.)
#[test]
fn init_reads_capabilities_without_an_event() {
    let mut f = Fixture::new(false);
    assert_eq!(f.ctx.cap_calls, 1);
    assert!(f.drain().is_empty());
    assert_eq!(f.ctx.cap_calls, 1, "polling does not re-read them");
}

/// The backend event becomes one engine event of kind 4 with every other
/// field zero, and the capabilities are read again, once.
#[test]
fn change_is_reported_and_capabilities_reread() {
    let mut f = Fixture::new(false);
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    assert_eq!(f.ctx.cap_calls, 1, "nothing happens until the engine polls");
    assert_eq!(f.drain(), [(EV_CAPABILITIES_CHANGED, 0, 0, 0)]);
    assert_eq!(f.ctx.cap_calls, 2);
    assert!(f.drain().is_empty(), "reported once");
    assert_eq!(f.ctx.cap_calls, 2);
}

/// The output and submission fields of the backend event are ignored: the
/// engine event carries none.
#[test]
fn backend_event_fields_are_not_carried() {
    let mut f = Fixture::new(false);
    f.ctx.events.push(BackendEvent {
        submission: 77,
        output: 5,
        kind: BACKEND_CAPABILITIES_CHANGED,
    });
    assert_eq!(f.drain(), [(EV_CAPABILITIES_CHANGED, 0, 0, 0)]);
}

/// After the event the engine plans against the new values: a backend that
/// could not replace a pending commit now can.
#[test]
fn replace_pending_follows_the_new_capabilities() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ready(2);
    let (_, a) = f.present(1);
    assert_eq!(f.present(2).0, CE_ERR_BUSY);

    f.ctx.replace_pending = true;
    // Still the old values until the event is taken: no event, no re-read.
    assert_eq!(f.present(2).0, CE_ERR_BUSY);
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    assert_eq!(f.drain(), [(EV_CAPABILITIES_CHANGED, 0, 0, 0)]);
    let (status, b) = f.present(2);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [a, b]);
    // The replaced one is reported like any replacement.
    assert_eq!(f.drain(), [(EV_DROPPED, 0, a, 0), (EV_RELEASED, 0, 0, 1)]);
}

/// The reverse: a backend that lost the ability is believed.
#[test]
fn replace_pending_can_be_withdrawn() {
    let mut f = Fixture::new(true);
    f.ready(1);
    f.ready(2);
    f.ctx.replace_pending = false;
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    assert_eq!(f.drain().len(), 1);
    f.present(1);
    assert_eq!(f.present(2).0, CE_ERR_BUSY);
}

/// The output set changes (output 0 is gone, 7 appears): a frame for output 0
/// that was fine before is refused with a status (not an event), and nothing
/// reaches commit; a frame for 7 is accepted.
#[test]
fn removed_output_refuses_the_old_frame() {
    let mut f = Fixture::new(false);
    f.ready(1);
    f.ctx.output_id = 7;
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    assert_eq!(f.drain(), [(EV_CAPABILITIES_CHANGED, 0, 0, 0)]);
    let (status, _) = f.present(1);
    assert_eq!(status, CE_ERR_UNKNOWN_OUTPUT);
    assert!(f.ctx.commits.is_empty());
    assert!(f.drain().is_empty());
    assert_eq!(f.state(1), READY);
    let (status, sub) = f.present_on(1, 7);
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, [sub]);
}

/// A pending submission survives the event and still latches normally; the
/// order of the backend queue is kept.
#[test]
fn pending_submission_survives_the_change() {
    let mut f = Fixture::new(false);
    f.ready(1);
    let (_, a) = f.present(1);
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    f.backend(BACKEND_LATCHED, a);
    assert_eq!(
        f.drain(),
        [(EV_CAPABILITIES_CHANGED, 0, 0, 0), (EV_PRESENTED, 0, a, 0)]
    );
    assert_eq!(f.state(1), SCANNING);
}

/// Two changes are two events and two re-reads; an unknown backend kind
/// between them is skipped silently.
#[test]
fn repeated_changes_and_unknown_kinds() {
    let mut f = Fixture::new(false);
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    f.backend(0x7F, 0);
    f.backend(BACKEND_CAPABILITIES_CHANGED, 0);
    assert_eq!(
        f.drain(),
        [
            (EV_CAPABILITIES_CHANGED, 0, 0, 0),
            (EV_CAPABILITIES_CHANGED, 0, 0, 0)
        ]
    );
    assert_eq!(f.ctx.cap_calls, 3);
}

/// A latch alone does not re-read the capabilities.
#[test]
fn a_latch_does_not_reread_capabilities() {
    let mut f = Fixture::new(false);
    f.ready(1);
    let (_, a) = f.present(1);
    f.backend(BACKEND_LATCHED, a);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, a, 0)]);
    assert_eq!(f.ctx.cap_calls, 1);
}
