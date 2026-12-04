//! Rotation and reflection requests on fake BCM2711 (HVS5) and BCM2712 (HVS6)
//! devices, against the transform masks the engine sees.
//!
//! Today's mask. composition-drm neither reads nor programs the `rotation`
//! property, and the `Vc4Hvs5`/`Vc4Hvs6` profiles add no transform claim, so
//! every vc4 plane reaches the engine with `transforms == 0`
//! (`docs/platform-capabilities.md` (BCM2711 section), `docs/platform-capabilities.md` (BCM2712 section), observed
//! 2026-11-28). Only `Normal` passes; every other transform is refused with
//! `RejectReasons::TRANSFORM` and the engine has no fallback, it reports
//! `NoPlane`.
//!
//! Recorded property. BCM2712 `rotation` offers rotate-0, rotate-180,
//! reflect-x and reflect-y on every plane, no 90/270 (observed 2026-11-28,
//! `docs/platform-capabilities.md` (BCM2712 section)). BCM2711 has only the current value
//! (rotate-0) recorded; the source says 0/180/reflect-x/reflect-y for both
//! generations (`docs/vc4-transform-source.md`, read from source, not run).
//!
//! For profile-tighten: the later tests show what the engine does once the
//! mask is `Normal | Rotate180 | FlipH | FlipV` (reflect-x is horizontal
//! mirroring, `FlipH`; reflect-y is `FlipV`). The difference between today's
//! 0x0 and that mask is the claim to tighten, and the BCM2711 mask still
//! needs a board read before it may be claimed as observed. This is a model,
//! not a hardware result.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Transform, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);

const ALL: [Transform; 6] = [
    Transform::Normal,
    Transform::Rotate90,
    Transform::Rotate180,
    Transform::Rotate270,
    Transform::FlipH,
    Transform::FlipV,
];

/// The mask the BCM2712 `rotation` property reports (observed 2026-11-28),
/// and what the source says for HVS5 too.
fn recorded_mask() -> u8 {
    Transform::Normal.mask()
        | Transform::Rotate180.mask()
        | Transform::FlipH.mask()
        | Transform::FlipV.mask()
}

#[derive(Clone, Copy)]
struct Device {
    name: &'static str,
    size: (u32, u32),
    primary: u32,
    overlay: u32,
}

/// Reterminal DSI output and its primary/overlay (observed 2026-11-28).
const BCM2711: Device = Device {
    name: "bcm2711",
    size: (720, 1280),
    primary: 79,
    overlay: 127,
};
/// Raspberry Pi 5 HDMI output; plane ids are model values.
const BCM2712: Device = Device {
    name: "bcm2712",
    size: (1920, 1080),
    primary: 83,
    overlay: 90,
};

fn plane(id: u32, kind: PlaneKind, transforms: u8) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        transforms,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        zpos: match kind {
            PlaneKind::Primary => Zpos::Fixed(0),
            _ => Zpos::Range { min: 1, max: 17 },
        },
        ..PlaneCaps::default()
    };
    caps.formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps
}

fn caps(dev: Device, transforms: u8) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(dev.size.0, dev.size.1),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(dev.primary, PlaneKind::Primary, transforms))
        .unwrap();
    caps.planes
        .push(plane(dev.overlay, PlaneKind::Overlay, transforms))
        .unwrap();
    caps
}

fn engine(dev: Device, transforms: u8) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(dev, transforms)));
    for id in [100, 101] {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: Size::new(64, 64),
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn layer(id: u32, z: i32, transform: Transform) -> Layer {
    let source = Rect::new(0, 0, 64, 64);
    let mut layer = Layer::new(BufferId(id), source, Rect::new(z * 8, z * 8, 64, 64), z);
    layer.blend = BlendMode::Opaque;
    layer.transform = transform;
    layer
}

/// Planes used for the layers, or the refused layer and its reasons.
fn place(dev: Device, mask: u8, layers: &[Layer]) -> Result<Vec<u32>, (usize, RejectReasons)> {
    let mut eng = engine(dev, mask);
    match eng.validate(&Frame {
        output: OUT,
        layers,
    }) {
        Ok(plan) => Ok(plan.assignments().iter().map(|a| a.plane.0).collect()),
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => Err((layer, reasons)),
        Err(other) => panic!("unexpected error {other:?}"),
    }
}

// Today: transforms 0x0 on every plane. Normal is placed; the five other
// transforms fall back (are refused) with the TRANSFORM reason, on both SoCs.
#[test]
fn today_only_normal_is_placed() {
    for dev in [BCM2711, BCM2712] {
        for t in ALL {
            let got = place(dev, 0, &[layer(100, 0, t)]);
            if t == Transform::Normal {
                assert_eq!(got, Ok(vec![dev.primary]), "{} {t:?}", dev.name);
            } else {
                let (index, reasons) = got.unwrap_err();
                assert_eq!(index, 0, "{} {t:?}", dev.name);
                assert!(
                    reasons.contains(RejectReasons::TRANSFORM),
                    "{} {t:?}",
                    dev.name
                );
            }
        }
    }
}

// Today, also for an upper layer: the overlay does not help either.
#[test]
fn today_a_transformed_upper_layer_is_refused() {
    for dev in [BCM2711, BCM2712] {
        let got = place(
            dev,
            0,
            &[
                layer(100, 0, Transform::Normal),
                layer(101, 1, Transform::FlipV),
            ],
        );
        let (index, reasons) = got.unwrap_err();
        assert_eq!(index, 1, "{}", dev.name);
        assert!(reasons.contains(RejectReasons::TRANSFORM), "{}", dev.name);
    }
}

// With the recorded rotation mask (rotate-0/180, reflect-x, reflect-y) the
// engine places those four on hardware and still refuses 90 and 270. The
// profile gap: today's profile would have to claim this mask for HVS6
// (BCM2712 observed) and HVS5 (source only) to get here.
#[test]
fn with_the_recorded_mask_the_four_offered_transforms_are_placed() {
    for dev in [BCM2711, BCM2712] {
        for t in ALL {
            let got = place(dev, recorded_mask(), &[layer(100, 0, t)]);
            match t {
                Transform::Rotate90 | Transform::Rotate270 => {
                    let (_, reasons) = got.unwrap_err();
                    assert!(
                        reasons.contains(RejectReasons::TRANSFORM),
                        "{} {t:?}",
                        dev.name
                    );
                }
                _ => assert_eq!(got, Ok(vec![dev.primary]), "{} {t:?}", dev.name),
            }
        }
    }
}

// Each transformed layer on its own plane, with the recorded mask.
#[test]
fn with_the_recorded_mask_a_transformed_overlay_is_placed() {
    for dev in [BCM2711, BCM2712] {
        let got = place(
            dev,
            recorded_mask(),
            &[
                layer(100, 0, Transform::Rotate180),
                layer(101, 1, Transform::FlipH),
            ],
        );
        assert_eq!(got, Ok(vec![dev.primary, dev.overlay]), "{}", dev.name);
    }
}
