//! SoW §7 bullet 6 through the C ABI: what the `ce_*` functions of the static
//! library do with buffer and layer descriptors whose format, modifier,
//! blend mode or size is wrong.
//!
//! The functions are called from Rust, as `composition-ffi`'s own
//! `malformed.rs` does, through C-layout mirrors of the header's structures
//! (the fields of the crate's own structures are private). The backend is a
//! table of `extern "C"` functions over a scripted context: one output, one
//! primary plane that takes XRGB8888 and ARGB8888, linear, opaque blend only.
//! The static library's Rust crate re-exports the same `#[no_mangle]`
//! functions, so this is the call path of a C caller. Host test: it claims
//! nothing about hardware or about what a kernel does with a buffer.
//!
//! Gap ids are those of `docs/buffer-validation.md`. The expectation is the
//! behaviour as found; nothing here is a defect, so nothing is ignored.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;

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
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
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

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');
const ARGB8888: u32 = fourcc(b'A', b'R', b'2', b'4');
/// A fourcc no plane lists and no table knows.
const UNKNOWN: u32 = fourcc(b'Z', b'Z', b'Z', b'Z');
const ALPHA_OPAQUE: u16 = 0xFFFF;
/// A vendor modifier no plane lists (`DRM_FORMAT_MOD_VENDOR_ARM` prefix).
const VENDOR_MODIFIER: u64 = 0x0800_0000_0000_0001;

// The header's CE_REJECT_* bits.
const REJECT_FORMAT: u32 = 1 << 1;
const REJECT_BLEND: u32 = 1 << 5;

const BLEND_OPAQUE: u8 = 0;
const BLEND_PREMULTIPLIED: u8 = 1;
const BLEND_COVERAGE: u8 = 2;

/// Counts what the engine asked of the backend.
#[derive(Default)]
struct Ctx {
    checks: usize,
    commits: usize,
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
    plane.kind = 0;
    plane.outputs = 1;
    plane.format_count = 2;
    for (slot, format) in plane.formats.iter_mut().zip([XRGB8888, ARGB8888]) {
        *slot = Format {
            modifier: 0,
            format,
        };
    }
    plane.plane_alpha = 1;
    // Opaque only: Premultiplied and Coverage are not supported.
    plane.blend_modes = 0b001;
    plane.transforms = 1;
    out.planes[0] = plane;
}

unsafe extern "C" fn be_check(
    ctx: *mut c_void,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Ctx` given to `ce_engine_init`.
    unsafe { (*ctx.cast::<Ctx>()).checks += 1 };
    CE_OK
}

unsafe extern "C" fn be_commit(
    ctx: *mut c_void,
    _submission: u64,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
    // SAFETY: as in `be_check`.
    unsafe { (*ctx.cast::<Ctx>()).commits += 1 };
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
    // Boxed: the engine keeps pointers into both.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    engine: *mut ce_engine,
}

impl Fixture {
    fn new() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = Box::new(Ctx::default());
        // SAFETY: the storage is aligned and `CE_ENGINE_SIZE` bytes long;
        // `OPS` is a valid table and `ctx` outlives the engine (same struct).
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

    /// Registers a buffer, marks it written, and returns the register status.
    fn register(&mut self, id: u32, width: u32, height: u32, format: u32, modifier: u64) -> i32 {
        let info = BufferInfo {
            modifier,
            width,
            height,
            format,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        let status = unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) };
        if status == CE_OK {
            // SAFETY: the engine is live.
            assert_eq!(unsafe { ce_finish_write(self.engine, id) }, CE_OK);
        }
        status
    }

    fn present_layer(&mut self, layer: Layer) -> (i32, ErrorInfo) {
        let layers = [layer];
        let frame = Frame {
            layers: layers.as_ptr(),
            layer_count: 1,
            output: 0,
        };
        let mut info = ErrorInfo::default();
        let mut submission = 0u64;
        // SAFETY: the engine is live; `frame` and `layers` are valid for the
        // call; the out pointers are valid locals.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status, "info.status repeats the return");
        (status, info)
    }
}

fn layer(buffer: u32, blend: u8) -> Layer {
    let full = Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    Layer {
        buffer,
        source: full,
        destination: full,
        z_order: 0,
        alpha: ALPHA_OPAQUE,
        blend,
        transform: 0,
    }
}

#[test]
fn unknown_format_registers_then_no_plane_takes_it() {
    let mut f = Fixture::new();
    // BV-G1: the core does not know which fourcc values exist. An unknown
    // one registers without complaint; it is just a value no plane lists.
    assert_eq!(f.register(1, 64, 64, UNKNOWN, 0), CE_OK);
    assert_eq!(f.register(2, 64, 64, 0, 0), CE_OK, "fourcc 0 registers too");

    for buffer in [1, 2] {
        let (status, info) = f.present_layer(layer(buffer, BLEND_OPAQUE));
        assert_eq!(status, CE_ERR_NO_PLANE);
        assert_eq!(info.layer, 0);
        // Only the format bit: an unknown fourcc with Opaque blend needs
        // Opaque in the plane mask, which this plane has.
        assert_eq!(info.reasons, REJECT_FORMAT, "buffer {buffer}");
    }
    assert_eq!((f.ctx.checks, f.ctx.commits), (0, 0), "backend never asked");
}

#[test]
fn unsupported_modifier_reports_the_same_bit_as_a_format() {
    let mut f = Fixture::new();
    // The format is one the plane lists, but only as linear.
    assert_eq!(f.register(1, 64, 64, XRGB8888, VENDOR_MODIFIER), CE_OK);
    assert_eq!(f.register(2, 64, 64, XRGB8888, 0), CE_OK);

    let (status, bad) = f.present_layer(layer(1, BLEND_OPAQUE));
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_eq!(bad.reasons, REJECT_FORMAT);

    // BV-G5: a modifier mismatch and a fourcc mismatch both report
    // CE_REJECT_FORMAT; a C caller cannot tell them apart.
    f.register(3, 64, 64, UNKNOWN, 0);
    let (_, unknown) = f.present_layer(layer(3, BLEND_OPAQUE));
    assert_eq!(bad.reasons, unknown.reasons);

    // The same format, linear, is accepted.
    let (status, _) = f.present_layer(layer(2, BLEND_OPAQUE));
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, 1);
}

#[test]
fn blend_mode_the_plane_lacks_is_a_blend_reject() {
    let mut f = Fixture::new();
    assert_eq!(f.register(1, 64, 64, XRGB8888, 0), CE_OK);
    assert_eq!(f.register(2, 64, 64, ARGB8888, 0), CE_OK);

    for buffer in [1, 2] {
        for blend in [BLEND_PREMULTIPLIED, BLEND_COVERAGE] {
            let (status, info) = f.present_layer(layer(buffer, blend));
            // Also for XRGB8888: an opaque format does not make a
            // non-opaque blend mode free.
            assert_eq!(status, CE_ERR_NO_PLANE, "buffer {buffer} blend {blend}");
            assert_eq!(info.reasons, REJECT_BLEND);
        }
    }
    // BV-G6: the engine only checks that the plane supports the mode. Nothing
    // looks at pixels, so whether an ARGB8888 buffer really is premultiplied
    // is a promise by the producer and cannot be tested here.

    // A blend byte outside 0..=2 never reaches the planner: the call fails
    // with CE_ERR_INVALID_ARGUMENT and names the layer.
    let (status, info) = f.present_layer(layer(2, 3));
    assert_eq!(status, CE_ERR_INVALID_ARGUMENT);
    assert_eq!((info.layer, info.reasons), (0, 0));

    let (status, _) = f.present_layer(layer(2, BLEND_OPAQUE));
    assert_eq!(status, CE_OK);
    assert_eq!(f.ctx.commits, 1);
}

#[test]
fn pitch_cannot_be_given_and_zero_size_is_caught_only_at_present() {
    // BV-G1/BV-G2: `ce_buffer_info` has no pitch, offset or byte size, so a
    // zero or too-small pitch is not expressible through the C ABI. The
    // descriptor is exactly modifier, width, height, format.
    assert_eq!(size_of::<BufferInfo>(), 24);
    assert_eq!(core::mem::align_of::<BufferInfo>(), 8);

    let mut f = Fixture::new();
    // What a C caller can get wrong is the size, and registration does not
    // check it (BV-G1): zero width, zero height and both register.
    assert_eq!(f.register(1, 0, 64, XRGB8888, 0), CE_OK);
    assert_eq!(f.register(2, 64, 0, XRGB8888, 0), CE_OK);
    assert_eq!(f.register(3, 32, 32, XRGB8888, 0), CE_OK);

    // The first check is the source rectangle against the registered size.
    for buffer in [1, 2, 3] {
        let (status, info) = f.present_layer(layer(buffer, BLEND_OPAQUE));
        assert_eq!(status, CE_ERR_INVALID_SOURCE, "buffer {buffer}");
        assert_eq!(info.layer, 0);
    }
    assert_eq!((f.ctx.checks, f.ctx.commits), (0, 0));
}
