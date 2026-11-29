//! SoW §3.2: the bounded-memory limits as the C ABI enforces them. The
//! header's `CE_MAX_*` values must equal `composition_core::limits`, the
//! buffer table must hold exactly `MAX_BUFFERS` entries, a frame may carry
//! exactly `MAX_LAYERS` layers and no more (refused on the count, before the
//! array is read), and output ids at or beyond `MAX_OUTPUTS` are unknown.
//!
//! Host result only: it says nothing about any board.
//!
//! The scripted backend here is deliberately small; `malformed.rs` covers
//! hostile input in general, this file only the capacity limits.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;

use composition_core::limits::{
    MAX_BUFFERS, MAX_FORMATS, MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES, MAX_RESOURCE_GROUPS,
};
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

/// The mirror structures must have the library's layout, else the tests
/// below would prove nothing.
#[test]
fn mirrors_match_the_library_layout() {
    assert!(ce_abi_check(
        size_of::<Capabilities>(),
        size_of::<Layer>(),
        size_of::<Frame>(),
        size_of::<Event>(),
        size_of::<Ops>(),
        size_of::<Assignment>(),
        CE_ENGINE_SIZE,
    ));
}

/// The value of `#define <name> <number>` in the shipped header.
fn header_define(name: &str) -> usize {
    let header = include_str!("../include/composition_engine.h");
    header
        .lines()
        .filter_map(|line| line.strip_prefix("#define "))
        .find_map(|rest| {
            let mut words = rest.split_whitespace();
            (words.next() == Some(name)).then(|| words.next())?
        })
        .unwrap_or_else(|| panic!("{name} is not defined in the header"))
        .parse()
        .unwrap_or_else(|_| panic!("{name} is not a plain number"))
}

#[test]
fn header_limits_equal_the_cores_limits() {
    assert_eq!(header_define("CE_MAX_OUTPUTS"), MAX_OUTPUTS);
    assert_eq!(header_define("CE_MAX_PLANES"), MAX_PLANES);
    assert_eq!(header_define("CE_MAX_LAYERS"), MAX_LAYERS);
    assert_eq!(header_define("CE_MAX_FORMATS"), MAX_FORMATS);
    assert_eq!(header_define("CE_MAX_BUFFERS"), MAX_BUFFERS);
    assert_eq!(header_define("CE_MAX_RESOURCE_GROUPS"), MAX_RESOURCE_GROUPS);
}

#[test]
fn capability_arrays_are_sized_by_the_limits() {
    // SAFETY: every field of `Capabilities` is a plain integer.
    let caps: Capabilities = unsafe { core::mem::zeroed() };
    assert_eq!(caps.planes.len(), MAX_PLANES);
    assert_eq!(caps.outputs.len(), MAX_OUTPUTS);
    assert_eq!(caps.groups.len(), MAX_RESOURCE_GROUPS);
    assert_eq!(caps.planes[0].formats.len(), MAX_FORMATS);
}

// ---- backend: MAX_OUTPUTS outputs, MAX_PLANES planes -----------------------

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `out` is the engine's description area, valid for writes.
    let out = unsafe { &mut *out };
    out.output_count = MAX_OUTPUTS as u32;
    for (index, output) in out.outputs.iter_mut().enumerate() {
        *output = OutputCaps {
            id: index as u32,
            width: 1920,
            height: 1080,
            refresh_mhz: 60_000,
        };
    }
    out.plane_count = MAX_PLANES as u32;
    for (index, plane) in out.planes.iter_mut().enumerate() {
        // SAFETY: every field of `PlaneCaps` is a plain integer.
        *plane = unsafe { core::mem::zeroed() };
        plane.id = 10 + index as u32;
        plane.kind = 1;
        plane.outputs = (1 << MAX_OUTPUTS) - 1;
        plane.format_count = 1;
        plane.formats[0] = Format {
            modifier: 0,
            format: XRGB8888,
        };
        plane.zpos_mutable = 1;
        plane.zpos_min = 0;
        plane.zpos_max = MAX_PLANES as i32 - 1;
        plane.blend_modes = 0b111;
        plane.transforms = 1;
    }
}

unsafe extern "C" fn be_check(
    _ctx: *mut c_void,
    frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    assert!(!frame.is_null() && count <= MAX_LAYERS);
    assert!(count == 0 || !assignments.is_null());
    CE_OK
}

unsafe extern "C" fn be_commit(
    _ctx: *mut c_void,
    _submission: u64,
    frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    assert!(!frame.is_null() && count <= MAX_LAYERS);
    assert!(count == 0 || !assignments.is_null());
    CE_OK
}

unsafe extern "C" fn be_poll(_ctx: *mut c_void, _out: *mut BackendEvent) -> bool {
    false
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
    engine: *mut ce_engine,
}

impl Fixture {
    fn new() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        // SAFETY: the storage is aligned and `CE_ENGINE_SIZE` bytes; the ops
        // table is valid and copied; the backend ignores its context.
        let mut ctx = 0u8;
        let engine = unsafe {
            ce_engine_init(
                storage.0.as_mut_ptr().cast(),
                CE_ENGINE_SIZE,
                (&OPS as *const Ops).cast(),
                (&raw mut ctx).cast(),
            )
        };
        assert!(!engine.is_null());
        Fixture {
            _storage: storage,
            engine,
        }
    }

    fn reg(&mut self, id: u32) -> i32 {
        let info = BufferInfo {
            modifier: 0,
            width: 64,
            height: 64,
            format: XRGB8888,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) }
    }

    fn ready(&mut self, id: u32) {
        assert_eq!(self.reg(id), CE_OK);
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write(self.engine, id) }, CE_OK);
    }

    /// Takes every pending event, so that the engine's queues never fill.
    fn drain(&mut self) {
        for _ in 0..256 {
            let mut event = Event::default();
            // SAFETY: the engine is live; `event` is a valid local.
            if unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) } != 1 {
                return;
            }
        }
        panic!("poll never ran dry");
    }

    fn present(
        &mut self,
        layers: *const Layer,
        layer_count: usize,
        output: u32,
    ) -> (i32, ErrorInfo) {
        let frame = Frame {
            layers,
            layer_count,
            output,
        };
        let mut info = ErrorInfo::default();
        let mut submission = 0u64;
        // SAFETY: the engine is live; `frame` is a valid local whose layer
        // pointer is valid for the count, or the count is refused unread;
        // the out pointers are valid locals.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status);
        (status, info)
    }
}

fn layer(buffer: u32, z_order: i32) -> Layer {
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
        z_order,
        alpha: 0xFFFF,
        blend: 0,
        transform: 0,
    }
}

// ---- tests -----------------------------------------------------------------

#[test]
fn buffer_table_holds_exactly_max_buffers() {
    let mut f = Fixture::new();
    for id in 0..MAX_BUFFERS as u32 {
        assert_eq!(f.reg(id), CE_OK, "buffer {id}");
    }
    assert_eq!(f.reg(MAX_BUFFERS as u32), CE_ERR_BUFFER_TABLE_FULL);
    assert_eq!(f.reg(1 << 20), CE_ERR_BUFFER_TABLE_FULL);
    // A held id is refused, whichever way the engine words it.
    assert_ne!(f.reg(0), CE_OK);
    // One slot frees, one registration fits again, then it is full again.
    // SAFETY: the engine is live.
    assert_eq!(unsafe { ce_unregister_buffer(f.engine, 7) }, CE_OK);
    assert_eq!(f.reg(1000), CE_OK);
    assert_eq!(f.reg(1001), CE_ERR_BUFFER_TABLE_FULL);
}

#[test]
fn max_layers_is_accepted_and_one_more_is_refused_unread() {
    let mut f = Fixture::new();
    f.ready(1);
    let layers: Vec<Layer> = (0..MAX_LAYERS).map(|i| layer(1, i as i32)).collect();
    let (status, _) = f.present(layers.as_ptr(), MAX_LAYERS, 0);
    // Sixteen layers on sixteen planes: the ABI's bounds check passes and
    // the planner places them all.
    assert_eq!(status, CE_OK);

    // A dangling pointer with a count above the limit must never be read.
    let dangling = core::ptr::NonNull::<Layer>::dangling().as_ptr();
    for count in [MAX_LAYERS + 1, MAX_LAYERS * 2, usize::MAX] {
        let (status, info) = f.present(dangling, count, 0);
        assert_eq!(status, CE_ERR_TOO_MANY_LAYERS, "count {count}");
        assert_eq!(info.status, CE_ERR_TOO_MANY_LAYERS);
    }
}

#[test]
fn outputs_at_or_beyond_max_outputs_are_unknown() {
    let mut f = Fixture::new();
    f.ready(1);
    let layers = [layer(1, 0)];
    // Every output the backend declared is usable.
    for output in 0..MAX_OUTPUTS as u32 {
        let (status, _) = f.present(layers.as_ptr(), 1, output);
        assert_eq!(status, CE_OK, "output {output}");
        f.drain();
    }
    for output in [MAX_OUTPUTS as u32, MAX_OUTPUTS as u32 + 1, u32::MAX] {
        let (status, _) = f.present(layers.as_ptr(), 1, output);
        assert_eq!(status, CE_ERR_UNKNOWN_OUTPUT, "output {output}");
    }
}
