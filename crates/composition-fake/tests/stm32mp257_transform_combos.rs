//! Combined transforms on the modelled STM32MP257F-DK (LTDC) planes.
//!
//! MODEL, NOT A HARDWARE RESULT. Inferred, no hardware claim; nothing here ran
//! on the board and nothing counts toward M1, M2 or M3. The per-plane masks are
//! those of `stm32mp257_rotation.rs`, typed in from
//! `docs/stm32mp257-ltdc-transform-source.md` (read from source, ST tree
//! `v6.6-stm32mp`): plane 34 offers reflect-x, reflect-y, 180, 90 and 270;
//! planes 42 and 49 offer reflect-x and reflect-y only.
//!
//! `Transform` is a single value with no combined variants, so a DRM
//! "rotate-180 | reflect-x" is only askable as the single transform it equals
//! on screen. The three combinations are pinned as follows (inferred from the
//! dihedral algebra of the model, not from a picture):
//!
//! - 180 + reflect-x equals reflect-y: in every plane's mask, so the layer may
//!   take plane 34 or an overlay.
//! - reflect-x + reflect-y equals 180: primary only; a second such layer is
//!   refused (TRANSFORM from the overlays, IN_USE from plane 34).
//! - 90 + reflect-y is a diagonal reflection that equals none of the six
//!   `Transform` values, so it cannot be asked for. The model has no verdict
//!   for it; whether the real driver accepts the bit pair is not known.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Transform, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const P34: u32 = 34;
const P42: u32 = 42;
const P49: u32 = 49;
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

const PRIMARY_T: [Transform; 5] = [
    Transform::FlipH,
    Transform::FlipV,
    Transform::Rotate180,
    Transform::Rotate90,
    Transform::Rotate270,
];
const OVERLAY_T: [Transform; 2] = [Transform::FlipH, Transform::FlipV];

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];

fn plane(id: u32, kind: PlaneKind, transforms: &[Transform]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling: None,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: transforms.iter().fold(0, |m, t| m | t.mask()),
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in RGB_FORMATS.iter().copied() {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in [
        plane(P34, PlaneKind::Primary, &PRIMARY_T),
        plane(P42, PlaneKind::Overlay, &OVERLAY_T),
        plane(P49, PlaneKind::Overlay, &OVERLAY_T),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps()))
}

fn register(engine: &mut Eng, id: u32, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    engine
        .register_buffer(
            id,
            BufferInfo {
                size: SIZE,
                format,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    let full = Rect::new(0, 0, SIZE.width, SIZE.height);
    let mut l = Layer::new(buffer, full, full, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn placement(engine: &mut Eng, layers: &[Layer]) -> Vec<(usize, u32)> {
    engine
        .validate(&frame(layers))
        .unwrap()
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0))
        .collect()
}

fn refusal(engine: &mut Eng, layers: &[Layer]) -> (usize, RejectReasons) {
    match engine.validate(&frame(layers)).unwrap_err() {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

fn on(got: &[(usize, u32)], layer: usize) -> u32 {
    got.iter().find(|a| a.0 == layer).unwrap().1
}

/// A layer of `t` at z. 90 and 270 swap axes, so those use a square source
/// (no scaling is modelled) to keep SCALE out of the way.
fn tlayer(buffer: BufferId, z: i32, t: Transform) -> Layer {
    let mut l = layer(buffer, z);
    if t.swaps_axes() {
        let sq = Rect::new(0, 0, 1080, 1080);
        l.source = sq;
        l.destination = sq;
    }
    l.transform = t;
    l
}

/// Compose `second` after `first` on screen (dihedral group of the rectangle),
/// as far as the single-value `Transform` can say it. `None` when the result
/// is not one of the six values.
fn compose(first: Transform, second: Transform) -> Option<Transform> {
    use Transform::*;
    // (quarter turns, reflect-x applied first)
    fn split(t: Transform) -> (u8, bool) {
        match t {
            Normal => (0, false),
            Rotate90 => (1, false),
            Rotate180 => (2, false),
            Rotate270 => (3, false),
            FlipH => (0, true),
            FlipV => (2, true),
        }
    }
    let (r1, f1) = split(first);
    let (r2, f2) = split(second);
    // element = rot^r * flipH^f, and flipH * rot^k = rot^-k * flipH
    let r = if f2 { (r2 + 4 - r1) % 4 } else { (r2 + r1) % 4 };
    let f = f1 ^ f2;
    Some(match (r, f) {
        (0, false) => Normal,
        (1, false) => Rotate90,
        (2, false) => Rotate180,
        (3, false) => Rotate270,
        (0, true) => FlipH,
        (2, true) => FlipV,
        _ => return None,
    })
}

#[test]
fn compose_matches_the_three_combinations() {
    use Transform::*;
    assert_eq!(compose(Rotate180, FlipH), Some(FlipV));
    assert_eq!(compose(FlipH, FlipV), Some(Rotate180));
    assert_eq!(compose(Rotate90, FlipV), None);
    assert_eq!(compose(Rotate90, FlipH), None);
}

/// 180 + reflect-x is reflect-y: a lone layer takes plane 34, an upper layer
/// can use an overlay.
#[test]
fn rotate180_plus_reflect_x_places_like_reflect_y() {
    let t = compose(Transform::Rotate180, Transform::FlipH).unwrap();
    assert_eq!(t, Transform::FlipV);
    let mut e = engine();
    let b = register(&mut e, 1, XR24);
    assert_eq!(placement(&mut e, &[tlayer(b, 0, t)]), [(0, P34)]);

    let mut e = engine();
    let a = register(&mut e, 1, XR24);
    let b = register(&mut e, 2, AR24);
    let got = placement(&mut e, &[layer(a, 0), tlayer(b, 1, t)]);
    assert_eq!(on(&got, 0), P34, "{got:?}");
    assert!([P42, P49].contains(&on(&got, 1)), "{got:?}");
}

/// Three layers with 180 + reflect-x each: all place, using all three planes.
#[test]
fn three_rotate180_plus_reflect_x_layers_use_all_planes() {
    let t = compose(Transform::Rotate180, Transform::FlipH).unwrap();
    let mut e = engine();
    let layers: Vec<Layer> = (0..3)
        .map(|i| {
            let b = register(&mut e, i + 1, XR24);
            tlayer(b, i as i32, t)
        })
        .collect();
    let got = placement(&mut e, &layers);
    let mut planes: Vec<u32> = got.iter().map(|a| a.1).collect();
    planes.sort_unstable();
    assert_eq!(planes, [P34, P42, P49]);
}

/// Reflect-x + reflect-y is 180: a lone layer takes plane 34.
#[test]
fn reflect_x_plus_reflect_y_lone_layer_takes_the_primary() {
    let t = compose(Transform::FlipH, Transform::FlipV).unwrap();
    assert_eq!(t, Transform::Rotate180);
    let mut e = engine();
    let b = register(&mut e, 1, XR24);
    assert_eq!(placement(&mut e, &[tlayer(b, 0, t)]), [(0, P34)]);
}

/// Reflect-x + reflect-y on two layers: the second finds plane 34 taken and
/// no 180 on the overlays, so it is refused (TRANSFORM and IN_USE).
#[test]
fn reflect_x_plus_reflect_y_on_two_layers_is_refused() {
    let t = compose(Transform::FlipH, Transform::FlipV).unwrap();
    let mut e = engine();
    let a = register(&mut e, 1, XR24);
    let b = register(&mut e, 2, AR24);
    let (idx, reasons) = refusal(&mut e, &[tlayer(a, 0, t), tlayer(b, 1, t)]);
    assert_eq!(idx, 1);
    assert!(reasons.contains(RejectReasons::TRANSFORM), "{reasons:?}");
    assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
}

/// Reflect-x + reflect-y with a plain layer: the combined layer takes plane
/// 34 and the plain one an overlay, in either order.
#[test]
fn reflect_x_plus_reflect_y_with_plain_layer_places() {
    let t = Transform::Rotate180;
    for rotated_on_top in [false, true] {
        let mut e = engine();
        let a = register(&mut e, 1, XR24);
        let b = register(&mut e, 2, AR24);
        let (la, lb) = if rotated_on_top {
            (layer(a, 0), tlayer(b, 1, t))
        } else {
            (tlayer(a, 0, t), layer(b, 1))
        };
        let got = placement(&mut e, &[la, lb]);
        let (r, p) = if rotated_on_top { (1, 0) } else { (0, 1) };
        assert_eq!(on(&got, r), P34, "{got:?}");
        assert!([P42, P49].contains(&on(&got, p)), "{got:?}");
    }
}

/// 90 + reflect-y has no `Transform` value, so there is no placement verdict.
/// The single parts are known: 90 is primary only, reflect-y is on every plane.
#[test]
fn rotate90_plus_reflect_y_is_not_expressible() {
    assert_eq!(compose(Transform::Rotate90, Transform::FlipV), None);
    let mut e = engine();
    let b = register(&mut e, 1, XR24);
    assert_eq!(
        placement(&mut e, &[tlayer(b, 0, Transform::Rotate90)]),
        [(0, P34)]
    );
    let mut e = engine();
    let a = register(&mut e, 1, XR24);
    let b = register(&mut e, 2, AR24);
    let got = placement(&mut e, &[layer(a, 0), tlayer(b, 1, Transform::FlipV)]);
    assert!([P42, P49].contains(&on(&got, 1)), "{got:?}");
}
