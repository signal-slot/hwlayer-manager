//! The candidate AM62P DSS two-plane topology of
//! `crates/composition-core/tests/am62p_dss.rs`, built through the C API and
//! planned with `ce_advise` and `ce_explain_layer`. Host test on a model: the
//! outcomes must match what the core test asserts. The constants are the ones
//! that test reads from source (`backends/twoplane/ce_twoplane.c`).
//!
//! What the C API cannot express here, and which is not added:
//! - `PlanError::NoPlane` as a value: `ce_advise` never returns it. A frame
//!   that does not fit the planes is `CE_OK` with `CE_PLACE_COMPOSE` and a
//!   blocker (composition disabled) or a composed run (enabled). The static
//!   per-plane reasons come from `ce_explain_layer`. `ce_present` is not used.
//! - `Zpos::Fixed(z)` is `zpos_mutable == 0` with `zpos_min == zpos_max == z`,
//!   and `scaling: None` is `can_scale == 0`. Both are expressed.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ptr::null_mut;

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
#[derive(Clone, Copy, Default)]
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
#[derive(Clone, Copy, Default)]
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

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferEntry {
    buffer: u32,
    info: BufferInfo,
}

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const RGB565: u32 = fourcc(b'R', b'G', b'1', b'6');
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');
const ARGB8888: u32 = fourcc(b'A', b'R', b'2', b'4');
const ALPHA_OPAQUE: u16 = 0xFFFF;
const BLEND_OPAQUE: u8 = 0;
const BLEND_PREMULTIPLIED: u8 = 1;
const PLACE_PLANE: u8 = 0;
const PLACE_COMPOSE: u8 = 1;
const BLOCKER_NONE: u8 = 0;
const BLOCKER_STATIC: u8 = 1;
const REJECT_FORMAT: u32 = 1 << 1;
const REJECT_BLEND: u32 = 1 << 5;

const APP: u32 = 0;
const SAFETY: u32 = 1;
const OUT: u32 = 0;
const W: u32 = 1280;
const H: u32 = 800;
const APP_FORMATS: [u32; 3] = [RGB565, XRGB8888, ARGB8888];

fn plane(id: u32, kind: u8, z: i32, blend: u8, formats: &[u32]) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut p: PlaneCaps = unsafe { core::mem::zeroed() };
    p.id = id;
    p.kind = kind;
    p.outputs = 1;
    p.zpos_min = z;
    p.zpos_max = z;
    p.blend_modes = 1 << blend;
    p.transforms = 1;
    p.full_output_only = 1;
    p.format_count = formats.len() as u32;
    for (i, f) in formats.iter().enumerate() {
        p.formats[i] = Format {
            modifier: 0,
            format: *f,
        };
    }
    p
}

/// app: primary, zpos 0, opaque only; safety: overlay, zpos 1, premultiplied
/// only, ARGB8888 only; both normal transform, no scaler, full output only.
fn caps() -> Box<Capabilities> {
    // SAFETY: every field of `Capabilities` is a plain integer.
    let mut c: Box<Capabilities> = Box::new(unsafe { core::mem::zeroed() });
    c.output_count = 1;
    c.outputs[0] = OutputCaps {
        id: OUT,
        width: W,
        height: H,
        refresh_mhz: 60_000,
    };
    c.plane_count = 2;
    c.planes[0] = plane(APP, 0, 0, BLEND_OPAQUE, &APP_FORMATS);
    c.planes[1] = plane(SAFETY, 1, 1, BLEND_PREMULTIPLIED, &[ARGB8888]);
    c.replace_pending = 1;
    c
}

fn entry(buffer: u32, format: u32) -> BufferEntry {
    BufferEntry {
        buffer,
        info: BufferInfo {
            modifier: 0,
            width: W,
            height: H,
            format,
        },
    }
}

fn layer(buffer: u32, z_order: i32, blend: u8) -> Layer {
    let r = Rect {
        x: 0,
        y: 0,
        width: W,
        height: H,
    };
    Layer {
        buffer,
        source: r,
        destination: r,
        z_order,
        alpha: ALPHA_OPAQUE,
        blend,
        transform: 0,
    }
}

fn app_layer(buffer: u32, z: i32) -> Layer {
    layer(buffer, z, BLEND_OPAQUE)
}

fn safety_layer(buffer: u32, z: i32) -> Layer {
    layer(buffer, z, BLEND_PREMULTIPLIED)
}

fn advise(layers: &[Layer], buffers: &[BufferEntry], compose: bool) -> Box<Advice> {
    let caps = caps();
    let frame = Frame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: OUT,
    };
    let options = AdviseOptions {
        compose: ComposeTarget {
            modifier: 0,
            format: XRGB8888,
            blend: BLEND_OPAQUE,
            enabled: compose as u8,
        },
        ..AdviseOptions::default()
    };
    // SAFETY: every field of `Advice` is a plain integer.
    let mut advice: Box<Advice> = Box::new(unsafe { core::mem::zeroed() });
    let mut info = ErrorInfo::default();
    // SAFETY: the mirrors have the header's layout; the pointers are valid.
    let status = unsafe {
        ce_advise(
            (&raw const *caps).cast(),
            buffers.as_ptr().cast(),
            buffers.len(),
            (&raw const frame).cast(),
            (&raw const options).cast(),
            None,
            null_mut(),
            (&raw mut *advice).cast(),
            (&raw mut info).cast(),
        )
    };
    assert_eq!(status, CE_OK, "reasons {:#x}", info.reasons);
    advice
}

/// (plane, zpos) of each layer, in frame order; `None` if not on a plane.
fn planes(a: &Advice) -> Vec<Option<(u32, i32)>> {
    a.layers[..a.layer_count as usize]
        .iter()
        .map(|l| (l.placement == PLACE_PLANE).then_some((l.assignment.plane, l.assignment.zpos)))
        .collect()
}

#[test]
fn two_layers_map_to_the_two_planes() {
    let layers = [app_layer(1, 0), safety_layer(2, 1)];
    let b = [entry(1, XRGB8888), entry(2, ARGB8888)];
    for compose in [false, true] {
        let a = advise(&layers, &b, compose);
        assert_eq!(planes(&a), vec![Some((APP, 0)), Some((SAFETY, 1))]);
        assert!(a.layers[..2].iter().all(|l| l.blocker == BLOCKER_NONE));
        assert_eq!(a.has_compose, 0, "direct: nothing composed");
    }
}

#[test]
fn app_formats_reach_the_app_plane_and_safety_keeps_its_plane() {
    for f in APP_FORMATS {
        let a = advise(&[app_layer(1, 0)], &[entry(1, f)], false);
        assert_eq!(planes(&a), vec![Some((APP, 0))], "{f:#x}");
    }
    // A premultiplied layer alone cannot use the opaque-only app plane.
    let a = advise(&[safety_layer(1, 0)], &[entry(1, ARGB8888)], false);
    assert_eq!(planes(&a), vec![Some((SAFETY, 1))]);
    // Frame order does not decide the plane.
    let b = [entry(1, XRGB8888), entry(2, ARGB8888)];
    let a = advise(&[safety_layer(2, 1), app_layer(1, 0)], &b, false);
    assert_eq!(planes(&a), vec![Some((SAFETY, 1)), Some((APP, 0))]);
}

#[test]
fn safety_plane_takes_only_argb8888() {
    let caps = caps();
    let l = safety_layer(1, 0);
    let info = BufferInfo {
        modifier: 0,
        width: W,
        height: H,
        format: RGB565,
    };
    let mut reasons = [0u32; 16];
    let mut err = ErrorInfo::default();
    // SAFETY: the mirrors have the header's layout; the pointers are valid.
    let status = unsafe {
        ce_explain_layer(
            (&raw const *caps).cast(),
            OUT,
            (&raw const l).cast(),
            (&raw const info).cast(),
            reasons.as_mut_ptr(),
            (&raw mut err).cast(),
        )
    };
    assert_eq!(status, CE_OK);
    assert_ne!(reasons[SAFETY as usize] & REJECT_FORMAT, 0);
    // Without composition the layer is left to the caller, blocked statically.
    let a = advise(&[l], &[entry(1, RGB565)], false);
    assert_eq!(planes(&a), vec![None]);
    assert_eq!(a.layers[0].placement, PLACE_COMPOSE);
    assert_eq!(a.layers[0].blocker, BLOCKER_STATIC);
    // `ce_advise` reports only the reasons every plane shares: the app plane
    // refuses the blend, the safety plane the format, so none is common. The
    // core test sees FORMAT in `NoPlane`, which the C API does not return.
    assert_eq!(a.layers[0].reasons, 0);
    assert_ne!(reasons[APP as usize] & REJECT_BLEND, 0);
}

#[test]
fn a_third_layer_has_no_plane_and_advise_composes() {
    let layers = [app_layer(1, 0), app_layer(2, 1), safety_layer(3, 2)];
    let b = [entry(1, XRGB8888), entry(2, ARGB8888), entry(3, ARGB8888)];
    // Composition off: not all three fit, so none is placed on a plane.
    let a = advise(&layers, &b, false);
    assert_eq!(a.has_compose, 0);
    assert!(a.layers[..3].iter().all(|l| l.placement == PLACE_COMPOSE));
    // Composition on: a run is composed, the top safety layer keeps its plane.
    let a = advise(&layers, &b, true);
    assert_eq!(a.has_compose, 1);
    assert_eq!(a.layers[2].placement, PLACE_PLANE);
    assert_eq!(a.layers[2].assignment.plane, SAFETY);
    assert_eq!(a.layers[2].blocker, BLOCKER_NONE);
    assert!(a.compose_low <= a.compose_high && a.compose_high < 2);
}
