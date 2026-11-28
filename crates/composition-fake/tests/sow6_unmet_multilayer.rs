//! SoW §6 item 6 for frames of several layers: what the unmet-constraint
//! report says when more than one layer cannot be placed, when some layers
//! can be placed, and when the frame fails only through contention.
//! Single-layer cases are in `sow6_unmet_report.rs`.
//!
//! # As found
//!
//! `PlanError::NoPlane` carries one layer index and one reason set: the layer
//! the bottom-to-top search got deepest on, with the union of the reasons of
//! the planes tried for it. A second failing layer above it is not named
//! (`only_the_deepest_failing_layer_is_named`). The ignored test states the
//! expected behaviour. Placed layers are never named, and contention gives
//! IN_USE / Z_ORDER / RESOURCE only, without per-property bits.
//!
//! No `src/` file is changed.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, Rect, RejectReasons, ResourceGroup, ScaleLimits, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const ONE: u32 = 0x1_0000;

fn plane(id: u32, zpos: Zpos, formats: &[PixelFormat]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    for format in formats {
        caps.formats.push(FormatModifier::linear(*format)).unwrap();
    }
    caps
}

fn scaler(plane: PlaneCaps) -> PlaneCaps {
    PlaneCaps {
        scaling: Some(ScaleLimits {
            max_upscale: 4 * ONE,
            max_downscale: 4 * ONE,
        }),
        ..plane
    }
}

fn caps(planes: &[PlaneCaps], groups: &[ResourceGroup]) -> Capabilities {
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
    for group in groups {
        caps.resource_groups.push(*group).unwrap();
    }
    caps
}

/// Full-screen linear buffers 1..=n, ready to show.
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

/// A scaled-down layer that covers only part of the output.
fn window(buffer: u32, z_order: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, Rect::new(0, 0, 640, 360), z_order)
}

fn validate(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<(), Error> {
    engine
        .validate(&Frame {
            output: OUT,
            layers,
        })
        .map(|_| ())
}

fn no_plane(layer: usize, reasons: RejectReasons) -> Error {
    Error::Plan(PlanError::NoPlane { layer, reasons })
}

fn assert_untouched(engine: &Engine<FakeBackend>) {
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.backend().scanout(OUT), None);
}

/// Four fixed-z planes without scaling; frame order is bottom to top.
fn four_plane_engine(formats: &[PixelFormat]) -> Engine<FakeBackend> {
    let planes = [
        plane(10, Zpos::Fixed(0), &[XRGB]),
        plane(11, Zpos::Fixed(1), &[XRGB]),
        plane(12, Zpos::Fixed(2), &[XRGB]),
        plane(13, Zpos::Fixed(3), &[XRGB]),
    ];
    engine(caps(&planes, &[]), formats)
}

/// Layer 1 needs scaling nobody has, layer 3 needs ARGB nobody has.
fn two_failures() -> (Engine<FakeBackend>, [Layer; 4]) {
    (
        four_plane_engine(&[XRGB, XRGB, XRGB, ARGB]),
        [layer(1, 0), window(2, 1), layer(3, 2), layer(4, 3)],
    )
}

// ---- (a) two layers fail for different reasons ----

#[test]
fn only_the_deepest_failing_layer_is_named() {
    let (mut engine, layers) = two_failures();
    // Layer 1 (SCALING) is reached first; layer 3 (FORMAT) is never examined.
    assert_eq!(
        validate(&mut engine, &layers),
        Err(no_plane(1, RejectReasons::SCALING))
    );
    assert_untouched(&engine);
}

#[test]
fn the_other_failure_appears_only_after_the_first_is_fixed() {
    let (mut engine, mut layers) = two_failures();
    layers[1] = layer(2, 1);
    assert_eq!(
        validate(&mut engine, &layers),
        Err(no_plane(3, RejectReasons::FORMAT))
    );
}

#[test]
#[ignore = "gap: report names only the first unmet layer"]
fn expected_report_names_every_failing_layer_with_its_own_reasons() {
    // Expected: one pass tells the caller that layer 1 fails for SCALING and
    // layer 3 for FORMAT. NoPlane has room for one layer, so the Debug text
    // is checked. Design: collect (layer, reasons) for each layer examined
    // against the planes left free, instead of stopping at the first.
    let (mut engine, layers) = two_failures();
    let text = format!("{:?}", validate(&mut engine, &layers));
    assert!(text.contains("SCALING"), "{text}");
    assert!(text.contains("FORMAT"), "{text}");
    assert!(
        text.contains("layer: 1") && text.contains("layer: 3"),
        "{text}"
    );
}

// ---- (b) placeable layers are not reported ----

#[test]
fn placeable_layers_are_not_in_the_report() {
    // Layer 0 is a scaled window and placeable on plane 10 (the only
    // scaler). SCALING must not leak into the report for layer 2.
    let planes = [
        scaler(plane(10, Zpos::Fixed(0), &[XRGB])),
        plane(11, Zpos::Fixed(1), &[XRGB]),
        plane(12, Zpos::Fixed(2), &[XRGB]),
    ];
    let mut engine = engine(caps(&planes, &[]), &[XRGB, XRGB, ARGB]);
    let layers = [window(1, 0), layer(2, 1), layer(3, 2)];
    let result = validate(&mut engine, &layers);
    let Err(Error::Plan(PlanError::NoPlane { layer, reasons })) = result else {
        panic!("expected NoPlane, got {result:?}");
    };
    assert_eq!(layer, 2);
    assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
    assert!(!reasons.contains(RejectReasons::SCALING), "{reasons:?}");
    assert_untouched(&engine);
}

#[test]
fn the_named_layer_fails_and_the_rest_are_legal() {
    let (mut engine, layers) = two_failures();
    let Err(Error::Plan(PlanError::NoPlane { layer, .. })) = validate(&mut engine, &layers) else {
        panic!("expected NoPlane");
    };
    assert_eq!(layer, 1);
    assert!(validate(&mut engine, &[layers[0]]).is_ok());
    assert!(validate(&mut engine, &[layers[2]]).is_ok());
    assert!(validate(&mut engine, &[layers[0], layers[2]]).is_ok());
}

// ---- (c) contention is reported as contention ----

#[test]
fn plane_count_shortage_is_reported_as_in_use_only() {
    let planes = [
        plane(10, Zpos::Fixed(0), &[XRGB]),
        plane(11, Zpos::Fixed(1), &[XRGB]),
    ];
    let mut engine = engine(caps(&planes, &[]), &[XRGB, XRGB, XRGB]);
    let layers = [layer(1, 0), layer(2, 1), layer(3, 2)];
    for l in &layers {
        assert!(validate(&mut engine, &[*l]).is_ok(), "legal alone");
    }
    assert_eq!(
        validate(&mut engine, &layers),
        Err(no_plane(2, RejectReasons::IN_USE))
    );
    assert_untouched(&engine);
}

#[test]
fn resource_contention_names_no_layer_property() {
    // Planes 10 and 11 (indexes 1 and 2) share one scaler unit.
    let group = ResourceGroup {
        consumers: LayerTraits::SCALED,
        planes: 0b110,
        capacity: 1,
    };
    let planes = [
        plane(9, Zpos::Fixed(0), &[XRGB]),
        scaler(plane(10, Zpos::Fixed(1), &[XRGB])),
        scaler(plane(11, Zpos::Fixed(2), &[XRGB])),
    ];
    let mut engine = engine(caps(&planes, &[group]), &[XRGB, XRGB, XRGB]);
    let layers = [layer(1, 0), window(2, 1), window(3, 2)];
    for l in &layers {
        assert!(validate(&mut engine, &[*l]).is_ok(), "legal alone");
    }
    let result = validate(&mut engine, &layers);
    let Err(Error::Plan(PlanError::NoPlane { layer, reasons })) = result else {
        panic!("expected NoPlane, got {result:?}");
    };
    assert_eq!(layer, 2);
    assert!(reasons.contains(RejectReasons::RESOURCE), "{reasons:?}");
    // As found: backtracking also tried the scaled layer on the plane
    // without a scaler, so SCALING joins the union next to RESOURCE. The
    // report says contention (RESOURCE, IN_USE) is present, but it does not
    // single the contention out. Layer properties that no plane tried
    // rejected stay out.
    assert_eq!(
        reasons,
        RejectReasons::SCALING
            | RejectReasons::Z_ORDER
            | RejectReasons::RESOURCE
            | RejectReasons::IN_USE
    );
    for bit in [
        RejectReasons::FORMAT,
        RejectReasons::SOURCE_SIZE,
        RejectReasons::ALPHA,
        RejectReasons::BLEND,
        RejectReasons::TRANSFORM,
        RejectReasons::FULL_OUTPUT,
    ] {
        assert!(!reasons.contains(bit), "{bit:?} in {reasons:?}");
    }
    assert_untouched(&engine);
}

// ---- (d) determinism ----

#[test]
fn the_report_is_the_same_on_every_call_and_every_fresh_engine() {
    let (mut engine, layers) = two_failures();
    let first = validate(&mut engine, &layers);
    assert!(first.is_err());
    for _ in 0..10 {
        assert_eq!(validate(&mut engine, &layers), first);
    }
    for _ in 0..3 {
        let (mut fresh, layers) = two_failures();
        assert_eq!(validate(&mut fresh, &layers), first);
    }
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(engine.present(&frame).map(|_| ()), first);
    assert_untouched(&engine);
}
