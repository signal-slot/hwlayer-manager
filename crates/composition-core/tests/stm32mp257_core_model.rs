//! A modelled STM32MP257 LTDC (three planes) through composition-core's
//! planner. modelled/inferred, not observed.
//!
//! The plane list follows `docs/platform-capabilities.md` (STM32MP257 section) (planes 34,
//! 42 and 49: one primary and two overlays, no cursor plane). The ST driver
//! creates no cursor plane at all and initialises the CRTC with a NULL
//! cursor (`docs/stm32mp257-ltdc-cursor-source.md`, read from source). The
//! blend, scaling and zpos claims are typed in from the `Stm32Ltdc` profile
//! of `crates/composition-drm/src/profile.rs` (read from source; that crate
//! is not a dependency here):
//!
//! - every plane claims straight alpha (`Coverage`) only;
//! - the primary (34) and the first overlay (42) claim scaling,
//!   `max_upscale` of 1080x and `max_downscale` of 1x (so no reduction); the
//!   second overlay (49) does not scale;
//! - zpos is a range 0..=2 on all three planes;
//! - formats: 34 and 49 are RGB only, 42 adds NV12 (the only YUV 4:2:0
//!   plane); only `Transform::Normal` is claimed, as the profile does.
//!
//! Nothing here was measured on a board; only composition-core's public API
//! is used, and, as a `tests/` file, it is host-only and does not affect the
//! thumbv7em build.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    ScaleLimits, Size, Transform, Zpos,
};

const W: u32 = 1920;
const H: u32 = 1080;
const OUT: OutputId = OutputId(0);
const P_PRIMARY: PlaneId = PlaneId(34);
const P_OVERLAY: PlaneId = PlaneId(42);
const P_OVERLAY2: PlaneId = PlaneId(49);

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

fn plane(id: PlaneId, kind: PlaneKind, formats: &[PixelFormat]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id,
        kind,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 2 },
        blend_modes: BlendMode::Coverage.mask(),
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    p
}

fn model() -> Capabilities {
    let scale = Some(ScaleLimits {
        max_upscale: 1080 << 16,
        max_downscale: 1 << 16,
    });
    let rgb = [PixelFormat::XRGB8888, PixelFormat::ARGB8888];
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut primary = plane(P_PRIMARY, PlaneKind::Primary, &rgb);
    primary.scaling = scale;
    let mut overlay = plane(
        P_OVERLAY,
        PlaneKind::Overlay,
        &[rgb[0], rgb[1], PixelFormat::NV12],
    );
    overlay.scaling = scale;
    // The second overlay: RGB only, no scaling (the profile gives scaling to
    // the first overlay only).
    let overlay2 = plane(P_OVERLAY2, PlaneKind::Overlay, &rgb);
    for p in [primary, overlay, overlay2] {
        caps.planes.push(p).unwrap();
    }
    caps
}

fn buffers() -> Buffers {
    Buffers(vec![
        buf(1, W, H, PixelFormat::XRGB8888),
        buf(2, 384, 540, PixelFormat::XRGB8888),
        buf(3, 64, 64, PixelFormat::XRGB8888),
        buf(4, 200, 100, PixelFormat::XRGB8888),
        buf(5, 640, 360, PixelFormat::NV12),
        buf(6, 800, 600, PixelFormat::XRGB8888),
    ])
}

fn background() -> Layer {
    Layer::new(BufferId(1), Rect::new(0, 0, W, H), Rect::new(0, 0, W, H), 0)
}

fn window() -> Layer {
    Layer::new(
        BufferId(2),
        Rect::new(0, 0, 384, 540),
        Rect::new(960, 270, 384, 540),
        1,
    )
}

fn third() -> Layer {
    Layer::new(
        BufferId(3),
        Rect::new(0, 0, 64, 64),
        Rect::new(500, 500, 64, 64),
        2,
    )
}

fn small(z: i32) -> Layer {
    Layer::new(
        BufferId(4),
        Rect::new(0, 0, 200, 100),
        Rect::new(10, 10, 200, 100),
        z,
    )
}

fn nv12(dst_x: i32, z: i32) -> Layer {
    Layer::new(
        BufferId(5),
        Rect::new(0, 0, 640, 360),
        Rect::new(dst_x, 0, 640, 360),
        z,
    )
}

fn run(layers: &[Layer]) -> Result<composition_core::planner::Plan, PlanError> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    plan(&frame, &model(), &buffers())
}

fn plane_of(p: &composition_core::planner::Plan, layer: usize) -> PlaneId {
    p.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .plane
}

#[test]
fn one_layer_uses_the_primary() {
    let p = run(&[background()]).unwrap();
    assert_eq!(p.assignments().len(), 1);
    assert_eq!(plane_of(&p, 0), P_PRIMARY);
}

#[test]
fn two_layers_use_primary_and_overlay() {
    let p = run(&[background(), window()]).unwrap();
    assert_eq!(p.assignments().len(), 2);
    assert_eq!(plane_of(&p, 0), P_PRIMARY);
    assert_eq!(plane_of(&p, 1), P_OVERLAY);
}

#[test]
fn three_layers_fill_all_three_planes() {
    let p = run(&[background(), window(), third()]).unwrap();
    assert_eq!(p.assignments().len(), 3);
    assert_eq!(plane_of(&p, 0), P_PRIMARY);
    assert_eq!(plane_of(&p, 1), P_OVERLAY);
    assert_eq!(plane_of(&p, 2), P_OVERLAY2);
}

#[test]
fn four_layers_do_not_fit_on_three_planes() {
    let r = run(&[background(), window(), third(), small(3)]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
}

#[test]
fn the_third_plane_takes_any_rgb_layer_at_native_size() {
    let p = run(&[background(), window(), small(2)]).unwrap();
    assert_eq!(plane_of(&p, 2), P_OVERLAY2);
}

#[test]
fn the_third_plane_does_not_scale() {
    // Plane 49 has no scaler, so only two layers per frame can be upscaled
    // (34 and 42). Three upscaled layers have no plane for the third.
    let up = |x, z| {
        Layer::new(
            BufferId(4),
            Rect::new(0, 0, 200, 100),
            Rect::new(x, 10, 400, 200),
            z,
        )
    };
    let r = run(&[up(0, 0), up(500, 1), up(1000, 2)]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
    // Two upscaled layers plus an unscaled one fit; the unscaled one may
    // take plane 49.
    let p = run(&[up(0, 0), up(500, 1), small(2)]).unwrap();
    assert_eq!(p.assignments().len(), 3);
    assert_eq!(plane_of(&p, 2), P_OVERLAY2);
}

#[test]
fn the_third_plane_has_no_nv12() {
    // 49 is RGB only; 42 is the only NV12 plane, so two NV12 layers beside
    // a background have no plane for the second.
    let r = run(&[background(), nv12(0, 1), nv12(700, 2)]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
}

#[test]
fn nv12_only_fits_the_overlay() {
    let p = run(&[background(), nv12(100, 1)]).unwrap();
    assert_eq!(plane_of(&p, 1), P_OVERLAY);
    // A lone NV12 layer is not full-screen, but it still can only use the
    // overlay: the primary has no NV12.
    let p = run(&[nv12(0, 0)]).unwrap();
    assert_eq!(plane_of(&p, 0), P_OVERLAY);
}

#[test]
fn two_nv12_layers_have_only_one_plane_to_use() {
    let r = run(&[nv12(0, 0), nv12(700, 1)]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
}

#[test]
fn upscale_is_accepted_on_the_scaling_planes() {
    // 800x600 to 1600x900: factors 2 and 1.5, inside the claim.
    let scaled = Layer::new(
        BufferId(6),
        Rect::new(0, 0, 800, 600),
        Rect::new(0, 0, 1600, 900),
        1,
    );
    let p = run(&[background(), scaled]).unwrap();
    assert_eq!(plane_of(&p, 1), P_OVERLAY);
}

#[test]
fn downscale_is_refused_on_every_plane() {
    // 800x600 to 400x300: a reduction, and max_downscale is 1x.
    let reduced = Layer::new(
        BufferId(6),
        Rect::new(0, 0, 800, 600),
        Rect::new(0, 0, 400, 300),
        0,
    );
    let r = run(&[reduced]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
}

#[test]
fn premultiplied_layers_are_refused_on_every_plane() {
    let mut premul = window();
    premul.blend = BlendMode::Premultiplied;
    // All three planes claim Coverage only.
    let r = run(&[background(), premul]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
}
