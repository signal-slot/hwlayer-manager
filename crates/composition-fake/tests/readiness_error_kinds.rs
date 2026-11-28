//! Every error kind a readiness token can carry, and what the engine shows
//! for each (docs/sync-fences.md §3.1), on the fake backend. Host tests only.
//!
//! `ReadinessState` has three variants: `Pending` (not an error yet),
//! `Failed` (the client reported it) and `TimedOut` (the readiness timeout
//! expired). Both error kinds give the same refusal and the same dropped
//! frame; the kind is told apart by `Engine::readiness`. The plain timeout
//! scenario is covered elsewhere; here it gets one row.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const PRIMARY: PlaneId = PlaneId(1);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

const T: ReadyToken = ReadyToken(17);
const OTHER: ReadyToken = ReadyToken(23);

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
        id: PRIMARY,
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

/// An engine with buffers A, B and C registered and writable.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B, C] {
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

fn dropped(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission,
    }
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

#[test]
fn pending_is_refused_like_the_errors_but_is_not_one() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(e.readiness(A).unwrap().is_pending());
    assert_eq!(show(&mut e, A), not_ready(A));
    // Unlike the error kinds, a signal recovers it.
    assert_eq!(e.readiness_signalled(T), 1);
    show(&mut e, A).unwrap();
}

#[test]
fn failed_without_waiting_backend_is_a_refusal_naming_the_buffer() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));
    let state = e.readiness(A).unwrap();
    assert_eq!(state, ReadinessState::Failed(T));
    assert!(!state.is_pending());
    assert_eq!(state.token(), T);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().commit_count(), 0);
}

#[test]
fn timed_out_without_waiting_backend_is_the_same_refusal_with_its_own_state() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(5));
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(5);
    let state = e.readiness(A).unwrap();
    assert_eq!(state, ReadinessState::TimedOut(T));
    assert_ne!(state, ReadinessState::Failed(T));
    assert!(!state.is_pending());
    assert_eq!(state.token(), T);
    // The same PresentError as for Failed: the API does not split them.
    assert_eq!(show(&mut e, A), not_ready(A));
    assert!(drain(&mut e).is_empty());
}

#[test]
fn failed_and_timed_out_on_a_waiting_backend_give_the_same_dropped_frame() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));
    let failed_events = drain(&mut e);
    assert_eq!(
        failed_events,
        [dropped(sub), DisplayEvent::Released { buffer: A }]
    );
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);

    // Timed out: the one timeout row.
    let mut e = engine(true);
    e.set_readiness_timeout(Some(5));
    e.finish_write_pending(A, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    e.advance_time(5);
    let timed_events = drain(&mut e);
    assert_eq!(
        timed_events,
        [dropped(sub), DisplayEvent::Released { buffer: A }]
    );
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);

    // Identical in shape; only `readiness` tells the kinds apart.
    assert_eq!(failed_events, timed_events);
}

#[test]
fn each_buffer_keeps_the_kind_of_its_own_token() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(10));
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(5);
    e.finish_write_pending(C, OTHER).unwrap();
    // A fails by report, C then times out.
    assert_eq!(e.readiness_failed(T), Ok(1));
    e.advance_time(15);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::TimedOut(OTHER)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(show(&mut e, C), not_ready(C));
    // A buffer never given a token is unaffected.
    assert_eq!(e.readiness(B), None);
}

#[test]
fn a_failure_of_an_unknown_token_is_not_an_error_and_changes_nothing() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_failed(OTHER), Ok(0));
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(e.backend().failed_tokens().is_empty());
    assert!(drain(&mut e).is_empty());
}

#[test]
fn a_failed_kind_does_not_become_timed_out_later() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(5));
    e.finish_write_pending(A, T).unwrap();
    e.readiness_failed(T).unwrap();
    e.advance_time(1000);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
}

#[test]
fn misuse_of_finish_write_pending_has_its_own_errors() {
    let mut e = engine(false);
    assert_eq!(
        e.finish_write_pending(BufferId(50), T),
        Err(Error::Present(PresentError::UnknownBuffer(BufferId(50))))
    );
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(
        e.finish_write_pending(A, OTHER),
        Err(Error::Present(PresentError::BufferNotWritable(A)))
    );
    // The failed attempt left the first token alone.
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.readiness(BufferId(50)), None);
}

#[test]
fn rewriting_clears_either_error_kind() {
    for timed_out in [false, true] {
        let mut e = engine(false);
        e.set_readiness_timeout(Some(1));
        e.finish_write_pending(A, T).unwrap();
        if timed_out {
            e.advance_time(1);
        } else {
            e.readiness_failed(T).unwrap();
        }
        assert!(e.readiness(A).is_some());
        e.begin_write(A).unwrap();
        e.finish_write(A).unwrap();
        assert_eq!(e.readiness(A), None);
        show(&mut e, A).unwrap();
    }
}
