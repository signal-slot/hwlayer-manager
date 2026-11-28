//! One rejection per capability dimension of SoW §3.1 bullet 2.
//!
//! For each dimension a capability set is built in which only that dimension
//! forbids the layer: the frame is refused with exactly that reason (or, for
//! commit behaviour, a busy result), and the same frame passes once that one
//! dimension is allowed. Everything goes through `Engine::validate` /
//! `present` on the fake backend.
//!
//! Host-only results: nothing here is a hardware claim and none of it counts
//! toward a milestone. `alignment` is not modelled by `Capabilities`; its
//! test is ignored and marks the gap.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, RejectReasons, ResourceGroup, ScaleLimits, Size, Transform,
    Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const OTHER_OUT: OutputId = OutputId(1);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const RGB565: PixelFormat = PixelFormat::RGB565;
const TILED: Modifier = Modifier(0x0100_0000_0000_0001);
const ONE: u32 = 0x1_0000;

/// An overlay on output 0 taking linear `formats`, opaque and premultiplied
/// blending, no alpha, no scaling, no transform.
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

fn caps(planes: &[PlaneCaps], groups: &[ResourceGroup]) -> Capabilities {
    let mut caps = Capabilities::default();
    for id in [OUT, OTHER_OUT] {
        caps.outputs
            .push(OutputCaps {
                id,
                size: SCREEN,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    for plane in planes {
        caps.planes.push(*plane).unwrap();
    }
    for group in groups {
        caps.resource_groups.push(*group).unwrap();
    }
    caps
}

/// Engine with full-screen buffers 1..=n of the given format/modifier, ready.
fn engine(caps: Capabilities, buffers: &[(PixelFormat, Modifier)]) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for (i, (format, modifier)) in buffers.iter().enumerate() {
        let id = BufferId(i as u32 + 1);
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size: SCREEN,
                    format: *format,
                    modifier: *modifier,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
    }
    engine
}

fn linear(formats: &[PixelFormat]) -> Vec<(PixelFormat, Modifier)> {
    formats.iter().map(|f| (*f, Modifier::LINEAR)).collect()
}

fn layer(buffer: u32, z_order: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z_order)
}

fn validate(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<(), Error> {
    engine
        .validate(&Frame {
            output: OUT,
            layers,
        })
        .map(|_| ())
}

fn refused(layer: usize, reasons: RejectReasons) -> Result<(), Error> {
    Err(Error::Plan(PlanError::NoPlane { layer, reasons }))
}

/// `bad` forbids the layers only through one dimension, `good` allows it;
/// the same layers must be refused with `reasons` on `bad` and pass on
/// `good`.
fn only_this_dimension(
    bad: Capabilities,
    good: Capabilities,
    buffers: &[(PixelFormat, Modifier)],
    layers: &[Layer],
    refused_layer: usize,
    reasons: RejectReasons,
) {
    let mut engine_bad = engine(bad, buffers);
    assert_eq!(
        validate(&mut engine_bad, layers),
        refused(refused_layer, reasons)
    );
    // A refused frame touches nothing.
    assert_eq!(engine_bad.backend().commit_count(), 0);
    assert_eq!(engine_bad.backend().scanout(OUT), None);

    let mut engine_good = engine(good, buffers);
    assert_eq!(validate(&mut engine_good, layers), Ok(()));
}

#[test]
fn format() {
    let layers = [layer(1, 0)];
    only_this_dimension(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB, ARGB])], &[]),
        &linear(&[ARGB]),
        &layers,
        0,
        RejectReasons::FORMAT,
    );
}

#[test]
fn modifier() {
    // Same pixel format on both; only the layout differs.
    let layers = [layer(1, 0)];
    let mut tiled = plane(10, Zpos::Fixed(0), &[]);
    tiled
        .formats
        .push(FormatModifier {
            format: XRGB,
            modifier: TILED,
        })
        .unwrap();
    let mut both = plane(10, Zpos::Fixed(0), &[XRGB]);
    both.formats
        .push(FormatModifier {
            format: XRGB,
            modifier: TILED,
        })
        .unwrap();
    only_this_dimension(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        caps(&[both], &[]),
        &[(XRGB, TILED)],
        &layers,
        0,
        RejectReasons::FORMAT,
    );
    // And a plane that takes only the tiled layout refuses the linear buffer.
    let mut engine = engine(caps(&[tiled], &[]), &linear(&[XRGB]));
    assert_eq!(
        validate(&mut engine, &layers),
        refused(0, RejectReasons::FORMAT)
    );
}

#[test]
fn scaling_ratio() {
    let half = Layer::new(BufferId(1), FULL, Rect::new(0, 0, 640, 360), 0);
    let scaler = |up, down| PlaneCaps {
        scaling: Some(ScaleLimits {
            max_upscale: up,
            max_downscale: down,
        }),
        ..plane(10, Zpos::Fixed(0), &[XRGB])
    };
    // No scaler at all.
    only_this_dimension(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        caps(&[scaler(ONE, 2 * ONE)], &[]),
        &linear(&[XRGB]),
        &[half],
        0,
        RejectReasons::SCALING,
    );
    // A scaler, but not by this factor: a 2x reduction against a 1.5x limit.
    only_this_dimension(
        caps(&[scaler(ONE, ONE + ONE / 2)], &[]),
        caps(&[scaler(ONE, 2 * ONE)], &[]),
        &linear(&[XRGB]),
        &[half],
        0,
        RejectReasons::SCALING,
    );
    // Enlargement: a 640x360 source shown full screen is 2x up.
    let small = Layer::new(BufferId(1), Rect::new(0, 0, 640, 360), FULL, 0);
    only_this_dimension(
        caps(&[scaler(ONE + ONE / 2, ONE)], &[]),
        caps(&[scaler(2 * ONE, ONE)], &[]),
        &linear(&[XRGB]),
        &[small],
        0,
        RejectReasons::SCALING,
    );
}

#[test]
#[ignore = "gap: capability dimension not modelled; owner decision"]
fn alignment() {
    // PlaneCaps has no position or size alignment (e.g. x multiple of 2 for
    // YUV, width multiple of 16): only `max_source` bounds the source size.
    // Nothing to build until the model gains the field.
    unimplemented!("gap: capability dimension not modelled; owner decision");
}

#[test]
fn alpha_constant() {
    let mut translucent = layer(1, 0);
    translucent.alpha = 0x8000;
    only_this_dimension(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        caps(
            &[PlaneCaps {
                plane_alpha: true,
                ..plane(10, Zpos::Fixed(0), &[XRGB])
            }],
            &[],
        ),
        &linear(&[XRGB]),
        &[translucent],
        0,
        RejectReasons::ALPHA,
    );
}

#[test]
fn alpha_blend_mode() {
    // Coverage (non-premultiplied) blending of an ARGB layer.
    let mut coverage = layer(1, 0);
    coverage.blend = BlendMode::Coverage;
    only_this_dimension(
        caps(&[plane(10, Zpos::Fixed(0), &[ARGB])], &[]),
        caps(
            &[PlaneCaps {
                blend_modes: BlendMode::Opaque.mask()
                    | BlendMode::Premultiplied.mask()
                    | BlendMode::Coverage.mask(),
                ..plane(10, Zpos::Fixed(0), &[ARGB])
            }],
            &[],
        ),
        &linear(&[ARGB]),
        &[coverage],
        0,
        RejectReasons::BLEND,
    );
    // Premultiplied blending, with a plane that offers opaque only.
    let mut premultiplied = layer(1, 0);
    premultiplied.blend = BlendMode::Premultiplied;
    only_this_dimension(
        caps(
            &[PlaneCaps {
                blend_modes: BlendMode::Opaque.mask(),
                ..plane(10, Zpos::Fixed(0), &[ARGB])
            }],
            &[],
        ),
        caps(&[plane(10, Zpos::Fixed(0), &[ARGB])], &[]),
        &linear(&[ARGB]),
        &[premultiplied],
        0,
        RejectReasons::BLEND,
    );
}

#[test]
fn rotation_transform() {
    let mut flipped = layer(1, 0);
    flipped.transform = Transform::FlipH;
    only_this_dimension(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        caps(
            &[PlaneCaps {
                transforms: Transform::FlipH.mask(),
                ..plane(10, Zpos::Fixed(0), &[XRGB])
            }],
            &[],
        ),
        &linear(&[XRGB]),
        &[flipped],
        0,
        RejectReasons::TRANSFORM,
    );
    // Rotation specifically: a 180 degree turn needs its own bit; flips do
    // not stand in for it.
    let mut turned = layer(1, 0);
    turned.transform = Transform::Rotate180;
    only_this_dimension(
        caps(
            &[PlaneCaps {
                transforms: Transform::FlipH.mask() | Transform::FlipV.mask(),
                ..plane(10, Zpos::Fixed(0), &[XRGB])
            }],
            &[],
        ),
        caps(
            &[PlaneCaps {
                transforms: Transform::Rotate180.mask(),
                ..plane(10, Zpos::Fixed(0), &[XRGB])
            }],
            &[],
        ),
        &linear(&[XRGB]),
        &[turned],
        0,
        RejectReasons::TRANSFORM,
    );
}

#[test]
fn zorder_fixed_zpos() {
    // Layer 0 (RGB565) can only use plane 10, layer 1 (XRGB) only plane 11, so
    // the only question is whether plane 11 sits above plane 10.
    let layers = [layer(1, 0), layer(2, 1)];
    let planes = |z10, z11| {
        [
            plane(10, Zpos::Fixed(z10), &[RGB565]),
            plane(11, Zpos::Fixed(z11), &[XRGB]),
        ]
    };
    only_this_dimension(
        caps(&planes(1, 0), &[]),
        caps(&planes(0, 1), &[]),
        &linear(&[RGB565, XRGB]),
        &layers,
        1,
        RejectReasons::FORMAT | RejectReasons::Z_ORDER,
    );
}

#[test]
fn shared_resource_group() {
    // Two planes, both formats fine; a shared pool of fetch units limits how
    // many may be enabled at once.
    let layers = [layer(1, 0), layer(2, 1)];
    let planes = [
        plane(10, Zpos::Fixed(0), &[XRGB]),
        plane(11, Zpos::Fixed(1), &[XRGB]),
    ];
    let pool = |capacity| ResourceGroup {
        consumers: LayerTraits::ANY,
        planes: 0b11,
        capacity,
    };
    only_this_dimension(
        caps(&planes, &[pool(1)]),
        caps(&planes, &[pool(2)]),
        &linear(&[XRGB, XRGB]),
        &layers,
        1,
        RejectReasons::IN_USE | RejectReasons::RESOURCE | RejectReasons::Z_ORDER,
    );
}

#[test]
fn output_availability() {
    // The only plane is routed to the second output; the frame is for the
    // first.
    let routed_elsewhere = PlaneCaps {
        outputs: 0b10,
        ..plane(10, Zpos::Fixed(0), &[XRGB])
    };
    only_this_dimension(
        caps(&[routed_elsewhere], &[]),
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        &linear(&[XRGB]),
        &[layer(1, 0)],
        0,
        // The planner also notes IN_USE for a plane it skipped on routing.
        RejectReasons::OUTPUT | RejectReasons::IN_USE,
    );
}

#[test]
fn commit_behaviour_replace_pending() {
    // The capability description says whether a commit may replace one that
    // has not latched yet; without it the second present is busy.
    let present_twice = |replace_pending: bool| {
        let mut caps = caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]);
        caps.replace_pending = replace_pending;
        let mut engine = engine(caps, &linear(&[XRGB]));
        let layers = [layer(1, 0)];
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        engine.present(&frame).unwrap();
        engine.present(&frame).map(|_| ())
    };
    assert_eq!(
        present_twice(false),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert_eq!(present_twice(true), Ok(()));
}
