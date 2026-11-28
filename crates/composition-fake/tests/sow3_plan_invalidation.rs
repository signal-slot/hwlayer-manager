//! SoW §3.3: "Plan must bind resource assignment to the validated output
//! configuration and be invalidated when backend resources or capabilities
//! change." Host test on the fake backend; not a hardware result.
//!
//! Already pinned elsewhere (not repeated here):
//! - `engine.rs`: a plan is `PlanMismatch` for other layers and `StalePlan`
//!   after a polled capability change; `Engine::probe` stales plans.
//! - `lifecycle.rs`: a refresh-rate modeset stales an old plan; device loss
//!   between validate and commit fails the commit with `DeviceLost`.
//! - `event_order.rs`: a capability change queued but not yet polled stales
//!   the plan in `commit`.
//! - `trace.rs`: the `StalePlan` commit appears in the trace.
//!
//! Angles added here: loss then recovery, a removed format and a removed
//! plane after polling, an output that is not the validated one, changed
//! layer geometry, a buffer unregistered after validation, and that
//! re-validation after each change gives a plan that commits.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const OTHER: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const APP: BufferId = BufferId(1);
const SAFETY: BufferId = BufferId(2);

fn plane(id: u32, kind: PlaneKind, zpos: i32, format: PixelFormat) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    caps.formats.push(FormatModifier::linear(format)).unwrap();
    caps
}

fn caps(overlay_format: Option<PixelFormat>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(31, PlaneKind::Primary, 0, PixelFormat::RGB565))
        .unwrap();
    if let Some(format) = overlay_format {
        caps.planes
            .push(plane(41, PlaneKind::Overlay, 1, format))
            .unwrap();
    }
    caps
}

fn info(format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(1280, 720),
        format,
        modifier: Modifier::LINEAR,
    }
}

fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(Some(PixelFormat::ARGB8888))));
    for (buffer, format) in [(APP, PixelFormat::RGB565), (SAFETY, PixelFormat::ARGB8888)] {
        engine.register_buffer(buffer, info(format)).unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layers() -> [Layer; 2] {
    let mut safety = Layer::new(SAFETY, FULL, FULL, 10);
    safety.blend = BlendMode::Premultiplied;
    [Layer::new(APP, FULL, FULL, 0), safety]
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

#[test]
fn plan_from_before_a_device_loss_and_recovery_is_stale() {
    let mut engine = engine();
    let layers = layers();
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();

    engine.backend_mut().lose_device();
    assert_eq!(drain(&mut engine), [DisplayEvent::DeviceLost]);
    // Recovery with identical capabilities does not revive the plan.
    engine
        .backend_mut()
        .restore(caps(Some(PixelFormat::ARGB8888)));
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    let commits = engine.backend().commit_count();
    assert_eq!(engine.commit(&frame, &plan), Err(Error::StalePlan));
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.buffer_state(APP), Some(BufferState::Ready));

    let fresh = engine.validate(&frame).unwrap();
    engine.commit(&frame, &fresh).unwrap();
}

#[test]
fn plan_is_stale_after_a_plane_or_a_format_disappears_and_revalidation_decides() {
    let mut engine = engine();
    let layers = layers();
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    assert_eq!(plan.assignments().len(), 2);

    // The overlay stays but no longer takes ARGB8888.
    engine
        .backend_mut()
        .set_capabilities(caps(Some(PixelFormat::RGB565)));
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(engine.commit(&frame, &plan), Err(Error::StalePlan));
    assert!(
        engine.validate(&frame).is_err(),
        "no plane takes the safety layer's format any more"
    );
    assert_eq!(engine.backend().commit_count(), 0);

    // The overlay is gone altogether; the application layer alone fits.
    engine.backend_mut().set_capabilities(caps(None));
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    assert!(engine.validate(&frame).is_err());
    let app_only = [layers[0]];
    let frame = Frame {
        output: OUT,
        layers: &app_only,
    };
    let fresh = engine.validate(&frame).unwrap();
    assert_eq!(fresh.assignments().len(), 1);
    engine.commit(&frame, &fresh).unwrap();
}

#[test]
fn plan_is_bound_to_the_validated_output_and_layer_geometry() {
    let mut engine = engine();
    let layers = layers();
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();

    // Another output, same layers.
    let other = Frame {
        output: OTHER,
        layers: &layers,
    };
    assert_eq!(engine.commit(&other, &plan), Err(Error::PlanMismatch));

    // Same buffers, one destination rectangle moved.
    let mut moved = layers;
    moved[0].destination = Rect::new(10, 0, 1270, 720);
    let moved_frame = Frame {
        output: OUT,
        layers: &moved,
    };
    assert_eq!(engine.commit(&moved_frame, &plan), Err(Error::PlanMismatch));

    // Same layers, one dropped.
    let fewer = Frame {
        output: OUT,
        layers: &layers[..1],
    };
    assert_eq!(engine.commit(&fewer, &plan), Err(Error::PlanMismatch));

    // None of the refusals touched the backend or the buffers.
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.buffer_state(APP), Some(BufferState::Ready));
    // The plan itself is still good for the frame it was made from.
    engine.commit(&frame, &plan).unwrap();
}

#[test]
fn plan_whose_buffer_was_unregistered_does_not_commit() {
    let mut engine = engine();
    let layers = layers();
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    engine.unregister_buffer(APP).unwrap();
    // A buffer change does not bump the plan generation, so the plan is
    // not StalePlan; the commit must still fail cleanly on the unknown buffer.
    let result = engine.commit(&frame, &plan);
    assert!(result.is_err(), "committed a frame with a removed buffer");
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.buffer_state(APP), None);
    assert_eq!(engine.buffer_state(SAFETY), Some(BufferState::Ready));

    // Re-validation fails while the buffer is missing; once it is
    // registered again a fresh plan commits.
    assert!(engine.validate(&frame).is_err());
    engine
        .register_buffer(APP, info(PixelFormat::RGB565))
        .unwrap();
    engine.finish_write(APP).unwrap();
    let fresh = engine.validate(&frame).unwrap();
    engine.commit(&frame, &fresh).unwrap();
}
