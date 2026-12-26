//! The fill of a spare through the C API (`ce_fill_buffer`;
//! `docs/precomposition-q10-stopped-producer.md`, §5), driven as a C caller
//! would: C-layout structures, a scripted backend table over two fixed
//! planes and a `ce_blender` callback table over host memory, passed to the
//! call itself.
//!
//! Covered: a successful fill, then a validate and a present of a frame with
//! the filled spare as the destination of the composition; two spares used
//! in turn while one is on screen; every refusal leaving the spare as it was
//! (blender not called, pixels and state unchanged, a spoiled spare still
//! spoiled); a failing blender spoiling the spare until it is filled again
//! or redrawn; null arguments.
//!
//! Only observable C results are asserted: return codes, out-parameters,
//! the blender calls and the host pixels. Host only; nothing here says how
//! a display controller behaves.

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
const BACKEND_LATCHED: u8 = 0;

const OUT: u32 = 0;
const W: u32 = 64;
const H: u32 = 48;
/// The two spares, engine-writable, the size of the output.
const S1: u32 = 1;
const S2: u32 = 2;
/// The background the spares are filled from: what the stopped producer
/// last drew, before any blend. Not engine-writable.
const BG: u32 = 3;
/// Two overlays; U1 is blended into the spare, U2 has the second plane.
const U1: u32 = 4;
const U2: u32 = 5;
/// The size of the output but not engine-writable.
const NW: u32 = 6;
/// Engine-writable, half the width: a background of another size.
const HALF: u32 = 7;
/// Never registered.
const NONE: u32 = 99;
const UW: u32 = 12;
const UH: u32 = 8;

const BG_COLOUR: u32 = 0xFF20_4060;
/// What the spares hold before their first fill: not the background.
const STALE: u32 = 0xFF11_1111;
const OVER1: u32 = 0x8080_0000;
const OVER2: u32 = 0x8000_0080;

/// Only U1 (layer 1) may be blended.
const MASK: u32 = 1 << 1;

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
    // Boxed: the engine keeps pointers into the storage and the context,
    // and the blender table points at the host blender.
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

/// What `ce_fill_buffer` returned and wrote.
#[derive(Debug, PartialEq, Eq)]
struct Fill {
    status: i32,
    pixels: u32,
    info: ErrorInfo,
}

/// `*pixels` before the call: the library writes it on `CE_OK` only.
const UNWRITTEN: u32 = 0xBEEF;

impl Fixture {
    /// Every buffer registered, drawn and finished. No blender is set with
    /// `ce_set_blender`: the fill takes its own table.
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
        f.add(S1, W, H, XRGB8888, writable, STALE);
        f.add(S2, W, H, XRGB8888, writable, STALE);
        f.add(BG, W, H, XRGB8888, 0, BG_COLOUR);
        f.add(U1, UW, UH, ARGB8888, 0, OVER1);
        f.add(U2, UW, UH, ARGB8888, 0, OVER2);
        f.add(NW, W, H, XRGB8888, 0, STALE);
        f.add(HALF, W / 2, H, XRGB8888, writable, BG_COLOUR);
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

    /// The C table over the host blender.
    fn table(&mut self) -> CBlender {
        CBlender {
            user: (&raw mut *self.blender).cast(),
            blend: Some(host_blend),
        }
    }

    /// `ce_fill_buffer` with `table` (null if `None`).
    fn fill_with(&mut self, spare: u32, background: u32, table: Option<&CBlender>) -> Fill {
        let mut pixels = UNWRITTEN;
        let mut info = ErrorInfo {
            status: 12345,
            ..ErrorInfo::default()
        };
        let table = table.map_or(null(), |t| (t as *const CBlender).cast());
        // SAFETY: the engine is live; the table, if any, is a live local
        // whose `user` is the boxed host blender; the out pointers are live
        // locals.
        let status = unsafe {
            ce_fill_buffer(
                self.engine,
                spare,
                background,
                table,
                &mut pixels,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status, "info.status differs from the return");
        Fill {
            status,
            pixels,
            info,
        }
    }

    /// `ce_fill_buffer` with the host blender's table.
    fn fill(&mut self, spare: u32, background: u32) -> Fill {
        let table = self.table();
        self.fill_with(spare, background, Some(&table))
    }

    fn state(&self, buffer: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, buffer) }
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

    /// `ce_present_mask` of `layers` with the blender of `ce_set_blender`,
    /// which the fixture sets to the host blender first.
    fn present_mask(&mut self, layers: &[Layer]) -> (i32, u64, Composition, ErrorInfo) {
        let table = self.table();
        // SAFETY: the engine is live; the table is a live local, and the
        // blender it names is boxed and outlives the engine.
        let status = unsafe {
            ce_set_blender(
                self.engine,
                (&table as *const CBlender).cast(),
                size_of::<CBlender>(),
            )
        };
        assert_eq!(status, CE_OK);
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

    /// Latches the pending submission and drains the engine's events.
    fn vsync(&mut self) {
        self.ctx.vsync();
        self.events();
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

    fn calls(&self) -> usize {
        self.blender.calls.len()
    }

    fn pixel(&self, buffer: u32, x: u32, y: u32) -> u32 {
        let pixels = &self.blender.buffers[&buffer];
        pixels.data[(y * pixels.width + x) as usize]
    }

    fn pixels(&self, buffer: u32) -> Vec<u32> {
        self.blender.buffers[&buffer].data.clone()
    }
}

fn frame(layers: &[Layer]) -> Frame {
    Frame {
        layers: layers.as_ptr(),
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

/// `spare` in place of the stopped destination, U1 at (4, 6) over it and
/// U2 at (40, 20): three layers for two planes, so U1 is blended into the
/// spare.
fn layers(spare: u32) -> [Layer; 3] {
    let overlay = |buffer, x, y, z| {
        layer(
            buffer,
            rect(0, 0, UW, UH),
            rect(x, y, UW, UH),
            z,
            BLEND_PREMULTIPLIED,
        )
    };
    [
        layer(spare, rect(0, 0, W, H), rect(0, 0, W, H), 0, BLEND_OPAQUE),
        overlay(U1, 4, 6, 1),
        overlay(U2, 40, 20, 2),
    ]
}

/// The C form of the composition of U1 into the spare.
fn composition() -> Composition {
    let mut c = Composition::zero();
    c.sources[0] = BlendSource {
        layer: 1,
        source: rect(0, 0, UW, UH),
        destination: rect(4, 6, UW, UH),
    };
    c.destination_layer = 0;
    c.source_count = 1;
    c.blended = 1 << 1;
    c.has_composition = 1;
    c
}

/// The one op of a fill of a whole output-sized buffer from BG.
fn fill_op() -> BlendOp {
    BlendOp {
        src: BG,
        src_rect: rect(0, 0, W, H),
        dst_rect: rect(0, 0, W, H),
        alpha: CE_ALPHA_OPAQUE,
        blend: BLEND_OPAQUE,
    }
}

fn ok_fill() -> Fill {
    Fill {
        status: CE_OK,
        pixels: W * H,
        info: ErrorInfo::default(),
    }
}

fn refused(status: i32, buffer: u32) -> Fill {
    Fill {
        status,
        pixels: UNWRITTEN,
        info: ErrorInfo {
            status,
            buffer,
            ..ErrorInfo::default()
        },
    }
}

/// The spare holds the background everywhere, U1 blended at (4, 6), and
/// nothing else blended.
fn assert_composed(f: &Fixture, spare: u32) {
    assert_eq!(f.pixel(spare, 4, 6), over(OVER1, BG_COLOUR));
    assert_eq!(
        f.pixel(spare, 4 + UW - 1, 6 + UH - 1),
        over(OVER1, BG_COLOUR)
    );
    assert_eq!(f.pixel(spare, 3, 6), BG_COLOUR);
    assert_eq!(f.pixel(spare, 40, 20), BG_COLOUR);
}

// ---- a successful fill -----------------------------------------------------

#[test]
fn a_fill_copies_the_background_with_one_opaque_op() {
    let mut f = Fixture::new();
    assert_eq!(f.fill(S1, BG), ok_fill());
    assert_eq!(f.blender.calls, vec![(S1, vec![fill_op()])]);
    assert!(f.pixels(S1).iter().all(|&p| p == BG_COLOUR));
    // A fresh frame: ready, and the background is not touched.
    assert_eq!(f.state(S1), CE_BUFFER_READY);
    assert_eq!(f.state(BG), CE_BUFFER_READY);
    assert!(f.pixels(BG).iter().all(|&p| p == BG_COLOUR));
    // The other spare is untouched.
    assert!(f.pixels(S2).iter().all(|&p| p == STALE));
    // The fill emits no event and commits nothing.
    assert_eq!(f.events(), Vec::new());
    assert_eq!(f.ctx.commits, 0);
}

#[test]
fn a_filled_spare_is_validated_and_presented_as_the_destination() {
    let mut f = Fixture::new();
    assert_eq!(f.fill(S1, BG).status, CE_OK);
    let (status, plan, info) = f.validate_mask(&layers(S1));
    assert_eq!((status, info), (CE_OK, ErrorInfo::default()));
    assert_eq!(plan, composition());
    // Validation blends nothing.
    assert_eq!(f.calls(), 1);

    let (status, submission, plan, info) = f.present_mask(&layers(S1));
    assert_eq!((status, info), (CE_OK, ErrorInfo::default()));
    assert_ne!(submission, u64::MAX);
    assert_eq!(plan, composition());
    assert_eq!(f.ctx.commits, 1);
    assert_eq!(f.calls(), 2);
    assert_eq!(f.blender.calls[1].0, S1);
    assert_composed(&f, S1);
    assert_eq!(f.state(S1), CE_BUFFER_SUBMITTED);
}

#[test]
fn two_spares_take_turns_while_one_is_on_screen() {
    let mut f = Fixture::new();
    assert_eq!(f.fill(S1, BG).status, CE_OK);
    assert_eq!(f.present_mask(&layers(S1)).0, CE_OK);
    f.vsync();
    assert_eq!(f.state(S1), CE_BUFFER_SCANNING);

    // The one on screen cannot be filled, and is not changed by trying.
    let before = f.pixels(S1);
    assert_eq!(f.fill(S1, BG), refused(CE_ERR_BUFFER_IN_USE, S1));
    assert_eq!(f.pixels(S1), before);
    assert_eq!(f.calls(), 2);

    // The overlay moved: the other spare is filled and presented.
    assert_eq!(f.fill(S2, BG), ok_fill());
    assert!(f.pixels(S2).iter().all(|&p| p == BG_COLOUR));
    let (status, _, plan, _) = f.present_mask(&layers(S2));
    assert_eq!((status, plan), (CE_OK, composition()));
    assert_composed(&f, S2);
    f.vsync();
    assert_eq!(f.state(S2), CE_BUFFER_SCANNING);

    // S1 left the screen; filled again, it is a destination once more.
    assert_eq!(f.state(S1), CE_BUFFER_READY);
    assert_eq!(f.fill(S1, BG), ok_fill());
    assert!(f.pixels(S1).iter().all(|&p| p == BG_COLOUR));
    assert_eq!(f.present_mask(&layers(S1)).0, CE_OK);
    assert_composed(&f, S1);
}

#[test]
fn a_blended_spare_is_refused_until_filled_again() {
    let mut f = Fixture::new();
    assert_eq!(f.fill(S1, BG).status, CE_OK);
    assert_eq!(f.present_mask(&layers(S1)).0, CE_OK);
    f.vsync();
    assert_eq!(f.fill(S2, BG).status, CE_OK);
    assert_eq!(f.present_mask(&layers(S2)).0, CE_OK);
    f.vsync();
    // S1 was blended for an earlier frame; another frame into it is
    // refused, as for any destination, until the fill makes it fresh.
    let mut moved = layers(S1);
    moved[1].destination = rect(8, 6, UW, UH);
    let (status, _, _, info) = f.present_mask(&moved);
    assert_eq!((status, info.buffer), (CE_ERR_ALREADY_BLENDED, S1));
    assert_eq!(f.fill(S1, BG).status, CE_OK);
    assert_eq!(f.present_mask(&moved).0, CE_OK);
    assert_eq!(f.pixel(S1, 8, 6), over(OVER1, BG_COLOUR));
    assert_eq!(f.pixel(S1, 4, 6), BG_COLOUR);
}

#[test]
fn info_may_be_null() {
    let mut f = Fixture::new();
    let table = f.table();
    let mut pixels = UNWRITTEN;
    // SAFETY: the engine is live; the table and `pixels` are live locals.
    let status = unsafe {
        ce_fill_buffer(
            f.engine,
            S1,
            BG,
            (&table as *const CBlender).cast(),
            &mut pixels,
            null_mut(),
        )
    };
    assert_eq!((status, pixels), (CE_OK, W * H));
    // SAFETY: as above; a refusal with a null `info` writes nothing.
    let status = unsafe {
        ce_fill_buffer(
            f.engine,
            S1,
            NONE,
            (&table as *const CBlender).cast(),
            &mut pixels,
            null_mut(),
        )
    };
    assert_eq!(status, CE_ERR_UNKNOWN_BUFFER);
}

// ---- refusals ----------------------------------------------------------------

/// What a refusal must leave as it was: the blender calls, the spare's
/// pixels and its state.
struct Snapshot {
    calls: usize,
    pixels: Vec<u32>,
    state: i32,
}

fn snapshot(f: &Fixture, spare: u32) -> Snapshot {
    Snapshot {
        calls: f.calls(),
        pixels: f.pixels(spare),
        state: f.state(spare),
    }
}

fn assert_unchanged(f: &Fixture, spare: u32, before: &Snapshot) {
    assert_eq!(f.calls(), before.calls, "the blender was called");
    assert_eq!(f.pixels(spare), before.pixels, "the spare's pixels changed");
    assert_eq!(f.state(spare), before.state, "the spare's state changed");
}

#[test]
fn every_refusal_leaves_a_fresh_spare_as_it_was() {
    let mut f = Fixture::new();
    assert_eq!(f.fill(S1, BG).status, CE_OK);
    let before = snapshot(&f, S1);

    assert_eq!(f.fill(NONE, BG), refused(CE_ERR_UNKNOWN_BUFFER, NONE));
    assert_eq!(f.fill(S1, NONE), refused(CE_ERR_UNKNOWN_BUFFER, NONE));
    assert_eq!(f.fill(S1, S1), refused(CE_ERR_DUPLICATE_BUFFER, S1));
    assert_eq!(f.fill(NW, BG), refused(CE_ERR_BUFFER_NOT_WRITABLE, NW));
    assert_eq!(f.fill(S1, HALF), refused(CE_ERR_BLEND_UNSUPPORTED, 0));
    assert_eq!(f.fill(HALF, S1), refused(CE_ERR_BLEND_UNSUPPORTED, 0));
    assert_eq!(f.fill_with(S1, BG, None), refused(CE_ERR_NO_BLENDER, 0));
    let no_function = CBlender {
        user: null_mut(),
        blend: None,
    };
    assert_eq!(
        f.fill_with(S1, BG, Some(&no_function)),
        refused(CE_ERR_INVALID_ARGUMENT, 0)
    );

    // The background being drawn.
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_begin_write(f.engine, BG) }, CE_OK);
    assert_eq!(f.fill(S1, BG), refused(CE_ERR_BUFFER_NOT_READY, BG));
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_finish_write(f.engine, BG) }, CE_OK);

    assert_unchanged(&f, S1, &before);
    assert_eq!(f.calls(), 1);
    assert!(f.pixels(NW).iter().all(|&p| p == STALE));
    assert!(f.pixels(HALF).iter().all(|&p| p == BG_COLOUR));
    // Still fresh: the spare is a destination.
    let (status, _, plan, _) = f.present_mask(&layers(S1));
    assert_eq!((status, plan), (CE_OK, composition()));
    assert_composed(&f, S1);
}

#[test]
fn a_spare_being_drawn_is_refused_and_stays_writable() {
    let mut f = Fixture::new();
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_begin_write(f.engine, S2) }, CE_OK);
    let before = snapshot(&f, S2);
    assert_eq!(before.state, CE_BUFFER_WRITABLE);
    assert_eq!(f.fill(S2, BG), refused(CE_ERR_BUFFER_NOT_READY, S2));
    assert_unchanged(&f, S2, &before);
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_finish_write(f.engine, S2) }, CE_OK);
    assert_eq!(f.fill(S2, BG), ok_fill());
}

#[test]
fn refusals_ahead_of_the_buffer_checks_win_over_them() {
    // A null `pixels` or a table without a function is refused before an
    // unknown buffer would be.
    let mut f = Fixture::new();
    let no_function = CBlender {
        user: null_mut(),
        blend: None,
    };
    assert_eq!(
        f.fill_with(NONE, NONE, Some(&no_function)),
        refused(CE_ERR_INVALID_ARGUMENT, 0)
    );
    // The buffer checks come before the size and the blender.
    assert_eq!(
        f.fill_with(NW, HALF, None),
        refused(CE_ERR_BUFFER_NOT_WRITABLE, NW)
    );
    assert_eq!(
        f.fill_with(S1, HALF, None),
        refused(CE_ERR_BLEND_UNSUPPORTED, 0)
    );
    assert_eq!(f.calls(), 0);
}

// ---- a failing blender -------------------------------------------------------

#[test]
fn a_failing_blender_spoils_the_spare_until_it_is_filled_again() {
    let mut f = Fixture::new();
    f.blender.fail_on = Some((S1, -7));
    let fill = f.fill(S1, BG);
    assert_eq!(
        fill,
        Fill {
            status: CE_ERR_BLEND_PLATFORM,
            pixels: UNWRITTEN,
            info: ErrorInfo {
                status: CE_ERR_BLEND_PLATFORM,
                platform: -7,
                ..ErrorInfo::default()
            },
        }
    );
    assert_eq!(f.calls(), 1);
    // Ready, but refused as a destination: half of it was written.
    assert_eq!(f.state(S1), CE_BUFFER_READY);
    let (status, _, _, info) = f.present_mask(&layers(S1));
    assert_eq!((status, info.buffer), (CE_ERR_ALREADY_BLENDED, S1));
    assert_eq!(f.ctx.commits, 0);
    assert_eq!(f.calls(), 1);

    // A refusal leaves it spoiled.
    assert_eq!(f.fill_with(S1, BG, None).status, CE_ERR_NO_BLENDER);
    assert_eq!(f.fill(S1, HALF).status, CE_ERR_BLEND_UNSUPPORTED);
    assert_eq!(f.present_mask(&layers(S1)).0, CE_ERR_ALREADY_BLENDED);

    // Filled again, it is a destination.
    assert_eq!(f.fill(S1, BG), ok_fill());
    assert!(f.pixels(S1).iter().all(|&p| p == BG_COLOUR));
    let (status, _, plan, _) = f.present_mask(&layers(S1));
    assert_eq!((status, plan), (CE_OK, composition()));
    assert_composed(&f, S1);
}

#[test]
fn a_spoiled_spare_is_also_cleared_by_a_redraw() {
    let mut f = Fixture::new();
    f.blender.fail_on = Some((S1, i64::from(CE_ERR_BLEND_UNKNOWN_BUFFER)));
    assert_eq!(f.fill(S1, BG), refused(CE_ERR_BLEND_UNKNOWN_BUFFER, S1));
    assert_eq!(f.present_mask(&layers(S1)).0, CE_ERR_ALREADY_BLENDED);
    f.redraw(S1, BG_COLOUR);
    assert_eq!(f.present_mask(&layers(S1)).0, CE_OK);
    assert_composed(&f, S1);
}

#[test]
fn an_unsupported_answer_of_the_blender_spoils_too() {
    let mut f = Fixture::new();
    f.blender.fail_on = Some((S2, i64::from(CE_ERR_BLEND_UNSUPPORTED)));
    assert_eq!(f.fill(S2, BG), refused(CE_ERR_BLEND_UNSUPPORTED, 0));
    assert_eq!(f.calls(), 1);
    assert_eq!(f.present_mask(&layers(S2)).0, CE_ERR_ALREADY_BLENDED);
}

// ---- null arguments ----------------------------------------------------------

#[test]
fn null_engine_and_null_pixels_are_refused() {
    let mut f = Fixture::new();
    let table = f.table();
    let before = snapshot(&f, S1);
    let mut pixels = UNWRITTEN;
    let mut info = ErrorInfo::default();
    // SAFETY: a null engine is refused before anything else is read.
    let status = unsafe {
        ce_fill_buffer(
            null_mut(),
            S1,
            BG,
            (&table as *const CBlender).cast(),
            &mut pixels,
            (&raw mut info).cast(),
        )
    };
    assert_eq!((status, pixels), (CE_ERR_INVALID_ARGUMENT, UNWRITTEN));
    assert_eq!(info, refused(CE_ERR_INVALID_ARGUMENT, 0).info);
    // SAFETY: the engine is live; a null `pixels` is refused before the
    // fill.
    let status = unsafe {
        ce_fill_buffer(
            f.engine,
            S1,
            BG,
            (&table as *const CBlender).cast(),
            null_mut(),
            (&raw mut info).cast(),
        )
    };
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
    assert_eq!(info.status, CE_ERR_INVALID_ARGUMENT);
    // SAFETY: everything null: refused, nothing read or written.
    let status = unsafe { ce_fill_buffer(null_mut(), S1, BG, null(), null_mut(), null_mut()) };
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
    assert_unchanged(&f, S1, &before);
    assert_eq!(f.fill(S1, BG), ok_fill());
}
