//! Lifecycle of an engine handle through the C API.
//!
//! The header has no destroy function: `ce_engine_init` builds the engine in
//! caller-provided storage and says "There is nothing to destroy". So the
//! lifecycle here is init, use, and the caller dropping or reusing the
//! storage. There is nothing to call with null either. Covered: init with no
//! use, two independent handles, a failed init followed by a good one, and
//! 100 init cycles over the same storage with no state carried over.
//!
//! Using a handle after its storage was dropped is undefined behaviour and is
//! not tested. Null and malformed arguments are the business of `malformed.rs`.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::ptr::null_mut;

use composition_ffi::*;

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
struct Assignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: Rect,
    destination: Rect,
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
#[derive(Clone, Copy, Default)]
struct Event {
    submission: u64,
    output: u32,
    buffer: u32,
    kind: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut Capabilities)>,
    check: Option<unsafe extern "C" fn(*mut c_void, *const Frame, *const Assignment, usize) -> i32>,
    commit: Option<
        unsafe extern "C" fn(*mut c_void, u64, *const Frame, *const Assignment, usize) -> i32,
    >,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut BackendEvent) -> bool>,
}

const XRGB8888: u32 = 0x3432_5258; // 'X' 'R' '2' '4'
const BUFFER_UNKNOWN: i32 = -1;
const BUFFER_WRITABLE: i32 = 0;
const BUFFER_READY: i32 = 1;
const BUFFER_SUBMITTED: i32 = 2;
const BUFFER_SCANNING: i32 = 3;
const EV_PRESENTED: u8 = 0;

/// A backend with one output and one primary plane that latches at once.
#[derive(Default)]
struct Ctx {
    commits: Vec<u64>,
    next: usize,
}

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `out` is the engine's zeroed description area, valid for writes.
    let out = unsafe { &mut *out };
    out.output_count = 1;
    out.outputs[0] = OutputCaps {
        id: 0,
        width: 1920,
        height: 1080,
        refresh_mhz: 60_000,
    };
    out.plane_count = 1;
    let plane = &mut out.planes[0];
    plane.id = 10;
    plane.outputs = 1;
    plane.format_count = 1;
    plane.formats[0] = Format {
        modifier: 0,
        format: XRGB8888,
    };
    plane.plane_alpha = 1;
    plane.blend_modes = 0b111;
    plane.transforms = 1;
}

unsafe extern "C" fn be_check(
    _ctx: *mut c_void,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
    CE_OK
}

unsafe extern "C" fn be_commit(
    ctx: *mut c_void,
    submission: u64,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to `ce_engine_init`, alive in the test.
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    ctx.commits.push(submission);
    CE_OK
}

unsafe extern "C" fn be_poll(ctx: *mut c_void, out: *mut BackendEvent) -> bool {
    // SAFETY: as in `be_commit`; `out` is valid for writes.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    match ctx.commits.get(ctx.next) {
        Some(&submission) => {
            *out = BackendEvent {
                submission,
                output: 0,
                kind: 0,
            };
            ctx.next += 1;
            true
        }
        None => false,
    }
}

static OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

fn new_storage() -> Box<Storage> {
    Box::new(Storage([0xA5; CE_ENGINE_SIZE]))
}

/// `ce_engine_init` over `storage` and `ctx`; null on failure.
fn init(storage: &mut Storage, ctx: &mut Ctx) -> *mut ce_engine {
    // SAFETY: the storage is aligned and `CE_ENGINE_SIZE` bytes long, `OPS` is
    // a valid table, and the caller keeps both alive while the engine is used.
    unsafe {
        ce_engine_init(
            (&raw mut *storage).cast(),
            CE_ENGINE_SIZE,
            (&raw const OPS).cast(),
            (&raw mut *ctx).cast(),
        )
    }
}

fn state(engine: *mut ce_engine, buffer: u32) -> i32 {
    // SAFETY: `engine` came from a successful init whose storage is alive.
    unsafe { ce_buffer_state(engine, buffer) }
}

fn register(engine: *mut ce_engine, buffer: u32) -> i32 {
    let info = BufferInfo {
        modifier: 0,
        width: 64,
        height: 64,
        format: XRGB8888,
    };
    // SAFETY: the engine is live and `info` is a valid local.
    unsafe { ce_register_buffer(engine, buffer, (&raw const info).cast()) }
}

fn finish(engine: *mut ce_engine, buffer: u32) -> i32 {
    // SAFETY: the engine is live.
    unsafe { ce_finish_write(engine, buffer) }
}

/// Shows `buffer` on output 0; returns the status and the submission.
fn present(engine: *mut ce_engine, buffer: u32) -> (i32, u64) {
    let area = Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    let layer = Layer {
        buffer,
        source: area,
        destination: area,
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
    // SAFETY: the engine is live; the frame, its layer and the out pointer are
    // valid locals; no error info is wanted (null is allowed).
    let status = unsafe {
        ce_present(
            engine,
            (&raw const frame).cast(),
            &mut submission,
            null_mut(),
        )
    };
    (status, submission)
}

/// Polls once: the return code and the event.
fn poll(engine: *mut ce_engine) -> (i32, Event) {
    let mut event = Event::default();
    // SAFETY: the engine is live; `event` is a valid local.
    let rc = unsafe { ce_poll_event(engine, (&raw mut event).cast()) };
    (rc, event)
}

#[test]
fn init_with_no_use_then_drop() {
    let mut storage = new_storage();
    let mut ctx = Ctx::default();
    let engine = init(&mut storage, &mut ctx);
    assert!(!engine.is_null());
    // Creating it commits nothing.
    assert!(ctx.commits.is_empty());
    // No destroy call exists; dropping the storage ends the engine.
    drop(storage);
}

#[test]
fn fresh_engine_is_empty() {
    let mut storage = new_storage();
    let mut ctx = Ctx::default();
    let engine = init(&mut storage, &mut ctx);
    assert!(!engine.is_null());
    assert_eq!(state(engine, 1), BUFFER_UNKNOWN);
    assert_eq!(poll(engine).0, 0);
}

#[test]
fn two_handles_are_independent() {
    let (mut sa, mut sb) = (new_storage(), new_storage());
    let (mut ca, mut cb) = (Ctx::default(), Ctx::default());
    let a = init(&mut sa, &mut ca);
    let b = init(&mut sb, &mut cb);
    assert!(!a.is_null() && !b.is_null() && a != b);

    // The same buffer id registers in both: no shared table.
    assert_eq!(register(a, 1), CE_OK);
    assert_eq!(register(b, 1), CE_OK);
    assert_eq!(finish(a, 1), CE_OK);
    assert_eq!(state(a, 1), BUFFER_READY);
    assert_eq!(state(b, 1), BUFFER_WRITABLE);
    assert_eq!(present(a, 1).0, CE_OK);
    // The engine may already have seen the latch by the time present returns.
    assert!([BUFFER_SUBMITTED, BUFFER_SCANNING].contains(&state(a, 1)));
    assert_eq!(state(b, 1), BUFFER_WRITABLE);
    assert_eq!((ca.commits.len(), cb.commits.len()), (1, 0));

    // End A; B keeps working.
    drop(sa);
    drop(ca);
    assert_eq!(finish(b, 1), CE_OK);
    let (status, submission) = present(b, 1);
    assert_eq!(status, CE_OK);
    assert_eq!(cb.commits, [submission]);
    let (rc, event) = poll(b);
    assert_eq!(rc, 1);
    assert_eq!(
        (event.kind, event.submission, event.output),
        (EV_PRESENTED, submission, 0)
    );
}

#[test]
fn failed_init_then_good_init() {
    let mut storage = new_storage();
    let mut ctx = Ctx::default();
    // SAFETY: a null storage pointer is checked and refused before any use.
    let none = unsafe {
        ce_engine_init(
            null_mut(),
            CE_ENGINE_SIZE,
            (&raw const OPS).cast(),
            (&raw mut ctx).cast(),
        )
    };
    assert!(none.is_null());
    // The refusal changed nothing: the same storage still takes an engine.
    let engine = init(&mut storage, &mut ctx);
    assert!(!engine.is_null());
    assert_eq!(register(engine, 1), CE_OK);
}

#[test]
fn hundred_cycles_carry_no_state() {
    // One storage block reused each time, holding the previous engine's
    // leftovers, with a new context each cycle.
    let mut storage = new_storage();
    let mut first_submission = None;
    for cycle in 0..100 {
        let mut ctx = Ctx::default();
        let engine = init(&mut storage, &mut ctx);
        assert!(!engine.is_null(), "cycle {cycle}");
        // Buffers of the previous cycle are gone.
        assert_eq!(state(engine, 1), BUFFER_UNKNOWN, "cycle {cycle}");
        assert_eq!(poll(engine).0, 0, "cycle {cycle}");
        // Registering id 1 again is not a duplicate.
        assert_eq!(register(engine, 1), CE_OK, "cycle {cycle}");
        assert_eq!(finish(engine, 1), CE_OK, "cycle {cycle}");
        let (status, submission) = present(engine, 1);
        assert_eq!(status, CE_OK, "cycle {cycle}");
        // The submission counter starts over with each engine.
        assert_eq!(
            *first_submission.get_or_insert(submission),
            submission,
            "cycle {cycle}"
        );
        assert_eq!(ctx.commits, [submission], "cycle {cycle}");
        let (rc, event) = poll(engine);
        assert_eq!((rc, event.kind), (1, EV_PRESENTED), "cycle {cycle}");
        assert_eq!(poll(engine).0, 0, "cycle {cycle}");
    }
}
