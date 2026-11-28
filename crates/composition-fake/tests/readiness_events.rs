//! Event order with pending readiness on the fake backend (SoW §7,
//! docs/sync-fences.md §3.1).
//!
//! "Submitted" is a frame the engine accepted (`present` returned its
//! `SubmissionId`); "latched" is `DisplayEvent::Presented`; "released" is
//! `DisplayEvent::Released`. Host tests only: nothing here is a statement
//! about hardware.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const T: ReadyToken = ReadyToken(5);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine
}

fn show(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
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

fn dropped(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission,
    }
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

fn has_presented(events: &[DisplayEvent]) -> bool {
    events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Presented { .. }))
}

#[test]
fn pending_buffer_emits_no_submitted_event_on_a_refusing_backend() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    // No submission id exists, so no frame was submitted.
    assert_eq!(show(&mut e, A), not_ready(A));
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
}

#[test]
fn signalled_then_submitted_latched_released_in_order() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert!(show(&mut e, A).is_err());
    assert!(drain(&mut e).is_empty());

    assert_eq!(e.readiness_signalled(T), 1);
    // Submitted: the frame is accepted, and nothing is latched yet.
    let first = show(&mut e, A).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(drain(&mut e).is_empty());
    // Latched.
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    // Released once a later frame replaces it on screen.
    e.finish_write(B).unwrap();
    let second = show(&mut e, B).unwrap();
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [presented(second), DisplayEvent::Released { buffer: A }]
    );
}

#[test]
fn waiting_backend_submits_pending_but_latches_only_after_signal() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    // Submitted while pending: the backend waits, so this is allowed...
    let first = show(&mut e, A).unwrap();
    // ...but nothing is latched however many vblanks pass.
    e.backend_mut().vsync();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);

    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    assert_eq!(e.readiness(A), None);

    e.finish_write(B).unwrap();
    let second = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [presented(second), DisplayEvent::Released { buffer: A }]
    );
}

#[test]
fn failed_token_drops_the_held_submission_and_never_latches_it() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let held = show(&mut e, A).unwrap();
    assert!(drain(&mut e).is_empty());

    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(
        drain(&mut e),
        [dropped(held), DisplayEvent::Released { buffer: A }]
    );
    // A late signal and vblanks change nothing and never latch the buffer.
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(!has_presented(&drain(&mut e)));
    // The failed buffer is refused until written again.
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.backend().failed_tokens(), [T]);
}

#[test]
fn timed_out_token_drops_the_held_submission_and_never_latches_it() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    e.advance_time(0);
    e.finish_write_pending(A, T).unwrap();
    let held = show(&mut e, A).unwrap();
    e.advance_time(99);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    e.advance_time(100);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(
        drain(&mut e),
        [dropped(held), DisplayEvent::Released { buffer: A }]
    );
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(!has_presented(&drain(&mut e)));
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(show(&mut e, A), not_ready(A));
}

#[test]
fn failed_token_on_a_refusing_backend_is_a_refusal_without_events() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert!(drain(&mut e).is_empty());
    assert_eq!(show(&mut e, A), not_ready(A));
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    // Writing it again clears the failure; plain readiness works.
    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    let sub = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
}
