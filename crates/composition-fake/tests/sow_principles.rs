//! Host evidence for the SoW §2 principles and §3.1 responsibilities that the
//! fake backend can show. Each test is named `sow2_<principle>_<case>`.
//!
//! Only cases that no other test in this crate pins are here; the others are
//! listed in docs/sow-architecture-audit.md. Where behaviour falls short of
//! the SoW the test asserts what happens today and says so with a
//! `SoW §2 gap:` comment. Nothing here is a hardware result.

use composition_core::fixed::CapacityError;
use composition_core::limits::{MAX_BUFFERS, MAX_LAYERS, MAX_PLANES};
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, RejectReasons, Size, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const OUT_SIZE: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const TOP: BufferId = BufferId(3);

const LOW: PlaneId = PlaneId(31);
const HIGH: PlaneId = PlaneId(41);

fn plane(id: PlaneId, kind: PlaneKind, zpos: i32, format: PixelFormat) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        outputs: 1,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    caps.formats.push(FormatModifier::linear(format)).unwrap();
    caps
}

/// RGB565 plane under an ARGB8888 plane; the top plane has constant alpha
/// only when `alpha` is set.
fn caps(alpha: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: OUT_SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(LOW, PlaneKind::Primary, 0, PixelFormat::RGB565))
        .unwrap();
    let mut high = plane(HIGH, PlaneKind::Overlay, 1, PixelFormat::ARGB8888);
    high.plane_alpha = alpha;
    caps.planes.push(high).unwrap();
    caps
}

fn info(format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: OUT_SIZE,
        format,
        modifier: Modifier::LINEAR,
    }
}

fn engine_with(caps: Capabilities) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for (buffer, format) in [
        (A, PixelFormat::RGB565),
        (B, PixelFormat::RGB565),
        (TOP, PixelFormat::ARGB8888),
    ] {
        engine.register_buffer(buffer, info(format)).unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn engine() -> Engine<FakeBackend> {
    engine_with(caps(false))
}

fn base(buffer: BufferId) -> Layer {
    Layer::new(buffer, FULL, FULL, 0)
}

fn top() -> Layer {
    let mut layer = Layer::new(TOP, FULL, FULL, 10);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

// ---- Presentation rather than rendering --------------------------------

#[test]
fn sow2_presentation_clipped_layer_scans_out_the_original_buffer() {
    // A layer reaching past the output is clipped by the plan; the plane
    // still shows the registered buffer, not a copy cut to size.
    // (Whole-layer plane assignment is pinned by engine.rs
    // `two_layers_reach_two_planes_and_buffers_rotate_safely` and planner.rs
    // `every_layer_gets_its_own_plane_and_nothing_is_composed_in_software`.)
    let mut engine = engine();
    let layers = [Layer::new(A, FULL, Rect::new(-100, 0, 1280, 720), 0)];
    let clipped = engine.validate(&frame(&layers));
    // Unscaled and axis-aligned: the clip falls on whole source pixels.
    let plan = clipped.unwrap();
    assert_eq!(plan.assignments().len(), 1);
    engine.commit(&frame(&layers), &plan).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(
        engine.backend().scanout(OUT).unwrap(),
        [PlaneState {
            plane: LOW,
            buffer: A,
            zpos: 0
        }]
    );
    // One commit to the backend, no intermediate buffer registered.
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.buffer_state(BufferId(4)), None);
}

// ---- Capability-driven -------------------------------------------------

#[test]
fn sow2_capability_narrowing_turns_an_accepted_attribute_into_a_named_rejection() {
    // The same layer is legal or not depending only on the capabilities.
    // (Per-attribute reasons: planner.rs
    // `alpha_blend_and_transform_each_report_their_own_reason`,
    // `unsupported_format_or_modifier_reports_format`,
    // `scaling_limits_are_exact_per_axis`.)
    let faded = Layer {
        alpha: 0x8000,
        blend: BlendMode::Premultiplied,
        ..top()
    };
    let layers = [base(A), faded];

    let mut with_alpha = engine_with(caps(true));
    let plan = with_alpha.validate(&frame(&layers)).unwrap();
    assert_eq!(plan.assignments().len(), 2);

    let mut without = engine_with(caps(false));
    assert_eq!(
        without.validate(&frame(&layers)),
        Err(Error::Plan(PlanError::NoPlane {
            layer: 1,
            // The low plane fails on format, the top one on alpha.
            reasons: RejectReasons::FORMAT | RejectReasons::ALPHA
        }))
    );

    // Narrowing at run time: the old plan goes stale and the same frame is
    // now refused for the same named reason.
    with_alpha.backend_mut().set_capabilities(caps(false));
    assert_eq!(drain(&mut with_alpha), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(
        with_alpha.commit(&frame(&layers), &plan),
        Err(Error::StalePlan)
    );
    assert_eq!(
        with_alpha.validate(&frame(&layers)),
        Err(Error::Plan(PlanError::NoPlane {
            layer: 1,
            reasons: RejectReasons::FORMAT | RejectReasons::ALPHA
        }))
    );
}

// ---- Correctness first -------------------------------------------------

#[test]
fn sow2_correctness_unplaceable_top_layer_refuses_the_whole_present() {
    // The bottom layer fits, the top one needs constant alpha that no plane
    // has: the frame is refused whole, nothing reaches the backend and no
    // buffer changes state. (Partial-frame refusal and an untouched screen:
    // planner.rs `more_layers_than_planes_is_refused_not_trimmed`,
    // `a_refusal_does_not_disturb_what_is_on_screen`.)
    let mut engine = engine();
    let layers = [
        base(A),
        Layer {
            alpha: 0x8000,
            ..top()
        },
    ];
    let result = engine.present(&frame(&layers));
    assert!(matches!(
        result,
        Err(Error::Plan(PlanError::NoPlane { layer: 1, .. }))
    ));
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.backend().scanout(OUT), None);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(TOP), Some(BufferState::Ready));
    assert!(drain(&mut engine).is_empty());

    // Dropping the top layer by hand is the caller's decision, and works.
    let layers = [base(A)];
    engine.present(&frame(&layers)).unwrap();
}

// ---- Explicit ownership ------------------------------------------------

#[test]
fn sow2_ownership_a_plan_is_not_bound_to_the_engine_that_made_it() {
    // SoW §2 gap: a plan carries a frame fingerprint and a capability
    // generation, not the identity of the engine or backend that made it.
    // With identical capabilities another engine accepts it. Binding to one
    // owner is thus a property of the caller holding a single engine, not
    // something the API enforces.
    let mut one = engine();
    let mut other = engine();
    let layers = [base(A)];
    let plan = one.validate(&frame(&layers)).unwrap();
    other.commit(&frame(&layers), &plan).unwrap();
    assert_eq!(other.backend().commit_count(), 1);
    assert_eq!(one.backend().commit_count(), 0);

    // What is enforced: the plan must match the frame, so a plan of this
    // engine cannot commit another frame either.
    let layers_b = [base(B)];
    assert_eq!(
        one.commit(&frame(&layers_b), &plan),
        Err(Error::PlanMismatch)
    );
}

#[test]
fn sow2_ownership_a_buffer_in_flight_cannot_be_taken_back_or_unregistered() {
    // The engine owns a buffer from submit to release; the client may not
    // write or unregister it meanwhile.
    let mut engine = engine();
    let layers = [base(A)];
    engine.present(&frame(&layers)).unwrap();
    assert_eq!(
        engine.begin_write(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(
        engine.unregister_buffer(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    engine.backend_mut().vsync();
    drain(&mut engine);
    // Scanning is still the display's.
    assert_eq!(
        engine.unregister_buffer(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
}

// ---- Separation of concerns --------------------------------------------

#[test]
fn sow2_separation_validate_has_no_effect_on_buffers_events_or_hardware() {
    let mut engine = engine();
    let layers = [base(A), top()];
    let before = [A, B, TOP].map(|b| engine.buffer_state(b));

    let plan = engine.validate(&frame(&layers)).unwrap();
    engine.validate(&frame(&layers)).unwrap();

    assert_eq!([A, B, TOP].map(|b| engine.buffer_state(b)), before);
    assert!(engine.backend().check_count() >= 1);
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OUT), None);
    assert!(drain(&mut engine).is_empty());
    // A validated buffer is not locked: the client may still draw into it.
    engine.begin_write(A).unwrap();
    engine.finish_write(A).unwrap();
    // And the plan stays usable afterwards.
    engine.commit(&frame(&layers), &plan).unwrap();
}

#[test]
fn sow2_separation_commit_accepts_but_events_report_in_a_later_call() {
    let mut engine = engine();
    let layers = [base(A)];
    let plan = engine.validate(&frame(&layers)).unwrap();
    let submission = engine.commit(&frame(&layers), &plan).unwrap();
    // Commit returned: accepted, nothing latched, nothing reported.
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(engine.backend().pending(OUT), Some(submission));
    assert!(drain(&mut engine).is_empty());
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
}

// ---- Fixed capacity fails clearly --------------------------------------

#[test]
fn sow2_fixed_capacity_overflows_are_errors_never_truncation() {
    // Layers: a distinct error (also planner.rs
    // `layers_beyond_the_core_limit_are_a_distinct_error`).
    let mut engine = engine();
    let layers = [base(A); MAX_LAYERS + 1];
    assert_eq!(
        engine.validate(&frame(&layers)),
        Err(Error::Plan(PlanError::TooManyLayers {
            count: MAX_LAYERS + 1
        }))
    );

    // Planes in the capability set.
    let mut caps = Capabilities::default();
    for id in 0..MAX_PLANES as u32 {
        caps.planes
            .push(plane(
                PlaneId(id),
                PlaneKind::Overlay,
                id as i32,
                PixelFormat::RGB565,
            ))
            .unwrap();
    }
    assert_eq!(caps.planes.push(PlaneCaps::default()), Err(CapacityError));

    // Buffers in the registry.
    let mut engine = Engine::new(FakeBackend::new(Capabilities::default()));
    for id in 0..MAX_BUFFERS as u32 {
        engine
            .register_buffer(BufferId(id), info(PixelFormat::RGB565))
            .unwrap();
    }
    assert_eq!(
        engine.register_buffer(BufferId(MAX_BUFFERS as u32), info(PixelFormat::RGB565)),
        Err(Error::Present(PresentError::BufferTableFull))
    );
}

// ---- Desired / submitted / latched / released --------------------------

#[test]
fn sow2_states_old_buffer_stays_scanning_and_unreleased_until_the_new_latch() {
    // Same ordering as engine.rs
    // `two_layers_reach_two_planes_and_buffers_rotate_safely`, with the
    // events between commit and latch pinned too.
    let mut engine = engine();
    let first = [base(A)];
    engine.present(&frame(&first)).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    engine.backend_mut().vsync();
    drain(&mut engine);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    // Desired: the client now wants B. A frame is only a description, and
    // holding it changes nothing.
    let second = [base(B)];
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    // Submitted: accepted by the hardware, not latched.
    let submission = engine.present(&frame(&second)).unwrap();
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert!(drain(&mut engine).is_empty(), "no release before the latch");
    // Latched: B scans, and only then is A released.
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert_eq!(engine.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
}
