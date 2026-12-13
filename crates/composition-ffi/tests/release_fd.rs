//! The optional release-fence export of the C ABI, called from Rust:
//! `ce_release_fence_ops`, `ce_set_release_fence_ops` and
//! `ce_buffer_release_fd`, as declared in `include/composition_engine.h`.
//!
//! The backend is a table of `extern "C"` functions over a scripted context,
//! as in `readiness.rs`. Its `take_release_fd` hook hands out fake
//! descriptor numbers from a counter: no real descriptor is opened or
//! closed, and nothing here says how a real driver or sync_file behaves.
//! Host only; no device.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::{align_of, size_of};
use core::ptr::{null, null_mut};

use composition_ffi::*;

const HEADER: &str = include_str!("../include/composition_engine.h");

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
type TakeFn = unsafe extern "C" fn(*mut c_void, u32, *mut i32) -> i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut Capabilities)>,
    check: Option<CheckFn>,
    commit: Option<CommitFn>,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut BackendEvent) -> bool>,
}

/// Mirror of `ce_release_fence_ops` as the header declares it.
#[repr(C)]
#[derive(Clone, Copy)]
struct ReleaseFenceOps {
    take_release_fd: Option<TakeFn>,
}

// ---- header constants ------------------------------------------------------

const XRGB8888: u32 = 0x3432_5258; // 'X' 'R' '2' '4'
const EV_PRESENTED: u8 = 0;
const EV_RELEASED: u8 = 2;
const BACKEND_LATCHED: u8 = 0;
const WRITABLE: i32 = 0;
const READY: i32 = 1;
const SCANNING: i32 = 3;

const OUT: u32 = 0;
const BUF_A: u32 = 1;
const BUF_B: u32 = 2;
const UNKNOWN: u32 = 99;

/// The first fake descriptor the hook hands out.
const FIRST_FD: i32 = 100;

// ---- scripted backend ------------------------------------------------------

/// What `take_release_fd` does.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
enum Hook {
    /// CE_OK with the next number of the counter.
    #[default]
    Fd,
    /// CE_ERR_NO_RELEASE_FENCE, `*fd_out` untouched.
    NoFence,
    /// This status, `*fd_out` untouched.
    Fail(i32),
    /// CE_OK with this (negative) descriptor.
    BadFd(i32),
}

#[derive(Default)]
struct Ctx {
    events: Vec<BackendEvent>,
    /// The commit not yet latched.
    pending: Option<u64>,
    hook: Hook,
    /// Buffers `take_release_fd` was called for, in order.
    take_calls: Vec<u32>,
    /// Fake descriptors handed out so far.
    handed_out: i32,
}

impl Ctx {
    fn vsync(&mut self) {
        if let Some(submission) = self.pending.take() {
            self.events.push(BackendEvent {
                submission,
                output: OUT,
                kind: BACKEND_LATCHED,
            });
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
    let ctx = unsafe { &mut *ctx.cast::<Ctx>() };
    ctx.pending = Some(submission);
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

unsafe extern "C" fn be_take_release_fd(ctx: *mut c_void, buffer: u32, fd_out: *mut i32) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to init; `fd_out` is valid for writes.
    let (ctx, fd_out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *fd_out) };
    ctx.take_calls.push(buffer);
    match ctx.hook {
        Hook::Fd => {
            *fd_out = FIRST_FD + ctx.handed_out;
            ctx.handed_out += 1;
            CE_OK
        }
        Hook::NoFence => CE_ERR_NO_RELEASE_FENCE,
        Hook::Fail(code) => code,
        Hook::BadFd(fd) => {
            *fd_out = fd;
            CE_OK
        }
    }
}

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

const FENCE_OPS: ReleaseFenceOps = ReleaseFenceOps {
    take_release_fd: Some(be_take_release_fd),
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
    /// An engine over the scripted backend, with the release-fence hook
    /// registered when `hooks` is set, and buffers A and B registered.
    fn new(hooks: bool) -> Self {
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
        if hooks {
            assert_eq!(f.set_ops(Some(&FENCE_OPS)), CE_OK);
        }
        f.register(BUF_A);
        f.register(BUF_B);
        f
    }

    /// `ce_set_release_fence_ops` with the size of the mirror.
    fn set_ops(&mut self, ops: Option<&ReleaseFenceOps>) -> i32 {
        self.set_ops_sized(ops, size_of::<ReleaseFenceOps>())
    }

    fn set_ops_sized(&mut self, ops: Option<&ReleaseFenceOps>, size: usize) -> i32 {
        let ops = ops.map_or(null(), |ops| ops as *const ReleaseFenceOps);
        // SAFETY: the engine is live; `ops` is a valid table whose function
        // accepts the fixture's `ctx`, or null.
        unsafe { ce_set_release_fence_ops(self.engine, ops.cast(), size) }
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

    fn unregister(&mut self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_unregister_buffer(self.engine, id) }
    }

    fn state(&self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, id) }
    }

    /// `ce_buffer_release_fd`: (status, `*fd_out`). `*fd_out` is poisoned
    /// first, so a call that leaves it alone shows.
    fn take(&mut self, id: u32) -> (i32, i32) {
        let mut fd = 0x7EAD;
        // SAFETY: the engine is live; `fd` is a valid local.
        let status = unsafe { ce_buffer_release_fd(self.engine, id, &mut fd) };
        (status, fd)
    }

    /// Makes `buffer` writable if it is not, finishes it, presents it, lets
    /// it latch and drains the queue: (kind, buffer) per event.
    fn show(&mut self, buffer: u32) -> Vec<(u8, u32)> {
        // SAFETY (all blocks below): the engine is live; the frame, its
        // layer and `event` are valid locals for the calls.
        if self.state(buffer) != WRITABLE {
            assert_eq!(unsafe { ce_begin_write(self.engine, buffer) }, CE_OK);
        }
        assert_eq!(unsafe { ce_finish_write(self.engine, buffer) }, CE_OK);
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
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(status, CE_OK);
        self.ctx.vsync();
        let mut seen = Vec::new();
        loop {
            let mut event = Event {
                submission: 0,
                output: 0,
                buffer: 0,
                kind: 0xDE,
            };
            let rc = unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) };
            if rc != 1 {
                assert_eq!(rc, 0);
                break;
            }
            seen.push((event.kind, event.buffer));
        }
        assert_eq!(self.state(buffer), SCANNING);
        seen
    }

    /// Shows A, then B: B's latch releases A. Leaves A ready, B scanning.
    fn release_a(&mut self) {
        assert_eq!(self.show(BUF_A), [(EV_PRESENTED, 0)]);
        let events = self.show(BUF_B);
        assert_eq!(events, [(EV_PRESENTED, 0), (EV_RELEASED, BUF_A)]);
        assert_eq!(self.state(BUF_A), READY);
    }
}

// ---- tests -----------------------------------------------------------------

#[test]
fn a_take_after_a_release_returns_the_hooks_fd_once() {
    let mut f = Fixture::new(true);
    f.release_a();
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));
    assert_eq!(f.ctx.take_calls, [BUF_A]);
}

#[test]
fn a_second_take_fails_without_calling_the_hook() {
    let mut f = Fixture::new(true);
    f.release_a();
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert_eq!(f.ctx.take_calls, [BUF_A]);
    assert_eq!(f.ctx.handed_out, 1);
}

#[test]
fn a_take_before_any_release_fails_without_calling_the_hook() {
    let mut f = Fixture::new(true);
    // Registered, never shown.
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    // On screen, not released yet.
    let events = f.show(BUF_A);
    assert!(events.iter().all(|&(kind, _)| kind != EV_RELEASED));
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    // B was never released either; A's release does not count for B.
    f.show(BUF_B);
    assert_eq!(f.take(BUF_B), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert!(f.ctx.take_calls.is_empty());
}

#[test]
fn without_hooks_every_take_fails() {
    let mut f = Fixture::new(false);
    f.release_a();
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert!(f.ctx.take_calls.is_empty());
}

#[test]
fn removing_the_hooks_stops_takes_and_a_release_before_registration_counts() {
    let mut f = Fixture::new(false);
    // Released while no hook is registered: the record is kept.
    f.release_a();
    assert_eq!(f.set_ops(Some(&FENCE_OPS)), CE_OK);
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));

    // NULL ops removes the hook.
    f.show(BUF_A); // releases B
    assert_eq!(f.set_ops(None), CE_OK);
    assert_eq!(f.take(BUF_B), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert_eq!(f.ctx.take_calls, [BUF_A]);
    // The refused take did not consume B's record.
    assert_eq!(f.set_ops(Some(&FENCE_OPS)), CE_OK);
    assert_eq!(f.take(BUF_B), (CE_OK, FIRST_FD + 1));
}

#[test]
fn a_hook_without_a_fence_consumes_the_release() {
    let mut f = Fixture::new(true);
    f.ctx.hook = Hook::NoFence;
    f.release_a();
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert_eq!(f.ctx.take_calls, [BUF_A]);
    // Cleared whatever the hook returned: no second call.
    f.ctx.hook = Hook::Fd;
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert_eq!(f.ctx.take_calls, [BUF_A]);
}

#[test]
fn hook_errors_are_passed_on_and_a_bad_fd_is_a_platform_error() {
    for (hook, expected) in [
        (Hook::Fail(CE_ERR_DEVICE_LOST), CE_ERR_DEVICE_LOST),
        (Hook::Fail(-1234), -1234),
        (Hook::Fail(7), CE_ERR_BACKEND_PLATFORM),
        (Hook::BadFd(-1), CE_ERR_BACKEND_PLATFORM),
        (Hook::BadFd(i32::MIN), CE_ERR_BACKEND_PLATFORM),
    ] {
        let mut f = Fixture::new(true);
        f.ctx.hook = hook;
        f.release_a();
        assert_eq!(f.take(BUF_A), (expected, -1), "{hook:?}");
        f.ctx.hook = Hook::Fd;
        assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1), "{hook:?}");
        assert_eq!(f.ctx.take_calls, [BUF_A], "{hook:?}");
    }
}

#[test]
fn fd_zero_is_a_valid_descriptor() {
    let mut f = Fixture::new(true);
    f.ctx.hook = Hook::BadFd(0);
    f.release_a();
    assert_eq!(f.take(BUF_A), (CE_OK, 0));
}

#[test]
fn an_unknown_buffer_is_refused_before_the_hook() {
    let mut f = Fixture::new(true);
    f.release_a();
    assert_eq!(f.take(UNKNOWN), (CE_ERR_UNKNOWN_BUFFER, -1));
    assert!(f.ctx.take_calls.is_empty());
    // A's record is untouched.
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));
}

#[test]
fn unregistering_drops_the_record() {
    let mut f = Fixture::new(true);
    f.release_a();
    assert_eq!(f.unregister(BUF_A), CE_OK);
    assert_eq!(f.take(BUF_A), (CE_ERR_UNKNOWN_BUFFER, -1));
    f.register(BUF_A);
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert!(f.ctx.take_calls.is_empty());
}

#[test]
fn null_arguments_are_refused() {
    let mut f = Fixture::new(true);
    f.release_a();
    // SAFETY: null pointers are what is under test; `fd` is a valid local.
    unsafe {
        assert_eq!(
            ce_buffer_release_fd(f.engine, BUF_A, null_mut()),
            CE_ERR_INVALID_ARGUMENT
        );
        let mut fd = 0x7EAD;
        assert_eq!(
            ce_buffer_release_fd(null_mut(), BUF_A, &mut fd),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(fd, -1);
        assert_eq!(
            ce_buffer_release_fd(null_mut(), BUF_A, null_mut()),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_set_release_fence_ops(
                null_mut(),
                (&FENCE_OPS as *const ReleaseFenceOps).cast(),
                size_of::<ReleaseFenceOps>()
            ),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_set_release_fence_ops(null_mut(), null(), 0),
            CE_ERR_INVALID_ARGUMENT
        );
    }
    // None of this consumed A's record.
    assert!(f.ctx.take_calls.is_empty());
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));
}

#[test]
fn a_wrong_size_or_a_null_hook_is_refused_and_changes_nothing() {
    let mut f = Fixture::new(true);
    let size = size_of::<ReleaseFenceOps>();
    for wrong in [0, 1, size - 1, size + 1, 2 * size, usize::MAX] {
        assert_eq!(
            f.set_ops_sized(Some(&FENCE_OPS), wrong),
            CE_ERR_INVALID_ARGUMENT,
            "{wrong}"
        );
    }
    let null_hook = ReleaseFenceOps {
        take_release_fd: None,
    };
    assert_eq!(f.set_ops(Some(&null_hook)), CE_ERR_INVALID_ARGUMENT);
    // The registered hook is still there.
    f.release_a();
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));

    // Refused on an engine without hooks: it stays without.
    let mut g = Fixture::new(false);
    assert_eq!(
        g.set_ops_sized(Some(&FENCE_OPS), size + 8),
        CE_ERR_INVALID_ARGUMENT
    );
    assert_eq!(g.set_ops(Some(&null_hook)), CE_ERR_INVALID_ARGUMENT);
    g.release_a();
    assert_eq!(g.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert!(g.ctx.take_calls.is_empty());

    // With NULL ops the size is not looked at, as for the readiness ops.
    assert_eq!(f.set_ops_sized(None, 0), CE_OK);
}

#[test]
fn the_next_release_rearms_the_take() {
    let mut f = Fixture::new(true);
    f.release_a();
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));
    // B released by A's next latch: only B is armed.
    assert_eq!(f.show(BUF_A), [(EV_PRESENTED, 0), (EV_RELEASED, BUF_B)]);
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert_eq!(f.take(BUF_B), (CE_OK, FIRST_FD + 1));
    // A released again by B: armed again, once.
    assert_eq!(f.show(BUF_B), [(EV_PRESENTED, 0), (EV_RELEASED, BUF_A)]);
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD + 2));
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
    assert_eq!(f.ctx.take_calls, [BUF_A, BUF_B, BUF_A]);
}

#[test]
fn releases_not_taken_give_one_fd() {
    let mut f = Fixture::new(true);
    f.release_a();
    // A released twice without a take in between: still one take.
    f.show(BUF_A);
    f.show(BUF_B);
    assert_eq!(f.take(BUF_A), (CE_OK, FIRST_FD));
    assert_eq!(f.take(BUF_A), (CE_ERR_NO_RELEASE_FENCE, -1));
}

// ---- layout and the unchanged ABI check -------------------------------------

#[test]
fn release_fence_ops_layout() {
    let p = size_of::<usize>();
    // One function pointer, as the header declares.
    assert_eq!(size_of::<ReleaseFenceOps>(), p);
    assert_eq!(
        size_of::<ce_release_fence_ops>(),
        size_of::<ReleaseFenceOps>()
    );
    assert_eq!(
        align_of::<ce_release_fence_ops>(),
        align_of::<ReleaseFenceOps>()
    );
}

#[test]
fn header_declares_the_release_fence_api() {
    let start = HEADER
        .find("typedef struct ce_release_fence_ops {")
        .expect("ce_release_fence_ops in the header");
    let end = HEADER.find("} ce_release_fence_ops;").expect("its end");
    let mut body = &HEADER[start..end];
    body = &body[body.find('{').unwrap() + 1..];
    let mut text = String::new();
    while let Some(open) = body.find("/*") {
        text.push_str(&body[..open]);
        body = &body[open + body[open..].find("*/").unwrap() + 2..];
    }
    text.push_str(body);
    let members: Vec<String> = text
        .split(';')
        .map(|m| m.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|m| !m.is_empty())
        .collect();
    assert_eq!(
        members,
        ["ce_status (*take_release_fd)(void *ctx, uint32_t buffer, int32_t *fd_out)"]
    );
    assert!(HEADER.contains(
        "ce_status ce_set_release_fence_ops(ce_engine *engine, const ce_release_fence_ops *ops,\n\
         \t\t\t\t   size_t ops_size);"
    ));
    assert!(HEADER.contains(
        "#define CE_SET_RELEASE_FENCE_OPS(engine, ops) \\\n\
         \tce_set_release_fence_ops((engine), (ops), sizeof(ce_release_fence_ops))"
    ));
    assert!(HEADER.contains(
        "ce_status ce_buffer_release_fd(ce_engine *engine, uint32_t buffer, int32_t *fd_out);"
    ));
    assert!(HEADER.contains("#define CE_ERR_NO_RELEASE_FENCE (-40)"));
    assert_eq!(CE_ERR_NO_RELEASE_FENCE, -40);
}

#[test]
fn existing_layouts_and_abi_check_are_unaffected() {
    // The sizes the header's structures had before this export (see
    // abi_layout.rs); the release-fence hook lives in its own structure.
    let p = size_of::<usize>();
    assert_eq!(size_of::<ce_backend_ops>(), 4 * p);
    assert_eq!(size_of::<ce_event>(), 24);
    assert_eq!(size_of::<ce_layer>(), 44);
    assert!(ce_abi_check(
        size_of::<ce_capabilities>(),
        size_of::<ce_layer>(),
        size_of::<ce_frame>(),
        size_of::<ce_event>(),
        size_of::<ce_backend_ops>(),
        size_of::<ce_assignment>(),
        CE_ENGINE_SIZE,
    ));
    // The mirrors this file passes to the library match it too.
    assert!(ce_abi_check(
        size_of::<Capabilities>(),
        size_of::<Layer>(),
        size_of::<Frame>(),
        size_of::<Event>(),
        size_of::<Ops>(),
        size_of::<ce_assignment>(),
        CE_ENGINE_SIZE,
    ));
}
