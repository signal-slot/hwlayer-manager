//! SoW §3.2 bounded-memory mode, the limit errors `sow3_limits.rs` does not
//! reach: `CE_ERR_TOO_MANY_OUTPUTS` and `CE_ERR_TOO_MANY_BUFFERS`. (That file
//! covers `CE_ERR_TOO_MANY_LAYERS` and `CE_ERR_BUFFER_TABLE_FULL`; they are
//! not repeated here.)
//!
//! * `CE_ERR_TOO_MANY_OUTPUTS` is NOT reachable through the C ABI with a
//!   well-behaved backend: the engine keeps one slot per output it has
//!   submitted to, and frees the slot of an output the backend stops
//!   declaring on `CE_BACKEND_CAPABILITIES_CHANGED` (SoW §7 hotplug: its
//!   pending submission is Dropped and its buffers Released first). A backend
//!   declares at most `CE_MAX_OUTPUTS` outputs, so a renamed output takes the
//!   freed slot. The slot stays taken only while the event queue lacks the
//!   room for the vanished output's events, which a C caller polling the
//!   queue empty never sees. The test of the limit is ignored as a gap.
//! * `CE_ERR_TOO_MANY_BUFFERS` is NOT reachable through the C ABI: a frame
//!   holds at most `CE_MAX_LAYERS` layers (more is `CE_ERR_TOO_MANY_LAYERS`
//!   first) and the engine's per-submission buffer set is sized the same, so
//!   it can never overflow. The test below is ignored as a gap.
//!
//! Host result only: it says nothing about any board.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;

use composition_core::limits::{MAX_LAYERS, MAX_OUTPUTS};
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
#[derive(Clone, Copy, Default)]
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

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');

const BACKEND_CAPABILITIES_CHANGED: u8 = 2;

/// Scripted backend state: the output ids it declares, and one event to
/// report from the next poll.
struct Ctx {
    ids: [u32; 4],
    replace_pending: bool,
    events: Vec<BackendEvent>,
}

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to init; `out` is valid for writes.
    let (ctx, out) = unsafe { (&*ctx.cast::<Ctx>(), &mut *out) };
    out.output_count = MAX_OUTPUTS as u32;
    for (index, output) in out.outputs.iter_mut().enumerate() {
        *output = OutputCaps {
            id: ctx.ids[index],
            width: 1920,
            height: 1080,
            refresh_mhz: 60_000,
        };
    }
    out.plane_count = 1;
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
    plane.id = 10;
    plane.outputs = (1 << MAX_OUTPUTS) - 1;
    plane.format_count = 1;
    plane.formats[0] = Format {
        modifier: 0,
        format: XRGB8888,
    };
    plane.blend_modes = 0b111;
    plane.transforms = 1;
    out.planes[0] = plane;
    out.replace_pending = u8::from(ctx.replace_pending);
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
    _ctx: *mut c_void,
    _submission: u64,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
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

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

struct Fixture {
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    engine: *mut ce_engine,
}

impl Fixture {
    fn new() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx {
            ids: [0, 1, 2, 3],
            replace_pending: false,
            events: Vec::new(),
        });
        // SAFETY: the storage is aligned and `CE_ENGINE_SIZE` bytes; the ops
        // table is valid and copied; the context outlives the engine (both
        // live in the fixture).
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

    fn ready(&mut self, id: u32) {
        let info = BufferInfo {
            modifier: 0,
            width: 64,
            height: 64,
            format: XRGB8888,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        assert_eq!(
            unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) },
            CE_OK
        );
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write(self.engine, id) }, CE_OK);
    }

    /// Takes every pending event; returns the kinds seen.
    fn drain(&mut self) -> Vec<u8> {
        let mut kinds = Vec::new();
        for _ in 0..256 {
            let mut event = Event::default();
            // SAFETY: the engine is live; `event` is a valid local.
            if unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) } != 1 {
                return kinds;
            }
            kinds.push(event.kind);
        }
        panic!("poll never ran dry");
    }

    fn present(&mut self, layers: *const Layer, layer_count: usize, output: u32) -> i32 {
        let frame = Frame {
            layers,
            layer_count,
            output,
        };
        let mut info = ErrorInfo::default();
        let mut submission = 0u64;
        // SAFETY: the engine is live; `frame` is a valid local whose layer
        // pointer is valid for the count; the out pointers are valid locals.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status);
        status
    }
}

fn layer(buffer: u32) -> Layer {
    let rect = Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    Layer {
        buffer,
        source: rect,
        destination: rect,
        z_order: 0,
        alpha: 0xFFFF,
        blend: 0,
        transform: 0,
    }
}

// ---- tests -----------------------------------------------------------------

/// `MAX_OUTPUTS` distinct outputs take a submission each. When the backend
/// declares id 20 in place of id 3, output 3 is forgotten: its pending
/// submission is Dropped and its buffer Released before the
/// capabilities-changed event, and id 20 takes the freed slot.
#[test]
fn a_renamed_output_takes_the_slot_of_the_output_that_went_away() {
    let mut f = Fixture::new();
    // One buffer per output: a buffer on screen cannot be reused.
    for id in 0..MAX_OUTPUTS as u32 {
        f.ready(id);
    }
    f.ready(100);
    for output in 0..MAX_OUTPUTS as u32 {
        let l = [layer(output)];
        assert_eq!(f.present(l.as_ptr(), 1, output), CE_OK, "output {output}");
    }
    f.drain();

    // The backend now declares id 20 in place of id 3, and lets a pending
    // commit be replaced.
    f.ctx.ids = [0, 1, 2, 20];
    f.ctx.replace_pending = true;
    f.ctx.events.push(BackendEvent {
        submission: 0,
        output: 0,
        kind: BACKEND_CAPABILITIES_CHANGED,
    });
    // Dropped (output 3's pending submission), Released (buffer 3),
    // CapabilitiesChanged.
    assert_eq!(f.drain(), [1, 2, 4]);

    let l = [layer(100)];
    assert_eq!(f.present(l.as_ptr(), 1, 20), CE_OK);
    // The outputs that stayed keep working, and buffer 3 is free again.
    let l = [layer(3)];
    assert_eq!(f.present(l.as_ptr(), 1, 0), CE_OK);
    f.drain();
}

/// Gap: `CE_ERR_TOO_MANY_OUTPUTS` has no trigger in the C ABI once a
/// vanished output's slot is freed (see the file comment). The desired
/// behaviour, were one reachable, is that a fifth distinct output is refused
/// with the named code. Running this test shows the code actually returned.
#[test]
#[ignore = "gap: CE_ERR_TOO_MANY_OUTPUTS is unreachable through the C ABI; a vanished output frees its slot"]
fn too_many_outputs_is_reachable() {
    let mut f = Fixture::new();
    for id in 0..=MAX_OUTPUTS as u32 {
        f.ready(id);
    }
    for output in 0..MAX_OUTPUTS as u32 {
        let l = [layer(output)];
        assert_eq!(f.present(l.as_ptr(), 1, output), CE_OK, "output {output}");
    }
    f.drain();
    f.ctx.ids = [0, 1, 2, 20];
    f.ctx.replace_pending = true;
    f.ctx.events.push(BackendEvent {
        submission: 0,
        output: 0,
        kind: BACKEND_CAPABILITIES_CHANGED,
    });
    f.drain();
    let l = [layer(MAX_OUTPUTS as u32)];
    assert_eq!(f.present(l.as_ptr(), 1, 20), CE_ERR_TOO_MANY_OUTPUTS);
}

/// Gap: `CE_ERR_TOO_MANY_BUFFERS` has no trigger in the C ABI. The desired
/// behaviour, were one reachable, is that a frame naming more distinct
/// buffers than the engine holds per submission returns it; but the frame is
/// capped at `CE_MAX_LAYERS` layers and refused as `CE_ERR_TOO_MANY_LAYERS`
/// first. Running this test shows the code actually returned.
#[test]
#[ignore = "gap: CE_ERR_TOO_MANY_BUFFERS is unreachable through the C ABI; the layer limit trips first"]
fn too_many_buffers_is_reachable() {
    let mut f = Fixture::new();
    let count = MAX_LAYERS + 1;
    for id in 0..count as u32 {
        f.ready(id);
    }
    let layers: Vec<Layer> = (0..count as u32).map(layer).collect();
    assert_eq!(
        f.present(layers.as_ptr(), count, 0),
        CE_ERR_TOO_MANY_BUFFERS
    );
}
