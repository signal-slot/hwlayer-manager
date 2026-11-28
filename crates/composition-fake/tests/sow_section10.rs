//! SoW §10 bullet 1, unit tests on the fake backend: planner conflicts,
//! scaling limits, format mismatch, z-order, missing resources and event
//! order.
//!
//! These are host tests of the fake backend (`composition-fake`) driven
//! through the public API of `composition-core`. They claim no hardware
//! result. Each test pins what the code does today and names, in a comment,
//! the older test it complements; the older tests hold the broader matrices.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat,
    PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, ResourceGroup, ScaleLimits,
    Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const RGB565: PixelFormat = PixelFormat::RGB565;
/// A scale factor of 1 in 16.16 fixed point.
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

fn scaler(plane: PlaneCaps, up: u32, down: u32) -> PlaneCaps {
    PlaneCaps {
        scaling: Some(ScaleLimits {
            max_upscale: up,
            max_downscale: down,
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
    for p in planes {
        caps.planes.push(*p).unwrap();
    }
    for g in groups {
        caps.resource_groups.push(*g).unwrap();
    }
    caps
}

/// Buffer `i + 1` is a ready full-screen linear buffer of `formats[i]`.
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

fn window(buffer: u32, width: u32, height: u32, z_order: i32) -> Layer {
    Layer::new(
        BufferId(buffer),
        FULL,
        Rect::new(0, 0, width, height),
        z_order,
    )
}

/// (layer index, plane id, zpos) per assignment, or the planner's error.
fn validate(
    engine: &mut Engine<FakeBackend>,
    layers: &[Layer],
) -> Result<Vec<(usize, u32, i32)>, Error> {
    engine
        .validate(&Frame {
            output: OUT,
            layers,
        })
        .map(|plan| {
            plan.assignments()
                .iter()
                .map(|a| (a.layer, a.plane.0, a.zpos))
                .collect()
        })
}

fn no_plane(layer: usize, reasons: RejectReasons) -> Error {
    Error::Plan(PlanError::NoPlane { layer, reasons })
}

// ---- planner conflicts ----------------------------------------------------

/// Complements `planner.rs::more_layers_than_planes_is_refused_not_trimmed`
/// and `a_shared_scaler_serves_one_scaled_layer_at_a_time`: here the conflict
/// is two layers for one plane, and a refused `present` leaves no commit.
#[test]
fn sow10_planner_conflict_two_layers_one_plane_names_the_second() {
    let mut engine = engine(caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]), &[XRGB; 2]);
    let layers = [layer(1, 0), layer(2, 1)];
    assert_eq!(
        validate(&mut engine, &layers),
        Err(no_plane(1, RejectReasons::IN_USE))
    );
    let result = engine.present(&Frame {
        output: OUT,
        layers: &layers,
    });
    assert_eq!(result, Err(no_plane(1, RejectReasons::IN_USE)));
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OUT), None);
}

/// Complements `planner.rs::a_shared_scaler_with_two_units_allows_two_but_not_three`:
/// a shared resource group, capacity 1, is a conflict between two scaled
/// layers that each fit a plane on their own.
#[test]
fn sow10_planner_conflict_shared_resource_group_reports_resource() {
    let group = ResourceGroup {
        consumers: LayerTraits::SCALED,
        planes: 0b11,
        capacity: 1,
    };
    let two = [
        scaler(plane(10, Zpos::Fixed(0), &[XRGB]), 2 * ONE, 2 * ONE),
        scaler(plane(11, Zpos::Fixed(1), &[XRGB]), 2 * ONE, 2 * ONE),
    ];
    let mut engine = engine(caps(&two, &[group]), &[XRGB; 2]);
    assert!(validate(&mut engine, &[window(1, 640, 360, 0), layer(2, 1)]).is_ok());
    match validate(
        &mut engine,
        &[window(1, 640, 360, 0), window(2, 640, 360, 1)],
    ) {
        Err(Error::Plan(PlanError::NoPlane { layer: 1, reasons })) => {
            assert!(reasons.contains(RejectReasons::RESOURCE), "{reasons:?}");
        }
        other => panic!("unexpected {other:?}"),
    }
}

// ---- scaling limits -------------------------------------------------------

/// Complements `planner.rs::scaling_limits_are_exact_per_axis`: only the
/// reason and the exact edge, for downscale and upscale separately.
#[test]
fn sow10_scaling_limit_one_step_past_the_limit_reports_scaling() {
    let plane = scaler(plane(10, Zpos::Fixed(0), &[XRGB]), 2 * ONE, ONE);
    let mut engine = engine(caps(&[plane], &[]), &[XRGB]);
    let scaled = |sw, sh, dw, dh| {
        [Layer::new(
            BufferId(1),
            Rect::new(0, 0, sw, sh),
            Rect::new(0, 0, dw, dh),
            0,
        )]
    };
    // Upscale limit is 2x, downscale limit is 1x (none).
    assert_eq!(
        validate(&mut engine, &scaled(640, 360, 1280, 720)),
        Ok(vec![(0, 10, 0)])
    );
    assert_eq!(
        validate(&mut engine, &scaled(639, 360, 1280, 720)),
        Err(no_plane(0, RejectReasons::SCALING))
    );
    assert_eq!(
        validate(&mut engine, &scaled(1280, 720, 1279, 720)),
        Err(no_plane(0, RejectReasons::SCALING))
    );
}

/// Complements `planner.rs::a_plane_without_scaler_refuses_any_scaling`.
#[test]
fn sow10_scaling_limit_plane_without_scaler_refuses_one_pixel_of_scaling() {
    let mut engine = engine(caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]), &[XRGB]);
    assert_eq!(
        validate(&mut engine, &[window(1, 1280, 719, 0)]),
        Err(no_plane(0, RejectReasons::SCALING))
    );
    assert_eq!(validate(&mut engine, &[layer(1, 0)]), Ok(vec![(0, 10, 0)]));
}

// ---- format mismatch ------------------------------------------------------

/// Complements `planner.rs::unsupported_format_or_modifier_reports_format`.
#[test]
fn sow10_format_mismatch_reports_format_and_nothing_is_committed() {
    let mut engine = engine(
        caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]),
        &[RGB565, XRGB],
    );
    assert_eq!(
        validate(&mut engine, &[layer(1, 0)]),
        Err(no_plane(0, RejectReasons::FORMAT))
    );
    let result = engine.present(&Frame {
        output: OUT,
        layers: &[layer(1, 0)],
    });
    assert_eq!(result, Err(no_plane(0, RejectReasons::FORMAT)));
    assert_eq!(engine.backend().commit_count(), 0);
    // The buffer stays ready: a refused frame does not consume it.
    assert_eq!(engine.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(validate(&mut engine, &[layer(2, 0)]), Ok(vec![(0, 10, 0)]));
}

/// Complements `planner.rs::the_plane_accepting_the_modifier_is_chosen`: the
/// modifier is part of the match, not only the fourcc.
#[test]
fn sow10_format_mismatch_modifier_alone_is_a_format_mismatch() {
    let mut engine = engine(caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]), &[XRGB]);
    engine
        .register_buffer(
            BufferId(9),
            BufferInfo {
                size: SCREEN,
                format: XRGB,
                modifier: Modifier(0x0100_0000_0000_0001),
            },
        )
        .unwrap();
    engine.finish_write(BufferId(9)).unwrap();
    assert_eq!(
        validate(&mut engine, &[layer(9, 0)]),
        Err(no_plane(0, RejectReasons::FORMAT))
    );
}

// ---- z-order --------------------------------------------------------------

/// Complements `planner.rs::fixed_zpos_planes_decide_stacking_whatever_the_frame_order`.
#[test]
fn sow10_zorder_layer_order_maps_to_plane_zpos_order() {
    let mut engine = engine(
        caps(
            &[
                plane(10, Zpos::Fixed(5), &[XRGB]),
                plane(11, Zpos::Fixed(2), &[XRGB]),
            ],
            &[],
        ),
        &[XRGB; 2],
    );
    // The lower z_order lands on the lower plane zpos, whatever the frame order.
    assert_eq!(
        validate(&mut engine, &[layer(1, 1), layer(2, 9)]),
        Ok(vec![(0, 11, 2), (1, 10, 5)])
    );
    assert_eq!(
        validate(&mut engine, &[layer(1, 9), layer(2, 1)]),
        Ok(vec![(1, 11, 2), (0, 10, 5)])
    );
}

/// Complements `planner.rs::z_order_a_fixed_plane_cannot_honour_is_reported`
/// and `a_zpos_range_too_small_for_the_stack_is_a_z_order_error`.
#[test]
fn sow10_zorder_unreachable_stacking_reports_z_order() {
    let range = Zpos::Range { min: 0, max: 1 };
    let planes = [
        plane(10, range, &[XRGB]),
        plane(11, range, &[XRGB]),
        plane(12, range, &[XRGB]),
    ];
    let mut engine = engine(caps(&planes, &[]), &[XRGB; 3]);
    assert_eq!(
        validate(&mut engine, &[layer(1, 0), layer(2, 1), layer(3, 2)]),
        Err(no_plane(2, RejectReasons::IN_USE | RejectReasons::Z_ORDER))
    );
}

// ---- missing resources ----------------------------------------------------

/// Complements `planner.rs::missing_resources_report_the_exact_variant`.
#[test]
fn sow10_missing_resource_unknown_output_and_buffer_have_own_variants() {
    let mut engine = engine(caps(&[plane(10, Zpos::Fixed(0), &[XRGB])], &[]), &[XRGB]);
    assert_eq!(
        engine.validate(&Frame {
            output: OutputId(3),
            layers: &[],
        }),
        Err(Error::Plan(PlanError::UnknownOutput(OutputId(3))))
    );
    assert_eq!(
        validate(&mut engine, &[layer(42, 0)]),
        Err(Error::Plan(PlanError::UnknownBuffer {
            layer: 0,
            buffer: BufferId(42)
        }))
    );
    assert_eq!(engine.backend().commit_count(), 0);
}

/// Complements `planner.rs::an_empty_frame_is_valid_even_without_planes`: a
/// plane-less capability set (as when a lease holds no plane) refuses any
/// layer with `IN_USE`.
#[test]
fn sow10_missing_resource_no_planes_refuses_every_layer() {
    let mut engine = engine(caps(&[], &[]), &[XRGB]);
    assert_eq!(
        validate(&mut engine, &[layer(1, 0)]),
        Err(no_plane(0, RejectReasons::IN_USE))
    );
    assert_eq!(validate(&mut engine, &[]), Ok(vec![]));
}

// ---- event order ----------------------------------------------------------

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<Result<DisplayEvent, Error>> {
    let mut events = Vec::new();
    loop {
        match engine.poll_event() {
            Ok(None) => return events,
            Ok(Some(event)) => events.push(Ok(event)),
            Err(error) => events.push(Err(error)),
        }
    }
}

fn two_plane_engine() -> Engine<FakeBackend> {
    let mut c = caps(
        &[
            plane(10, Zpos::Fixed(0), &[XRGB]),
            plane(11, Zpos::Fixed(1), &[XRGB]),
        ],
        &[],
    );
    c.replace_pending = true;
    engine(c, &[XRGB; 3])
}

fn show(engine: &mut Engine<FakeBackend>, buffer: u32) -> SubmissionId {
    engine
        .present(&Frame {
            output: OUT,
            layers: &[layer(buffer, 0)],
        })
        .unwrap()
}

/// Complements `event_order.rs::duplicate_latch_in_commit_does_not_fail_the_accepted_frame`
/// and the randomised `random_event_order_keeps_the_invariants`: the plain
/// sequence, Presented first, the previous buffer's Released with the next
/// latch.
#[test]
fn sow10_event_order_presented_precedes_release_of_the_previous_buffer() {
    let mut engine = two_plane_engine();
    let first = show(&mut engine, 1);
    assert_eq!(drain(&mut engine), []);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [Ok(DisplayEvent::Presented {
            output: OUT,
            submission: first
        })]
    );
    assert_eq!(
        engine.buffer_state(BufferId(1)),
        Some(BufferState::Scanning)
    );
    let second = show(&mut engine, 2);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [
            Ok(DisplayEvent::Presented {
                output: OUT,
                submission: second
            }),
            Ok(DisplayEvent::Released {
                buffer: BufferId(1)
            }),
        ]
    );
}

/// Complements `event_order.rs::latch_of_a_replaced_submission_is_not_the_new_one`:
/// a frame replaced while pending is Dropped, never Presented, and its buffer
/// is released.
#[test]
fn sow10_event_order_replaced_pending_frame_is_dropped_not_presented() {
    let mut engine = two_plane_engine();
    let old = show(&mut engine, 1);
    let new = show(&mut engine, 2);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [
            Ok(DisplayEvent::Dropped {
                output: OUT,
                submission: old
            }),
            Ok(DisplayEvent::Released {
                buffer: BufferId(1)
            }),
            Ok(DisplayEvent::Presented {
                output: OUT,
                submission: new
            }),
        ]
    );
}

/// Complements `event_order.rs::events_after_device_lost_are_errors_and_change_nothing`:
/// on loss, Dropped for the pending frame, then Released, then DeviceLost.
#[test]
fn sow10_event_order_device_lost_follows_drop_and_release() {
    let mut engine = two_plane_engine();
    let id = show(&mut engine, 1);
    engine.backend_mut().lose_device();
    assert_eq!(
        drain(&mut engine),
        [
            Ok(DisplayEvent::Dropped {
                output: OUT,
                submission: id
            }),
            Ok(DisplayEvent::Released {
                buffer: BufferId(1)
            }),
            Ok(DisplayEvent::DeviceLost),
        ]
    );
    assert_eq!(engine.buffer_state(BufferId(1)), Some(BufferState::Ready));
}
