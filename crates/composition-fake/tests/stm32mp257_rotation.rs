//! Transform placement on the modelled STM32MP257F-DK (LTDC) planes.
//!
//! MODEL, NOT A HARDWARE RESULT. Nothing here ran on the board and nothing
//! counts toward M1, M2 or M3. The per-plane transform masks are typed in from
//! `docs/stm32mp257-ltdc-transform-source.md` (read from source, ST tree
//! `v6.6-stm32mp`, `ltdc.c`); no picture or board test backs them:
//!
//! - plane 34 (primary): reflect-x, reflect-y, 180 and, because the property
//!   is created before `crtc_rotation` is cleared, 90 and 270 (doc section 3,
//!   `ltdc.c:2263-2276`, `2774`, `2820-2826`; read from source). Committing 90
//!   or 270 is inferred to be unsafe on this board; the model only says the
//!   property offers them.
//! - planes 42 and 49 (overlays): reflect-x and reflect-y only; 90, 180 and 270
//!   are not in the overlay mask (`ltdc.c:2311-2314`; read from source).
//!
//! Not expressible with the existing API: `Transform` has no combined
//! reflect-x plus reflect-y value other than `Rotate180`, so the overlay case
//! "reflect-x + reflect-y together" (doc section 5, plane 49 row) cannot be
//! asked for; `Rotate180` on an overlay is refused here because 180 is not in
//! the overlay mask (read from source). The fake has no rotation-memory,
//! `vdisplay > 1366` or 90/270 second-layer rules, and no pixel output, so
//! predicted pictures are not testable.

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

const ALL: [Transform; 5] = [
    Transform::FlipH,
    Transform::FlipV,
    Transform::Rotate180,
    Transform::Rotate90,
    Transform::Rotate270,
];

/// Untransformed layers place one per plane, bottom one on 34.
#[test]
fn untransformed_layers_place_on_every_plane() {
    let mut e = engine();
    let bufs: Vec<BufferId> = (1..=3).map(|i| register(&mut e, i, XR24)).collect();
    let layers: Vec<Layer> = bufs
        .iter()
        .enumerate()
        .map(|(i, b)| layer(*b, i as i32))
        .collect();
    let got = placement(&mut e, &layers);
    assert_eq!(on(&got, 0), P34, "{got:?}");
    let mut planes: Vec<u32> = got.iter().map(|a| a.1).collect();
    planes.sort_unstable();
    assert_eq!(planes, [P34, P42, P49]);
}

/// Every transform of the primary mask places a lone layer on plane 34
/// (read from source: doc section 3, 90/270 offered on this board).
#[test]
fn lone_transformed_layer_lands_on_the_primary() {
    for t in ALL {
        let mut e = engine();
        let b = register(&mut e, 1, XR24);
        assert_eq!(placement(&mut e, &[tlayer(b, 0, t)]), [(0, P34)], "{t:?}");
    }
}

/// Reflect-x / reflect-y on the second layer can use an overlay (42 or 49).
#[test]
fn flips_on_an_upper_layer_land_on_an_overlay() {
    for t in [Transform::FlipH, Transform::FlipV] {
        let mut e = engine();
        let a = register(&mut e, 1, XR24);
        let b = register(&mut e, 2, AR24);
        let got = placement(&mut e, &[layer(a, 0), tlayer(b, 1, t)]);
        assert_eq!(on(&got, 0), P34, "{t:?} {got:?}");
        assert!([P42, P49].contains(&on(&got, 1)), "{t:?} {got:?}");
    }
}

/// Rotate-180, 90 and 270 are not in the overlay mask: a second layer asking
/// for the same one finds only plane 34 taken, so it is refused with TRANSFORM
/// (from both overlays) and IN_USE (from the primary).
#[test]
fn second_rotated_layer_is_refused_for_transform() {
    for t in [
        Transform::Rotate180,
        Transform::Rotate90,
        Transform::Rotate270,
    ] {
        let mut e = engine();
        let a = register(&mut e, 1, XR24);
        let b = register(&mut e, 2, AR24);
        let (idx, reasons) = refusal(&mut e, &[tlayer(a, 0, t), tlayer(b, 1, t)]);
        assert_eq!(idx, 1, "{t:?}");
        assert!(
            reasons.contains(RejectReasons::TRANSFORM),
            "{t:?} {reasons:?}"
        );
        assert!(reasons.contains(RejectReasons::IN_USE), "{t:?} {reasons:?}");
    }
}

/// The planner is not tied to layer order: a rotated upper layer over a plain
/// bottom one still places, the rotated layer on 34 and the plain one on an
/// overlay.
#[test]
fn rotated_upper_layer_over_plain_bottom_takes_the_primary() {
    let mut e = engine();
    let a = register(&mut e, 1, XR24);
    let b = register(&mut e, 2, AR24);
    let got = placement(&mut e, &[layer(a, 0), tlayer(b, 1, Transform::Rotate180)]);
    assert_eq!(on(&got, 1), P34, "{got:?}");
    assert!([P42, P49].contains(&on(&got, 0)), "{got:?}");
}

/// A rotated bottom layer under a plain top layer places: 180 on 34, plain on
/// an overlay.
#[test]
fn rotated_bottom_layer_with_plain_top_places() {
    let mut e = engine();
    let a = register(&mut e, 1, XR24);
    let b = register(&mut e, 2, AR24);
    let got = placement(&mut e, &[tlayer(a, 0, Transform::Rotate180), layer(b, 1)]);
    assert_eq!(on(&got, 0), P34, "{got:?}");
    assert!([P42, P49].contains(&on(&got, 1)), "{got:?}");
}

/// Flips on all three layers: every layer places, using all three planes.
#[test]
fn flips_on_three_layers_use_all_planes() {
    let mut e = engine();
    let ts = [Transform::FlipH, Transform::FlipV, Transform::FlipH];
    let layers: Vec<Layer> = ts
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let b = register(&mut e, i as u32 + 1, XR24);
            tlayer(b, i as i32, *t)
        })
        .collect();
    let got = placement(&mut e, &layers);
    let mut planes: Vec<u32> = got.iter().map(|a| a.1).collect();
    planes.sort_unstable();
    assert_eq!(planes, [P34, P42, P49]);
}
