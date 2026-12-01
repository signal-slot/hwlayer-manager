//! SoW §7 bullet 4 through the C ABI: dropped or overwritten pending frames
//! are observable, with an exact tally. Calls are the `extern "C"` functions
//! the static library exports (scripted backend, host only; no C compiler).
//!
//! Already pinned by `sow7_c_events.rs` and so skipped here: a single
//! replaced pending frame yields one Dropped event; replacing with the same
//! buffer drops without release; a busy commit refuses instead of dropping.
//! This file adds the multi-frame views: a chain of N overtaken submissions,
//! the exact-once release of their buffers, and a seeded tally.
//!
//! Behaviour recorded as found: with `replace_pending` each new present
//! drops the previous pending submission at once (Dropped, then Released of
//! its buffer); the latch of the newest gives Presented.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]
// Reason: the C-layout fixture is copied whole; not all of it is used here.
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

    /// One `ce_poll_event`: (kind, output, submission, buffer), or `None`.
    fn poll(&mut self) -> Option<(u8, u32, u64, u32)> {
        let mut event = Event {
            submission: 0xDEAD,
            output: 0xDEAD,
            buffer: 0xDEAD,
            kind: 0xDE,
        };
        // SAFETY: the engine is live; `event` is a valid local.
        let rc = unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) };
        (rc == 1).then_some((event.kind, event.output, event.submission, event.buffer))
    }

    fn begin(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_begin_write(self.engine, id) }
    }
}

const N: u32 = 5;

fn drain(f: &mut Fixture) -> Vec<(u8, u32, u64, u32)> {
    let mut out = Vec::new();
    while let Some(e) = f.poll() {
        out.push(e);
    }
    out
}

/// (a) N submissions with the latch held back, then one latch: each
/// overtaken submission is Dropped, the newest is Presented, and
/// submitted = presented + dropped.
#[test]
fn overtaken_submissions_are_dropped_and_newest_presented() {
    let mut f = Fixture::new(true);
    let mut subs = Vec::new();
    for id in 1..=N {
        f.ready(id);
        let (status, s) = f.present(id);
        assert_eq!(status, CE_OK);
        subs.push(s);
    }
    f.backend(BACKEND_LATCHED, *subs.last().unwrap());
    let events = drain(&mut f);
    let dropped: Vec<u64> = events
        .iter()
        .filter(|e| e.0 == EV_DROPPED)
        .map(|e| e.2)
        .collect();
    let presented: Vec<u64> = events
        .iter()
        .filter(|e| e.0 == EV_PRESENTED)
        .map(|e| e.2)
        .collect();
    assert_eq!(dropped, subs[..subs.len() - 1].to_vec(), "{events:?}");
    assert_eq!(presented, vec![subs[subs.len() - 1]]);
    assert_eq!(subs.len(), presented.len() + dropped.len());
    assert_eq!(f.state(N), SCANNING);
}

/// (b) The buffers of the dropped submissions are Released exactly once; the
/// newest, now scanning, is not released.
#[test]
fn dropped_buffers_are_released_exactly_once() {
    let mut f = Fixture::new(true);
    let mut last = 0;
    for id in 1..=N {
        f.ready(id);
        last = f.present(id).1;
    }
    f.backend(BACKEND_LATCHED, last);
    let events = drain(&mut f);
    for id in 1..N {
        let n = events
            .iter()
            .filter(|e| e.0 == EV_RELEASED && e.3 == id)
            .count();
        assert_eq!(n, 1, "buffer {id}: {events:?}");
        assert_eq!(f.state(id), READY);
    }
    assert!(!events.iter().any(|e| e.0 == EV_RELEASED && e.3 == N));
    assert_eq!(f.state(N), SCANNING);
    assert!(drain(&mut f).is_empty(), "no late duplicate events");
}

/// (c) A seeded loop of submissions and latches keeps the tally exact:
/// submitted = presented + dropped + (1 while a frame is pending).
#[test]
fn seeded_tally_stays_exact() {
    for seed in 1..=8u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let mut f = Fixture::new(true);
        for id in 1..=4 {
            f.ready(id);
        }
        let (mut submitted, mut presented, mut dropped) = (0usize, 0usize, 0usize);
        let mut released = [0usize; 5];
        let mut pending: Option<u64> = None;
        for _ in 0..200 {
            if next() % 3 != 0 {
                let ready: Vec<u32> = (1..=4).filter(|&b| f.state(b) == READY).collect();
                if ready.is_empty() {
                    continue;
                }
                let b = ready[(next() % ready.len() as u64) as usize];
                let (status, s) = f.present(b);
                assert_eq!(status, CE_OK, "seed {seed}");
                submitted += 1;
                pending = Some(s);
            } else if let Some(s) = pending.take() {
                f.backend(BACKEND_LATCHED, s);
            }
            for e in drain(&mut f) {
                match e.0 {
                    EV_PRESENTED => presented += 1,
                    EV_DROPPED => dropped += 1,
                    EV_RELEASED => released[e.3 as usize] += 1,
                    _ => {}
                }
            }
            let in_flight = usize::from(pending.is_some());
            assert_eq!(submitted, presented + dropped + in_flight, "seed {seed}");
        }
        let _ = released;
    }
}
