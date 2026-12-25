//! Baseline of the single-composition C path (`ce_validate_mask`,
//! `ce_present_mask`, `ce_set_blender`) under adversarial orders: a commit
//! failure after the blend, a blender error, a missing blender, a frame that
//! needs two separated runs. It pins today's contract, which later changes
//! of the C API must keep for existing callers. Only observable C results are
//! asserted: return codes, out-parameters, the order of callback calls and
//! events. Host only; the backend is a scripted table over one plane and the
//! blender works on host memory. Nothing here says how a display controller
//! behaves.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null;
use std::collections::HashMap;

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

const fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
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
#[derive(Clone, Copy, Default, Debug)]
struct Event {
    submission: u64,
    output: u32,
    buffer: u32,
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

impl Composition {
    /// A value the library never writes, to see whether it wrote at all.
    fn sentinel() -> Self {
        Self {
            sources: [BlendSource {
                layer: 0xAAAA,
                source: rect(-7, -7, 7, 7),
                destination: rect(-7, -7, 7, 7),
            }; 15],
            destination_layer: 0xDEAD,
            source_count: 0xDEAD,
            blended: 0xDEAD,
            has_composition: 0xEE,
        }
    }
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

// ---- header constants ------------------------------------------------------

const XRGB8888: u32 = 0x3432_5258; // 'X' 'R' '2' '4'
const ARGB8888: u32 = 0x3432_5241; // 'A' 'R' '2' '4'
const BLEND_OPAQUE: u8 = 0;
const BLEND_PREMULTIPLIED: u8 = 1;
const EV_PRESENTED: u8 = 0;
const EV_RELEASED: u8 = 2;
const BACKEND_LATCHED: u8 = 0;
const READY: i32 = 1;
const SUBMITTED: i32 = 2;

const OUT: u32 = 0;
const W: u32 = 64;
const H: u32 = 48;
/// The destination: full-screen, opaque, engine-writable.
const BUF_D: u32 = 1;
/// The overlay blended into it.
const BUF_U: u32 = 2;
const UW: u32 = 8;
const UH: u32 = 6;

/// The destination's background and the overlay's colour (premultiplied
/// half-transparent red).
const BACKGROUND: u32 = 0xFF20_4060;
const OVERLAY: u32 = 0x8080_0000;

// ---- scripted backend ------------------------------------------------------

#[derive(Default)]
struct Ctx {
    events: Vec<BackendEvent>,
    pending: Option<u64>,
    /// The next commit fails with this status.
    fail_commit: Option<i32>,
    commits: u32,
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
        width: W,
        height: H,
        refresh_mhz: 60_000,
    };
    out.plane_count = 1;
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
    plane.id = 10;
    plane.outputs = 1;
    plane.format_count = 2;
    plane.formats[0] = Format {
        modifier: 0,
        format: XRGB8888,
    };
    plane.formats[1] = Format {
        modifier: 0,
        format: ARGB8888,
    };
    plane.blend_modes = 0b11;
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
    if let Some(code) = ctx.fail_commit.take() {
        return code;
    }
    ctx.commits += 1;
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

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

// ---- host-memory blender ---------------------------------------------------

/// Pixels of one buffer, premultiplied ARGB8888, row-major.
struct Pixels {
    width: u32,
    data: Vec<u32>,
}

#[derive(Default)]
struct HostBlender {
    buffers: HashMap<u32, Pixels>,
    /// Every call: the destination and the operations as received.
    calls: Vec<(u32, Vec<BlendOp>)>,
    /// Return this instead of blending.
    forced: Option<i64>,
}

/// `s + d * (255 - a) / 255` per channel, rounded to nearest: the
/// premultiplied "over" of one pixel.
fn over(src: u32, dst: u32, alpha: u16) -> u32 {
    let scale = |c: u32| (c * u32::from(alpha) + 0x7FFF) / 0xFFFF;
    let s = [24, 16, 8, 0].map(|sh| scale((src >> sh) & 0xFF));
    let a = s[0];
    let d = [24, 16, 8, 0].map(|sh| (dst >> sh) & 0xFF);
    let mut out = 0;
    for i in 0..4 {
        let c = s[i] + (d[i] * (255 - a) + 127) / 255;
        out |= c.min(255) << [24, 16, 8, 0][i];
    }
    out
}

impl HostBlender {
    fn blend(&mut self, dst: u32, ops: &[BlendOp]) -> i64 {
        self.calls.push((dst, ops.to_vec()));
        if let Some(forced) = self.forced {
            return forced;
        }
        let mut written = 0i64;
        for op in ops {
            let Some(src) = self.buffers.get(&op.src) else {
                return i64::from(CE_ERR_BLEND_UNKNOWN_BUFFER);
            };
            let rows: Vec<Vec<u32>> = (0..op.src_rect.height)
                .map(|row| {
                    let y = op.src_rect.y as u32 + row;
                    let at = (y * src.width + op.src_rect.x as u32) as usize;
                    src.data[at..at + op.src_rect.width as usize].to_vec()
                })
                .collect();
            let Some(d) = self.buffers.get_mut(&dst) else {
                return i64::from(CE_ERR_BLEND_UNKNOWN_BUFFER);
            };
            for (row, line) in rows.iter().enumerate() {
                let y = op.dst_rect.y as u32 + row as u32;
                for (col, &px) in line.iter().enumerate() {
                    let at = (y * d.width + op.dst_rect.x as u32) as usize + col;
                    d.data[at] = if op.blend == BLEND_OPAQUE {
                        px | 0xFF00_0000
                    } else {
                        over(px, d.data[at], op.alpha)
                    };
                    written += 1;
                }
            }
        }
        written
    }
}

unsafe extern "C" fn host_blend(
    user: *mut c_void,
    dst: u32,
    ops: *const BlendOp,
    op_count: usize,
) -> i64 {
    // SAFETY: `user` is the `HostBlender` given to `ce_set_blender`; the
    // library passes `op_count` valid operations.
    let (blender, ops) = unsafe {
        (
            &mut *user.cast::<HostBlender>(),
            core::slice::from_raw_parts(ops, op_count),
        )
    };
    blender.blend(dst, ops)
}

// ---- fixture -------------------------------------------------------------

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

struct Fixture {
    // Boxed: the engine keeps pointers into all three.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    blender: Box<HostBlender>,
    engine: *mut ce_engine,
}

fn info(width: u32, height: u32, format: u32) -> BufferInfo {
    BufferInfo {
        modifier: 0,
        width,
        height,
        format,
    }
}

impl Fixture {
    /// An engine over the scripted backend with no buffer and no blender.
    fn bare() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::<Ctx>::default();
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
        Fixture {
            _storage: storage,
            ctx,
            blender: Box::default(),
            engine,
        }
    }

    /// D registered with `d_flags`, U registered, both drawn and finished;
    /// the host blender holds their pixels and is set when `blender` is.
    fn new(d_flags: u32, blender: bool) -> Self {
        let mut f = Self::bare();
        assert_eq!(f.register(BUF_D, info(W, H, XRGB8888), d_flags), CE_OK);
        assert_eq!(f.register(BUF_U, info(UW, UH, ARGB8888), 0), CE_OK);
        f.blender.buffers.insert(
            BUF_D,
            Pixels {
                width: W,
                data: vec![BACKGROUND; (W * H) as usize],
            },
        );
        f.blender.buffers.insert(
            BUF_U,
            Pixels {
                width: UW,
                data: vec![OVERLAY; (UW * UH) as usize],
            },
        );
        f.finish(BUF_D);
        f.finish(BUF_U);
        if blender {
            assert_eq!(f.set_blender(Some(host_blend)), CE_OK);
        }
        f
    }

    fn register(&mut self, buffer: u32, info: BufferInfo, flags: u32) -> i32 {
        // SAFETY: the engine is live; `info` is a live local.
        unsafe {
            ce_register_buffer_flags(
                self.engine,
                buffer,
                (&info as *const BufferInfo).cast(),
                flags,
            )
        }
    }

    fn finish(&mut self, buffer: u32) {
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write(self.engine, buffer) }, CE_OK);
    }

    /// The producer redraws D: begin, repaint the background, finish.
    fn redraw_d(&mut self) {
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_begin_write(self.engine, BUF_D) }, CE_OK);
        let d = self.blender.buffers.get_mut(&BUF_D).unwrap();
        d.data.fill(BACKGROUND);
        self.finish(BUF_D);
    }

    fn set_blender(&mut self, blend: Option<BlendFn>) -> i32 {
        let table = CBlender {
            user: (&raw mut *self.blender).cast(),
            blend,
        };
        // SAFETY: the engine is live; the table is a live local, and the
        // blender it names is boxed and outlives the engine.
        unsafe {
            ce_set_blender(
                self.engine,
                (&table as *const CBlender).cast(),
                size_of::<CBlender>(),
            )
        }
    }

    fn state(&self, buffer: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, buffer) }
    }

    fn validate(&mut self, layers: &[Layer], mask: u32) -> (i32, Composition, ErrorInfo) {
        let frame = frame(layers);
        let mut composition = Composition::sentinel();
        let mut info = ErrorInfo {
            status: 12345,
            ..ErrorInfo::default()
        };
        // SAFETY: the engine is live; every pointer is a live local.
        let status = unsafe {
            ce_validate_mask(
                self.engine,
                (&frame as *const Frame).cast(),
                mask,
                (&raw mut composition).cast(),
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status);
        (status, composition, info)
    }

    fn present(&mut self, layers: &[Layer], mask: u32) -> (i32, u64, Composition, ErrorInfo) {
        let frame = frame(layers);
        let mut submission = u64::MAX;
        let mut composition = Composition::sentinel();
        let mut info = ErrorInfo {
            status: 12345,
            ..ErrorInfo::default()
        };
        // SAFETY: the engine is live; every pointer is a live local.
        let status = unsafe {
            ce_present_mask(
                self.engine,
                (&frame as *const Frame).cast(),
                mask,
                &mut submission,
                (&raw mut composition).cast(),
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status);
        (status, submission, composition, info)
    }

    fn events(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        loop {
            let mut event = Event::default();
            // SAFETY: the engine is live; `event` is a live local.
            match unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) } {
                1 => out.push(event),
                0 => return out,
                other => panic!("ce_poll_event returned {other}"),
            }
        }
    }

    fn d_pixel(&self, x: u32, y: u32) -> u32 {
        self.blender.buffers[&BUF_D].data[(y * W + x) as usize]
    }
}

fn frame(layers: &[Layer]) -> Frame {
    Frame {
        layers: if layers.is_empty() {
            null()
        } else {
            layers.as_ptr()
        },
        layer_count: layers.len(),
        output: OUT,
    }
}

fn layer(buffer: u32, source: Rect, destination: Rect, z: i32, blend: u8) -> Layer {
    Layer {
        buffer,
        source,
        destination,
        z_order: z,
        alpha: CE_ALPHA_OPAQUE,
        blend,
        transform: 0,
    }
}

/// D full-screen beneath U at (`x`, `y`).
fn scene(x: i32, y: i32) -> [Layer; 2] {
    [
        layer(BUF_D, rect(0, 0, W, H), rect(0, 0, W, H), 0, BLEND_OPAQUE),
        layer(
            BUF_U,
            rect(0, 0, UW, UH),
            rect(x, y, UW, UH),
            1,
            BLEND_PREMULTIPLIED,
        ),
    ]
}

const MASK_U: u32 = 1 << 1;

// ---- the flag ----------------------------------------------------------------

const BUF_V: u32 = 3;
const BUF_E: u32 = 4;
const MASK_V: u32 = 1 << 2;

impl Fixture {
    /// Register one more buffer, with pixels of one colour.
    fn add(&mut self, buffer: u32, width: u32, height: u32, format: u32, flags: u32, colour: u32) {
        assert_eq!(
            self.register(buffer, info(width, height, format), flags),
            CE_OK
        );
        self.blender.buffers.insert(
            buffer,
            Pixels {
                width,
                data: vec![colour; (width * height) as usize],
            },
        );
        self.finish(buffer);
    }
}

fn overlay(buffer: u32, x: i32, y: i32, z: i32) -> Layer {
    layer(
        buffer,
        rect(0, 0, UW, UH),
        rect(x, y, UW, UH),
        z,
        BLEND_PREMULTIPLIED,
    )
}

fn op(src: u32, x: i32, y: i32) -> BlendOp {
    BlendOp {
        src,
        src_rect: rect(0, 0, UW, UH),
        dst_rect: rect(x, y, UW, UH),
        alpha: CE_ALPHA_OPAQUE,
        blend: BLEND_PREMULTIPLIED,
    }
}

/// D beneath U (at 10,20) and V (at 30,5): two sources into one destination.
fn two_sources() -> [Layer; 3] {
    let [d, u] = scene(10, 20);
    [d, u, overlay(BUF_V, 30, 5, 2)]
}

fn two_source_fixture(blender: bool) -> Fixture {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, blender);
    f.add(BUF_V, UW, UH, ARGB8888, 0, 0x4000_4000);
    f
}

// (1)
#[test]
fn validate_mask_fills_the_composition_and_blends_nothing() {
    let mut f = two_source_fixture(true);
    let (status, composition, info) = f.validate(&two_sources(), MASK_U | MASK_V);
    assert_eq!(status, CE_OK, "{info:?}");
    assert_eq!(info, ErrorInfo::default());
    assert_eq!(composition.has_composition, 1);
    assert_eq!(composition.destination_layer, 0);
    assert_eq!(composition.source_count, 2);
    assert_eq!(composition.blended, MASK_U | MASK_V);
    assert_eq!(
        composition.sources[0],
        BlendSource {
            layer: 1,
            source: rect(0, 0, UW, UH),
            destination: rect(10, 20, UW, UH)
        }
    );
    assert_eq!(
        composition.sources[1],
        BlendSource {
            layer: 2,
            source: rect(0, 0, UW, UH),
            destination: rect(30, 5, UW, UH)
        }
    );
    // Unused entries are zero (written in full).
    assert!(composition.sources[2..]
        .iter()
        .all(|s| *s == BlendSource::default()));
    // Every buffer is unblended and nothing was called or submitted.
    assert!(f.blender.calls.is_empty());
    assert_eq!(f.ctx.commits, 0);
    for (x, y) in [(10, 20), (30, 5), (0, 0)] {
        assert_eq!(f.d_pixel(x, y), BACKGROUND);
    }
    assert!(f.events().is_empty());
    for b in [BUF_D, BUF_U, BUF_V] {
        assert_eq!(f.state(b), READY, "buffer {b}");
    }
    // Validating again is the same; D is not counted as blended, so a
    // different frame still plans.
    let (status, again, _) = f.validate(&two_sources(), MASK_U | MASK_V);
    assert_eq!((status, again), (CE_OK, composition));
    let (status, ..) = f.validate(&scene(1, 1), MASK_U);
    assert_eq!(status, CE_OK);
}

// (2)
#[test]
fn present_mask_blends_once_in_source_order_with_the_plan_rectangles() {
    let mut f = two_source_fixture(true);
    let (status, submission, composition, info) = f.present(&two_sources(), MASK_U | MASK_V);
    assert_eq!(status, CE_OK, "{info:?}");
    assert_ne!(submission, u64::MAX);
    assert_eq!(composition.source_count, 2);
    assert_eq!(
        f.blender.calls,
        vec![(BUF_D, vec![op(BUF_U, 10, 20), op(BUF_V, 30, 5)])],
        "one call, sources bottom first"
    );
    assert_eq!(f.ctx.commits, 1);
    // The sources' buffers are released in plan order, before the latch.
    let events = f.events();
    let released: Vec<_> = events.iter().map(|e| (e.kind, e.buffer)).collect();
    assert_eq!(released, vec![(EV_RELEASED, BUF_U), (EV_RELEASED, BUF_V)]);
    assert_eq!(f.state(BUF_D), SUBMITTED);
    f.ctx.vsync();
    let events = f.events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(
        (events[0].kind, events[0].submission),
        (EV_PRESENTED, submission)
    );
}

// (3)
#[test]
fn a_commit_failure_after_the_blend_is_retried_without_blending_again() {
    let mut f = two_source_fixture(true);
    f.ctx.fail_commit = Some(CE_ERR_BACKEND_BUSY);
    let (status, submission, composition, _) = f.present(&two_sources(), MASK_U | MASK_V);
    assert_eq!(status, CE_ERR_BACKEND_BUSY);
    assert_eq!(submission, u64::MAX);
    assert_eq!(composition, Composition::sentinel(), "untouched on failure");
    assert_eq!(f.blender.calls.len(), 1, "blended before the commit failed");
    assert_eq!(f.ctx.commits, 0);
    let blended = (f.d_pixel(10, 20), f.d_pixel(30, 5));
    assert_ne!(blended.0, BACKGROUND);
    assert_ne!(blended.1, BACKGROUND);
    f.events();

    // Retry of the same frame: committed, the blend callback not called.
    let (status, submission, composition, info) = f.present(&two_sources(), MASK_U | MASK_V);
    assert_eq!(status, CE_OK, "{info:?}");
    assert_ne!(submission, u64::MAX);
    assert_eq!(composition.source_count, 2);
    assert_eq!(f.blender.calls.len(), 1, "blended twice");
    assert_eq!(f.ctx.commits, 1);
    assert_eq!((f.d_pixel(10, 20), f.d_pixel(30, 5)), blended);
}

// (4)
#[test]
fn a_different_frame_into_a_blended_destination_is_refused_until_begin_write() {
    let mut f = two_source_fixture(true);
    f.ctx.fail_commit = Some(CE_ERR_BACKEND_BUSY);
    let (status, ..) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_ERR_BACKEND_BUSY);
    assert_eq!(f.blender.calls.len(), 1);
    f.events();

    // Different rectangle, and a different set of sources: both refused,
    // naming D, with nothing blended, committed or released.
    for layers in [&scene(20, 10)[..], &two_sources()[..]] {
        let (status, submission, composition, info) = f.present(layers, MASK_U | MASK_V);
        assert_eq!(status, CE_ERR_ALREADY_BLENDED);
        assert_eq!(info.buffer, BUF_D);
        assert_eq!(submission, u64::MAX);
        assert_eq!(composition, Composition::sentinel());
        assert_eq!(f.blender.calls.len(), 1);
        assert_eq!(f.ctx.commits, 0);
        assert!(f.events().is_empty());
    }
    assert_eq!(f.d_pixel(20, 10), BACKGROUND);
    // ce_validate_mask is not a write: it still plans.
    let (status, ..) = f.validate(&scene(20, 10), MASK_U);
    assert_eq!(status, CE_OK);

    // The producer redraws D (begin-write); the other frame now blends.
    f.redraw_d();
    let (status, ..) = f.present(&scene(20, 10), MASK_U);
    assert_eq!(status, CE_OK);
    assert_eq!(f.blender.calls.len(), 2);
    assert_eq!(f.ctx.commits, 1);
    assert_eq!(f.d_pixel(4, 4), BACKGROUND, "the old blend is gone");
    assert_ne!(f.d_pixel(20, 10), BACKGROUND);
}

// (5)
#[test]
fn a_blender_error_is_reported_and_the_destination_counts_as_blended() {
    let mut f = two_source_fixture(true);
    f.blender.forced = Some(-77);
    let (status, submission, composition, info) = f.present(&two_sources(), MASK_U | MASK_V);
    assert_eq!(status, CE_ERR_BLEND_PLATFORM);
    assert_eq!(info.platform, -77);
    assert_eq!(submission, u64::MAX);
    assert_eq!(composition, Composition::sentinel());
    assert_eq!(f.blender.calls.len(), 1);
    assert_eq!(f.ctx.commits, 0, "no commit after a failed blend");
    // Afterwards D counts as blended: another frame is refused, and the
    // blender is not called again.
    f.blender.forced = None;
    let (status, _, _, info) = f.present(&scene(8, 8), MASK_U);
    assert_eq!(status, CE_ERR_ALREADY_BLENDED);
    assert_eq!(info.buffer, BUF_D);
    assert_eq!(f.blender.calls.len(), 1);
    assert_eq!(f.ctx.commits, 0);
    // Only the producer's redraw clears it.
    f.redraw_d();
    let (status, ..) = f.present(&scene(8, 8), MASK_U);
    assert_eq!(status, CE_OK);
    assert_eq!(f.blender.calls.len(), 2);
}

// (6)
#[test]
fn a_composed_plan_without_a_blender_is_refused_before_anything_changes() {
    let mut f = two_source_fixture(false);
    let (status, submission, composition, _) = f.present(&two_sources(), MASK_U | MASK_V);
    assert_eq!(status, CE_ERR_NO_BLENDER);
    assert_eq!(submission, u64::MAX);
    assert_eq!(composition, Composition::sentinel());
    assert_eq!(f.ctx.commits, 0);
    assert!(f.blender.calls.is_empty());
    assert!(f.events().is_empty());
    assert_eq!(f.d_pixel(10, 20), BACKGROUND);
    for b in [BUF_D, BUF_U, BUF_V] {
        assert_eq!(f.state(b), READY, "buffer {b}");
    }
    // Planning does not need a blender.
    let (status, ..) = f.validate(&two_sources(), MASK_U | MASK_V);
    assert_eq!(status, CE_OK);
    // The refusal left D unblended: a different frame passes once a blender
    // is registered, with no CE_ERR_ALREADY_BLENDED.
    assert_eq!(f.set_blender(Some(host_blend)), CE_OK);
    let (status, ..) = f.present(&scene(20, 10), MASK_U);
    assert_eq!(status, CE_OK);
    assert_eq!(f.blender.calls.len(), 1);
}

// (7)
#[test]
fn a_frame_needing_two_separated_runs_is_refused_with_no_plane() {
    let mut f = two_source_fixture(true);
    // D, U, E, V: E (engine-writable, not in the mask) separates two runs
    // [U] and [V]; each run needs its own destination and plane.
    f.add(
        BUF_E,
        W,
        H,
        XRGB8888,
        CE_BUFFER_FLAG_ENGINE_WRITABLE,
        BACKGROUND,
    );
    let [d, u] = scene(10, 20);
    let e = layer(BUF_E, rect(0, 0, W, H), rect(0, 0, W, H), 2, BLEND_OPAQUE);
    let layers = [d, u, e, overlay(BUF_V, 30, 5, 3)];
    let mask = MASK_U | MASK_V;

    let (status, composition, info) = f.validate(&layers, mask);
    assert_eq!(status, CE_ERR_NO_PLANE, "{info:?}");
    assert_eq!(composition, Composition::sentinel());
    let (status, submission, composition, info) = f.present(&layers, mask);
    assert_eq!(status, CE_ERR_NO_PLANE, "{info:?}");
    assert_eq!(submission, u64::MAX);
    assert_eq!(composition, Composition::sentinel());
    // Refused before anything changed.
    assert!(f.blender.calls.is_empty());
    assert_eq!(f.ctx.commits, 0);
    assert!(f.events().is_empty());
    assert_eq!(f.d_pixel(10, 20), BACKGROUND);
    // And D is not marked: a frame that fits still blends into it.
    let (status, ..) = f.present(&scene(10, 20), MASK_U);
    assert_eq!(status, CE_OK);
}
