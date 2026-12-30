//! Behaviour that the wording of `composition_engine.h` states: device loss
//! with nothing pending and with two outputs, the alpha byte written by an
//! opaque copy, a blend and a fill,
//! and the codes of a retried or busy composed present when a buffer is being
//! drawn. Host only; nothing here says how a display controller behaves.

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

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Event {
    submission: u64,
    output: u32,
    buffer: u32,
    kind: u8,
}

#[repr(C)]
struct Surface {
    pixels: *mut u32,
    len: usize,
    width: u32,
    height: u32,
    stride: u32,
}

#[repr(C)]
struct Params {
    dst_format: u32,
    src_x: u32,
    src_y: u32,
    src_width: u32,
    src_height: u32,
    dst_x: u32,
    dst_y: u32,
    alpha: u16,
    blend: u8,
}

#[test]
fn mirrors_have_the_library_sizes() {
    assert!(ce_abi_check_precompose(
        size_of::<BlendSource>(),
        size_of::<Composition>(),
        size_of::<BlendOp>(),
        size_of::<CBlender>(),
    ));
    assert!(ce_abi_check_blend(
        size_of::<Surface>(),
        size_of::<Params>()
    ));
    assert_eq!(size_of::<ErrorInfo>(), size_of::<ce_error_info>());
    assert_eq!(size_of::<Event>(), size_of::<ce_event>());
}

// ---- scripted backend and blender ----------------------------------------

const XRGB8888: u32 = 0x3432_5258;
const ARGB8888: u32 = 0x3432_5241;
const BLEND_OPAQUE: u8 = 0;
const BLEND_PREMULTIPLIED: u8 = 1;
const BLEND_COVERAGE: u8 = 2;
const BACKEND_LATCHED: u8 = 0;
const BACKEND_DEVICE_LOST: u8 = 1;
const STATE_WRITABLE: i32 = 0;
const STATE_READY: i32 = 1;
/// The destination: full-screen and engine-writable.
const BUF_D: u32 = 1;
/// The overlay blended into it.
const BUF_U: u32 = 2;
/// Another full-screen buffer, to keep the output busy without showing D.
const BUF_E: u32 = 3;
const W: u32 = 64;
const H: u32 = 48;

#[derive(Default)]
struct Ctx {
    /// A second output with a plane of its own.
    two_outputs: bool,
    pending: Option<u64>,
    /// The output of the last commit, which the next latch names.
    output: u32,
    latch: Option<u64>,
    lose: bool,
    fail_commit: bool,
}

/// One output and one plane, so that two layers need a composition; on
/// request a second output like it.
unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is valid for writes.
    let (ctx, out) = unsafe { (&*ctx.cast::<Ctx>(), &mut *out) };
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
    if ctx.two_outputs {
        out.output_count = 2;
        out.outputs[1] = OutputCaps {
            id: 1,
            ..out.outputs[0]
        };
        out.plane_count = 2;
        out.planes[1] = PlaneCaps {
            id: 11,
            outputs: 0b10,
            ..out.planes[0]
        };
    }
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
    // SAFETY: `ctx` is the `Ctx` given to init; `frame` is valid for reads.
    let (ctx, frame) = unsafe { (&mut *ctx.cast::<Ctx>(), &*frame) };
    if ctx.fail_commit {
        return CE_ERR_BACKEND_BUSY;
    }
    ctx.pending = Some(submission);
    ctx.output = frame.output;
    CE_OK
}

unsafe extern "C" fn be_poll(ctx: *mut c_void, out: *mut BackendEvent) -> bool {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is valid for writes.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    if core::mem::take(&mut ctx.lose) {
        *out = BackendEvent {
            kind: BACKEND_DEVICE_LOST,
            ..BackendEvent::default()
        };
        return true;
    }
    let Some(submission) = ctx.latch.take() else {
        return false;
    };
    *out = BackendEvent {
        submission,
        output: ctx.output,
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

/// Counts its calls, and fails on request.
#[derive(Default)]
struct Blends {
    calls: u32,
    fail: bool,
}

unsafe extern "C" fn count_blend(
    user: *mut c_void,
    _dst: u32,
    _ops: *const BlendOp,
    _op_count: usize,
) -> i64 {
    // SAFETY: `user` is the `Blends` given to `ce_set_blender`.
    let blends = unsafe { &mut *user.cast::<Blends>() };
    blends.calls += 1;
    if blends.fail {
        i64::from(CE_ERR_BLEND_PLATFORM)
    } else {
        0
    }
}

// ---- fixture -------------------------------------------------------------

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

#[repr(C)]
struct ReadinessOps {
    set_readiness: Option<unsafe extern "C" fn(*mut c_void, u32, u64) -> i32>,
    clear_readiness: Option<unsafe extern "C" fn(*mut c_void, u32)>,
    readiness_failed: Option<unsafe extern "C" fn(*mut c_void, u64)>,
}

unsafe extern "C" fn take_token(_ctx: *mut c_void, _buffer: u32, _token: u64) -> i32 {
    CE_OK
}

struct Fixture {
    // Boxed: the engine keeps pointers into all three.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    blends: Box<Blends>,
    engine: *mut ce_engine,
}

impl Fixture {
    /// D, U and E registered, drawn and finished; the blender set.
    fn new() -> Self {
        Self::with(Ctx::default())
    }

    fn with(ctx: Ctx) -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(ctx);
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
        let mut blends = Box::new(Blends::default());
        let info = BufferInfo {
            modifier: 0,
            width: W,
            height: H,
            format: XRGB8888,
        };
        for (buffer, flags) in [
            (BUF_D, CE_BUFFER_FLAG_ENGINE_WRITABLE),
            (BUF_U, 0),
            (BUF_E, 0),
        ] {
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
        // SAFETY: the engine is live; `blends` is boxed and outlives it.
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

    fn begin_write(&mut self, buffer: u32) {
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_begin_write(self.engine, buffer) }, CE_OK);
    }

    fn state(&self, buffer: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, buffer) }
    }

    fn events(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        let mut event = Event::default();
        // SAFETY: the engine is live; `event` has the layout of `ce_event`.
        while unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) } == 1 {
            events.push(event);
        }
        events
    }

    /// The backend latches the pending frame; the engine learns of it.
    fn latch(&mut self) {
        self.ctx.latch = self.ctx.pending.take();
        self.events();
    }

    /// `ce_present` of `buffer` alone, without a composition.
    fn show(&mut self, buffer: u32) -> (i32, u32) {
        self.show_on(0, buffer)
    }

    fn show_on(&mut self, output: u32, buffer: u32) -> (i32, u32) {
        let layers = [layer(buffer, 0)];
        let frame = Frame {
            output,
            ..frame(&layers)
        };
        let mut info = ErrorInfo::default();
        // SAFETY: the engine is live; every pointer is a live local or null.
        let status = unsafe {
            ce_present(
                self.engine,
                (&frame as *const Frame).cast(),
                core::ptr::null_mut(),
                (&raw mut info).cast(),
            )
        };
        (status, info.buffer)
    }

    /// U blended into D; returns the status and the buffer it names.
    fn compose(&mut self) -> (i32, u32) {
        let layers = [layer(BUF_D, 0), layer(BUF_U, 1)];
        let frame = frame(&layers);
        let mut info = ErrorInfo::default();
        // SAFETY: the engine is live; every pointer is a live local or null.
        let status = unsafe {
            ce_present_mask(
                self.engine,
                (&frame as *const Frame).cast(),
                1 << 1,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (&raw mut info).cast(),
            )
        };
        (status, info.buffer)
    }

    /// [`Fixture::compose`], checked to agree with `ce_present_multi`. For
    /// refusals that change nothing only.
    fn compose_both(&mut self) -> (i32, u32) {
        let single = self.compose();
        let layers = [layer(BUF_D, 0), layer(BUF_U, 1)];
        let frame = frame(&layers);
        let mut info = ErrorInfo::default();
        let mut composition = [Composition {
            sources: [BlendSource::default(); 15],
            destination_layer: 0,
            source_count: 0,
            blended: 0,
            has_composition: 0,
        }];
        // SAFETY: the engine is live; every pointer is a live local or null.
        let status = unsafe {
            ce_present_multi(
                self.engine,
                (&frame as *const Frame).cast(),
                1 << 1,
                core::ptr::null_mut(),
                composition.as_mut_ptr().cast(),
                composition.len(),
                core::ptr::null_mut(),
                (&raw mut info).cast(),
            )
        };
        assert_eq!(single, (status, info.buffer), "ce_present_mask and _multi");
        single
    }

    /// A composed present whose blend ran and whose commit failed.
    fn compose_and_fail_commit(&mut self) {
        self.ctx.fail_commit = true;
        assert_eq!(self.compose().0, CE_ERR_BACKEND_BUSY);
        self.ctx.fail_commit = false;
        assert_eq!(self.blends.calls, 1);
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

// ---- device loss ---------------------------------------------------------

fn released(buffer: u32) -> Event {
    Event {
        buffer,
        kind: CE_EVENT_RELEASED,
        ..Event::default()
    }
}

const LOST: Event = Event {
    submission: 0,
    output: 0,
    buffer: 0,
    kind: CE_EVENT_DEVICE_LOST,
};

#[test]
fn a_loss_with_nothing_pending_releases_the_screen_first() {
    let mut f = Fixture::new();
    assert_eq!(f.show(BUF_E).0, CE_OK);
    f.latch();
    f.begin_write(BUF_U);
    f.ctx.lose = true;
    assert_eq!(f.events(), [released(BUF_E), LOST]);
    assert_eq!(f.state(BUF_E), STATE_READY);
    // A buffer that was not in use keeps its state.
    assert_eq!(f.state(BUF_U), STATE_WRITABLE);
}

#[test]
fn a_loss_with_a_pending_frame_releases_it_before_the_screen() {
    for (next, released_buffers) in [(BUF_U, &[BUF_U, BUF_E][..]), (BUF_E, &[BUF_E][..])] {
        let mut f = Fixture::new();
        assert_eq!(f.show(BUF_E).0, CE_OK);
        f.latch();
        assert_eq!(f.show(next).0, CE_OK);
        let submission = f.ctx.pending.unwrap();
        f.ctx.lose = true;
        let mut expected = vec![Event {
            submission,
            kind: CE_EVENT_DROPPED,
            ..Event::default()
        }];
        expected.extend(released_buffers.iter().map(|&b| released(b)));
        expected.push(LOST);
        assert_eq!(f.events(), expected);
    }
}

#[test]
fn a_loss_with_nothing_pending_or_on_screen_is_one_event() {
    let mut f = Fixture::new();
    f.ctx.lose = true;
    assert_eq!(f.events(), [LOST]);
}

#[test]
fn a_loss_on_two_outputs_releases_one_output_after_the_other() {
    let mut f = Fixture::with(Ctx {
        two_outputs: true,
        ..Ctx::default()
    });
    // Output 0 has D on screen; output 1 has U on screen and E pending.
    assert_eq!(f.show_on(0, BUF_D).0, CE_OK);
    f.latch();
    assert_eq!(f.show_on(1, BUF_U).0, CE_OK);
    f.latch();
    assert_eq!(f.show_on(1, BUF_E).0, CE_OK);
    let submission = f.ctx.pending.unwrap();
    f.ctx.lose = true;
    let dropped = Event {
        submission,
        output: 1,
        kind: CE_EVENT_DROPPED,
        ..Event::default()
    };
    // D, on screen on output 0, comes before E, pending on output 1.
    let expected = [
        dropped,
        released(BUF_D),
        released(BUF_E),
        released(BUF_U),
        LOST,
    ];
    assert_eq!(f.events(), expected);
}

// ---- the alpha byte ------------------------------------------------------

/// `ce_blend` of one pixel at full plane alpha.
fn blend_one(blend: u8, dst_format: u32, src: u32, dst: u32) -> u32 {
    let (mut s, mut d) = (src, dst);
    let surface = |pixels: &mut u32| Surface {
        pixels,
        len: 1,
        width: 1,
        height: 1,
        stride: 1,
    };
    let (d_surface, s_surface) = (surface(&mut d), surface(&mut s));
    let params = Params {
        dst_format,
        src_x: 0,
        src_y: 0,
        src_width: 1,
        src_height: 1,
        dst_x: 0,
        dst_y: 0,
        alpha: CE_ALPHA_OPAQUE,
        blend,
    };
    // SAFETY: every structure is a live local over one live word.
    let written = unsafe {
        ce_blend(
            (&d_surface as *const Surface).cast(),
            (&s_surface as *const Surface).cast(),
            (&params as *const Params).cast(),
            core::ptr::null_mut(),
            0,
        )
    };
    // A skipped pixel is counted like a written one.
    assert_eq!(written, 1);
    d
}

#[test]
fn an_opaque_copy_writes_ff_to_the_alpha_byte() {
    for format in [ARGB8888, XRGB8888] {
        for src in [0x0012_3456, 0x8012_3456, 0xFF12_3456] {
            let out = blend_one(BLEND_OPAQUE, format, src, 0x4000_0000);
            assert_eq!(out, 0xFF12_3456);
        }
        for blend in [BLEND_PREMULTIPLIED, BLEND_COVERAGE] {
            let out = blend_one(blend, format, 0xFF12_3456, 0x4000_0000);
            assert_eq!(out, 0xFF12_3456);
        }
    }
}

#[test]
fn a_source_pixel_with_alpha_zero_leaves_the_destination_as_it_was() {
    for format in [ARGB8888, XRGB8888] {
        for blend in [BLEND_PREMULTIPLIED, BLEND_COVERAGE] {
            let out = blend_one(blend, format, 0x0012_3456, 0x4065_4321);
            assert_eq!(out, 0x4065_4321);
        }
    }
}

#[test]
fn a_blended_pixel_of_xrgb_has_ff_in_the_alpha_byte() {
    for blend in [BLEND_PREMULTIPLIED, BLEND_COVERAGE] {
        let out = blend_one(blend, XRGB8888, 0x8012_3456, 0x0000_0000);
        assert_eq!(out >> 24, 0xFF);
    }
}

const FILL_PIXELS: usize = (W * H) as usize;

/// Buffers 4 (spare) and 5 (background) in memory, blended with `ce_blend`.
unsafe extern "C" fn copy_blend(
    user: *mut c_void,
    dst: u32,
    ops: *const BlendOp,
    op_count: usize,
) -> i64 {
    assert_eq!((dst, op_count), (4, 1));
    // SAFETY: `user` is the two pixel buffers; `ops` holds one op.
    let (memory, op) = unsafe { (&mut *user.cast::<[[u32; FILL_PIXELS]; 2]>(), &*ops) };
    assert_eq!(
        (op.src, op.blend, op.alpha),
        (5, BLEND_OPAQUE, CE_ALPHA_OPAQUE)
    );
    let [spare, background] = memory;
    for (d, &s) in spare.iter_mut().zip(background.iter()) {
        *d = blend_one(BLEND_OPAQUE, ARGB8888, s, *d);
    }
    FILL_PIXELS as i64
}

#[test]
fn a_fill_with_ce_blend_does_not_keep_the_backgrounds_alpha() {
    let f = Fixture::new();
    let info = BufferInfo {
        modifier: 0,
        width: W,
        height: H,
        format: ARGB8888,
    };
    for (buffer, flags) in [(4, CE_BUFFER_FLAG_ENGINE_WRITABLE), (5, 0)] {
        // SAFETY: the engine is live; `info` is a live local.
        unsafe {
            let info = (&info as *const BufferInfo).cast();
            assert_eq!(
                ce_register_buffer_flags(f.engine, buffer, info, flags),
                CE_OK
            );
            assert_eq!(ce_finish_write(f.engine, buffer), CE_OK);
        }
    }
    let mut memory = Box::new([[0u32; FILL_PIXELS], [0x8012_3456; FILL_PIXELS]]);
    let table = CBlender {
        user: (&raw mut *memory).cast(),
        blend: Some(copy_blend),
    };
    let mut pixels = 0;
    // SAFETY: the engine is live; `table` and `memory` outlive the call.
    let status = unsafe {
        ce_fill_buffer(
            f.engine,
            4,
            5,
            (&table as *const CBlender).cast(),
            &mut pixels,
            core::ptr::null_mut(),
        )
    };
    assert_eq!((status, pixels as usize), (CE_OK, FILL_PIXELS));
    assert!(memory[0].iter().all(|&p| p == 0xFF12_3456));
}

// ---- a blended layer being drawn -----------------------------------------

#[test]
fn a_blended_layer_being_drawn_is_not_ready() {
    let mut f = Fixture::new();
    f.begin_write(BUF_U);
    assert_eq!(f.compose_both(), (CE_ERR_BUFFER_NOT_READY, BUF_U));
    assert_eq!(f.blends.calls, 0);
}

#[test]
fn a_retry_is_refused_while_a_blended_layer_is_drawn_and_after() {
    let mut f = Fixture::new();
    f.compose_and_fail_commit();
    // Nothing redrawn: the retry commits without blending again.
    f.ctx.fail_commit = true;
    assert_eq!(f.compose().0, CE_ERR_BACKEND_BUSY);
    f.ctx.fail_commit = false;
    f.begin_write(BUF_U);
    assert_eq!(f.compose_both(), (CE_ERR_BUFFER_NOT_READY, BUF_U));
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_finish_write(f.engine, BUF_U) }, CE_OK);
    assert_eq!(f.compose_both(), (CE_ERR_ALREADY_BLENDED, BUF_D));
    assert_eq!(f.blends.calls, 1);
}

#[test]
fn a_retry_is_refused_while_a_blended_layer_waits_for_a_token() {
    let mut f = Fixture::new();
    f.compose_and_fail_commit();
    f.begin_write(BUF_U);
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_finish_write_ready(f.engine, BUF_U, 7) }, CE_OK);
    assert_eq!(f.compose(), (CE_ERR_BUFFER_NOT_READY, BUF_U));
    assert_eq!(f.blends.calls, 1);
}

#[test]
fn a_retry_after_a_failed_blend_is_refused() {
    let mut f = Fixture::new();
    f.blends.fail = true;
    assert_eq!(f.compose().0, CE_ERR_BLEND_PLATFORM);
    f.blends.fail = false;
    assert_eq!(f.compose(), (CE_ERR_ALREADY_BLENDED, BUF_D));
    assert_eq!(f.blends.calls, 1);
}

// ---- which code comes first on a busy output -----------------------------

#[test]
fn busy_comes_before_a_blended_layer_being_drawn() {
    let mut f = Fixture::new();
    assert_eq!(f.show(BUF_E).0, CE_OK);
    f.begin_write(BUF_U);
    assert_eq!(f.compose_both(), (CE_ERR_BUSY, 0));
    f.latch();
    assert_eq!(f.compose_both(), (CE_ERR_BUFFER_NOT_READY, BUF_U));
}

#[test]
fn a_shown_buffer_being_drawn_comes_before_busy() {
    let mut f = Fixture::new();
    assert_eq!(f.show(BUF_E).0, CE_OK);
    f.begin_write(BUF_D);
    assert_eq!(f.compose_both(), (CE_ERR_BUFFER_NOT_READY, BUF_D));
    assert_eq!(f.show(BUF_D), (CE_ERR_BUFFER_NOT_READY, BUF_D));
    assert_eq!(f.blends.calls, 0);
}

#[test]
fn busy_comes_before_a_pending_token_only_if_the_backend_waits_for_it() {
    for (waits, buffer, expected) in [
        (false, BUF_D, (CE_ERR_BUFFER_NOT_READY, BUF_D)),
        (true, BUF_D, (CE_ERR_BUSY, 0)),
        (false, BUF_U, (CE_ERR_BUSY, 0)),
        (true, BUF_U, (CE_ERR_BUSY, 0)),
    ] {
        let mut f = Fixture::new();
        if waits {
            let ops = ReadinessOps {
                set_readiness: Some(take_token),
                clear_readiness: None,
                readiness_failed: None,
            };
            // SAFETY: the engine is live and copies `ops`.
            let status = unsafe {
                ce_set_readiness_ops(
                    f.engine,
                    (&ops as *const ReadinessOps).cast(),
                    size_of::<ReadinessOps>(),
                )
            };
            assert_eq!(status, CE_OK);
        }
        assert_eq!(f.show(BUF_E).0, CE_OK);
        f.begin_write(buffer);
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write_ready(f.engine, buffer, 7) }, CE_OK);
        assert_eq!(f.compose_both(), expected, "waits={waits} buffer={buffer}");
        assert_eq!(f.blends.calls, 0);
    }
}
