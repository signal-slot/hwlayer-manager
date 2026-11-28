//! SoW §1 Objective 2: direct scanout and multiple hardware overlay planes,
//! subject to the actual hardware capabilities.
//!
//! Host model on the fake backend: nothing here reached a kernel or a board,
//! so none of it is milestone evidence.
//!
//! What the API does (observed in these tests): `Plan` carries only plane
//! `Assignment`s, there is no composition or copy step in it. A frame that
//! needs more planes than the output has is not trimmed and not flagged for
//! fallback by `validate`/`present`: it is refused with
//! `Error::Plan(PlanError::NoPlane { layer, reasons: IN_USE })`, `layer`
//! being the first layer left without a plane. Fallback guidance is the
//! separate `advise` call (covered in `advise_*.rs`, not repeated here).
//!
//! Not duplicated: `planner.rs` already covers N+1-on-N refusal with fixed
//! zpos, format refusal, and fixed-zpos stacking; this file adds the
//! Objective 2 reading: direct placement of the registered buffer on the
//! primary plane, one plane per layer in z-order with the frame listed in
//! scrambled order, and an overlay-only format landing on the overlay.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);

const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

fn plane(id: u32, kind: PlaneKind, zpos: i32, formats: &[PixelFormat]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    for format in formats {
        caps.formats.push(FormatModifier::linear(*format)).unwrap();
    }
    caps
}

fn caps(planes: &[PlaneCaps]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for plane in planes {
        caps.planes.push(*plane).unwrap();
    }
    caps
}

/// Engine with buffers 1.. of the given formats, all written and ready.
fn engine(caps: Capabilities, formats: &[PixelFormat]) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for (i, format) in formats.iter().enumerate() {
        let id = BufferId(i as u32 + 1);
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size: SCREEN,
                    format: *format,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
    }
    engine
}

fn layer(buffer: u32, z_order: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z_order)
}

#[test]
fn one_fullscreen_layer_goes_straight_onto_the_primary_plane() {
    let mut engine = engine(
        caps(&[
            plane(10, PlaneKind::Primary, 0, &[XRGB]),
            plane(11, PlaneKind::Overlay, 1, &[XRGB, ARGB]),
        ]),
        &[XRGB],
    );
    let layers = [layer(1, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    // Exactly one assignment and nothing else: no composition step exists
    // in a Plan; the layer's buffer is the one scanned out.
    let a = plan.assignments();
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].layer, 0);
    assert_eq!(a[0].plane, PlaneId(10));
    assert_eq!(a[0].source, FULL);
    assert_eq!(a[0].destination, FULL);

    let submission = engine.commit(&frame, &plan).unwrap();
    assert_eq!(engine.backend().pending(OUT), Some(submission));
    engine.backend_mut().vsync();
    // The very buffer the application registered is on the plane: no copy
    // and no intermediate buffer was introduced (the engine knows no other).
    assert_eq!(
        engine.backend().scanout(OUT).unwrap(),
        [PlaneState {
            plane: PlaneId(10),
            buffer: BufferId(1),
            zpos: 0
        }]
    );
}

#[test]
fn n_layers_on_n_planes_each_get_their_own_plane_in_z_order() {
    const N: usize = 4;
    let planes: Vec<_> = (0..N)
        .map(|i| {
            let kind = if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            };
            plane(10 + i as u32, kind, i as i32, &[XRGB])
        })
        .collect();
    let mut engine = engine(caps(&planes), &[XRGB; N]);
    // Buffer i+1 has z_order i; the frame lists them scrambled.
    let layers = [layer(3, 2), layer(1, 0), layer(4, 3), layer(2, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    let a = plan.assignments();
    assert_eq!(a.len(), N);

    let mut used: Vec<u32> = a.iter().map(|x| x.plane.0).collect();
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), N, "every layer has a distinct plane");

    // Sort the assignments by programmed zpos: that must be z_order order.
    let mut by_zpos: Vec<_> = a.iter().collect();
    by_zpos.sort_by_key(|x| x.zpos);
    let order: Vec<i32> = by_zpos.iter().map(|x| layers[x.layer].z_order).collect();
    assert_eq!(order, [0, 1, 2, 3]);

    engine.commit(&frame, &plan).unwrap();
    engine.backend_mut().vsync();
    let mut shown: Vec<_> = engine.backend().scanout(OUT).unwrap().to_vec();
    shown.sort_by_key(|p| p.zpos);
    let buffers: Vec<u32> = shown.iter().map(|p| p.buffer.0).collect();
    assert_eq!(buffers, [1, 2, 3, 4]);
}

#[test]
fn n_plus_one_layers_are_refused_with_no_plane_in_use_and_nothing_is_shown() {
    const N: usize = 3;
    let planes: Vec<_> = (0..N)
        .map(|i| plane(10 + i as u32, PlaneKind::Overlay, i as i32, &[XRGB]))
        .collect();
    let mut engine = engine(caps(&planes), &[XRGB; N + 1]);
    let layers: Vec<_> = (0..=N).map(|i| layer(i as u32 + 1, i as i32)).collect();
    let result = engine.present(&Frame {
        output: OUT,
        layers: &layers,
    });
    // Refused, not trimmed and not turned into a composition: the API has
    // no "needs fallback" success value; fallback is what `advise` is for.
    assert_eq!(
        result,
        Err(Error::Plan(PlanError::NoPlane {
            layer: N,
            reasons: RejectReasons::IN_USE
        }))
    );
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.backend().scanout(OUT), None);
}

#[test]
fn a_format_only_an_overlay_supports_lands_on_the_overlay() {
    let mut engine = engine(
        caps(&[
            plane(10, PlaneKind::Primary, 0, &[XRGB]),
            plane(11, PlaneKind::Overlay, 1, &[XRGB, NV12]),
        ]),
        &[NV12, XRGB],
    );
    // Alone: the NV12 layer cannot use the primary plane, so the overlay.
    let layers = [layer(1, 0)];
    let plan = engine
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap();
    assert_eq!(plan.assignments().len(), 1);
    assert_eq!(plan.assignments()[0].plane, PlaneId(11));

    // With an XRGB layer below it: XRGB takes the primary plane and NV12
    // stays on the overlay above it.
    let layers = [layer(2, 0), layer(1, 1)];
    let plan = engine
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap();
    let on = |layer: usize| {
        plan.assignments()
            .iter()
            .find(|a| a.layer == layer)
            .unwrap()
            .plane
    };
    assert_eq!(on(0), PlaneId(10));
    assert_eq!(on(1), PlaneId(11));
}
