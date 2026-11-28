//! SoW §3.1 "Core", the last three responsibilities, pinned on the fake
//! backend:
//!
//! * the buffer state machine writable -> submitted -> queued/latched/
//!   scanning -> released, and "a successful submission is not proof that the
//!   requested frame was displayed or that old buffers are reusable";
//! * the distinction between desired, submitted, hardware-latched and safely
//!   released state;
//! * fixed/high-priority layers, and a clear failure when they cannot be
//!   preserved.
//!
//! Existing tests cover nearby ground and are cited where a test overlaps:
//! `lifecycle.rs` (`steady_state_releases_every_rotated_buffer_exactly_once`,
//! `startup_reports_capabilities_then_validates_and_commits_the_first_frame`,
//! `recovery_with_fewer_planes_degrades_instead_of_failing_open`),
//! `event_order.rs` (the random model of every state and event),
//! `pending_busy.rs` and `readiness.rs`.
//!
//! These tests assert the CURRENT behaviour of the host-side engine and the
//! fake backend. They are not hardware results: the fake has no real timing,
//! scanout or driver.
//!
//! Which §3.1 items are pinned here:
//! * state machine: `Writable`, `Ready`, `Submitted`, `Scanning` and the
//!   `Released` event (`s31_buffer_state_machine_*`, `s31_submission_is_not_*`);
//! * desired / submitted / latched / released kept apart
//!   (`s31_desired_submitted_latched_and_released_are_distinct`);
//! * fixed/high-priority layers (`s31_fixed_priority_layer_*`).
//!
//! Which have no observable public API:
//! * "queued" is not a separate `BufferState`: the engine reports `Submitted`
//!   from commit until the latch, and the backend's `pending()` (a fake-only
//!   accessor) is the only view of the queue. A frame behind a pending one
//!   exists only as a `Busy` refusal or a replacement, never as a state.
//! * There is no API to mark a layer fixed or high priority. A caller
//!   expresses priority through `Layer::z_order` and by naming the layer in the
//!   frame; the engine never drops a layer silently, so "preservation" means
//!   the whole frame is planned with every layer, or it is refused.
//! * "Safely released" has no query of its own: it is the `Released` event
//!   together with `buffer_state() == Ready`.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, RejectReasons, Size, SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const SAFETY: BufferId = BufferId(3);
const BASE: PlaneId = PlaneId(31);
const OVER: PlaneId = PlaneId(41);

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

fn caps(planes: &[PlaneCaps], replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(*p).unwrap();
    }
    caps
}

fn two_planes() -> [PlaneCaps; 2] {
    [
        plane(BASE, PlaneKind::Primary, 0, PixelFormat::RGB565),
        plane(OVER, PlaneKind::Overlay, 1, PixelFormat::ARGB8888),
    ]
}

fn info(format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(1280, 720),
        format,
        modifier: Modifier::LINEAR,
    }
}

/// Buffers are registered `Writable`.
fn engine_with(planes: &[PlaneCaps], replace_pending: bool) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(planes, replace_pending)));
    for (id, format) in [
        (A, PixelFormat::RGB565),
        (B, PixelFormat::RGB565),
        (SAFETY, PixelFormat::ARGB8888),
    ] {
        engine.register_buffer(id, info(format)).unwrap();
    }
    engine
}

fn ready_engine_with(planes: &[PlaneCaps], replace_pending: bool) -> Engine<FakeBackend> {
    let mut engine = engine_with(planes, replace_pending);
    for id in [A, B, SAFETY] {
        engine.finish_write(id).unwrap();
    }
    engine
}

fn ready_engine(replace_pending: bool) -> Engine<FakeBackend> {
    ready_engine_with(&two_planes(), replace_pending)
}

fn app(buffer: BufferId) -> Layer {
    Layer::new(buffer, FULL, FULL, 0)
}

fn safety() -> Layer {
    let mut layer = Layer::new(SAFETY, FULL, FULL, 10);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn present(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<SubmissionId, Error> {
    engine.present(&Frame {
        output: OUT,
        layers,
    })
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn in_use(buffer: BufferId) -> Error {
    Error::Present(PresentError::BufferInUse(buffer))
}

/// Writable -> Ready -> Submitted -> Scanning -> Ready (released) -> Writable.
/// Cf. `lifecycle.rs::steady_state_releases_every_rotated_buffer_exactly_once`
/// which does the rotation but not the first and last transitions.
#[test]
fn s31_buffer_state_machine_walks_writable_submitted_scanning_released() {
    let mut engine = engine_with(&two_planes(), true);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Writable));
    engine.finish_write(A).unwrap();
    engine.finish_write(SAFETY).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));

    let first = present(&mut engine, &[app(A), safety()]).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    engine.finish_write(B).unwrap();
    let second = present(&mut engine, &[app(B), safety()]).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(second), released(A)]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    // Only now may the producer draw into the old buffer again.
    engine.begin_write(A).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Writable));
    // A buffer that is being drawn into is not a valid layer source.
    assert_eq!(
        present(&mut engine, &[app(A), safety()]),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
}

/// `Ok(SubmissionId)` from `present` means the backend accepted the frame,
/// nothing more: no `Presented`, nothing on screen, buffer not reusable.
#[test]
fn s31_submission_is_not_proof_of_display() {
    let mut engine = ready_engine(true);
    let id = present(&mut engine, &[app(A), safety()]).unwrap();
    assert_eq!(engine.backend().pending(OUT), Some(id));
    assert_eq!(engine.backend().scanout(OUT), None, "nothing is on screen");
    assert!(drain(&mut engine).is_empty(), "no Presented was reported");
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(engine.begin_write(A), Err(in_use(A)));
}

/// The old buffer stays unusable after the *new* frame was accepted, until the
/// hardware latches the new one and the engine reports `Released`.
/// Cf. `lifecycle.rs::modeset_with_a_pending_frame_keeps_it_pending`.
#[test]
fn s31_submission_is_not_proof_of_release() {
    let mut engine = ready_engine(true);
    let first = present(&mut engine, &[app(A), safety()]).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);

    let second = present(&mut engine, &[app(B), safety()]).unwrap();
    // The successor was accepted, yet the screen still shows A.
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.begin_write(A), Err(in_use(A)));
    assert_eq!(engine.unregister_buffer(A), Err(in_use(A)));
    assert!(
        drain(&mut engine).is_empty(),
        "no Released before the latch"
    );
    assert_eq!(
        engine.backend().scanout(OUT).unwrap()[0],
        PlaneState {
            plane: BASE,
            buffer: A,
            zpos: 0
        }
    );

    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(second), released(A)]);
    engine.begin_write(A).unwrap();
}

/// A frame the backend accepted and that was replaced before it latched is
/// `Dropped`, never `Presented`, and its buffer is freed by event only.
#[test]
fn s31_replaced_submission_releases_its_buffer_only_by_event() {
    let mut engine = ready_engine(true);
    let old = present(&mut engine, &[app(A), safety()]).unwrap();
    let new = present(&mut engine, &[app(B), safety()]).unwrap();
    assert!(new > old);
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT,
        submission: old
    }));
    assert!(events.contains(&released(A)));
    assert!(!events.contains(&presented(old)));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
}

/// With a backend that cannot replace a pending frame, a second frame is
/// refused (`Busy`) and changes no buffer state: a refused frame is not
/// "queued" as far as the public state goes. Cf. `pending_busy.rs`.
#[test]
fn s31_queued_behind_a_pending_frame_is_refused_not_a_state() {
    let mut engine = ready_engine(false);
    let first = present(&mut engine, &[app(A), safety()]).unwrap();
    let commits = engine.backend().commit_count();
    assert_eq!(
        present(&mut engine, &[app(B), safety()]),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(engine.backend().pending(OUT), Some(first));
}

/// Desired, submitted, latched and released are four observable things, and
/// they change at four distinct moments.
#[test]
fn s31_desired_submitted_latched_and_released_are_distinct() {
    let mut engine = ready_engine(true);
    let first = present(&mut engine, &[app(A), safety()]).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);

    // Desired: a frame the caller holds. Validation produces a plan and
    // changes no engine, buffer or backend state.
    let desired_layers = [app(B), safety()];
    let desired = Frame {
        output: OUT,
        layers: &desired_layers,
    };
    let plan = engine.validate(&desired).unwrap();
    assert_eq!(plan.assignments().len(), 2);
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));

    // Submitted: committing makes it pending, with an id, and no more.
    let submitted = engine.commit(&desired, &plan).unwrap();
    assert_eq!(engine.backend().pending(OUT), Some(submitted));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(
        engine.backend().scanout(OUT).unwrap()[0].buffer,
        A,
        "hardware still shows the old frame"
    );
    assert!(drain(&mut engine).is_empty());

    // Latched: the hardware took it.
    engine.backend_mut().vsync();
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.backend().scanout(OUT).unwrap()[0].buffer, B);
    // The engine's own record moves only when it takes the event: hardware
    // latched state and engine-reported state are not the same instant.
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
    let events = drain(&mut engine);
    assert_eq!(events[0], presented(submitted));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Scanning));

    // Released: reported after the latch, only for the superseded buffer.
    assert_eq!(events[1..], [released(A)]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(
        engine.buffer_state(SAFETY),
        Some(BufferState::Scanning),
        "the buffer both frames use is never released"
    );
}

/// A desired frame the engine refuses is never submitted: it neither reaches
/// the backend nor moves any buffer.
#[test]
fn s31_a_refused_desired_frame_is_never_submitted() {
    let mut engine = ready_engine(true);
    let commits = engine.backend().commit_count();
    let unknown = [app(BufferId(99)), safety()];
    assert!(present(&mut engine, &unknown).is_err());
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.backend().pending(OUT), None);
    for id in [A, B, SAFETY] {
        assert_eq!(engine.buffer_state(id), Some(BufferState::Ready));
    }
}

/// The fixed/high-priority layer is requested through `z_order`; with the
/// planes available it is placed on the topmost plane, whatever its position
/// in the frame.
#[test]
fn s31_fixed_priority_layer_is_placed_above_the_application_layer() {
    let mut engine = ready_engine(true);
    let layers = [safety(), app(A)];
    let plan = engine
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap();
    let assigned: Vec<_> = plan
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane))
        .collect();
    assert!(assigned.contains(&(0, OVER)), "{assigned:?}");
    assert!(assigned.contains(&(1, BASE)), "{assigned:?}");
}

/// When the planes can no longer carry the priority layer, validation fails
/// with `PlanError::NoPlane` naming a layer and a reason, and nothing is
/// committed; the layer is not dropped to make the rest fit.
/// Cf. `lifecycle.rs::recovery_with_fewer_planes_degrades_instead_of_failing_open`.
#[test]
fn s31_fixed_priority_layer_failure_names_the_layer_and_reason() {
    // Only an RGB565 plane remains: the ARGB8888 safety layer cannot go on it.
    let only_rgb = [plane(BASE, PlaneKind::Primary, 0, PixelFormat::RGB565)];
    let mut engine = ready_engine_with(&only_rgb, true);
    let layers = [app(A), safety()];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let Err(Error::Plan(PlanError::NoPlane { reasons, .. })) = engine.validate(&frame) else {
        panic!("expected NoPlane");
    };
    assert_ne!(reasons, RejectReasons::NONE);
    assert!(matches!(
        present(&mut engine, &layers),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.buffer_state(SAFETY), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    // The priority layer alone fails the same way: it is not silently
    // replaced by an empty or partial frame.
    assert!(matches!(
        present(&mut engine, &[safety()]),
        Err(Error::Plan(PlanError::NoPlane { layer: 0, .. }))
    ));
    assert_eq!(engine.backend().commit_count(), 0);
}

/// Too few planes for the layers refuses the whole frame even when a subset
/// would fit: the engine does not choose a layer to sacrifice, and what is on
/// screen stays.
#[test]
fn s31_fixed_priority_layer_is_not_sacrificed_when_planes_run_out() {
    let one_argb = [plane(OVER, PlaneKind::Primary, 0, PixelFormat::ARGB8888)];
    let mut engine = ready_engine_with(&one_argb, true);
    let id = present(&mut engine, &[safety()]).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(id)]);
    assert!(matches!(
        present(&mut engine, &[app(A), safety()]),
        Err(Error::Plan(_))
    ));
    assert_eq!(engine.backend().scanout(OUT).unwrap()[0].buffer, SAFETY);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.buffer_state(SAFETY), Some(BufferState::Scanning));
}
