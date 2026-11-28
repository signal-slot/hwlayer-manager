//! SoW §6 item 6 (explicit report of unmet constraints when no legal
//! assignment exists) and item 5 (backend-specific final validation).
//!
//! `composition-fake/tests/planner.rs` already pins several single reasons.
//! This file adds what is not there: one frame per `RejectReasons` bit, the
//! reported layer index, combinations, the `Debug` form, the exact
//! backend-rejection counts, the search limits, and the pass-through into
//! `Error::Plan`.
//!
//! # How complete the report is (as found)
//!
//! The report is NOT a list of every unmet constraint of every layer. The
//! planner searches layers bottom to top and `PlanError::NoPlane` carries only
//! the layer the search got deepest on, with the union of the reasons of every
//! plane tried for that layer. Layers above it are never examined, and layers
//! below it that were placed are not mentioned. The tests record this
//! behaviour; they add no API.
//!
//! Also as found: `PlanError::Aborted` cannot be seen through `Engine`. A
//! `GiveUp` from the backend check is turned into `Error::Backend(..)` with
//! the backend's own error (the fake gives up only when the device is lost).

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier,
    Frame, Layer, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps,
    PlaneId, PlaneKind, Rect, RejectReasons, ResourceGroup, ScaleLimits, SearchLimits, Size,
    Transform, Zpos,
};
use composition_fake::FakeBackend;
use std::cell::Cell;
use std::rc::Rc;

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

// ---- (1) every reason bit, from a frame that fails for it ----

type Case = (Engine<FakeBackend>, Vec<Layer>, usize, RejectReasons);

/// Builds the failing frame for `bit`: the engine, the layers, the frame
/// index that must be named and the exact reasons the planner reports today.
fn failing_frame(bit: RejectReasons) -> Case {
    let base = plane(10, Zpos::Fixed(0), &[XRGB]);
    let second = plane(11, Zpos::Fixed(1), &[XRGB]);
    let one = |p: PlaneCaps| engine(caps(&[p], &[]), &[XRGB, XRGB]);
    let two = |a: PlaneCaps, b: PlaneCaps| engine(caps(&[a, b], &[]), &[XRGB, XRGB]);
    match bit {
        // More layers than planes attachable to the output: the planner
        // reports OUTPUT together with IN_USE for the first layer left
        // without an attachable plane.
        RejectReasons::OUTPUT => (
            two(PlaneCaps { outputs: 0, ..base }, second),
            vec![layer(1, 0), layer(2, 1)],
            1,
            RejectReasons::OUTPUT | RejectReasons::IN_USE,
        ),
        RejectReasons::FORMAT => (
            engine(caps(&[base], &[]), &[ARGB]),
            vec![layer(1, 0)],
            0,
            bit,
        ),
        RejectReasons::SCALING => (one(base), vec![window(1, 0)], 0, bit),
        RejectReasons::SOURCE_SIZE => (
            one(PlaneCaps {
                max_source: Some(Size::new(640, 360)),
                ..base
            }),
            vec![layer(1, 0)],
            0,
            bit,
        ),
        RejectReasons::ALPHA => (
            one(base),
            vec![Layer {
                alpha: 0x8000,
                ..layer(1, 0)
            }],
            0,
            bit,
        ),
        RejectReasons::BLEND => (
            one(base),
            vec![Layer {
                blend: BlendMode::Coverage,
                ..layer(1, 0)
            }],
            0,
            bit,
        ),
        RejectReasons::TRANSFORM => (
            one(base),
            vec![Layer {
                transform: Transform::FlipH,
                ..layer(1, 0)
            }],
            0,
            bit,
        ),
        RejectReasons::FULL_OUTPUT => (
            one(PlaneCaps {
                full_output_only: true,
                ..base
            }),
            // Unscaled, so SCALING is not involved.
            vec![Layer::new(
                BufferId(1),
                Rect::new(0, 0, 640, 360),
                Rect::new(0, 0, 640, 360),
                0,
            )],
            0,
            bit,
        ),
        // Two layers, one plane.
        RejectReasons::IN_USE => (one(base), vec![layer(1, 0), layer(2, 1)], 1, bit),
        // Two planes at the same fixed position cannot be stacked. The plane
        // already taken is tried too, so IN_USE accompanies Z_ORDER.
        RejectReasons::Z_ORDER => (
            two(
                base,
                PlaneCaps {
                    id: PlaneId(11),
                    ..base
                },
            ),
            vec![layer(1, 0), layer(2, 1)],
            1,
            RejectReasons::Z_ORDER | RejectReasons::IN_USE,
        ),
        // One scaler unit shared by two scaling planes, two scaled layers.
        RejectReasons::RESOURCE => {
            let group = ResourceGroup {
                consumers: LayerTraits::SCALED,
                planes: 0b11,
                capacity: 1,
            };
            (
                engine(
                    caps(&[scaler(base), scaler(second)], &[group]),
                    &[XRGB, XRGB],
                ),
                vec![window(1, 0), window(2, 1)],
                1,
                // Backtracking also tried layer 0 on the upper plane, which
                // leaves the lower one below it: Z_ORDER joins the set.
                RejectReasons::RESOURCE | RejectReasons::IN_USE | RejectReasons::Z_ORDER,
            )
        }
        other => panic!("unknown reason {other:?}"),
    }
}

#[test]
fn every_reject_reason_is_reported_for_the_layer_that_fails() {
    let bits = [
        RejectReasons::OUTPUT,
        RejectReasons::FORMAT,
        RejectReasons::SCALING,
        RejectReasons::SOURCE_SIZE,
        RejectReasons::ALPHA,
        RejectReasons::BLEND,
        RejectReasons::TRANSFORM,
        RejectReasons::FULL_OUTPUT,
        RejectReasons::IN_USE,
        RejectReasons::Z_ORDER,
        RejectReasons::RESOURCE,
    ];
    for bit in bits {
        let (mut engine, layers, index, exact) = failing_frame(bit);
        let result = validate(&mut engine, &layers);
        let Err(Error::Plan(PlanError::NoPlane { layer, reasons })) = result else {
            panic!("{bit:?}: expected NoPlane, got {result:?}");
        };
        assert_eq!(layer, index, "{bit:?}: wrong layer named");
        assert!(reasons.contains(bit), "{bit:?} missing from {reasons:?}");
        assert_eq!(reasons, exact, "{bit:?}: reasons as found");
        assert_untouched(&engine);
    }
}

#[test]
fn the_layer_index_is_the_frame_index_not_the_stacking_position() {
    // Frame index 0 is the top layer (z 5), index 1 the bottom one. The
    // bottom layer is placed, the top one fails: index 0 is named.
    let mut engine = engine(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        &[XRGB, XRGB],
    );
    let layers = [layer(1, 5), layer(2, 0)];
    assert_eq!(
        validate(&mut engine, &layers),
        Err(no_plane(0, RejectReasons::IN_USE))
    );
}

// ---- (2) several constraints at once; the report is the deepest layer ----

#[test]
fn constraints_of_all_planes_tried_for_a_layer_are_combined() {
    // Plane A scales but has no ARGB; plane B has ARGB but no scaler.
    let a = scaler(plane(10, Zpos::Fixed(0), &[XRGB]));
    let b = plane(11, Zpos::Fixed(1), &[ARGB]);
    let mut engine = engine(caps(&[a, b], &[]), &[ARGB]);
    assert_eq!(
        validate(&mut engine, &[window(1, 0)]),
        Err(no_plane(0, RejectReasons::FORMAT | RejectReasons::SCALING))
    );
}

#[test]
fn only_the_deepest_layer_is_reported_not_every_unmet_layer() {
    // PARTIAL COVERAGE: layer 0 (bottom) needs scaling nobody has, layer 1
    // (top) needs ARGB nobody has. The report names layer 0 and SCALING
    // only; layer 1's FORMAT problem is not listed because the search never
    // got past layer 0. Fixing layer 0 alone would then reveal layer 1.
    let mut engine = engine(
        caps(
            &[
                plane(10, Zpos::Fixed(0), &[XRGB]),
                plane(11, Zpos::Fixed(1), &[XRGB]),
            ],
            &[],
        ),
        &[XRGB, ARGB],
    );
    let layers = [window(1, 0), layer(2, 1)];
    assert_eq!(
        validate(&mut engine, &layers),
        Err(no_plane(0, RejectReasons::SCALING))
    );
    // With layer 0 made placeable the other layer's problem appears.
    let layers = [layer(1, 0), layer(2, 1)];
    assert_eq!(
        validate(&mut engine, &layers),
        Err(no_plane(1, RejectReasons::FORMAT))
    );
}

#[test]
fn an_unplaceable_frame_is_never_trimmed_to_fit() {
    let mut engine = engine(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        &[XRGB, XRGB],
    );
    let result = validate(&mut engine, &[layer(1, 0), layer(2, 1)]);
    assert!(matches!(
        result,
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    assert_untouched(&engine);
}

// ---- (3) Debug names every set bit ----

#[test]
fn debug_names_every_set_bit() {
    let names = [
        (RejectReasons::OUTPUT, "OUTPUT"),
        (RejectReasons::FORMAT, "FORMAT"),
        (RejectReasons::SCALING, "SCALING"),
        (RejectReasons::SOURCE_SIZE, "SOURCE_SIZE"),
        (RejectReasons::ALPHA, "ALPHA"),
        (RejectReasons::BLEND, "BLEND"),
        (RejectReasons::TRANSFORM, "TRANSFORM"),
        (RejectReasons::FULL_OUTPUT, "FULL_OUTPUT"),
        (RejectReasons::Z_ORDER, "Z_ORDER"),
        (RejectReasons::RESOURCE, "RESOURCE"),
        (RejectReasons::IN_USE, "IN_USE"),
    ];
    let mut all = RejectReasons::NONE;
    for (bit, name) in names {
        assert_eq!(format!("{bit:?}"), name);
        all |= bit;
    }
    assert_eq!(
        format!("{all:?}"),
        "OUTPUT | FORMAT | SCALING | SOURCE_SIZE | ALPHA | BLEND | TRANSFORM | \
         FULL_OUTPUT | Z_ORDER | RESOURCE | IN_USE"
    );
    assert_eq!(
        format!("{:?}", RejectReasons::FORMAT | RejectReasons::SCALING),
        "FORMAT | SCALING"
    );
    assert_eq!(format!("{:?}", RejectReasons::NONE), "NONE");
    // The error as a whole prints the readable set too.
    let text = format!(
        "{:?}",
        no_plane(2, RejectReasons::ALPHA | RejectReasons::BLEND)
    );
    assert!(
        text.contains("ALPHA | BLEND") && text.contains("layer: 2"),
        "{text}"
    );
}

// ---- (4) backend final validation (SoW §6 item 5) ----

/// Two layers, two planes at fixed positions: one legal assignment.
fn fixed_pair() -> Engine<FakeBackend> {
    engine(
        caps(
            &[
                plane(10, Zpos::Fixed(0), &[XRGB]),
                plane(11, Zpos::Fixed(1), &[XRGB]),
            ],
            &[],
        ),
        &[XRGB, XRGB],
    )
}

/// Two layers, two planes with free ranges: two legal assignments.
fn ranged_pair() -> Engine<FakeBackend> {
    let range = Zpos::Range { min: 0, max: 3 };
    engine(
        caps(&[plane(10, range, &[XRGB]), plane(11, range, &[XRGB])], &[]),
        &[XRGB, XRGB],
    )
}

#[test]
fn a_backend_that_refuses_everything_gives_backend_rejected_with_the_count() {
    let mut engine = fixed_pair();
    let seen = Rc::new(Cell::new(0u32));
    let counter = Rc::clone(&seen);
    engine.backend_mut().set_check_hook(move |_, _| {
        counter.set(counter.get() + 1);
        false
    });
    let result = validate(&mut engine, &[layer(1, 0), layer(2, 1)]);
    assert_eq!(
        result,
        Err(Error::Plan(PlanError::BackendRejected { candidates: 1 }))
    );
    assert_eq!(seen.get(), engine.backend().check_count());
    assert_eq!(engine.backend().check_count(), 1);
    assert_untouched(&engine);
}

#[test]
fn candidates_equal_the_number_of_assignments_offered_to_the_backend() {
    let mut engine = ranged_pair();
    engine.backend_mut().set_check_hook(|_, _| false);
    let result = validate(&mut engine, &[layer(1, 0), layer(2, 1)]);
    let checks = engine.backend().check_count();
    assert_eq!(checks, 2, "both legal assignments are tried");
    assert_eq!(
        result,
        Err(Error::Plan(PlanError::BackendRejected {
            candidates: checks
        }))
    );
    assert_untouched(&engine);
}

#[test]
fn present_reports_the_same_rejection_and_leaves_the_display_alone() {
    let mut engine = fixed_pair();
    engine.backend_mut().set_check_hook(|_, _| false);
    let layers = [layer(1, 0), layer(2, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(
        engine.present(&frame),
        Err(Error::Plan(PlanError::BackendRejected { candidates: 1 }))
    );
    assert_untouched(&engine);
}

#[test]
fn a_give_up_surfaces_as_the_backend_error_never_as_a_plan() {
    // GiveUp (device lost) ends the search at once. Through the engine the
    // backend's own error is returned, so `PlanError::Aborted` is not
    // observable here.
    let mut engine = ranged_pair();
    engine.backend_mut().lose_device();
    let result = validate(&mut engine, &[layer(1, 0), layer(2, 1)]);
    assert_eq!(result, Err(Error::Backend(BackendError::DeviceLost)));
    assert_eq!(engine.backend().check_count(), 1, "no further candidates");
}

#[test]
fn the_static_report_comes_before_any_backend_check() {
    let mut engine = engine(caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]), &[ARGB]);
    engine.backend_mut().set_check_hook(|_, _| true);
    assert_eq!(
        validate(&mut engine, &[layer(1, 0)]),
        Err(no_plane(0, RejectReasons::FORMAT))
    );
    assert_eq!(engine.backend().check_count(), 0);
}

// ---- (5) search limits ----

#[test]
fn too_small_limits_give_limit_exceeded_and_no_plan() {
    let layers = [layer(1, 0), layer(2, 1)];

    // The frame is legal with the default limits.
    assert!(validate(&mut ranged_pair(), &layers).is_ok());

    for limits in [
        SearchLimits {
            steps: 0,
            backend_checks: 32,
        },
        SearchLimits {
            steps: 1,
            backend_checks: 32,
        },
        SearchLimits {
            steps: 20_000,
            backend_checks: 0,
        },
    ] {
        let mut engine = ranged_pair();
        engine.set_search_limits(limits);
        assert_eq!(
            validate(&mut engine, &layers),
            Err(Error::Plan(PlanError::LimitExceeded)),
            "{limits:?}"
        );
        assert_untouched(&engine);
    }
}

#[test]
fn a_check_budget_smaller_than_the_candidates_is_limit_exceeded_not_rejected() {
    // Two candidates exist and the backend refuses both, but only one check
    // is allowed: the search stopped early, so the answer is LimitExceeded
    // and not BackendRejected.
    let mut engine = ranged_pair();
    engine.set_search_limits(SearchLimits {
        steps: 20_000,
        backend_checks: 1,
    });
    engine.backend_mut().set_check_hook(|_, _| false);
    assert_eq!(
        validate(&mut engine, &[layer(1, 0), layer(2, 1)]),
        Err(Error::Plan(PlanError::LimitExceeded))
    );
    assert_eq!(engine.backend().check_count(), 1);
    assert_untouched(&engine);
}

// ---- (6) Engine maps plan errors unchanged ----

#[test]
fn engine_returns_plan_errors_unchanged_from_validate_and_present() {
    let mut engine = engine(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        &[XRGB, ARGB],
    );
    let cases: Vec<(Vec<Layer>, PlanError)> = vec![
        (
            vec![layer(2, 0)],
            PlanError::NoPlane {
                layer: 0,
                reasons: RejectReasons::FORMAT,
            },
        ),
        (
            vec![layer(1, 0), layer(1, 1)],
            PlanError::NoPlane {
                layer: 1,
                reasons: RejectReasons::IN_USE,
            },
        ),
        (
            vec![layer(9, 0)],
            PlanError::UnknownBuffer {
                layer: 0,
                buffer: BufferId(9),
            },
        ),
        (
            vec![Layer::new(BufferId(1), FULL, Rect::new(0, 0, 0, 0), 0)],
            PlanError::InvalidDestination { layer: 0 },
        ),
    ];
    for (layers, expected) in cases {
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        assert_eq!(engine.validate(&frame).err(), Some(Error::Plan(expected)));
        assert_eq!(engine.present(&frame), Err(Error::Plan(expected)));
    }
    assert_untouched(&engine);
}
