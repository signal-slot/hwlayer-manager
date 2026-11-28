//! SoW 3.3 buffer registration and immutable buffer metadata, through the C
//! ABI: `ce_register_buffer`, `ce_unregister_buffer`, `ce_buffer_state`,
//! `ce_present` and `ce_poll_event`.
//!
//! Evidence kind: host test, read from source; not milestone evidence.
//!
//! Observed behaviour, recorded as it is:
//! - A second registration of an id is refused with `CE_ERR_DUPLICATE_BUFFER`
//!   and leaves the first entry's state and metadata alone. No ABI call
//!   changes metadata; the only way to get other metadata is to unregister
//!   (allowed only when idle) and register again, which is a new buffer.
//! - The 65th buffer (`MAX_BUFFERS` = 64) gets `CE_ERR_BUFFER_TABLE_FULL`.
//! - Presenting an unregistered id gets `CE_ERR_UNKNOWN_BUFFER`.
//! - Unregistering a submitted or on-screen buffer is refused with
//!   `CE_ERR_BUFFER_IN_USE` (not deferred); it succeeds after the release.
//! - Gap (needs an owner decision, no test): the metadata (size, format)
//!   cannot be read back through the ABI, so immutability is shown only
//!   indirectly: by the refused re-registration and by layer validation still
//!   using the first registration's size.
//!
//! The bounded limits proper belong to `sow3_limits.rs`; the registration
//! limit appears here only as part of the registration contract.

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
const EV_RELEASED: u8 = 2;
const BACKEND_LATCHED: u8 = 0;
const UNREGISTERED: i32 = -1;
const WRITABLE: i32 = 0;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;
const SCANNING: i32 = 3;
/// `MAX_BUFFERS` of composition-core (limits.rs).
const MAX_BUFFERS: u32 = 64;

// ---- scripted backend ------------------------------------------------------

struct Ctx {
    events: Vec<BackendEvent>,
    commits: Vec<u64>,
}

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `out` is the engine's description area, valid for writes.
    let out = unsafe { &mut *out };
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

struct Fixture {
    // Boxed: the engine keeps pointers into both.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    engine: *mut ce_engine,
}

impl Fixture {
    fn new() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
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

    fn register(&mut self, id: u32, width: u32, height: u32) -> i32 {
        let info = BufferInfo {
            modifier: 0,
            width,
            height,
            format: XRGB8888,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) }
    }

    fn unregister(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_unregister_buffer(self.engine, id) }
    }

    fn finish_write(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_finish_write(self.engine, id) }
    }

    /// A registered 64x64 buffer, complete and idle.
    fn ready(&mut self, id: u32) {
        assert_eq!(self.register(id, 64, 64), CE_OK);
        assert_eq!(self.finish_write(id), CE_OK);
        assert_eq!(self.state(id), READY);
    }

    fn state(&self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, id) }
    }

    /// Presents `layer` alone on output 0; returns the status and the
    /// submission identifier.
    fn present_layer(&mut self, layer: Layer) -> (i32, u64) {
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

    /// Shows `buffer` full-size (64x64) at the top left.
    fn present(&mut self, buffer: u32) -> (i32, u64) {
        let rect = Rect {
            x: 0,
            y: 0,
            width: 64,
            height: 64,
        };
        self.present_layer(Layer {
            buffer,
            source: rect,
            destination: rect,
            z_order: 0,
            alpha: 0xFFFF,
            blend: 0,
            transform: 0,
        })
    }

    /// The backend reports a latch for `submission`.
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
}

// ---- tests ---------------------------------------------------------------

/// Register, complete, present, latch: the whole path works, and a new buffer
/// starts out writable, so it is not presentable before `ce_finish_write`.
#[test]
fn register_then_present_works() {
    let mut f = Fixture::new();
    assert_eq!(f.state(1), UNREGISTERED);
    assert_eq!(f.register(1, 64, 64), CE_OK);
    assert_eq!(f.state(1), WRITABLE, "a new buffer is writable");
    assert_eq!(f.present(1).0, CE_ERR_BUFFER_NOT_READY);
    assert_eq!(f.finish_write(1), CE_OK);
    assert_eq!(f.state(1), READY);
    let (status, sub) = f.present(1);
    assert_eq!(status, CE_OK);
    assert_eq!(f.state(1), SUBMITTED);
    f.latch(sub);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, sub, 0)]);
    assert_eq!(f.state(1), SCANNING);
}

/// The same id twice is refused with its own code; the first registration is
/// untouched, including its state.
#[test]
fn duplicate_registration_is_refused() {
    let mut f = Fixture::new();
    f.ready(1);
    assert_eq!(f.register(1, 64, 64), CE_ERR_DUPLICATE_BUFFER);
    assert_eq!(f.register(1, 128, 128), CE_ERR_DUPLICATE_BUFFER);
    assert_eq!(f.state(1), READY, "the refused calls changed nothing");
    assert_eq!(f.present(1).0, CE_OK);
}

/// Metadata is fixed at registration: a re-register with other metadata is
/// refused, and layer validation keeps using the first size (a 64x64 buffer
/// still cannot be shown as a 128x128 source).
#[test]
fn metadata_cannot_change_after_registration() {
    let mut f = Fixture::new();
    f.ready(1);
    assert_eq!(f.register(1, 128, 128), CE_ERR_DUPLICATE_BUFFER);
    let rect = Rect {
        x: 0,
        y: 0,
        width: 128,
        height: 128,
    };
    let (status, _) = f.present_layer(Layer {
        buffer: 1,
        source: rect,
        destination: rect,
        z_order: 0,
        alpha: 0xFFFF,
        blend: 0,
        transform: 0,
    });
    assert_eq!(status, CE_ERR_INVALID_SOURCE, "still a 64x64 buffer");
    assert_eq!(f.state(1), READY);
}

/// Unregistering and registering again is the only way to get other metadata;
/// the result is a new buffer, writable again, with the new size.
#[test]
fn unregister_then_register_is_a_new_buffer() {
    let mut f = Fixture::new();
    f.ready(1);
    assert_eq!(f.unregister(1), CE_OK);
    assert_eq!(f.state(1), UNREGISTERED);
    assert_eq!(f.register(1, 128, 128), CE_OK);
    assert_eq!(f.state(1), WRITABLE);
}

/// The table holds `MAX_BUFFERS`; one more is refused and is not entered.
/// A freed slot can be reused, and unregistering an unknown id is refused.
#[test]
fn registering_beyond_max_buffers_is_refused() {
    let mut f = Fixture::new();
    for id in 0..MAX_BUFFERS {
        assert_eq!(f.register(id, 64, 64), CE_OK, "buffer {id}");
    }
    assert_eq!(f.register(MAX_BUFFERS, 64, 64), CE_ERR_BUFFER_TABLE_FULL);
    assert_eq!(f.state(MAX_BUFFERS), UNREGISTERED);
    assert_eq!(f.unregister(5), CE_OK);
    assert_eq!(f.register(MAX_BUFFERS, 64, 64), CE_OK);
    assert_eq!(f.unregister(1000), CE_ERR_UNKNOWN_BUFFER);
}

/// A buffer that was never registered, or was unregistered, cannot be shown,
/// and nothing reaches the backend.
#[test]
fn presenting_an_unregistered_buffer_is_refused() {
    let mut f = Fixture::new();
    assert_eq!(f.present(7).0, CE_ERR_UNKNOWN_BUFFER);
    f.ready(7);
    assert_eq!(f.unregister(7), CE_OK);
    assert_eq!(f.present(7).0, CE_ERR_UNKNOWN_BUFFER);
    assert!(f.ctx.commits.is_empty());
}

/// Unregistering a submitted or on-screen buffer is refused (not deferred):
/// `CE_ERR_BUFFER_IN_USE`, state unchanged. It works once the next latch has
/// released the buffer.
#[test]
fn unregister_while_in_use_is_refused() {
    let mut f = Fixture::new();
    f.ready(1);
    f.ready(2);
    let (_, a) = f.present(1);
    assert_eq!(f.state(1), SUBMITTED);
    assert_eq!(f.unregister(1), CE_ERR_BUFFER_IN_USE);
    assert_eq!(f.state(1), SUBMITTED);

    f.latch(a);
    f.drain();
    assert_eq!(f.state(1), SCANNING);
    assert_eq!(f.unregister(1), CE_ERR_BUFFER_IN_USE);
    assert_eq!(f.state(1), SCANNING);

    let (_, b) = f.present(2);
    f.latch(b);
    assert_eq!(f.drain(), [(EV_PRESENTED, 0, b, 0), (EV_RELEASED, 0, 0, 1)]);
    assert_eq!(f.unregister(1), CE_OK, "released, so now allowed");
    assert_eq!(f.state(1), UNREGISTERED);
}

/// Null arguments are refused by the registration calls.
#[test]
fn null_arguments_are_refused() {
    let f = Fixture::new();
    // SAFETY: null is allowed for these pointers by the ABI.
    unsafe {
        assert_eq!(
            ce_register_buffer(f.engine, 1, core::ptr::null()),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_unregister_buffer(core::ptr::null_mut(), 1),
            CE_ERR_INVALID_ARGUMENT
        );
    }
    assert_eq!(f.state(1), UNREGISTERED);
}
