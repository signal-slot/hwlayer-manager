//! Alpha and opaque layers on a modelled STM32MP257 LTDC (three planes)
//! through composition-core's planner. INFERRED, not measured.
//!
//! The model is inferred from the `Stm32Ltdc` claims of
//! `crates/composition-drm/src/profile.rs` (read from source; that crate is
//! not a dependency here), like `stm32mp257_core_model.rs`, whose plane
//! setup is copied here without a cursor plane: three planes (34 primary, 42
//! and 49 overlays), XRGB8888 and ARGB8888 on all, NV12 on plane 42, straight
//! alpha (`Coverage`) blending only, and constant plane alpha on every plane
//! (an assumption of this model; the `plane_alpha` flag is switched off in
//! some tests to see the other case). Nothing here was observed on a board.
//! Only composition-core's public API is used.

#![forbid(unsafe_code)]

use composition_core::planner::{plan, Plan};
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, Transform, Zpos, ALPHA_OPAQUE,
};

const W: u32 = 1920;
const H: u32 = 1080;
const OUT: OutputId = OutputId(0);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buf(id: u32, w: u32, h: u32, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size: Size::new(w, h),
            format,
            modifier: Modifier::LINEAR,
        },
    )
}

fn plane(id: PlaneId, kind: PlaneKind, formats: &[PixelFormat], plane_alpha: bool) -> PlaneCaps {
    let mut p = PlaneCaps {
        id,
        kind,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 2 },
        blend_modes: BlendMode::Coverage.mask(),
        transforms: Transform::Normal.mask(),
        plane_alpha,
        ..PlaneCaps::default()
    };
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    p
}

fn model(plane_alpha: bool) -> Capabilities {
    let rgb = [PixelFormat::XRGB8888, PixelFormat::ARGB8888];
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let p34 = plane(P34, PlaneKind::Primary, &rgb, plane_alpha);
    let p42 = plane(
        P42,
        PlaneKind::Overlay,
        &[rgb[0], rgb[1], PixelFormat::NV12],
        plane_alpha,
    );
    let p49 = plane(P49, PlaneKind::Overlay, &rgb, plane_alpha);
    for p in [p34, p42, p49] {
        caps.planes.push(p).unwrap();
    }
    caps
}

fn buffers() -> Buffers {
    Buffers(vec![
        buf(1, W, H, PixelFormat::XRGB8888),
        buf(2, 400, 300, PixelFormat::ARGB8888),
        buf(3, 400, 300, PixelFormat::XRGB8888),
    ])
}

fn run_with(layers: &[Layer], plane_alpha: bool) -> Result<Plan, PlanError> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    plan(&frame, &model(plane_alpha), &buffers())
}

fn run(layers: &[Layer]) -> Result<Plan, PlanError> {
    run_with(layers, true)
}

fn plane_of(p: &Plan, layer: usize) -> PlaneId {
    p.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .plane
}

fn zpos_of(p: &Plan, layer: usize) -> i32 {
    p.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .zpos
}

fn background() -> Layer {
    Layer::new(BufferId(1), Rect::new(0, 0, W, H), Rect::new(0, 0, W, H), 0)
}

/// A 400x300 layer at `x` from buffer `buffer` at stacking order `z`.
fn win(buffer: u32, x: i32, z: i32) -> Layer {
    Layer::new(
        BufferId(buffer),
        Rect::new(0, 0, 400, 300),
        Rect::new(x, 100, 400, 300),
        z,
    )
}

/// An ARGB8888 layer with straight alpha blending.
fn argb(x: i32, z: i32) -> Layer {
    let mut l = win(2, x, z);
    l.blend = BlendMode::Coverage;
    l
}

fn sorted_planes(p: &Plan, n: usize) -> Vec<PlaneId> {
    let mut v: Vec<PlaneId> = (0..n).map(|i| plane_of(p, i)).collect();
    v.sort();
    v
}

fn no_plane(r: &Result<Plan, PlanError>) -> bool {
    matches!(r, Err(PlanError::NoPlane { .. }))
}

#[test]
fn opaque_layers_take_the_three_planes() {
    let p = run(&[background(), win(3, 100, 1), win(3, 300, 2)]).unwrap();
    assert_eq!(p.assignments().len(), 3);
    assert_eq!(plane_of(&p, 0), P34);
    assert_eq!(sorted_planes(&p, 3), [P34, P42, P49]);
}

#[test]
fn a_coverage_argb_layer_is_accepted() {
    let p = run(&[background(), argb(100, 1)]).unwrap();
    assert_eq!(p.assignments().len(), 2);
    assert_ne!(plane_of(&p, 1), P34);
}

#[test]
fn argb_treated_as_opaque_is_refused_without_an_opaque_blend_claim() {
    // Blend Opaque on an ARGB buffer: pixel alpha must be ignored, which
    // needs an Opaque blend claim; the model's planes claim Coverage only.
    let r = run(&[background(), win(2, 100, 1)]);
    assert!(no_plane(&r), "{r:?}");
    // The same layer from an XRGB buffer is known opaque and needs nothing.
    assert!(run(&[background(), win(3, 100, 1)]).is_ok());
}

#[test]
fn translucent_layers_need_plane_alpha() {
    let mut l = win(3, 100, 1);
    l.alpha = 0x8000;
    let p = run(&[background(), l]).unwrap();
    assert_eq!(p.assignments().len(), 2);
    let r = run_with(&[background(), l], false);
    assert!(no_plane(&r), "{r:?}");
}

#[test]
fn a_translucent_background_needs_plane_alpha_too() {
    let mut bg = background();
    bg.alpha = 0x4000;
    let p = run(&[bg]).unwrap();
    assert_eq!(plane_of(&p, 0), P34);
    assert!(run_with(&[bg], false).is_err());
}

#[test]
fn constant_alpha_and_coverage_combine() {
    let mut l = argb(100, 1);
    l.alpha = 0x8000;
    assert!(run(&[background(), l]).is_ok());
    assert!(run_with(&[background(), l], false).is_err());
}

#[test]
fn a_fully_transparent_layer_is_planned_like_a_half_transparent_one() {
    // The model asserts only that alpha 0 is not treated differently from
    // another constant alpha: both succeed with plane alpha, both fail
    // without it.
    let mut clear = win(3, 100, 1);
    clear.alpha = 0;
    let mut half = win(3, 100, 1);
    half.alpha = 0x8000;
    assert_eq!(
        run(&[background(), clear]).is_ok(),
        run(&[background(), half]).is_ok()
    );
    assert!(run(&[background(), half]).is_ok());
    assert!(run_with(&[background(), clear], false).is_err());
    assert!(run_with(&[background(), half], false).is_err());
}

#[test]
fn overlapping_alpha_layers_stack_on_separate_planes() {
    let mut a = argb(100, 1);
    a.alpha = 0x8000;
    let mut b = argb(200, 2);
    b.alpha = 0x4000;
    let p = run(&[background(), a, b]).unwrap();
    assert_eq!(p.assignments().len(), 3);
    assert_eq!(sorted_planes(&p, 3), [P34, P42, P49]);
    assert!(zpos_of(&p, 2) > zpos_of(&p, 1));
    assert!(zpos_of(&p, 1) > zpos_of(&p, 0));
}

#[test]
fn a_third_overlapping_alpha_layer_does_not_fit() {
    let mut layers = [background(), argb(100, 1), argb(150, 2), argb(200, 3)];
    for l in &mut layers[1..] {
        l.alpha = 0x8000;
    }
    let r = run(&layers);
    assert!(no_plane(&r), "{r:?}");
}

#[test]
fn layers_are_not_merged_even_when_they_do_not_overlap() {
    let r = run(&[background(), argb(0, 1), argb(500, 2), argb(1000, 3)]);
    assert!(no_plane(&r), "{r:?}");
}

#[test]
fn equal_z_alpha_layers_keep_frame_order() {
    // Same z: the later layer in the frame is on top.
    let p = run(&[background(), argb(100, 1), argb(200, 1)]).unwrap();
    assert!(zpos_of(&p, 2) > zpos_of(&p, 1), "{:?}", p.assignments());
    assert!(zpos_of(&p, 1) > zpos_of(&p, 0));
}

#[test]
fn the_opaque_alpha_constant_needs_no_plane_alpha() {
    let mut l = win(3, 100, 1);
    assert_eq!(l.alpha, ALPHA_OPAQUE);
    l.alpha = ALPHA_OPAQUE;
    assert!(run_with(&[background(), l], false).is_ok());
}
