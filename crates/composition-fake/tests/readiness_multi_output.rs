//! Readiness tokens (docs/sync-fences.md §3.1) across several outputs of
//! one fake backend. Host tests only; nothing here is a hardware claim.
//!
//! The fake supports several outputs, so these use one engine with two
//! outputs, each with its own primary plane. A pending token on one
//! output's buffer must hold back only that output.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1); // shown on output 0
const B: BufferId = BufferId(2); // shown on output 1
const T: ReadyToken = ReadyToken(5);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    for (i, id) in [OUT0, OUT1].into_iter().enumerate() {
        caps.outputs
            .push(OutputCaps {
                id,
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(1 + i as u32),
            kind: PlaneKind::Primary,
            outputs: 1 << i,
            zpos: Zpos::Fixed(0),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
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

fn show(
    engine: &mut Engine<FakeBackend>,
    output: OutputId,
    buffer: BufferId,
) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output,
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

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

#[test]
fn pending_readiness_on_one_output_does_not_hold_back_the_other() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write(B).unwrap();

    // Output 0 is refused; output 1 presents.
    assert_eq!(
        show(&mut e, OUT0, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert_eq!(e.backend().commit_count(), 0);
    let sub = show(&mut e, OUT1, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT1, sub)]);
    assert!(e.backend().scanout(OUT0).is_none());
    assert_eq!(e.backend().scanout(OUT1).unwrap()[0].buffer, B);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.readiness(B), None);

    // Signalling releases output 0.
    assert_eq!(e.readiness_signalled(T), 1);
    let sub = show(&mut e, OUT0, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT0, sub)]);
    assert_eq!(e.backend().scanout(OUT0).unwrap()[0].buffer, A);
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn waiting_backend_holds_only_the_output_whose_buffer_is_pending() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write(B).unwrap();

    let held = show(&mut e, OUT0, A).unwrap();
    let free = show(&mut e, OUT1, B).unwrap();
    assert_eq!(e.backend().waiting_tokens(OUT0), [T]);
    assert!(e.backend().waiting_tokens(OUT1).is_empty());

    // One vsync latches output 1 only.
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT1, free)]);
    assert!(e.backend().scanout(OUT0).is_none());
    assert!(e.backend().pending(OUT0).is_some());

    // Signalling releases the held output.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT0, held)]);
    assert_eq!(e.backend().scanout(OUT0).unwrap()[0].buffer, A);
    assert_eq!(e.backend().scanout(OUT1).unwrap()[0].buffer, B);
    assert_eq!(e.readiness(A), None);
}

#[test]
fn engine_signal_releases_the_held_output_and_leaves_the_other_alone() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write(B).unwrap();
    let held = show(&mut e, OUT0, A).unwrap();
    let free = show(&mut e, OUT1, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT1, free)]);

    assert_eq!(e.readiness_signalled(T), 1);
    assert!(e.backend().waiting_tokens(OUT0).is_empty());
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT0, held)]);
}

#[test]
fn failure_drops_only_the_held_output_submission() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write(B).unwrap();
    let held = show(&mut e, OUT0, A).unwrap();
    let free = show(&mut e, OUT1, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT1, free)]);

    assert_eq!(e.readiness_failed(T), Ok(1));
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT0,
        submission: held
    }));
    assert!(!events.iter().any(|ev| matches!(
        ev,
        DisplayEvent::Dropped { output, .. } if *output == OUT1
    )));
    // Output 1 is untouched.
    assert_eq!(e.backend().scanout(OUT1).unwrap()[0].buffer, B);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
}
