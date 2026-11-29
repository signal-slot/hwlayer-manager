//! SoW §6.3 (plane constraints) as a C caller of the static library sees it.
//!
//! The C symbols of `libcomposition_engine.a` (`ce_engine_init`,
//! `ce_register_buffer`, `ce_finish_write`, `ce_present`, `ce_poll_event`,
//! `ce_explain_layer`) are called over C-layout structures copied from
//! `crates/composition-ffi/include/composition_engine.h`; the compile-time
//! size and alignment checks below tie those mirrors to the crate's own
//! structures. The backend is a table of `extern "C"` functions over a
//! scripted context, as a C program would write it, so the plane each layer
//! landed on is what the `commit` callback was handed.
//!
//! Fixed inputs, four tests, no loops over large inputs. Host test: it claims
//! nothing about hardware. Behaviour is recorded as found; nothing here
//! changes `composition-core` or `composition-ffi`.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::{align_of, size_of};

use composition_ffi::*;

// ---- C-layout mirrors of the header's structures ---------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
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
#[derive(Clone, Copy, Default, PartialEq, Debug)]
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
#[derive(Clone, Copy, Default, Debug)]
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

// A C caller reads the crate's structures through these mirrors, so the
// layouts must agree exactly. `ce_abi_check` is the runtime check of the same
// thing; these are checked at compile time instead.
const _: () = assert!(size_of::<Rect>() == size_of::<ce_rect>());
const _: () = assert!(align_of::<Rect>() == align_of::<ce_rect>());
const _: () = assert!(size_of::<BufferInfo>() == size_of::<ce_buffer_info>());
const _: () = assert!(align_of::<BufferInfo>() == align_of::<ce_buffer_info>());
const _: () = assert!(size_of::<Layer>() == size_of::<ce_layer>());
const _: () = assert!(align_of::<Layer>() == align_of::<ce_layer>());
const _: () = assert!(size_of::<Frame>() == size_of::<ce_frame>());
const _: () = assert!(align_of::<Frame>() == align_of::<ce_frame>());
const _: () = assert!(size_of::<Assignment>() == size_of::<ce_assignment>());
const _: () = assert!(align_of::<Assignment>() == align_of::<ce_assignment>());
const _: () = assert!(size_of::<Format>() == size_of::<ce_format>());
const _: () = assert!(size_of::<PlaneCaps>() == size_of::<ce_plane_caps>());
const _: () = assert!(align_of::<PlaneCaps>() == align_of::<ce_plane_caps>());
const _: () = assert!(size_of::<OutputCaps>() == size_of::<ce_output_caps>());
const _: () = assert!(size_of::<ResourceGroup>() == size_of::<ce_resource_group>());
const _: () = assert!(size_of::<Capabilities>() == size_of::<ce_capabilities>());
const _: () = assert!(align_of::<Capabilities>() == align_of::<ce_capabilities>());
const _: () = assert!(size_of::<BackendEvent>() == size_of::<ce_backend_event>());
const _: () = assert!(size_of::<Event>() == size_of::<ce_event>());
const _: () = assert!(align_of::<Event>() == align_of::<ce_event>());
const _: () = assert!(size_of::<ErrorInfo>() == size_of::<ce_error_info>());
const _: () = assert!(align_of::<ErrorInfo>() == align_of::<ce_error_info>());
const _: () = assert!(size_of::<Ops>() == size_of::<ce_backend_ops>());
const _: () = assert!(align_of::<Ops>() == align_of::<ce_backend_ops>());

// ---- header constants -------------------------------------------------------

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');
const NV12: u32 = fourcc(b'N', b'V', b'1', b'2');
const ALPHA_OPAQUE: u16 = 0xFFFF;

/// `CE_PLANE_PRIMARY` / `CE_PLANE_OVERLAY`.
const PLANE_PRIMARY: u8 = 0;
const PLANE_OVERLAY: u8 = 1;

/// `CE_REJECT_*`: why a plane could not take a layer.
const REJECT_FORMAT: u32 = 1 << 1;
const REJECT_SCALING: u32 = 1 << 2;
const REJECT_IN_USE: u32 = 1 << 10;

/// `CE_BUFFER_READY` and `CE_BUFFER_SCANNING`.
const BUFFER_READY: i32 = 1;
const BUFFER_SCANNING: i32 = 3;

/// `CE_BACKEND_LATCHED` (into the backend) and `CE_EVENT_PRESENTED` (out).
const BACKEND_LATCHED: u8 = 0;
const EV_PRESENTED: u8 = 0;

/// The 1920x1080 output, as every scenario below uses it.
const OUTPUT: u32 = 0;
const OUTPUT_WIDTH: u32 = 1920;
const OUTPUT_HEIGHT: u32 = 1080;

// ---- fixed topologies -------------------------------------------------------

/// One plane (id 10, primary), XRGB8888 only, no scaling, fixed zpos 0.
fn caps_one_plane() -> Capabilities {
    let mut caps: Capabilities = unsafe { core::mem::zeroed() };
    // SAFETY: `Capabilities` is plain integers; zeroed is a valid all-off
    // state, which is what a C caller starts from before filling it in.
    caps.output_count = 1;
    caps.outputs[0] = OutputCaps {
        id: OUTPUT,
        width: OUTPUT_WIDTH,
        height: OUTPUT_HEIGHT,
        refresh_mhz: 60_000,
    };
    caps.plane_count = 1;
    caps.planes[0] = plane(10, PLANE_PRIMARY, &[XRGB8888]);
    caps
}

/// Two planes on the same output: the primary above (id 10, XRGB8888, no
/// scaling, fixed zpos 0) and an overlay (id 11, XRGB8888, scales up to 4x
/// each way, zpos 1..3).
fn caps_two_planes() -> Capabilities {
    let mut caps = caps_one_plane();
    caps.plane_count = 2;
    let mut overlay = plane(11, PLANE_OVERLAY, &[XRGB8888]);
    overlay.can_scale = 1;
    overlay.max_upscale = 4 << 16;
    overlay.max_downscale = 4 << 16;
    overlay.zpos_mutable = 1;
    overlay.zpos_min = 1;
    overlay.zpos_max = 3;
    caps.planes[1] = overlay;
    caps
}

fn plane(id: u32, kind: u8, formats: &[u32]) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
    plane.id = id;
    plane.kind = kind;
    plane.outputs = 1; // bit 0: the one output of these topologies
    plane.format_count = formats.len() as u32;
    for (slot, format) in plane.formats.iter_mut().zip(formats) {
        *slot = Format {
            modifier: 0, // CE_MODIFIER_LINEAR
            format: *format,
        };
    }
    plane.plane_alpha = 1;
    plane.blend_modes = 0b111; // CE_BLEND_OPAQUE, _PREMULTIPLIED, _COVERAGE
    plane.transforms = 1; // CE_TRANSFORM_NORMAL
    plane
}

/// A layer of a `w`x`h` buffer, drawn 1:1 at (0, 0) of the output.
fn layer(buffer: u32, w: u32, h: u32, z_order: i32) -> Layer {
    Layer {
        buffer,
        source: Rect {
            x: 0,
            y: 0,
            width: w,
            height: h,
        },
        destination: Rect {
            x: 0,
            y: 0,
            width: w,
            height: h,
        },
        z_order,
        alpha: ALPHA_OPAQUE,
        blend: 0,     // CE_BLEND_OPAQUE
        transform: 0, // CE_TRANSFORM_NORMAL
    }
}

// ---- scripted backend -------------------------------------------------------

struct Ctx {
    caps: Capabilities,
    check_calls: usize,
    commit_calls: usize,
    /// Assignments of the last `commit` call (these frames have at most 2).
    committed: [Assignment; 2],
    committed_count: usize,
    /// A latch to report for the last accepted submission, once.
    latch: Option<u64>,
    latch_reported: bool,
}

impl Ctx {
    fn new(caps: Capabilities) -> Self {
        Ctx {
            caps,
            check_calls: 0,
            commit_calls: 0,
            committed: [Assignment::default(); 2],
            committed_count: 0,
            latch: None,
            latch_reported: false,
        }
    }
}

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Ctx` given to `ce_engine_init` and stays alive as
    // long as the engine; `out` is the engine's description area.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    *out = ctx.caps;
}

unsafe extern "C" fn be_check(
    ctx: *mut c_void,
    frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    // SAFETY: the engine passes a valid frame and `count` assignments.
    let (ctx, frame) = unsafe { (&mut *ctx.cast::<Ctx>(), &*frame) };
    assert!(count <= frame.layer_count);
    assert!(count == 0 || !assignments.is_null());
    ctx.check_calls += 1;
    CE_OK
}

unsafe extern "C" fn be_commit(
    ctx: *mut c_void,
    submission: u64,
    frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    // SAFETY: as in `be_check`.
    let (ctx, frame) = unsafe { (&mut *ctx.cast::<Ctx>(), &*frame) };
    assert!(count == frame.layer_count, "commit must show every layer");
    assert!(count <= ctx.committed.len());
    if count != 0 {
        // SAFETY: a non-zero `count` means the engine passed `count` valid
        // assignments.
        let given = unsafe { core::slice::from_raw_parts(assignments, count) };
        for (slot, assignment) in ctx.committed.iter_mut().zip(given) {
            *slot = *assignment;
        }
    }
    ctx.committed_count = count;
    ctx.commit_calls += 1;
    ctx.latch = Some(submission);
    CE_OK
}

unsafe extern "C" fn be_poll(ctx: *mut c_void, out: *mut BackendEvent) -> bool {
    // SAFETY: as in `be_capabilities`.
    let (ctx, out) = unsafe { (&mut *ctx.cast::<Ctx>(), &mut *out) };
    match (ctx.latch, ctx.latch_reported) {
        (Some(submission), false) => {
            *out = BackendEvent {
                submission,
                output: OUTPUT,
                kind: BACKEND_LATCHED,
            };
            ctx.latch_reported = true;
            true
        }
        _ => false,
    }
}

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

// ---- fixture ----------------------------------------------------------------

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE + 64]);

struct Fixture {
    // Boxed: the engine keeps pointers into both.
    _storage: Box<Storage>,
    ctx: Box<Ctx>,
    engine: *mut ce_engine,
}

impl Fixture {
    fn new(caps: Capabilities) -> Self {
        let mut storage = Box::new(Storage([0xA5; CE_ENGINE_SIZE + 64]));
        let mut ctx = Box::new(Ctx::new(caps));
        let ops: *const Ops = &OPS;
        // SAFETY: `storage` is valid for `CE_ENGINE_SIZE` bytes at align 8,
        // `ops` is a valid ops table, and `ctx` outlives the engine.
        let engine = unsafe {
            ce_engine_init(
                storage.0.as_mut_ptr().cast(),
                CE_ENGINE_SIZE,
                ops.cast(),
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

    /// Registers a `w`x`h` buffer and finishes its first write, so it is
    /// ready to show, as a C producer would.
    fn ready(&mut self, id: u32, w: u32, h: u32, format: u32) {
        let info = BufferInfo {
            modifier: 0,
            width: w,
            height: h,
            format,
        };
        // SAFETY: the engine is live; `info` is a valid local.
        assert_eq!(
            unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) },
            CE_OK
        );
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write(self.engine, id) }, CE_OK);
    }

    fn state(&self, id: u32) -> i32 {
        // SAFETY: the engine is live.
        unsafe { ce_buffer_state(self.engine, id) }
    }

    /// Submits a frame of `layers` on `OUTPUT` and returns what the C call
    /// reported: the status, `ce_error_info`, and the submission id.
    fn present(&mut self, layers: &[Layer]) -> (i32, ErrorInfo, u64) {
        let frame = Frame {
            layers: layers.as_ptr(),
            layer_count: layers.len(),
            output: OUTPUT,
        };
        let mut info = ErrorInfo {
            status: 12345,
            layer: 0xDEAD,
            reasons: 0xDEAD,
            buffer: 0xDEAD,
            platform: 0x1234,
        };
        let mut submission = u64::MAX;
        // SAFETY: the engine is live; `frame` and its layers are valid for
        // the call; the out pointers are valid locals.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                (&raw mut info).cast(),
            )
        };
        assert_eq!(info.status, status, "info.status repeats the return");
        (status, info, submission)
    }

    fn poll(&mut self) -> (i32, Event) {
        let mut event = Event {
            submission: 0xDEAD,
            output: 0xDEAD,
            buffer: 0xDEAD,
            kind: 0xDE,
        };
        // SAFETY: the engine is live; `event` is a valid local.
        let rc = unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) };
        (rc, event)
    }

    /// The assignment the backend's `commit` was last handed.
    fn committed(&self) -> Assignment {
        assert_eq!(self.ctx.committed_count, 1);
        self.ctx.committed[0]
    }
}

// ---- §6.3: plane constraints as a C caller sees them ------------------------

/// (a) A buffer format the only plane does not list: `ce_present` refuses the
/// frame with `CE_ERR_NO_PLANE` and the FORMAT reason, and `ce_explain_layer`
/// names the same reason for that plane. `ce_present` composes nothing: the
/// composition target exists only in `ce_advise`, so the refusal is what the
/// present path can do.
#[test]
fn format_the_only_plane_lacks_is_refused_with_the_format_reason() {
    let mut f = Fixture::new(caps_one_plane());
    f.ready(1, 64, 64, NV12); // the plane lists XRGB8888 only
    let layers = [layer(1, 64, 64, 0)];
    let (status, info, submission) = f.present(&layers);
    assert_eq!(status, CE_ERR_NO_PLANE);
    assert_eq!(info.layer, 0, "the refusal names the layer");
    assert_ne!(info.reasons & REJECT_FORMAT, 0, "the reason is the format");
    assert_eq!(f.ctx.commit_calls, 0, "nothing was committed");
    assert_eq!(f.ctx.check_calls, 0, "no assignment reached the backend");
    assert_eq!(submission, u64::MAX, "no submission id was handed out");

    // The same reason without an engine, as `ce_explain_layer` reports it per
    // plane: reasons[0] is the plane the frame needed.
    let caps = caps_one_plane();
    let info_ = BufferInfo {
        modifier: 0,
        width: 64,
        height: 64,
        format: NV12,
    };
    let lay = layer(1, 64, 64, 0);
    let mut reasons = [0u32; 16]; // CE_MAX_PLANES
    let mut explained = ErrorInfo {
        status: 12345,
        ..ErrorInfo::default()
    };
    // SAFETY: `caps`, `lay` and `info_` are valid locals; `reasons` holds
    // CE_MAX_PLANES entries; the engine is not involved.
    let status = unsafe {
        ce_explain_layer(
            (&raw const caps).cast(),
            OUTPUT,
            (&raw const lay).cast(),
            (&raw const info_).cast(),
            reasons.as_mut_ptr(),
            (&raw mut explained).cast(),
        )
    };
    assert_eq!(status, CE_OK);
    assert_eq!(explained.status, CE_OK);
    assert_ne!(reasons[0] & REJECT_FORMAT, 0, "the plane lacks the format");
    assert_eq!(reasons[1..], [0u32; 15], "one plane, no other entries");
}

/// (b) A 128x128 buffer shown at 64x64 must scale. The topology has a plane
/// that cannot scale (id 10) and one that can (id 11); the plane the backend
/// is asked to program is the scaling one, never the other.
#[test]
fn scaled_layer_is_not_placed_on_the_plane_without_scaling() {
    let mut f = Fixture::new(caps_two_planes());
    f.ready(1, 128, 128, XRGB8888);
    let mut scaled = layer(1, 128, 128, 0);
    scaled.destination = Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    let (status, info, _submission) = f.present(&[scaled]);
    assert_eq!(status, CE_OK, "a scaling plane exists: {info:?}");
    let assignment = f.committed();
    assert_eq!(assignment.layer, 0);
    assert_eq!(
        assignment.plane_index, 1,
        "the layer went to planes[1], the scaling plane"
    );
    assert_eq!(assignment.plane, 11, "plane id 11: can_scale = 1");
    assert_eq!(
        assignment.destination,
        Rect {
            x: 0,
            y: 0,
            width: 64,
            height: 64,
        },
        "the scaling the C caller asked for is what the plane was told"
    );

    // Before any search: `ce_explain_layer` says on its own that the scaled
    // layer does not fit the non-scaling plane, and that scaling is not what
    // stops it on the scaling plane.
    let caps = caps_two_planes();
    let info_ = BufferInfo {
        modifier: 0,
        width: 128,
        height: 128,
        format: XRGB8888,
    };
    let mut reasons = [0u32; 16]; // CE_MAX_PLANES
    let mut explained = ErrorInfo {
        status: 12345,
        ..ErrorInfo::default()
    };
    // SAFETY: `caps`, `scaled` and `info_` are valid locals; `reasons` holds
    // CE_MAX_PLANES entries; the engine is not involved.
    let status = unsafe {
        ce_explain_layer(
            (&raw const caps).cast(),
            OUTPUT,
            (&raw const scaled).cast(),
            (&raw const info_).cast(),
            reasons.as_mut_ptr(),
            (&raw mut explained).cast(),
        )
    };
    assert_eq!(status, CE_OK);
    assert_ne!(reasons[0] & REJECT_SCALING, 0, "planes[0] cannot scale");
    assert_eq!(
        reasons[1], 0,
        "scaling does not stop the layer on planes[1]"
    );
}

/// (c) Two layers and one plane: `ce_present` is all-or-nothing, so it must
/// refuse the frame and name a layer rather than show one and forget the
/// other.
#[test]
fn two_layers_one_plane_report_the_unplaced_layer_and_commit_nothing() {
    let mut f = Fixture::new(caps_one_plane());
    f.ready(1, 64, 64, XRGB8888);
    f.ready(2, 64, 64, XRGB8888);
    let layers = [layer(1, 64, 64, 0), layer(2, 64, 64, 1)];
    let (status, info, submission) = f.present(&layers);
    assert_eq!(status, CE_ERR_NO_PLANE, "the frame was not split up");
    // As found: the search takes the plane for layer 0 first and fails at
    // layer 1, the second layer, which finds the only plane already taken.
    assert_eq!(
        info.layer, 1,
        "the refusal names layer 1, the one left over"
    );
    assert_ne!(
        info.reasons & REJECT_IN_USE,
        0,
        "the plane was taken by layer 0"
    );
    assert_eq!(f.ctx.commit_calls, 0, "nothing was committed");
    assert_eq!(
        f.ctx.check_calls, 0,
        "no full-frame assignment reached the backend"
    );
    assert_eq!(submission, u64::MAX, "no submission id was handed out");
    // Both buffers are untouched: still idle and ready, as if the frame had
    // never been offered.
    assert_eq!(f.state(1), BUFFER_READY, "buffer 1 still idle");
    assert_eq!(f.state(2), BUFFER_READY, "buffer 2 still idle");
}

/// (d) Positive control: a layer the plane can take is placed on it. The
/// backend is asked to program that plane with the layer's rectangles, and
/// the submission latches. As found: this scripted backend reports the latch
/// the moment its `commit` returns, which the header allows ("the new frame's
/// own latch may be reported as soon as it happens"), and the engine records
/// it before `ce_present` returns — so the buffer is already SCANNING when
/// the C caller looks, and `ce_poll_event` hands out the PRESENTED event.
#[test]
fn supported_layer_is_placed_on_the_plane() {
    let mut f = Fixture::new(caps_one_plane());
    f.ready(1, 64, 64, XRGB8888);
    let layers = [layer(1, 64, 64, 0)];
    let (status, info, submission) = f.present(&layers);
    assert_eq!(status, CE_OK, "{info:?}");
    assert_ne!(submission, u64::MAX, "the submission id was handed out");

    let assignment = f.committed();
    assert_eq!(assignment.layer, 0);
    assert_eq!(assignment.plane_index, 0);
    assert_eq!(assignment.plane, 10, "the only plane, id 10");
    assert_eq!(
        assignment.zpos, 0,
        "zpos of a fixed-zpos plane is its zpos_min"
    );
    assert_eq!(
        assignment.source,
        Rect {
            x: 0,
            y: 0,
            width: 64,
            height: 64,
        }
    );
    assert_eq!(
        assignment.destination,
        Rect {
            x: 0,
            y: 0,
            width: 64,
            height: 64,
        }
    );
    assert_eq!(
        f.ctx.check_calls, 1,
        "check was asked once about this assignment"
    );
    assert_eq!(
        f.state(1),
        BUFFER_SCANNING,
        "the backend reported the latch within its commit, and the engine recorded it"
    );

    // The C program polls; the engine reports the latch as a display event.
    let (rc, event) = f.poll();
    assert_eq!(rc, 1);
    assert_eq!(event.kind, EV_PRESENTED);
    assert_eq!(event.output, OUTPUT);
    assert_eq!(event.submission, submission);
    assert_eq!(f.state(1), BUFFER_SCANNING, "on screen");
    let (rc, _event) = f.poll();
    assert_eq!(rc, 0, "one latch, reported once");
}
