//! The pre-composition part of the C ABI, called from Rust as a C caller
//! would (`docs/precomposition-design.md`, §3, §6.1, §8 step 4):
//! `ce_register_buffer_flags`, `ce_validate_mask`, `ce_present_mask`,
//! `ce_set_blender`, the `ce_composition` query and the codes
//! `CE_ERR_ALREADY_BLENDED`, `CE_ERR_NO_BLENDER` and `CE_ERR_BLEND_*`.
//!
//! The backend is a table of `extern "C"` functions over a scripted context
//! with one plane, so a frame of two layers fits only with a composition.
//! The blender is a C-ABI function over buffers in host memory (`Vec<u32>`
//! of premultiplied ARGB8888 pixels) that blends premultiplied source over
//! destination with an exact integer rounding. Host only; no device, and
//! nothing here says how a display controller or a mapped DMA-BUF behaves.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{null, null_mut};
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

fn expected_composition(x: i32, y: i32) -> Composition {
    let mut sources = [BlendSource::default(); 15];
    sources[0] = BlendSource {
        layer: 1,
        source: rect(0, 0, UW, UH),
        destination: rect(x, y, UW, UH),
    };
    Composition {
        sources,
        destination_layer: 0,
        source_count: 1,
        blended: MASK_U,
        has_composition: 1,
    }
}

// ---- the flag ----------------------------------------------------------------

#[test]
fn register_buffer_flags_accepts_the_known_flag_and_refuses_others() {
    let mut f = Fixture::bare();
    assert_eq!(
        f.register(5, info(W, H, XRGB8888), CE_BUFFER_FLAG_ENGINE_WRITABLE),
        CE_OK
    );
    assert_eq!(f.state(5), 0);
    assert_eq!(f.register(6, info(W, H, XRGB8888), 0), CE_OK);
    for bad in [
        1 << 1,
        1 << 31,
        u32::MAX,
        CE_BUFFER_FLAG_ENGINE_WRITABLE | 1 << 5,
    ] {
        assert_eq!(
            f.register(7, info(W, H, XRGB8888), bad),
            CE_ERR_INVALID_ARGUMENT,
            "flags {bad:#x}"
        );
        assert_eq!(f.state(7), -1, "nothing registered for flags {bad:#x}");
    }
    // A duplicate is refused as by ce_register_buffer.
    assert_eq!(
        f.register(5, info(W, H, XRGB8888), CE_BUFFER_FLAG_ENGINE_WRITABLE),
        CE_ERR_DUPLICATE_BUFFER
    );
}

#[test]
fn register_buffer_flags_refuses_null_pointers() {
    let f = Fixture::bare();
    let i = info(W, H, XRGB8888);
    // SAFETY: null pointers are part of the contract; the rest are live.
    unsafe {
        assert_eq!(
            ce_register_buffer_flags(null_mut(), 1, (&i as *const BufferInfo).cast(), 0),
            CE_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            ce_register_buffer_flags(f.engine, 1, null(), CE_BUFFER_FLAG_ENGINE_WRITABLE),
            CE_ERR_INVALID_ARGUMENT
        );
    }
    assert_eq!(f.state(1), -1);
}

#[test]
fn without_the_flag_nothing_is_composed() {
    let mut f = Fixture::new(0, true);
    let (status, composition, info) = f.validate(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_ne!(info.reasons & CE_REJECT_COMPOSE_WRITABLE, 0, "{info:?}");
    assert_eq!(composition, Composition::sentinel(), "written on failure");
}

// ---- the mask and the composition query ---------------------------------------

#[test]
fn validate_mask_reports_the_composition() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, false);
    let (status, composition, info) = f.validate(&scene(10, 20), MASK_U);
    assert_eq!(status, CE_OK, "{info:?}");
    assert_eq!(info, ErrorInfo::default());
    assert_eq!(composition, expected_composition(10, 20));
    // Planning wrote nothing and needs no blender.
    assert!(f.blender.calls.is_empty());
    assert_eq!(f.d_pixel(10, 20), BACKGROUND);
    assert_eq!(f.state(BUF_D), READY);
    // ce_composition may be NULL.
    let layers = scene(10, 20);
    let frame = frame(&layers);
    // SAFETY: the engine is live; the frame is a live local.
    let status = unsafe {
        ce_validate_mask(
            f.engine,
            (&frame as *const Frame).cast(),
            MASK_U,
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(status, CE_OK);
}

#[test]
fn a_frame_that_fits_has_no_composition() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, false);
    let (status, composition, _) = f.validate(&scene(0, 0)[..1], CE_COMPOSE_MASK_ALL);
    assert_eq!(status, CE_OK);
    let mut empty = Composition::sentinel();
    empty.sources = [BlendSource::default(); 15];
    empty.destination_layer = 0;
    empty.source_count = 0;
    empty.blended = 0;
    empty.has_composition = 0;
    assert_eq!(composition, empty, "written in full, all zero");
}

#[test]
fn the_mask_decides_which_layers_may_be_blended() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    // No mask: as ce_present, the second layer has no plane.
    let (status, _, info) = f.validate(&scene(4, 4), 0);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_eq!(info.layer, 1);
    // The destination alone in the mask is not enough.
    let (status, _, info) = f.validate(&scene(4, 4), 1 << 0);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_ne!(info.reasons & CE_REJECT_COMPOSE_MASK, 0, "{info:?}");
    // Bits of layers the frame does not have are ignored.
    let (status, composition, _) = f.validate(&scene(4, 4), CE_COMPOSE_MASK_ALL);
    assert_eq!(status, CE_OK);
    assert_eq!(composition, expected_composition(4, 4));
    // ce_present keeps planning without a mask.
    let layers = scene(4, 4);
    let frame = frame(&layers);
    // SAFETY: the engine is live; the frame is a live local.
    let status = unsafe {
        ce_present(
            f.engine,
            (&frame as *const Frame).cast(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert!(f.blender.calls.is_empty());
}

#[test]
fn a_mask_bit_beyond_the_layer_limit_is_refused() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    for bad in [1 << 16, 1 << 31, u32::MAX, MASK_U | 1 << 20] {
        let (status, composition, info) = f.validate(&scene(4, 4), bad);
        assert_eq!(status, CE_ERR_INVALID_ARGUMENT, "mask {bad:#x}");
        assert_eq!(info.layer, 0);
        assert_eq!(composition, Composition::sentinel());
        let (status, submission, composition, _) = f.present(&scene(4, 4), bad);
        assert_eq!(status, CE_ERR_INVALID_ARGUMENT, "mask {bad:#x}");
        assert_eq!(submission, u64::MAX);
        assert_eq!(composition, Composition::sentinel());
    }
    assert!(f.blender.calls.is_empty());
    assert_eq!(f.ctx.commits, 0);
}

// ---- the blender table -------------------------------------------------------

#[test]
fn present_mask_blends_through_the_table_then_commits() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    let (status, submission, composition, info) = f.present(&scene(10, 20), MASK_U);
    assert_eq!(status, CE_OK, "{info:?}");
    assert_ne!(submission, u64::MAX);
    assert_eq!(composition, expected_composition(10, 20));
    assert_eq!(f.ctx.commits, 1);
    // One call, with the operation the plan describes.
    assert_eq!(
        f.blender.calls,
        vec![(
            BUF_D,
            vec![BlendOp {
                src: BUF_U,
                src_rect: rect(0, 0, UW, UH),
                dst_rect: rect(10, 20, UW, UH),
                alpha: CE_ALPHA_OPAQUE,
                blend: BLEND_PREMULTIPLIED,
            }]
        )]
    );
    // The covered pixels hold the blend, the others the background.
    let blended = over(OVERLAY, BACKGROUND, CE_ALPHA_OPAQUE);
    assert_ne!(blended, BACKGROUND);
    for y in 0..H {
        for x in 0..W {
            let inside = (10..10 + UW).contains(&x) && (20..20 + UH).contains(&y);
            let want = if inside { blended } else { BACKGROUND };
            assert_eq!(f.d_pixel(x, y), want, "pixel ({x}, {y})");
        }
    }
    // The overlay is released when the blend returns, before any latch; D
    // is submitted.
    let events = f.events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!((events[0].kind, events[0].buffer), (EV_RELEASED, BUF_U));
    assert_eq!(f.state(BUF_U), READY);
    assert_eq!(f.state(BUF_D), SUBMITTED);
    f.ctx.vsync();
    let events = f.events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(
        (events[0].kind, events[0].submission),
        (EV_PRESENTED, submission)
    );
}

#[test]
fn a_layer_alpha_reaches_the_blender() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    let mut layers = scene(0, 0);
    layers[1].alpha = 0x8000;
    let (status, ..) = f.present(&layers, MASK_U);
    assert_eq!(status, CE_OK);
    assert_eq!(f.blender.calls[0].1[0].alpha, 0x8000);
    assert_eq!(f.d_pixel(0, 0), over(OVERLAY, BACKGROUND, 0x8000));
}

#[test]
fn no_blender_is_its_own_code_and_writes_nothing() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, false);
    let (status, submission, composition, _) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_ERR_NO_BLENDER);
    assert_eq!(submission, u64::MAX);
    assert_eq!(composition, Composition::sentinel());
    assert_eq!(f.ctx.commits, 0);
    assert_eq!(f.d_pixel(4, 4), BACKGROUND);
    assert!(f.events().is_empty());
    // Nothing is blended, so the frame goes through once a blender is set.
    assert_eq!(f.set_blender(Some(host_blend)), CE_OK);
    let (status, ..) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_OK);
}

#[test]
fn already_blended_after_a_failed_commit_until_the_producer_redraws() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    // The blend happens, then the backend refuses the commit.
    f.ctx.fail_commit = Some(CE_ERR_BACKEND_BUSY);
    let (status, submission, composition, _) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_ERR_BACKEND_BUSY);
    assert_eq!(submission, u64::MAX);
    assert_eq!(composition, Composition::sentinel());
    assert_eq!(f.blender.calls.len(), 1);
    let blended = f.d_pixel(4, 4);
    assert_ne!(blended, BACKGROUND);
    // The overlay was released all the same.
    let events = f.events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!((events[0].kind, events[0].buffer), (EV_RELEASED, BUF_U));

    // Another frame into D: refused, nothing written.
    let (status, _, _, info) = f.present(&scene(20, 10), MASK_U);
    assert_eq!(status, CE_ERR_ALREADY_BLENDED);
    assert_eq!(info.buffer, BUF_D);
    assert_eq!(f.blender.calls.len(), 1);
    assert_eq!(f.d_pixel(20, 10), BACKGROUND);

    // The same frame again: committed without blending twice.
    let (status, ..) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_OK);
    assert_eq!(f.blender.calls.len(), 1, "blended twice");
    assert_eq!(f.d_pixel(4, 4), blended);
    f.ctx.vsync();
    f.events();

    // Still refused while D is on screen and not redrawn.
    let (status, ..) = f.present(&scene(20, 10), MASK_U);
    assert_eq!(status, CE_ERR_ALREADY_BLENDED);
    // Take D off the display (U alone), so that its producer can redraw it;
    // then it may be blended again.
    let only_u = [layer(
        BUF_U,
        rect(0, 0, UW, UH),
        rect(0, 0, UW, UH),
        0,
        BLEND_PREMULTIPLIED,
    )];
    let (status, ..) = f.present(&only_u, 0);
    assert_eq!(status, CE_OK);
    f.ctx.vsync();
    f.events();
    f.redraw_d();
    let (status, ..) = f.present(&scene(20, 10), MASK_U);
    assert_eq!(status, CE_OK);
    assert_eq!(f.blender.calls.len(), 2);
    assert_eq!(f.d_pixel(20, 10), blended);
    assert_eq!(f.d_pixel(4, 4), BACKGROUND);
}

#[test]
fn blender_errors_have_their_own_codes() {
    let cases: [(i64, i32, u32, i32); 7] = [
        // (returned, status, info.buffer, info.platform)
        (
            i64::from(CE_ERR_BLEND_UNSUPPORTED),
            CE_ERR_BLEND_UNSUPPORTED,
            0,
            0,
        ),
        (
            i64::from(CE_ERR_BLEND_UNKNOWN_BUFFER),
            CE_ERR_BLEND_UNKNOWN_BUFFER,
            BUF_D,
            0,
        ),
        (-1234, CE_ERR_BLEND_PLATFORM, 0, -1234),
        (
            i64::from(CE_ERR_BLEND_PLATFORM),
            CE_ERR_BLEND_PLATFORM,
            0,
            CE_ERR_BLEND_PLATFORM,
        ),
        (
            i64::from(CE_ERR_NO_BLENDER),
            CE_ERR_BLEND_PLATFORM,
            0,
            CE_ERR_NO_BLENDER,
        ),
        (i64::MIN, CE_ERR_BLEND_PLATFORM, 0, i32::MIN),
        (i64::from(u32::MAX) + 1, CE_ERR_BLEND_PLATFORM, 0, 0),
    ];
    for (returned, status_want, buffer, platform) in cases {
        let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
        f.blender.forced = Some(returned);
        let (status, submission, _, info) = f.present(&scene(4, 4), MASK_U);
        assert_eq!(status, status_want, "blender returned {returned}");
        assert_eq!(
            (info.buffer, info.platform),
            (buffer, platform),
            "blender returned {returned}"
        );
        assert_eq!(submission, u64::MAX);
        assert_eq!(f.ctx.commits, 0, "committed after a failed blend");
        // A failed blend counts: another frame into D is refused.
        f.blender.forced = None;
        let (status, ..) = f.present(&scene(8, 8), MASK_U);
        assert_eq!(
            status, CE_ERR_ALREADY_BLENDED,
            "blender returned {returned}"
        );
    }
    // UINT32_MAX itself is a count.
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    f.blender.forced = Some(i64::from(u32::MAX));
    let (status, ..) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_OK);
}

#[test]
fn set_blender_validates_its_arguments_and_changes_nothing_when_refusing() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    let good = CBlender {
        user: (&raw mut *f.blender).cast(),
        blend: Some(host_blend),
    };
    let no_fn = CBlender {
        user: null_mut(),
        blend: None,
    };
    // SAFETY: null and wrong-size arguments are part of the contract; the
    // tables are live locals and their blender outlives the engine.
    unsafe {
        assert_eq!(
            ce_set_blender(
                null_mut(),
                (&good as *const CBlender).cast(),
                size_of::<CBlender>()
            ),
            CE_ERR_INVALID_ARGUMENT
        );
        for size in [
            0,
            size_of::<CBlender>() - 1,
            size_of::<CBlender>() + 1,
            usize::MAX,
        ] {
            assert_eq!(
                ce_set_blender(f.engine, (&good as *const CBlender).cast(), size),
                CE_ERR_INVALID_ARGUMENT,
                "size {size}"
            );
        }
        assert_eq!(
            ce_set_blender(
                f.engine,
                (&no_fn as *const CBlender).cast(),
                size_of::<CBlender>()
            ),
            CE_ERR_INVALID_ARGUMENT
        );
    }
    // The blender set by the fixture is still there.
    let (status, ..) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_OK);
    assert_eq!(f.blender.calls.len(), 1);

    // NULL removes it, whatever the size.
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    // SAFETY: a null table is part of the contract.
    assert_eq!(unsafe { ce_set_blender(f.engine, null(), 0) }, CE_OK);
    let (status, ..) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_ERR_NO_BLENDER);
}

#[test]
fn a_null_user_pointer_is_passed_as_is() {
    unsafe extern "C" fn counts(
        user: *mut c_void,
        _dst: u32,
        _ops: *const BlendOp,
        n: usize,
    ) -> i64 {
        assert!(user.is_null());
        n as i64
    }
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, false);
    let table = CBlender {
        user: null_mut(),
        blend: Some(counts),
    };
    // SAFETY: the engine is live; the table is a live local.
    let set = unsafe {
        ce_set_blender(
            f.engine,
            (&table as *const CBlender).cast(),
            size_of::<CBlender>(),
        )
    };
    assert_eq!(set, CE_OK);
    let (status, ..) = f.present(&scene(4, 4), MASK_U);
    assert_eq!(status, CE_OK);
}

// ---- null and malformed arguments ------------------------------------------

#[test]
fn null_and_malformed_frames_are_refused_before_anything_changes() {
    let f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    let layers = scene(4, 4);
    let good = frame(&layers);
    let null_layers = Frame {
        layers: null(),
        layer_count: 2,
        output: OUT,
    };
    let too_many = Frame {
        layers: null(),
        layer_count: CE_MAX_LAYERS + 1,
        output: OUT,
    };
    let mut bad_blend = layers;
    bad_blend[1].blend = 7;
    let bad_blend_frame = frame(&bad_blend);
    let mut bad_transform = layers;
    bad_transform[0].transform = 9;
    let bad_transform_frame = frame(&bad_transform);

    let cases: [(*mut ce_engine, *const Frame, i32, u32); 6] = [
        (null_mut(), &good, CE_ERR_INVALID_ARGUMENT, 0),
        (f.engine, null(), CE_ERR_INVALID_ARGUMENT, 0),
        (f.engine, &null_layers, CE_ERR_INVALID_ARGUMENT, 0),
        (f.engine, &too_many, CE_ERR_TOO_MANY_LAYERS, 0),
        (f.engine, &bad_blend_frame, CE_ERR_INVALID_ARGUMENT, 1),
        (f.engine, &bad_transform_frame, CE_ERR_INVALID_ARGUMENT, 0),
    ];
    for (index, (engine, frame, want, layer)) in cases.into_iter().enumerate() {
        let mut composition = Composition::sentinel();
        let mut info = ErrorInfo::default();
        // SAFETY: every pointer is null or a live local.
        let status = unsafe {
            ce_validate_mask(
                engine,
                frame.cast(),
                MASK_U,
                (&raw mut composition).cast(),
                (&raw mut info).cast(),
            )
        };
        assert_eq!(
            (status, info.status, info.layer),
            (want, want, layer),
            "validate case {index}"
        );
        assert_eq!(
            composition,
            Composition::sentinel(),
            "validate case {index}"
        );

        let mut submission = u64::MAX;
        // SAFETY: as above.
        let status = unsafe {
            ce_present_mask(
                engine,
                frame.cast(),
                MASK_U,
                &mut submission,
                (&raw mut composition).cast(),
                (&raw mut info).cast(),
            )
        };
        assert_eq!(
            (status, info.status, info.layer),
            (want, want, layer),
            "present case {index}"
        );
        assert_eq!(submission, u64::MAX, "present case {index}");
        assert_eq!(composition, Composition::sentinel(), "present case {index}");
        // info may be NULL too.
        // SAFETY: as above.
        let status = unsafe {
            ce_present_mask(
                engine,
                frame.cast(),
                MASK_U,
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(status, want, "present case {index}, no outputs");
    }
    assert!(f.blender.calls.is_empty());
    assert_eq!(f.ctx.commits, 0);
    assert_eq!(f.state(BUF_D), READY);
    assert_eq!(f.state(BUF_U), READY);
}

#[test]
fn an_unregistered_buffer_is_reported_as_before() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    let mut layers = scene(4, 4);
    layers[1].buffer = 77;
    let (status, _, info) = f.validate(&layers, MASK_U);
    assert_eq!(status, CE_ERR_UNKNOWN_BUFFER);
    assert_eq!((info.layer, info.buffer), (1, 77));
}

#[test]
fn zero_layers_with_null_layers_present_nothing() {
    let mut f = Fixture::new(CE_BUFFER_FLAG_ENGINE_WRITABLE, true);
    let (status, submission, composition, _) = f.present(&[], CE_COMPOSE_MASK_ALL);
    assert_eq!(status, CE_OK);
    assert_ne!(submission, u64::MAX);
    assert_eq!(composition.has_composition, 0);
    assert!(f.blender.calls.is_empty());
}
