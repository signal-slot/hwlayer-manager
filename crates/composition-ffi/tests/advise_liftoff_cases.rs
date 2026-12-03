//! `ce_advise` and `composition_core::advise` on the scenes of the ported
//! libliftoff test cases.
//!
//! `crates/composition-core/tests/liftoff_cases.rs` ports six libliftoff
//! test cases (`test_alloc.c`, `test_prop.c`, commit c4226a7, read from source
//! in `docs/libliftoff-tests-source.md`) as scenes for `advise`. This file
//! rebuilds the same scenes from plain data, runs each through the C entry
//! point `ce_advise` and through `advise`, and asserts that placements
//! (plane, index, zpos, rectangles), blockers, reasons, the composition
//! assignment and run, and the number of composed layers are equal.
//!
//! This is a parity test of the two entry points. It does not run libliftoff
//! and says nothing about libliftoff's results; those are asserted in
//! `liftoff_cases.rs`.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::mem::size_of;

use composition_core as core_api;
use composition_core::{
    AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    Transform, Verdict, Zpos,
};
use composition_ffi::*;

// ---- C-layout mirrors of the header's structures -------------------------

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CRect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CBufferInfo {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CLayer {
    buffer: u32,
    source: CRect,
    destination: CRect,
    z_order: i32,
    alpha: u16,
    blend: u8,
    transform: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CFrame {
    layers: *const CLayer,
    layer_count: usize,
    output: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CAssignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: CRect,
    destination: CRect,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CFormat {
    modifier: u64,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CPlaneCaps {
    formats: [CFormat; 32],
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
struct COutputCaps {
    id: u32,
    width: u32,
    height: u32,
    refresh_mhz: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CResourceGroup {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CCapabilities {
    planes: [CPlaneCaps; 16],
    outputs: [COutputCaps; 4],
    groups: [CResourceGroup; 8],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CComposeTarget {
    modifier: u64,
    format: u32,
    blend: u8,
    enabled: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CAdviseOptions {
    max_steps: u32,
    max_backend_checks: u32,
    max_candidates: u32,
    compose: CComposeTarget,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CLayerAdvice {
    assignment: CAssignment,
    reasons: u32,
    placement: u8,
    blocker: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CAdvice {
    layers: [CLayerAdvice; 16],
    compose: CAssignment,
    layer_count: u32,
    compose_low: u32,
    compose_high: u32,
    has_compose: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CBufferEntry {
    buffer: u32,
    info: CBufferInfo,
}

// ---- scene description (the helper of liftoff_cases.rs, as data) ---------

const OUT: u32 = 0;
const W: u32 = 1920;
const H: u32 = 1080;

// Plane ids, named as in libliftoff's test_alloc.c.
const P: u32 = 1;
const C: u32 = 2;
const A: u32 = 3;
const B: u32 = 4;

const OPAQUE: u8 = 1 << 0;

/// The format that stands for "layer `n`" in a plane's compatibility list.
fn fmt(n: u8) -> u32 {
    u32::from_le_bytes([b'L', b'0', b'0', b'0' + n])
}

#[derive(Clone)]
struct PlaneSpec {
    id: u32,
    /// 0 primary, 1 overlay, 2 cursor.
    kind: u8,
    zpos: i32,
    plane_alpha: bool,
    formats: Vec<u32>,
}

fn plane(id: u32, kind: u8, zpos: i32, compatible: &[u8]) -> PlaneSpec {
    PlaneSpec {
        id,
        kind,
        zpos,
        plane_alpha: false,
        formats: compatible.iter().map(|n| fmt(*n)).collect(),
    }
}

struct Scene {
    planes: Vec<PlaneSpec>,
    layers: Vec<core_api::Layer>,
    /// Size of buffer `n` (1-based) is `sizes[n - 1]`, format `fmt(n)`.
    sizes: Vec<(u32, u32)>,
}

impl Scene {
    fn new(planes: Vec<PlaneSpec>) -> Self {
        Self {
            planes,
            layers: Vec::new(),
            sizes: Vec::new(),
        }
    }

    fn layer(&mut self, z: i32, at: (i32, i32), size: (u32, u32)) -> &mut core_api::Layer {
        let n = self.layers.len() as u32 + 1;
        self.sizes.push(size);
        self.layers.push(core_api::Layer::new(
            BufferId(n),
            Rect::new(0, 0, size.0, size.1),
            Rect::new(at.0, at.1, size.0, size.1),
            z,
        ));
        self.layers.last_mut().unwrap()
    }
}

/// The four planes of `test_alloc.c`; the primary also takes the
/// composition target `fmt(9)`.
fn alloc_planes(p: &[u8], c: &[u8], a: &[u8], b: &[u8]) -> Vec<PlaneSpec> {
    let mut with_target = p.to_vec();
    with_target.push(9);
    vec![
        plane(P, 0, 0, &with_target),
        plane(C, 2, 2, c),
        plane(A, 1, 1, a),
        plane(B, 1, 1, b),
    ]
}

// ---- the two inputs --------------------------------------------------------

fn c_caps(scene: &Scene) -> Box<CCapabilities> {
    // SAFETY: every field of `CCapabilities` is a plain integer.
    let mut caps: Box<CCapabilities> = Box::new(unsafe { core::mem::zeroed() });
    caps.output_count = 1;
    caps.outputs[0] = COutputCaps {
        id: OUT,
        width: W,
        height: H,
        refresh_mhz: 60_000,
    };
    caps.plane_count = scene.planes.len() as u32;
    for (slot, p) in caps.planes.iter_mut().zip(&scene.planes) {
        slot.id = p.id;
        slot.kind = p.kind;
        slot.outputs = 1;
        slot.format_count = p.formats.len() as u32;
        for (entry, format) in slot.formats.iter_mut().zip(&p.formats) {
            *entry = CFormat {
                modifier: 0,
                format: *format,
            };
        }
        slot.plane_alpha = p.plane_alpha as u8;
        slot.blend_modes = OPAQUE;
        slot.transforms = 1;
        slot.zpos_min = p.zpos;
        slot.zpos_max = p.zpos;
    }
    caps
}

fn rust_caps(scene: &Scene) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(OUT),
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in &scene.planes {
        let mut converted = PlaneCaps {
            id: PlaneId(p.id),
            kind: match p.kind {
                0 => PlaneKind::Primary,
                1 => PlaneKind::Overlay,
                _ => PlaneKind::Cursor,
            },
            outputs: 1,
            plane_alpha: p.plane_alpha,
            blend_modes: OPAQUE,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Fixed(p.zpos),
            ..PlaneCaps::default()
        };
        for format in &p.formats {
            converted
                .formats
                .push(FormatModifier {
                    format: PixelFormat(*format),
                    modifier: Modifier(0),
                })
                .unwrap();
        }
        caps.planes.push(converted).unwrap();
    }
    caps
}

fn c_layers(scene: &Scene) -> Vec<CLayer> {
    let rect = |r: Rect| CRect {
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height,
    };
    scene
        .layers
        .iter()
        .map(|l| {
            assert_eq!(l.blend, BlendMode::Opaque, "scene layers are opaque");
            assert_eq!(l.transform, Transform::Normal, "scene layers are upright");
            CLayer {
                buffer: l.buffer.0,
                source: rect(l.source),
                destination: rect(l.destination),
                z_order: l.z_order,
                alpha: l.alpha,
                blend: 0,
                transform: 0,
            }
        })
        .collect()
}

fn c_buffers(scene: &Scene) -> Vec<CBufferEntry> {
    scene
        .sizes
        .iter()
        .enumerate()
        .map(|(i, (width, height))| CBufferEntry {
            buffer: i as u32 + 1,
            info: CBufferInfo {
                modifier: 0,
                width: *width,
                height: *height,
                format: fmt(i as u8 + 1),
            },
        })
        .collect()
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let i = buffer.0 as usize;
        (1..=self.sizes.len()).contains(&i).then(|| BufferInfo {
            size: Size::new(self.sizes[i - 1].0, self.sizes[i - 1].1),
            format: PixelFormat(fmt(i as u8)),
            modifier: Modifier(0),
        })
    }
}

// ---- the two calls ---------------------------------------------------------

fn call_c(scene: &Scene) -> Box<CAdvice> {
    let caps = c_caps(scene);
    let layers = c_layers(scene);
    let buffers = c_buffers(scene);
    let frame = CFrame {
        layers: layers.as_ptr(),
        layer_count: layers.len(),
        output: OUT,
    };
    let options = CAdviseOptions {
        compose: CComposeTarget {
            modifier: 0,
            format: fmt(9),
            blend: 0,
            enabled: 1,
        },
        ..CAdviseOptions::default()
    };
    // SAFETY: every field of `CAdvice` is a plain integer.
    let mut advice: Box<CAdvice> = Box::new(unsafe { core::mem::zeroed() });
    let mut info = CErrorInfo::default();
    // SAFETY: the mirrors have the header's layout; `layers` and `buffers`
    // outlive the call and match their counts; the other pointers are valid
    // for the call; there is no check callback.
    let status = unsafe {
        ce_advise(
            (&raw const *caps).cast(),
            buffers.as_ptr().cast(),
            buffers.len(),
            (&raw const frame).cast(),
            (&raw const options).cast(),
            None,
            core::ptr::null_mut(),
            (&raw mut *advice).cast(),
            (&raw mut info).cast(),
        )
    };
    assert_eq!(status, CE_OK, "ce_advise status");
    advice
}

fn call_rust(scene: &Scene) -> core_api::Advice {
    let options = AdviseOptions {
        compose: Some(core_api::ComposeTarget {
            format: PixelFormat(fmt(9)),
            modifier: Modifier(0),
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let frame = core_api::Frame {
        output: OutputId(OUT),
        layers: &scene.layers,
    };
    core_api::advise(&frame, &rust_caps(scene), scene, &options, |_, _| {
        Verdict::Accept
    })
    .expect("advise accepts the scene")
}

// ---- comparison ------------------------------------------------------------

fn tuple(r: Rect) -> (i32, i32, u32, u32) {
    (r.x, r.y, r.width, r.height)
}

fn c_tuple(r: CRect) -> (i32, i32, u32, u32) {
    (r.x, r.y, r.width, r.height)
}

fn assert_assignment(what: &str, c: &CAssignment, rust: &core_api::Assignment) {
    let layer = u32::try_from(rust.layer).unwrap_or(CE_COMPOSE_LAYER);
    assert_eq!(c.layer, layer, "{what}.layer");
    assert_eq!(c.plane, rust.plane.0, "{what}.plane");
    assert_eq!(c.plane_index, rust.plane_index as u32, "{what}.plane_index");
    assert_eq!(c.zpos, rust.zpos, "{what}.zpos");
    assert_eq!(c_tuple(c.source), tuple(rust.source), "{what}.source");
    assert_eq!(
        c_tuple(c.destination),
        tuple(rust.destination),
        "{what}.destination"
    );
}

fn blocker_code(blocker: core_api::Blocker) -> u8 {
    match blocker {
        core_api::Blocker::None => CE_BLOCKER_NONE,
        core_api::Blocker::Static => CE_BLOCKER_STATIC,
        core_api::Blocker::Combination => CE_BLOCKER_COMBINATION,
        core_api::Blocker::Backend => CE_BLOCKER_BACKEND,
        core_api::Blocker::Clip => CE_BLOCKER_CLIP,
        core_api::Blocker::Budget => CE_BLOCKER_BUDGET,
    }
}

/// Runs the scene through both entry points and compares everything. Returns
/// the Rust advice so a test can pin the shape of the scene.
fn same(scene: &Scene) -> core_api::Advice {
    let c = call_c(scene);
    let rust = call_rust(scene);
    let layers = rust.layers();
    assert_eq!(c.layer_count as usize, layers.len(), "layer_count");
    let mut c_composed = 0;
    for (i, (c_layer, r)) in c.layers.iter().zip(layers).enumerate() {
        let what = format!("layers[{i}]");
        match &r.placement {
            core_api::Placement::Plane(a) => {
                assert_eq!(c_layer.placement, CE_PLACE_PLANE, "{what}.placement");
                assert_assignment(&what, &c_layer.assignment, a);
            }
            core_api::Placement::Compose => {
                assert_eq!(c_layer.placement, CE_PLACE_COMPOSE, "{what}.placement");
                c_composed += 1;
            }
            core_api::Placement::Hidden => {
                assert_eq!(c_layer.placement, CE_PLACE_HIDDEN, "{what}.placement");
            }
        }
        assert_eq!(c_layer.blocker, blocker_code(r.blocker), "{what}.blocker");
        assert_eq!(c_layer.reasons, r.reasons.bits(), "{what}.reasons");
    }
    let r_composed = layers
        .iter()
        .filter(|l| l.placement == core_api::Placement::Compose)
        .count();
    assert_eq!(c_composed, r_composed, "composed layer count");
    match rust.compose() {
        Some(a) => {
            assert_eq!(c.has_compose, 1, "has_compose");
            assert_eq!(c.compose.layer, CE_COMPOSE_LAYER, "compose.layer");
            assert_assignment("compose", &c.compose, a);
        }
        None => assert_eq!(c.has_compose, 0, "has_compose"),
    }
    let run = rust
        .compose_run()
        .map_or((0, 0), |(l, h)| (l as u32, h as u32));
    assert_eq!((c.compose_low, c.compose_high), run, "compose run");
    rust
}

fn plane_of(advice: &core_api::Advice, i: usize) -> Option<u32> {
    match &advice.layers()[i].placement {
        core_api::Placement::Plane(a) => Some(a.plane.0),
        _ => None,
    }
}

#[test]
fn mirrors_have_the_libraries_sizes() {
    assert!(ce_abi_check_advise(
        size_of::<CComposeTarget>(),
        size_of::<CAdviseOptions>(),
        size_of::<CLayerAdvice>(),
        size_of::<CAdvice>(),
        size_of::<CBufferEntry>(),
    ));
}

/// Mirrors libliftoff `test_alloc.c` `simple-3x`: P, A, C, no composition.
#[test]
fn simple_3x() {
    let mut s = Scene::new(alloc_planes(&[1], &[3], &[2], &[]));
    s.layer(0, (0, 0), (1920, 1080));
    s.layer(1, (0, 0), (100, 100));
    s.layer(2, (0, 0), (100, 100));
    let a = same(&s);
    assert!(a.is_direct());
    assert_eq!(
        (plane_of(&a, 0), plane_of(&a, 1), plane_of(&a, 2)),
        (Some(P), Some(A), Some(C))
    );
}

/// Mirrors libliftoff `test_alloc.c` `zpos-2x-fail`: composition needed.
#[test]
fn zpos_2x_fail() {
    let mut s = Scene::new(alloc_planes(&[2], &[1], &[], &[]));
    s.layer(1, (0, 0), (100, 100));
    s.layer(2, (0, 0), (1920, 1080));
    let a = same(&s);
    assert!(!a.is_direct());
}

/// Mirrors libliftoff `test_alloc.c` `zpos-3x-disjoint`: `advise` is not
/// direct here (see `liftoff_cases.rs`); only parity is asserted.
#[test]
fn zpos_3x_disjoint() {
    let mut s = Scene::new(alloc_planes(&[1], &[2], &[3], &[]));
    s.layer(1, (0, 0), (1920, 1080));
    s.layer(2, (0, 0), (100, 100));
    s.layer(3, (100, 100), (100, 100));
    let a = same(&s);
    assert!(!a.is_direct());
}

/// Mirrors libliftoff `test_alloc.c` `zpos-2x-reverse`: big on P, small on A.
#[test]
fn zpos_2x_reverse() {
    let mut s = Scene::new(alloc_planes(&[1, 2], &[], &[1, 2], &[]));
    s.layer(2, (0, 0), (100, 100));
    s.layer(1, (0, 0), (1920, 1080));
    let a = same(&s);
    assert!(a.is_direct());
    assert_eq!((plane_of(&a, 0), plane_of(&a, 1)), (Some(A), Some(P)));
}

fn alpha_planes() -> (PlaneSpec, PlaneSpec) {
    let no_alpha = plane(A, 1, 1, &[1, 9]);
    let mut with_alpha = plane(B, 1, 1, &[1, 9]);
    with_alpha.plane_alpha = true;
    (no_alpha, with_alpha)
}

/// Mirrors libliftoff `test_prop.c` `default-alpha`, half transparent layer,
/// only the plane without alpha.
#[test]
fn default_alpha_half_without_alpha_plane() {
    let (no_alpha, _) = alpha_planes();
    let mut s = Scene::new(vec![no_alpha]);
    s.layer(1, (0, 0), (256, 256)).alpha = 0x8000;
    let a = same(&s);
    assert!(!a.is_direct());
    assert_eq!(plane_of(&a, 0), None);
}

/// Mirrors libliftoff `test_prop.c` `default-alpha`, half transparent layer,
/// both planes.
#[test]
fn default_alpha_half_with_alpha_plane() {
    let (no_alpha, with_alpha) = alpha_planes();
    let mut s = Scene::new(vec![no_alpha, with_alpha]);
    s.layer(1, (0, 0), (256, 256)).alpha = 0x8000;
    let a = same(&s);
    assert!(a.is_direct());
    assert_eq!(plane_of(&a, 0), Some(B));
}

/// Mirrors libliftoff `test_prop.c` `default-alpha`, opaque layer, only the
/// plane without alpha.
#[test]
fn default_alpha_opaque_without_alpha_plane() {
    let (no_alpha, _) = alpha_planes();
    let mut s = Scene::new(vec![no_alpha]);
    s.layer(1, (0, 0), (256, 256));
    let a = same(&s);
    assert!(a.is_direct());
    assert_eq!(plane_of(&a, 0), Some(A));
}

/// Mirrors libliftoff `test_prop.c` `immutable-zpos`: layers 42 and 43 land
/// on the planes with zpos 1 and 2, and swapping the zpos swaps the planes.
#[test]
fn immutable_zpos() {
    let planes = vec![plane(A, 1, 1, &[1, 2]), plane(B, 1, 2, &[1, 2])];
    let mut s = Scene::new(planes);
    s.layer(42, (0, 0), (256, 256));
    s.layer(43, (128, 128), (256, 256));
    let a = same(&s);
    assert!(a.is_direct());
    assert_eq!((plane_of(&a, 0), plane_of(&a, 1)), (Some(A), Some(B)));

    s.layers[0].z_order = 43;
    s.layers[1].z_order = 42;
    let a = same(&s);
    assert!(a.is_direct());
    assert_eq!((plane_of(&a, 0), plane_of(&a, 1)), (Some(B), Some(A)));
}
