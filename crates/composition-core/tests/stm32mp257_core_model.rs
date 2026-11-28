//! A modelled STM32MP257 LTDC (three planes) through composition-core's
//! planner. INFERRED, not observed.
//!
//! The plane list, the scaling limits and the blend mode are typed in from
//! the `Stm32Ltdc` claims of `crates/composition-drm/src/profile.rs` (read
//! from source; that crate is not a dependency here):
//!
//! - every non-cursor plane claims straight alpha (`Coverage`) only;
//! - the primary and the first overlay claim scaling, `max_upscale` of
//!   1080x and `max_downscale` of 1x (so no reduction); later overlays and
//!   the cursor do not scale.
//!
//! The cursor plane is an assumption of this model: one ARGB8888-only plane
//! with a 64x64 source limit and no scaling, plane alpha or transform. Plane
//! ids, formats (NV12 on the first overlay only) and the zpos range follow
//! `docs/observed/stm32mp257-topology.md` loosely. Nothing here was measured
//! on a board; only composition-core's public API is used, and, as a
//! `tests/` file, it is host-only and does not affect the thumbv7em build.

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
const P_CURSOR: PlaneId = PlaneId(51);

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
    let mut cursor = plane(P_CURSOR, PlaneKind::Cursor, &[PixelFormat::ARGB8888]);
    cursor.max_source = Some(Size::new(64, 64));
    cursor.zpos = Zpos::Fixed(2);
    cursor.blend_modes = BlendMode::Premultiplied.mask();
    for p in [primary, overlay, cursor] {
        caps.planes.push(p).unwrap();
    }
    caps
}

fn buffers() -> Buffers {
    Buffers(vec![
        buf(1, W, H, PixelFormat::XRGB8888),
        buf(2, 384, 540, PixelFormat::XRGB8888),
        buf(3, 64, 64, PixelFormat::ARGB8888),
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

fn pointer() -> Layer {
    let mut l = Layer::new(
        BufferId(3),
        Rect::new(0, 0, 64, 64),
        Rect::new(500, 500, 64, 64),
        2,
    );
    l.blend = BlendMode::Premultiplied;
    l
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
    let p = run(&[background(), window(), pointer()]).unwrap();
    assert_eq!(p.assignments().len(), 3);
    assert_eq!(plane_of(&p, 0), P_PRIMARY);
    assert_eq!(plane_of(&p, 1), P_OVERLAY);
    assert_eq!(plane_of(&p, 2), P_CURSOR);
}

#[test]
fn four_layers_do_not_fit_on_three_planes() {
    let r = run(&[background(), window(), pointer(), small(3)]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
}

#[test]
fn a_large_xrgb_layer_never_lands_on_the_cursor() {
    // Third layer is 200x100 XRGB: the cursor takes ARGB8888 up to 64x64.
    let r = run(&[background(), window(), small(2)]);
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
fn premultiplied_layers_are_refused_on_the_straight_alpha_planes() {
    let mut premul = window();
    premul.blend = BlendMode::Premultiplied;
    // Primary and overlay claim Coverage only; the cursor takes
    // premultiplied but the 384x540 XRGB window does not fit it.
    let r = run(&[background(), premul]);
    assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
}
