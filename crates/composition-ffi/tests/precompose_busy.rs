//! Result codes of a composed present (`ce_present_mask`, `ce_present_multi`)
//! when a frame is pending on the output, and when the destination is not
//! ready. Host only; nothing here says how a display controller behaves.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;

use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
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
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct BlendSource {
    layer: u32,
    source: Rect,
    destination: Rect,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Composition {
    sources: [BlendSource; 15],
    destination_layer: u32,
    source_count: u32,
    blended: u32,
    has_composition: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BlendOp {
    src: u32,
    src_rect: Rect,
    dst_rect: Rect,
    alpha: u16,
    blend: u8,
}

type BlendFn = unsafe extern "C" fn(*mut c_void, u32, *const BlendOp, usize) -> i64;

#[repr(C)]
#[derive(Clone, Copy)]
struct CBlender {
    user: *mut c_void,
    blend: Option<BlendFn>,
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

#[test]
fn mirrors_have_the_library_sizes() {
    assert!(ce_abi_check_precompose(
        size_of::<BlendSource>(),
        size_of::<Composition>(),
        size_of::<BlendOp>(),
        size_of::<CBlender>(),
    ));
    assert_eq!(size_of::<ErrorInfo>(), size_of::<ce_error_info>());
}

// ---- scripted backend and blender ----------------------------------------

const XRGB8888: u32 = 0x3432_5258;
const BLEND_OPAQUE: u8 = 0;
const BACKEND_LATCHED: u8 = 0;
/// The destination: full-screen and engine-writable.
const BUF_D: u32 = 1;
/// The overlay blended into it.
const BUF_U: u32 = 2;
const W: u32 = 64;
const H: u32 = 48;

#[derive(Default)]
struct Ctx {
    replace_pending: bool,
    pending: Option<u64>,
    latch: Option<u64>,
}

/// One output and one plane, so that two layers need a composition.
unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is valid for writes.
    let (ctx, out) = unsafe { (&*ctx.cast::<Ctx>(), &mut *out) };
    out.replace_pending = u8::from(ctx.replace_pending);
    out.output_count = 1;
    out.outputs[0] = OutputCaps {
        id: 0,
        width: W,
        height: H,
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
    plane.blend_modes = 0b11;
    plane.transforms = 1;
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
    unsafe { &mut *ctx.cast::<Ctx>() }.pending = Some(submission);
    CE_OK
}

unsafe extern "C" fn be_poll(ctx: *mut c_void, out: *mut BackendEvent) -> bool {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is valid for writes.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    let Some(submission) = ctx.latch.take() else {
        return false;
    };
    *out = BackendEvent {
        submission,
        output: 0,
        kind: BACKEND_LATCHED,
    };
    true
}

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

/// Counts its calls: a refused present must not reach it.
unsafe extern "C" fn count_blend(
    user: *mut c_void,
    _dst: u32,
    _ops: *const BlendOp,
    _op_count: usize,
) -> i64 {
    // SAFETY: `user` is the counter given to `ce_set_blender`.
    unsafe { *user.cast::<u32>() += 1 };
    0
}

// ---- fixture -------------------------------------------------------------

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

struct Fixture {
    // Boxed: the engine keeps pointers into all three.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    blends: Box<u32>,
    engine: *mut ce_engine,
}

impl Fixture {
    /// D and U registered, drawn and finished; the blender set.
    fn new(replace_pending: bool) -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
            replace_pending,
            ..Ctx::default()
        });
        // SAFETY: the storage is large and aligned enough and outlives the
        // engine; `OPS` accepts `ctx`, which lives as long as the fixture.
        let engine = unsafe {
            ce_engine_init(
                storage.0.as_mut_ptr().cast(),
                CE_ENGINE_SIZE,
                (&OPS as *const Ops).cast(),
                (&raw mut *ctx).cast(),
            )
        };
        assert!(!engine.is_null());
        let mut blends = Box::new(0u32);
        let info = BufferInfo {
            modifier: 0,
            width: W,
            height: H,
            format: XRGB8888,
        };
        for (buffer, flags) in [(BUF_D, CE_BUFFER_FLAG_ENGINE_WRITABLE), (BUF_U, 0)] {
            // SAFETY: the engine is live; `info` is a live local.
            unsafe {
                let info = (&info as *const BufferInfo).cast();
                assert_eq!(ce_register_buffer_flags(engine, buffer, info, flags), CE_OK);
                assert_eq!(ce_finish_write(engine, buffer), CE_OK);
            }
        }
        let table = CBlender {
            user: (&raw mut *blends).cast(),
            blend: Some(count_blend),
        };
        // SAFETY: the engine is live; the counter is boxed and outlives it.
        let status = unsafe {
            ce_set_blender(
                engine,
                (&table as *const CBlender).cast(),
                size_of::<CBlender>(),
            )
        };
        assert_eq!(status, CE_OK);
        Fixture {
            _storage: storage,
            ctx,
            blends,
            engine,
        }
    }

    /// The backend latches the pending frame; the engine learns of it.
    fn latch(&mut self) {
        self.ctx.latch = self.ctx.pending.take();
        let mut event = [0u64; 4];
        // SAFETY: the engine is live; `event` is larger than `ce_event` and
        // aligned for it.
        while unsafe { ce_poll_event(self.engine, event.as_mut_ptr().cast()) } == 1 {}
    }

    /// Presents D alone, without a composition.
    fn show_d(&mut self) {
        let layers = [layer(BUF_D, 0)];
        let frame = frame(&layers);
        // SAFETY: the engine is live; every pointer is a live local or null.
        let status = unsafe {
            ce_present(
                self.engine,
                (&frame as *const Frame).cast(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, CE_OK);
    }

    /// Presents U blended into D through both calls, which must agree;
    /// returns the status and the buffer it names.
    fn compose(&mut self) -> (i32, u32) {
        let layers = [layer(BUF_D, 0), layer(BUF_U, 1)];
        let frame = frame(&layers);
        let frame = (&frame as *const Frame).cast();
        let mut single = ErrorInfo::default();
        let mut multi = ErrorInfo::default();
        let mut composition = [Composition {
            sources: [BlendSource::default(); 15],
            destination_layer: 0,
            source_count: 0,
            blended: 0,
            has_composition: 0,
        }];
        // SAFETY: the engine is live; every pointer is a live local or null.
        let (a, b) = unsafe {
            (
                ce_present_mask(
                    self.engine,
                    frame,
                    1 << 1,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    (&raw mut single).cast(),
                ),
                ce_present_multi(
                    self.engine,
                    frame,
                    1 << 1,
                    core::ptr::null_mut(),
                    composition.as_mut_ptr().cast(),
                    composition.len(),
                    core::ptr::null_mut(),
                    (&raw mut multi).cast(),
                ),
            )
        };
        assert_eq!((a, single), (b, multi), "ce_present_mask and _multi");
        assert_eq!(single.status, a);
        (a, single.buffer)
    }
}

fn layer(buffer: u32, z_order: i32) -> Layer {
    let all = Rect {
        x: 0,
        y: 0,
        width: W,
        height: H,
    };
    Layer {
        buffer,
        source: all,
        destination: all,
        z_order,
        alpha: CE_ALPHA_OPAQUE,
        blend: BLEND_OPAQUE,
        transform: 0,
    }
}

fn frame(layers: &[Layer]) -> Frame {
    Frame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: 0,
    }
}

// ---- the codes -----------------------------------------------------------

#[test]
fn a_pending_frame_is_busy() {
    let mut f = Fixture::new(false);
    f.show_d();
    assert_eq!(f.compose(), (CE_ERR_BUSY, 0));
    assert_eq!(*f.blends, 0);
}

#[test]
fn a_destination_being_drawn_is_not_ready() {
    let mut f = Fixture::new(false);
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_begin_write(f.engine, BUF_D) }, CE_OK);
    assert_eq!(f.compose(), (CE_ERR_BUFFER_NOT_READY, BUF_D));
    assert_eq!(*f.blends, 0);
}

#[test]
fn a_destination_shown_without_a_blend_is_in_use() {
    // On screen.
    let mut f = Fixture::new(false);
    f.show_d();
    f.latch();
    assert_eq!(f.compose(), (CE_ERR_BUFFER_IN_USE, BUF_D));
    assert_eq!(*f.blends, 0);

    // Waiting for its latch, on a backend that can replace the frame.
    let mut f = Fixture::new(true);
    f.show_d();
    assert_eq!(f.compose(), (CE_ERR_BUFFER_IN_USE, BUF_D));
    assert_eq!(*f.blends, 0);
}
