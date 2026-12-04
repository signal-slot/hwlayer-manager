//! `ce_advise` and `ce_explain_layer` on a modelled STM32MP257 (LTDC)
//! topology, through the C API.
//!
//! MODELLED / INFERRED: no hardware claim. The topology is the one of
//! `stm32mp257_ffi.rs` (a model of `docs/platform-capabilities.md` (STM32MP257 section) and
//! of the `Stm32Ltdc` profile claims): one 1920x1080@60 Hz output and three
//! planes, 34 the primary with a scaler, 42 an overlay with NV12 and a
//! scaler, 49 a cursor-class plane without a scaler. Linear modifiers only,
//! premultiplied blend, plane alpha, mutable zpos 0..=2, no transforms. The
//! scaling limits (up to 8x, no downscale) are a test stand-in.
//!
//! `ce_advise` is stateless and owns no handle. The only handles in play are
//! the buffers, which this file registers with an engine as a C caller
//! would, reads the table for the advice from, and unregisters at the end;
//! the fixture's `Drop` checks that every one was freed and that a second
//! unregister is refused as unknown.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;

use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct BufferInfo {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferEntry {
    buffer: u32,
    info: BufferInfo,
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
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ComposeTarget {
    modifier: u64,
    format: u32,
    blend: u8,
    enabled: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AdviseOptions {
    max_steps: u32,
    max_backend_checks: u32,
    max_candidates: u32,
    compose: ComposeTarget,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct LayerAdvice {
    assignment: Assignment,
    reasons: u32,
    placement: u8,
    blocker: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Advice {
    layers: [LayerAdvice; 16],
    compose: Assignment,
    layer_count: u32,
    compose_low: u32,
    compose_high: u32,
    has_compose: u8,
}

// ---- header constants ------------------------------------------------------

const fn fourcc(code: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*code)
}

const XR24: u32 = fourcc(b"XR24");
const NV12: u32 = fourcc(b"NV12");
const KIND_PRIMARY: u8 = 0;
const KIND_OVERLAY: u8 = 1;
const KIND_CURSOR: u8 = 2;
const BLEND_MASK_PREMULTIPLIED: u8 = 1 << 1;
const BLEND_PREMULTIPLIED: u8 = 1;
const TRANSFORM_ROTATE_90: u8 = 1;
const REJECT_FORMAT: u32 = 1 << 1;
const REJECT_SCALING: u32 = 1 << 2;
const REJECT_TRANSFORM: u32 = 1 << 6;
const SCREEN_W: u32 = 1920;
const SCREEN_H: u32 = 1080;
const OUT: u32 = 0;

const RGB: [u32; 4] = [XR24, fourcc(b"AR24"), fourcc(b"RG16"), fourcc(b"RG24")];

fn plane(id: u32, kind: u8, extra: &[u32], scaler: bool) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut p: PlaneCaps = unsafe { core::mem::zeroed() };
    p.id = id;
    p.outputs = 1;
    p.kind = kind;
    p.plane_alpha = 1;
    p.blend_modes = BLEND_MASK_PREMULTIPLIED;
    p.zpos_mutable = 1;
    p.zpos_min = 0;
    p.zpos_max = 2;
    if scaler {
        p.can_scale = 1;
        p.max_upscale = 8 << 16;
        p.max_downscale = 1 << 16;
    }
    for &code in RGB.iter().chain(extra) {
        p.formats[p.format_count as usize] = Format {
            modifier: 0,
            format: code,
        };
        p.format_count += 1;
    }
    p
}

fn caps() -> Box<Capabilities> {
    // SAFETY: every field of `Capabilities` is a plain integer.
    let mut c: Box<Capabilities> = Box::new(unsafe { core::mem::zeroed() });
    c.output_count = 1;
    c.outputs[0] = OutputCaps {
        id: OUT,
        width: SCREEN_W,
        height: SCREEN_H,
        refresh_mhz: 60_000,
    };
    c.plane_count = 3;
    c.planes[0] = plane(34, KIND_PRIMARY, &[], true);
    c.planes[1] = plane(42, KIND_OVERLAY, &[NV12], true);
    c.planes[2] = plane(49, KIND_CURSOR, &[], false);
    c
}

// ---- engine-held buffers -----------------------------------------------------

unsafe extern "C" fn be_capabilities(_ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `out` is the engine's description area, valid for writes.
    unsafe { *out = *caps() };
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut Capabilities)>,
    check: Option<unsafe extern "C" fn()>,
    commit: Option<unsafe extern "C" fn()>,
    poll_event: Option<unsafe extern "C" fn()>,
}

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: None,
    commit: None,
    poll_event: None,
};

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

/// Owns an engine and the buffers registered with it; `Drop` frees each one
/// and checks that none is left.
struct Buffers {
    _storage: Box<Storage>,
    engine: *mut ce_engine,
    table: Vec<BufferEntry>,
}

impl Buffers {
    fn new() -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut ctx = 0u8;
        // SAFETY: the storage is large and aligned enough and outlives the
        // engine; `OPS` is a valid table; the context is unused by it.
        let engine = unsafe {
            ce_engine_init(
                storage.0.as_mut_ptr().cast(),
                CE_ENGINE_SIZE,
                (&OPS as *const Ops).cast(),
                (&raw mut ctx).cast(),
            )
        };
        assert!(!engine.is_null());
        Buffers {
            _storage: storage,
            engine,
            table: Vec::new(),
        }
    }

    fn add(&mut self, id: u32, width: u32, height: u32, format: u32) -> BufferInfo {
        let info = BufferInfo {
            modifier: 0,
            width,
            height,
            format,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        let rc = unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) };
        assert_eq!(rc, CE_OK);
        self.table.push(BufferEntry { buffer: id, info });
        info
    }
}

impl Drop for Buffers {
    fn drop(&mut self) {
        for entry in &self.table {
            // SAFETY: the engine is live.
            let first = unsafe { ce_unregister_buffer(self.engine, entry.buffer) };
            // SAFETY: as above.
            let second = unsafe { ce_unregister_buffer(self.engine, entry.buffer) };
            if !std::thread::panicking() {
                assert_eq!(first, CE_OK, "buffer {} was not freed", entry.buffer);
                assert_eq!(
                    second, CE_ERR_UNKNOWN_BUFFER,
                    "buffer {} lingers",
                    entry.buffer
                );
            }
        }
    }
}

// ---- helpers -------------------------------------------------------------------

fn rect(width: u32, height: u32) -> Rect {
    Rect {
        x: 0,
        y: 0,
        width,
        height,
    }
}

fn layer(buffer: u32, source: Rect, destination: Rect, z_order: i32) -> Layer {
    Layer {
        buffer,
        source,
        destination,
        z_order,
        alpha: 0xFFFF,
        blend: BLEND_PREMULTIPLIED,
        transform: 0,
    }
}

fn advise(
    caps: &Capabilities,
    b: &Buffers,
    layers: &[Layer],
    compose: bool,
) -> (i32, Advice, ErrorInfo) {
    let frame = Frame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: OUT,
    };
    let options = AdviseOptions {
        compose: ComposeTarget {
            modifier: 0,
            format: XR24,
            blend: BLEND_PREMULTIPLIED,
            enabled: u8::from(compose),
        },
        ..AdviseOptions::default()
    };
    // SAFETY: every field of `Advice` is a plain integer.
    let mut advice: Advice = unsafe { core::mem::zeroed() };
    let mut info = ErrorInfo::default();
    // SAFETY: the mirrors have the header's layout; every pointer is valid.
    let status = unsafe {
        ce_advise(
            (caps as *const Capabilities).cast(),
            b.table.as_ptr().cast(),
            b.table.len(),
            (&raw const frame).cast(),
            (&raw const options).cast(),
            None,
            core::ptr::null_mut(),
            (&raw mut advice).cast(),
            (&raw mut info).cast(),
        )
    };
    assert_eq!(info.status, status);
    (status, advice, info)
}

fn explain(caps: &Capabilities, l: &Layer, info: &BufferInfo) -> (i32, [u32; 16]) {
    let mut reasons = [0xFFFF_FFFFu32; 16];
    // SAFETY: valid pointers as the function requires.
    let status = unsafe {
        ce_explain_layer(
            (caps as *const Capabilities).cast(),
            OUT,
            (l as *const Layer).cast(),
            (info as *const BufferInfo).cast(),
            reasons.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    (status, reasons)
}

// ---- tests (modelled topology, no hardware claim) --------------------------

/// An unscaled NV12 layer fits only plane 42.
#[test]
fn nv12_layer_is_advised_plane_42() {
    let caps = caps();
    let mut b = Buffers::new();
    b.add(1, 640, 480, NV12);
    let layers = [layer(1, rect(640, 480), rect(640, 480), 0)];
    let (status, advice, _) = advise(&caps, &b, &layers, false);
    assert_eq!(status, CE_OK);
    assert_eq!(advice.layer_count, 1);
    let a = advice.layers[0];
    assert_eq!(a.placement, CE_PLACE_PLANE);
    assert_eq!(a.blocker, CE_BLOCKER_NONE);
    assert_eq!(a.assignment.plane, 42);
    assert_eq!(a.assignment.plane_index, 1);
    assert_eq!(advice.has_compose, 0);

    // Same advice again: stateless and stable.
    let (_, again, _) = advise(&caps, &b, &layers, false);
    assert_eq!(again.layers[0], a);
}

/// An upscaled RGB layer goes to plane 34, the first plane with a scaler,
/// and plane 49 (no scaler) is the one that reports SCALING.
#[test]
fn scaled_layer_is_advised_plane_34() {
    let caps = caps();
    let mut b = Buffers::new();
    let info = b.add(1, 640, 360, XR24);
    let layers = [layer(1, rect(640, 360), rect(1280, 720), 0)];
    let (status, advice, _) = advise(&caps, &b, &layers, false);
    assert_eq!(status, CE_OK);
    let a = advice.layers[0];
    assert_eq!(a.placement, CE_PLACE_PLANE);
    assert_eq!(a.assignment.plane, 34);
    assert_eq!(a.assignment.destination, rect(1280, 720));

    let (status, reasons) = explain(&caps, &layers[0], &info);
    assert_eq!(status, CE_OK);
    assert_eq!(reasons[0], 0);
    assert_eq!(reasons[1], 0);
    assert_eq!(reasons[2], REJECT_SCALING);
    assert!(reasons[3..].iter().all(|r| *r == 0));
}

/// A rotated layer, and a downscaled one, fall back to composition; the
/// reasons per plane are the same on every call.
#[test]
fn unclaimed_transform_and_downscale_fall_back_with_stable_reasons() {
    let caps = caps();
    let mut b = Buffers::new();
    let info = b.add(1, 640, 480, XR24);
    let mut rotated = layer(1, rect(640, 480), rect(480, 640), 0);
    rotated.transform = TRANSFORM_ROTATE_90;
    let downscaled = layer(1, rect(640, 480), rect(320, 240), 0);

    for (l, bit) in [(rotated, REJECT_TRANSFORM), (downscaled, REJECT_SCALING)] {
        let (status, advice, _) = advise(&caps, &b, &[l], true);
        assert_eq!(status, CE_OK);
        let a = advice.layers[0];
        assert_eq!(a.placement, CE_PLACE_COMPOSE);
        assert_eq!(a.blocker, CE_BLOCKER_STATIC);
        assert_eq!(a.reasons & bit, bit);
        assert_eq!(advice.has_compose, 1);

        let (status, first) = explain(&caps, &l, &info);
        assert_eq!(status, CE_OK);
        assert_eq!(&first[..3], &[bit; 3], "every plane gives the same reason");
        assert!(first[3..].iter().all(|r| *r == 0));
        for _ in 0..3 {
            assert_eq!(explain(&caps, &l, &info), (CE_OK, first));
        }
    }

    // An NV12 buffer on the planes without NV12 reports FORMAT there only.
    let nv12 = b.add(2, 64, 64, NV12);
    let video = layer(2, rect(64, 64), rect(64, 64), 0);
    let (status, reasons) = explain(&caps, &video, &nv12);
    assert_eq!(status, CE_OK);
    assert_eq!(reasons[0], REJECT_FORMAT);
    assert_eq!(reasons[1], 0);
    assert_eq!(reasons[2], REJECT_FORMAT);

    // With composition disabled the rotated layer is still reported as
    // composed, with its blocker, and no composition target is returned.
    let (status, advice, _) = advise(&caps, &b, &[rotated], false);
    assert_eq!(status, CE_OK);
    assert_eq!(advice.layers[0].placement, CE_PLACE_COMPOSE);
    assert_eq!(advice.layers[0].blocker, CE_BLOCKER_STATIC);
    assert_eq!(advice.has_compose, 0);
}

/// A mixed frame; the fixture's `Drop` frees and checks every buffer.
#[test]
fn mixed_frame_places_each_layer_and_frees_every_buffer() {
    let caps = caps();
    let mut b = Buffers::new();
    b.add(1, 640, 360, XR24);
    b.add(2, 640, 480, NV12);
    let layers = [
        layer(1, rect(640, 360), rect(1280, 720), 0),
        layer(2, rect(640, 480), rect(640, 480), 1),
    ];
    let (status, advice, _) = advise(&caps, &b, &layers, false);
    assert_eq!(status, CE_OK);
    assert_eq!(advice.layers[0].assignment.plane, 34);
    assert_eq!(advice.layers[1].assignment.plane, 42);
    drop(b);
}
