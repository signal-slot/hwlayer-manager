//! Several pre-compositions per frame through the C API
//! (`ce_set_max_compositions`, `ce_validate_multi`, `ce_present_multi`;
//! `docs/precomposition-q10-multi.md`, Recommendation (ii)), driven as a C
//! caller would: C-layout structures, a scripted backend table over two
//! fixed planes and a blender table over host memory. The adversarial orders
//! of the note: two compositions in one frame, a failure of the second
//! blend, a commit failure after both blends and its retry, an output array
//! too small. Also that `ce_validate_mask` and `ce_present_mask` keep their
//! behaviour at the default and report the bottom composition above it.
//!
//! Only observable C results are asserted: return codes, out-parameters,
//! the order of callback calls, events and the host pixels. Host only;
//! nothing here says how a display controller behaves.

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
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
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

    /// What the header promises for an entry without a composition.
    fn zero() -> Self {
        Self {
            sources: [BlendSource::default(); 15],
            destination_layer: 0,
            source_count: 0,
            blended: 0,
            has_composition: 0,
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

const OUT: u32 = 0;
const W: u32 = 64;
const H: u32 = 48;
/// Lower destination: the whole output, engine-writable.
const D1: u32 = 1;
/// Upper destination: the right half of the output, engine-writable.
const D2: u32 = 2;
/// The overlays over D1 and over D2.
const U1: u32 = 3;
const U2: u32 = 4;
const UW: u32 = 12;
const UH: u32 = 8;
/// Where D2 is shown.
const D2_X: i32 = W as i32 / 2;

const BG1: u32 = 0xFF20_4060;
const BG2: u32 = 0xFF60_4020;
const OVER1: u32 = 0x8080_0000;
const OVER2: u32 = 0x8000_0080;

/// U1 and U2 may be blended; D2 (layer 2) only as a destination.
const MASK: u32 = (1 << 1) | (1 << 3);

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

/// Two fixed planes, zpos 0 and 1, XRGB and ARGB, opaque and premultiplied.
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
    out.plane_count = 2;
    for (index, slot) in out.planes.iter_mut().take(2).enumerate() {
        // SAFETY: every field of `PlaneCaps` is a plain integer.
        let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
        plane.id = 10 + index as u32;
        plane.kind = u8::from(index != 0);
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
        plane.zpos_min = index as i32;
        plane.zpos_max = index as i32;
        plane.blend_modes = 0b11;
        plane.transforms = 1;
        *slot = plane;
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
    /// The next call into this destination writes its first row, then
    /// returns this code: a blend that fails half-way.
    fail_on: Option<(u32, i64)>,
}

/// The premultiplied "over" of one pixel at full layer alpha, rounded to
/// nearest: `s + d * (255 - a) / 255` per channel.
fn over(src: u32, dst: u32) -> u32 {
    let a = src >> 24;
    let mut out = 0;
    for shift in [24, 16, 8, 0] {
        let s = (src >> shift) & 0xFF;
        let d = (dst >> shift) & 0xFF;
        out |= (s + (d * (255 - a) + 127) / 255).min(255) << shift;
    }
    out
}

impl HostBlender {
    fn blend(&mut self, dst: u32, ops: &[BlendOp]) -> i64 {
        self.calls.push((dst, ops.to_vec()));
        let failing = match self.fail_on {
            Some((buffer, code)) if buffer == dst => {
                self.fail_on = None;
                Some(code)
            }
            _ => None,
        };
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
                        over(px, d.data[at])
                    };
                    written += 1;
                }
                if let Some(code) = failing {
                    return code;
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

/// The result of one `_multi` call, as the caller sees it.
struct Multi {
    status: i32,
    submission: u64,
    out: Vec<Composition>,
    written: u32,
    info: ErrorInfo,
}

/// `written` before the call: the library never writes it.
const UNWRITTEN: u32 = 0xBEEF;

impl Fixture {
    /// D1, D2 (engine-writable), U1 and U2 registered, drawn and finished;
    /// the host blender holds their pixels and is set. The engine is at its
    /// default of one composition.
    fn new() -> Self {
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
        let mut f = Fixture {
            _storage: storage,
            ctx,
            blender: Box::default(),
            engine,
        };
        let writable = CE_BUFFER_FLAG_ENGINE_WRITABLE;
        f.add(D1, W, H, XRGB8888, writable, BG1);
        f.add(D2, W / 2, H, XRGB8888, writable, BG2);
        f.add(U1, UW, UH, ARGB8888, 0, OVER1);
        f.add(U2, UW, UH, ARGB8888, 0, OVER2);
        let table = CBlender {
            user: (&raw mut *f.blender).cast(),
            blend: Some(host_blend),
        };
        // SAFETY: the engine is live; the table is a live local, and the
        // blender it names is boxed and outlives the engine.
        let status = unsafe {
            ce_set_blender(
                f.engine,
                (&table as *const CBlender).cast(),
                size_of::<CBlender>(),
            )
        };
        assert_eq!(status, CE_OK);
        f
    }

    /// The fixture with two compositions allowed.
    fn two() -> Self {
        let mut f = Self::new();
        assert_eq!(f.set_max(2), CE_OK);
        f
    }

    fn add(&mut self, buffer: u32, width: u32, height: u32, format: u32, flags: u32, colour: u32) {
        let info = info(width, height, format);
        // SAFETY: the engine is live; `info` is a live local.
        let status = unsafe {
            ce_register_buffer_flags(
                self.engine,
                buffer,
                (&info as *const BufferInfo).cast(),
                flags,
            )
        };
        assert_eq!(status, CE_OK);
        self.blender.buffers.insert(
            buffer,
            Pixels {
                width,
                data: vec![colour; (width * height) as usize],
            },
        );
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write(self.engine, buffer) }, CE_OK);
    }

    fn set_max(&mut self, n: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_set_max_compositions(self.engine, n) }
    }

    /// The producer redraws `buffer`: begin, repaint, finish.
    fn redraw(&mut self, buffer: u32, colour: u32) {
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_begin_write(self.engine, buffer) }, CE_OK);
        self.blender
            .buffers
            .get_mut(&buffer)
            .unwrap()
            .data
            .fill(colour);
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write(self.engine, buffer) }, CE_OK);
    }

    fn validate_multi(&mut self, layers: &[Layer], out_count: usize) -> Multi {
        let frame = frame(layers);
        let mut out = vec![Composition::sentinel(); out_count.max(1)];
        let mut written = UNWRITTEN;
        let mut info = ErrorInfo {
            status: 12345,
            ..ErrorInfo::default()
        };
        // SAFETY: the engine is live; `out` holds at least `out_count`
        // entries; every other pointer is a live local.
        let status = unsafe {
            ce_validate_multi(
                self.engine,
                (&frame as *const Frame).cast(),
                MASK,
                out.as_mut_ptr().cast(),
                out_count,
                &mut written,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status);
        Multi {
            status,
            submission: u64::MAX,
            out,
            written,
            info,
        }
    }

    fn present_multi(&mut self, layers: &[Layer], out_count: usize) -> Multi {
        let frame = frame(layers);
        let mut out = vec![Composition::sentinel(); out_count.max(1)];
        let mut written = UNWRITTEN;
        let mut submission = u64::MAX;
        let mut info = ErrorInfo {
            status: 12345,
            ..ErrorInfo::default()
        };
        // SAFETY: as in `validate_multi`.
        let status = unsafe {
            ce_present_multi(
                self.engine,
                (&frame as *const Frame).cast(),
                MASK,
                &mut submission,
                out.as_mut_ptr().cast(),
                out_count,
                &mut written,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status);
        Multi {
            status,
            submission,
            out,
            written,
            info,
        }
    }

    fn present_mask(&mut self, layers: &[Layer]) -> (i32, u64, Composition, ErrorInfo) {
        let frame = frame(layers);
        let mut submission = u64::MAX;
        let mut composition = Composition::sentinel();
        let mut info = ErrorInfo::default();
        // SAFETY: the engine is live; every pointer is a live local.
        let status = unsafe {
            ce_present_mask(
                self.engine,
                (&frame as *const Frame).cast(),
                MASK,
                &mut submission,
                (&raw mut composition).cast(),
                (&raw mut info).cast(),
            )
        };
        (status, submission, composition, info)
    }

    fn validate_mask(&mut self, layers: &[Layer]) -> (i32, Composition, ErrorInfo) {
        let frame = frame(layers);
        let mut composition = Composition::sentinel();
        let mut info = ErrorInfo::default();
        // SAFETY: the engine is live; every pointer is a live local.
        let status = unsafe {
            ce_validate_mask(
                self.engine,
                (&frame as *const Frame).cast(),
                MASK,
                (&raw mut composition).cast(),
                (&raw mut info).cast(),
            )
        };
        (status, composition, info)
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

    /// The destinations of the blender calls so far, in order.
    fn calls(&self) -> Vec<u32> {
        self.blender.calls.iter().map(|(dst, _)| *dst).collect()
    }

    fn pixel(&self, buffer: u32, x: u32, y: u32) -> u32 {
        let pixels = &self.blender.buffers[&buffer];
        pixels.data[(y * pixels.width + x) as usize]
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

fn overlay(buffer: u32, x: i32, y: i32, z: i32) -> Layer {
    layer(
        buffer,
        rect(0, 0, UW, UH),
        rect(x, y, UW, UH),
        z,
        BLEND_PREMULTIPLIED,
    )
}

/// D1 with U1 at (4, 6) over it, D2 over the right half with U2 over it at
/// (D2_X + 8, 20). D2 is not in the mask, so one composition leaves three
/// layers for two planes.
fn layers() -> [Layer; 4] {
    [
        layer(D1, rect(0, 0, W, H), rect(0, 0, W, H), 0, BLEND_OPAQUE),
        overlay(U1, 4, 6, 1),
        layer(
            D2,
            rect(0, 0, W / 2, H),
            rect(D2_X, 0, W / 2, H),
            2,
            BLEND_OPAQUE,
        ),
        overlay(U2, D2_X + 8, 20, 3),
    ]
}

/// D1, U1 and D2: one composition places it on two planes.
fn one_run_layers() -> [Layer; 3] {
    let l = layers();
    [l[0], l[1], l[2]]
}

fn source(layer: u32, x: i32, y: i32) -> BlendSource {
    BlendSource {
        layer,
        source: rect(0, 0, UW, UH),
        destination: rect(x, y, UW, UH),
    }
}

/// The C form of the composition of U1 into D1.
fn low() -> Composition {
    let mut c = Composition::zero();
    c.sources[0] = source(1, 4, 6);
    c.destination_layer = 0;
    c.source_count = 1;
    c.blended = 1 << 1;
    c.has_composition = 1;
    c
}

/// The C form of the composition of U2 into D2, in D2's own pixels.
fn high() -> Composition {
    let mut c = Composition::zero();
    c.sources[0] = source(3, 8, 20);
    c.destination_layer = 2;
    c.source_count = 1;
    c.blended = 1 << 3;
    c.has_composition = 1;
    c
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

fn released(buffer: u32) -> Event {
    Event {
        submission: 0,
        output: 0,
        buffer,
        kind: EV_RELEASED,
    }
}

/// Every pixel under U1 in D1 and under U2 in D2 is blended exactly once,
/// and the pixels next to them are untouched.
fn assert_blended_once(f: &Fixture) {
    for (dx, dy) in [(0, 0), (UW - 1, UH - 1)] {
        assert_eq!(f.pixel(D1, 4 + dx, 6 + dy), over(OVER1, BG1));
        assert_eq!(f.pixel(D2, 8 + dx, 20 + dy), over(OVER2, BG2));
    }
    assert_eq!(f.pixel(D1, 3, 6), BG1);
    assert_eq!(f.pixel(D2, 7, 20), BG2);
}

// ---- the opt-in ------------------------------------------------------------

#[test]
fn set_max_compositions_takes_one_to_the_maximum_only() {
    let mut f = Fixture::new();
    // SAFETY: a null engine is refused before anything is read.
    assert_eq!(
        unsafe { ce_set_max_compositions(null_mut(), 1) },
        CE_ERR_INVALID_ARGUMENT
    );
    for n in [0, CE_MAX_COMPOSITIONS as u32 + 1, u32::MAX] {
        assert_eq!(f.set_max(n), CE_ERR_INVALID_ARGUMENT, "n = {n}");
    }
    // The refused values changed nothing: still 1, so one entry suffices
    // and the frame of two runs is refused.
    let r = f.validate_multi(&layers(), 1);
    assert_eq!(r.status, CE_ERR_NO_PLANE);
    for n in 1..=CE_MAX_COMPOSITIONS as u32 {
        assert_eq!(f.set_max(n), CE_OK, "n = {n}");
    }
    // At 2 one entry no longer suffices; a refused 0 keeps it at 2.
    assert_eq!(f.set_max(0), CE_ERR_INVALID_ARGUMENT);
    assert_eq!(
        f.validate_multi(&layers(), 1).status,
        CE_ERR_INVALID_ARGUMENT
    );
    // Back to 1: refused again, as by default.
    assert_eq!(f.set_max(1), CE_OK);
    assert_eq!(f.validate_multi(&layers(), 1).status, CE_ERR_NO_PLANE);
    assert!(f.calls().is_empty());
}

#[test]
fn default_keeps_one_composition_on_every_entry_point() {
    let mut f = Fixture::new();
    // Two separated runs: refused, with nothing written.
    let r = f.validate_multi(&layers(), 1);
    assert_eq!(r.status, CE_ERR_NO_PLANE);
    assert_eq!(r.out, [Composition::sentinel()]);
    assert_eq!(r.written, UNWRITTEN);
    // The reasons carry no COMPOSE_BELOW at the default.
    assert_eq!(r.info.reasons & CE_REJECT_COMPOSE_BELOW, 0);
    let (status, ..) = f.validate_mask(&layers());
    assert_eq!(status, CE_ERR_NO_PLANE);
    let (status, submission, composition, _) = f.present_mask(&layers());
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_eq!(submission, u64::MAX);
    assert_eq!(composition, Composition::sentinel());
    assert!(f.calls().is_empty());

    // One run: the same composition from `_mask` and `_multi`, and spare
    // entries are zeroed.
    let (status, composition, _) = f.validate_mask(&one_run_layers());
    assert_eq!(status, CE_OK);
    assert_eq!(composition, low());
    let r = f.validate_multi(&one_run_layers(), 3);
    assert_eq!(r.status, CE_OK);
    assert_eq!(r.written, 1);
    assert_eq!(r.out, [low(), Composition::zero(), Composition::zero()]);
    let r = f.present_multi(&one_run_layers(), 1);
    assert_eq!(r.status, CE_OK, "{:?}", r.info);
    assert_eq!(r.written, 1);
    assert_eq!(r.out, [low()]);
    assert_ne!(r.submission, u64::MAX);
    assert_eq!(f.calls(), [D1]);
}

// ---- two compositions in one frame ----------------------------------------

#[test]
fn validate_multi_reports_two_compositions_and_blends_nothing() {
    let mut f = Fixture::two();
    let r = f.validate_multi(&layers(), 2);
    assert_eq!(r.status, CE_OK, "{:?}", r.info);
    assert_eq!(r.written, 2);
    assert_eq!(r.out, [low(), high()]);
    // A larger array: the rest is zeroed.
    let r = f.validate_multi(&layers(), 4);
    assert_eq!(r.written, 2);
    assert_eq!(
        r.out,
        [low(), high(), Composition::zero(), Composition::zero()]
    );
    // `written` may be null.
    let frame = frame(&layers());
    let mut out = [Composition::sentinel(); 2];
    // SAFETY: the engine is live; `out` holds two entries.
    let status = unsafe {
        ce_validate_multi(
            f.engine,
            (&frame as *const Frame).cast(),
            MASK,
            out.as_mut_ptr().cast(),
            2,
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(status, CE_OK);
    assert_eq!(out, [low(), high()]);
    // `ce_validate_mask` reports the bottom one of the same plan.
    let (status, composition, _) = f.validate_mask(&layers());
    assert_eq!(status, CE_OK);
    assert_eq!(composition, low());
    assert!(f.calls().is_empty());
    assert_eq!(f.ctx.commits, 0);
    assert!(f.events().is_empty());
}

#[test]
fn two_compositions_are_blended_bottom_first_and_reported() {
    let mut f = Fixture::two();
    let r = f.present_multi(&layers(), 2);
    assert_eq!(r.status, CE_OK, "{:?}", r.info);
    assert_ne!(r.submission, u64::MAX);
    assert_eq!(r.written, 2);
    assert_eq!(r.out, [low(), high()]);
    // Once per composition, bottom first, each with its own operations.
    assert_eq!(
        f.blender.calls,
        [(D1, vec![op(U1, 4, 6)]), (D2, vec![op(U2, 8, 20)])]
    );
    assert_eq!(f.ctx.commits, 1);
    assert_blended_once(&f);
    // Both overlays are free when the blends return, before any latch.
    assert_eq!(f.events(), [released(U1), released(U2)]);
    f.ctx.vsync();
    assert_eq!(
        f.events(),
        [Event {
            submission: r.submission,
            output: OUT,
            buffer: 0,
            kind: EV_PRESENTED,
        }]
    );
}

#[test]
fn present_mask_above_one_blends_both_and_reports_the_bottom_one() {
    let mut f = Fixture::two();
    let (status, submission, composition, info) = f.present_mask(&layers());
    assert_eq!(status, CE_OK, "{info:?}");
    assert_ne!(submission, u64::MAX);
    assert_eq!(composition, low());
    assert_eq!(f.calls(), [D1, D2]);
    assert_blended_once(&f);
}

#[test]
fn an_output_array_too_small_is_refused_before_anything_happens() {
    let mut f = Fixture::two();
    for out_count in [0, 1] {
        let r = f.present_multi(&layers(), out_count);
        assert_eq!(r.status, CE_ERR_INVALID_ARGUMENT, "out_count {out_count}");
        assert_eq!(r.submission, u64::MAX);
        assert_eq!(r.written, UNWRITTEN);
        assert_eq!(r.out, [Composition::sentinel()]);
        let r = f.validate_multi(&layers(), out_count);
        assert_eq!(r.status, CE_ERR_INVALID_ARGUMENT);
        assert_eq!(r.written, UNWRITTEN);
        assert_eq!(r.out, [Composition::sentinel()]);
    }
    // Even a frame one composition places: the check is on the maximum,
    // not on the plan.
    let r = f.present_multi(&one_run_layers(), 1);
    assert_eq!(r.status, CE_ERR_INVALID_ARGUMENT);
    // A null array.
    let frame = frame(&layers());
    let mut written = UNWRITTEN;
    // SAFETY: the engine is live; the null array is refused before use.
    let status = unsafe {
        ce_present_multi(
            f.engine,
            (&frame as *const Frame).cast(),
            MASK,
            null_mut(),
            null_mut(),
            2,
            &mut written,
            null_mut(),
        )
    };
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
    assert_eq!(written, UNWRITTEN);
    // Nothing was planned, blended, committed or released.
    assert!(f.calls().is_empty());
    assert_eq!(f.ctx.commits, 0);
    assert!(f.events().is_empty());
    assert_eq!(f.pixel(D1, 4, 6), BG1);
    // The same call with room for two succeeds.
    assert_eq!(f.present_multi(&layers(), 2).status, CE_OK);
}

// ---- adversarial orders ------------------------------------------------------

#[test]
fn a_failure_of_the_second_blend_stops_there_and_is_retried_after_a_redraw() {
    let mut f = Fixture::two();
    f.blender.fail_on = Some((D2, -5));
    let r = f.present_multi(&layers(), 2);
    assert_eq!(r.status, CE_ERR_BLEND_PLATFORM);
    assert_eq!(r.info.platform, -5);
    assert_eq!(r.submission, u64::MAX);
    assert_eq!(r.written, UNWRITTEN);
    assert_eq!(r.out, [Composition::sentinel(); 2]);
    assert_eq!(f.calls(), [D1, D2]);
    assert_eq!(f.ctx.commits, 0, "no commit after a failed blend");
    // Both blends read their overlay: both are released, once.
    assert_eq!(f.events(), [released(U1), released(U2)]);

    // The same frame again: D2 counts as blended, D1 holds this very
    // composition; refused with D2 named and nothing blended.
    let r = f.present_multi(&layers(), 2);
    assert_eq!(r.status, CE_ERR_ALREADY_BLENDED);
    assert_eq!(r.info.buffer, D2);
    assert_eq!(f.calls().len(), 2);
    assert!(f.events().is_empty());

    // Once D2's producer redraws it, the same frame commits, blending D2
    // only.
    f.redraw(D2, BG2);
    let r = f.present_multi(&layers(), 2);
    assert_eq!(r.status, CE_OK, "{:?}", r.info);
    assert_eq!(r.written, 2);
    assert_eq!(r.out, [low(), high()]);
    assert_eq!(f.calls(), [D1, D2, D2]);
    assert_eq!(f.events(), [released(U2)]);
    assert_eq!(f.ctx.commits, 1);
    assert_blended_once(&f);
}

#[test]
fn a_commit_failure_after_both_blends_is_retried_without_blending_again() {
    let mut f = Fixture::two();
    f.ctx.fail_commit = Some(CE_ERR_BACKEND_BUSY);
    let r = f.present_multi(&layers(), 2);
    assert_eq!(r.status, CE_ERR_BACKEND_BUSY);
    assert_eq!(r.submission, u64::MAX);
    assert_eq!(r.written, UNWRITTEN);
    assert_eq!(r.out, [Composition::sentinel(); 2]);
    assert_eq!(f.calls(), [D1, D2], "blended before the commit failed");
    assert_eq!(f.ctx.commits, 0);
    assert_eq!(f.events(), [released(U1), released(U2)]);
    assert_blended_once(&f);

    // The retry: committed, the blender not called, both reported.
    let r = f.present_multi(&layers(), 2);
    assert_eq!(r.status, CE_OK, "{:?}", r.info);
    assert_ne!(r.submission, u64::MAX);
    assert_eq!(r.written, 2);
    assert_eq!(r.out, [low(), high()]);
    assert_eq!(f.calls().len(), 2, "blended twice");
    assert_eq!(f.ctx.commits, 1);
    assert!(f.events().is_empty());
    assert_blended_once(&f);
    f.ctx.vsync();
    assert_eq!(f.events().len(), 1);
}

#[test]
fn a_changed_frame_is_refused_while_either_destination_is_unredrawn() {
    const S1: u32 = 5;
    let mut f = Fixture::two();
    f.add(S1, W, H, XRGB8888, 0, BG1);
    assert_eq!(f.present_multi(&layers(), 2).status, CE_OK);
    f.ctx.vsync();
    // A frame of S1 alone latches, so that D1 and D2 are idle again.
    let idle = [layer(
        S1,
        rect(0, 0, W, H),
        rect(0, 0, W, H),
        0,
        BLEND_OPAQUE,
    )];
    assert_eq!(f.present_mask(&idle).0, CE_OK);
    f.ctx.vsync();
    f.events();
    // U1 moves; only D1 is redrawn. The frame-wide key refuses D2.
    let mut moved = layers();
    moved[1] = overlay(U1, 10, 10, 1);
    f.redraw(D1, BG1);
    let r = f.present_multi(&moved, 2);
    assert_eq!(r.status, CE_ERR_ALREADY_BLENDED);
    assert_eq!(r.info.buffer, D2);
    assert_eq!(r.written, UNWRITTEN);
    assert_eq!(f.calls().len(), 2);
    // With D2 redrawn too, it commits and blends both.
    f.redraw(D2, BG2);
    let r = f.present_multi(&moved, 2);
    assert_eq!(r.status, CE_OK, "{:?}", r.info);
    assert_eq!(f.calls(), [D1, D2, D1, D2]);
    assert_eq!(f.pixel(D1, 10, 10), over(OVER1, BG1));
    assert_eq!(f.pixel(D1, 4, 6), BG1);
}
