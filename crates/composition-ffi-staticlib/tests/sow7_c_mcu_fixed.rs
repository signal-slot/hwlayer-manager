//! SoW §7 bullet 7 (MCU targets: a fixed, allocation-free planning path with
//! bounded memory), as a C caller sees it through the C ABI: the capacities
//! are compile-time constants of the header (`CE_ENGINE_SIZE`,
//! `CE_MAX_LAYERS`, `CE_MAX_BUFFERS`), the engine lives in caller storage,
//! and a request beyond a capacity gets a status code, never silence.
//!
//! Host-only, and NOT measured on an MCU. The thumbv7em build uses
//! `--no-default-features --features panic-handler`, which cannot run on the
//! host; these tests run the default features (`std`) of the same C
//! functions, the closest configuration that can run here. They show the
//! behaviour of the C ABI code path, not stack use, code size, timing or
//! absence of allocation on a target.
//!
//! The C functions are the `#[no_mangle]` ones of `composition-ffi`, which
//! `composition-ffi-staticlib` re-exports as `libcomposition_engine.a`. The
//! structures are declared here with the layout of the header, because the
//! fields of the Rust mirrors are private. `ce_abi_check` guards the sizes.

// The C ABI cannot be called without `unsafe`; every block has a SAFETY comment.
#![allow(non_camel_case_types, unsafe_code)]

extern crate composition_ffi as _;

use std::ffi::c_void;

const CE_MAX_OUTPUTS: usize = 4;
const CE_MAX_PLANES: usize = 16;
const CE_MAX_LAYERS: usize = 16;
const CE_MAX_FORMATS: usize = 32;
const CE_MAX_BUFFERS: u32 = 64;
const CE_MAX_RESOURCE_GROUPS: usize = 8;
const CE_ENGINE_SIZE: usize = 28672;

const CE_OK: i32 = 0;
const CE_ERR_TOO_MANY_LAYERS: i32 = -11;
const CE_ERR_BUFFER_TABLE_FULL: i32 = -31;
const CE_FORMAT_XRGB8888: u32 = u32::from_le_bytes(*b"XR24");
const CE_PLANE_PRIMARY: u8 = 0;

const OUT: u32 = 7;
const PLANE: u32 = 31;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ce_rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
struct ce_buffer_info {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ce_layer {
    buffer: u32,
    source: ce_rect,
    destination: ce_rect,
    z_order: i32,
    alpha: u16,
    blend: u8,
    transform: u8,
}

#[repr(C)]
struct ce_frame {
    layers: *const ce_layer,
    layer_count: usize,
    output: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ce_assignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: ce_rect,
    destination: ce_rect,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ce_format {
    modifier: u64,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ce_plane_caps {
    formats: [ce_format; CE_MAX_FORMATS],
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
struct ce_output_caps {
    id: u32,
    width: u32,
    height: u32,
    refresh_mhz: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ce_resource_group {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

#[repr(C)]
struct ce_capabilities {
    planes: [ce_plane_caps; CE_MAX_PLANES],
    outputs: [ce_output_caps; CE_MAX_OUTPUTS],
    groups: [ce_resource_group; CE_MAX_RESOURCE_GROUPS],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
}

#[repr(C)]
struct ce_backend_event {
    submission: u64,
    output: u32,
    kind: u8,
}

#[repr(C)]
struct ce_backend_ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut ce_capabilities)>,
    check: Option<
        unsafe extern "C" fn(*mut c_void, *const ce_frame, *const ce_assignment, usize) -> i32,
    >,
    commit: Option<
        unsafe extern "C" fn(*mut c_void, u64, *const ce_frame, *const ce_assignment, usize) -> i32,
    >,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut ce_backend_event) -> bool>,
}

#[repr(C)]
#[derive(Default)]
struct ce_error_info {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
struct ce_engine {
    _private: [u8; 0],
}

extern "C" {
    fn ce_engine_init(
        storage: *mut c_void,
        size: usize,
        ops: *const ce_backend_ops,
        ctx: *mut c_void,
    ) -> *mut ce_engine;
    fn ce_register_buffer(engine: *mut ce_engine, buffer: u32, info: *const ce_buffer_info) -> i32;
    fn ce_finish_write(engine: *mut ce_engine, buffer: u32) -> i32;
    fn ce_present(
        engine: *mut ce_engine,
        frame: *const ce_frame,
        submission: *mut u64,
        info: *mut ce_error_info,
    ) -> i32;
}

/// Counts what reaches the backend, to show that a refused frame does not.
struct Backend {
    commits: u32,
}

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut ce_capabilities) {
    // SAFETY: the engine passes a zeroed, writable `ce_capabilities`.
    let out = unsafe { &mut *out };
    out.output_count = 1;
    out.outputs[0] = ce_output_caps {
        id: OUT,
        width: 640,
        height: 480,
        refresh_mhz: 60000,
    };
    out.plane_count = 1;
    out.planes[0].id = PLANE;
    out.planes[0].kind = CE_PLANE_PRIMARY;
    out.planes[0].outputs = 1;
    out.planes[0].format_count = 1;
    out.planes[0].blend_modes = 1; // opaque only
    out.planes[0].formats[0] = ce_format {
        modifier: 0,
        format: CE_FORMAT_XRGB8888,
    };
    out.replace_pending = 1;
}

unsafe extern "C" fn be_check(
    _ctx: *mut c_void,
    _frame: *const ce_frame,
    _assignments: *const ce_assignment,
    _count: usize,
) -> i32 {
    CE_OK
}

unsafe extern "C" fn be_commit(
    ctx: *mut c_void,
    _submission: u64,
    _frame: *const ce_frame,
    _assignments: *const ce_assignment,
    _count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Backend` that the test passed to `ce_engine_init`
    // and keeps alive, and nothing else uses it during the call.
    unsafe { (*ctx.cast::<Backend>()).commits += 1 };
    CE_OK
}

unsafe extern "C" fn be_poll_event(_ctx: *mut c_void, _out: *mut ce_backend_event) -> bool {
    false
}

static OPS: ce_backend_ops = ce_backend_ops {
    capabilities: Some(be_capabilities),
    check: Some(be_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll_event),
};

/// Engine storage of exactly the size the header promises, aligned as
/// `CE_ENGINE_ALIGN` (8) requires.
#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

fn buffer_info() -> ce_buffer_info {
    ce_buffer_info {
        modifier: 0,
        width: 640,
        height: 480,
        format: CE_FORMAT_XRGB8888,
    }
}

fn layer(buffer: u32) -> ce_layer {
    ce_layer {
        buffer,
        source: ce_rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        },
        destination: ce_rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        },
        z_order: 0,
        alpha: 0xFFFF,
        blend: 0,
        transform: 0,
    }
}

/// Creates an engine in storage of exactly `CE_ENGINE_SIZE` bytes, with one
/// buffer (id 1) registered and written.
fn engine_with_buffer(storage: &mut Storage, backend: &mut Backend) -> *mut ce_engine {
    // SAFETY: `storage` is writable, aligned to 8 and `CE_ENGINE_SIZE` long;
    // `OPS` is a valid table of functions that accept `backend`, which
    // outlives the engine in every caller.
    let engine = unsafe {
        ce_engine_init(
            storage.0.as_mut_ptr().cast(),
            storage.0.len(),
            &OPS,
            (backend as *mut Backend).cast(),
        )
    };
    assert!(
        !engine.is_null(),
        "ce_engine_init refused full-size storage"
    );
    let info = buffer_info();
    // SAFETY: `engine` comes from `ce_engine_init`; `info` is valid.
    assert_eq!(unsafe { ce_register_buffer(engine, 1, &info) }, CE_OK);
    // SAFETY: as above.
    assert_eq!(unsafe { ce_finish_write(engine, 1) }, CE_OK);
    engine
}

/// Presents `layers` on the output and returns the status and error info.
fn present(engine: *mut ce_engine, layers: &[ce_layer]) -> (i32, ce_error_info) {
    let frame = ce_frame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: OUT,
    };
    let mut submission = 0u64;
    let mut info = ce_error_info::default();
    // SAFETY: `engine` comes from `ce_engine_init`; `frame.layers` points to
    // `layer_count` layers that outlive the call; the out pointers are valid.
    let status = unsafe { ce_present(engine, &frame, &mut submission, &mut info) };
    (status, info)
}

#[test]
fn undersized_storage_is_refused_with_null_and_exact_size_works() {
    let mut storage = Storage([0; CE_ENGINE_SIZE]);
    let mut backend = Backend { commits: 0 };
    let ctx: *mut c_void = (&mut backend as *mut Backend).cast();
    // SAFETY: `storage` is writable for the size passed (64 bytes, far below
    // what the engine needs); it refuses before writing. `OPS` is valid.
    // CE_ENGINE_SIZE is an upper bound, so only a clearly too small size is
    // pinned here, not CE_ENGINE_SIZE - 1.
    let engine = unsafe { ce_engine_init(storage.0.as_mut_ptr().cast(), 64, &OPS, ctx) };
    assert!(engine.is_null(), "undersized storage must give NULL");
    // The same storage, at its full size, works afterwards.
    let engine = engine_with_buffer(&mut storage, &mut backend);
    assert_eq!(present(engine, &[layer(1)]).0, CE_OK);
    assert_eq!(backend.commits, 1);
}

#[test]
fn frame_over_the_layer_capacity_is_rejected_then_a_legal_frame_works() {
    let mut storage = Storage([0; CE_ENGINE_SIZE]);
    let mut backend = Backend { commits: 0 };
    let engine = engine_with_buffer(&mut storage, &mut backend);

    let too_many = vec![layer(1); CE_MAX_LAYERS + 1];
    let (status, info) = present(engine, &too_many);
    assert_eq!(status, CE_ERR_TOO_MANY_LAYERS);
    assert_eq!(info.status, CE_ERR_TOO_MANY_LAYERS);
    assert_eq!(
        backend.commits, 0,
        "a refused frame must not reach the backend"
    );

    // Refused again, identically: the refusal left no state behind.
    assert_eq!(present(engine, &too_many).0, CE_ERR_TOO_MANY_LAYERS);

    let (status, info) = present(engine, &[layer(1)]);
    assert_eq!(status, CE_OK);
    assert_eq!(info.status, CE_OK);
    assert_eq!(backend.commits, 1);
}

#[test]
fn buffer_table_full_is_reported_and_the_engine_keeps_working() {
    let mut storage = Storage([0; CE_ENGINE_SIZE]);
    let mut backend = Backend { commits: 0 };
    let engine = engine_with_buffer(&mut storage, &mut backend);

    let info = buffer_info();
    // Buffer 1 is registered; fill the table to CE_MAX_BUFFERS.
    for id in 2..=CE_MAX_BUFFERS {
        // SAFETY: `engine` comes from `ce_engine_init`; `info` is valid.
        assert_eq!(unsafe { ce_register_buffer(engine, id, &info) }, CE_OK);
    }
    // SAFETY: as above.
    let status = unsafe { ce_register_buffer(engine, CE_MAX_BUFFERS + 1, &info) };
    assert_eq!(status, CE_ERR_BUFFER_TABLE_FULL);

    // The full table does not stop a frame that uses a registered buffer.
    assert_eq!(present(engine, &[layer(1)]).0, CE_OK);
    assert_eq!(backend.commits, 1);
}
