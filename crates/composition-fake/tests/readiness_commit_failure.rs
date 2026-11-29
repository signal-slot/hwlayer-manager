//! A failed commit while buffers carry readiness tokens (SoW §7 commit
//! failure with docs/sync-fences.md §3.1), on the fake backend.
//!
//! Host tests only; nothing here is a hardware or vkms result.

use composition_core::{
    BackendError, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const PRIMARY: PlaneId = PlaneId(1);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

const T: ReadyToken = ReadyToken(17);
const U: ReadyToken = ReadyToken(18);
const PLATFORM: Error = Error::Backend(BackendError::Platform(-5));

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

/// A waiting backend with buffers A, B and C registered and writable.
fn engine() -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(true);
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

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

/// B finished without a token and on screen.
fn with_b_on_screen(engine: &mut Engine<FakeBackend>) {
    engine.finish_write(B).unwrap();
    let shown = show(engine, B).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(engine), [presented(shown)]);
}

#[test]
fn signalled_buffer_is_presented_on_retry_without_a_new_signal() {
    let mut e = engine();
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(A), None);

    e.backend_mut().fail_next_commits(1);
    assert_eq!(show(&mut e, A), Err(PLATFORM));
    // Nothing was submitted: no event, buffer idle, readiness still clear.
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.readiness(A), None);

    let id = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(id)]);
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
    assert!(e.backend().failed_tokens().is_empty());
}

#[test]
fn commit_failure_leaves_another_pending_buffer_unchanged() {
    let mut e = engine();
    e.finish_write_pending(A, T).unwrap();
    e.readiness_signalled(T);
    e.finish_write_pending(C, U).unwrap();

    e.backend_mut().fail_next_commits(1);
    assert_eq!(show(&mut e, A), Err(PLATFORM));
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(U)));
    assert_eq!(e.buffer_state(C), Some(BufferState::Ready));
    assert!(drain(&mut e).is_empty());
    assert!(e.backend().failed_tokens().is_empty());

    // C still waits on its own token; T's signal does not touch it.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(U)));
    assert_eq!(e.readiness_signalled(U), 1);
    assert_eq!(e.readiness(C), None);
    let id = show(&mut e, C).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(id)]);
}

#[test]
fn readiness_failed_after_a_failed_commit_releases_nothing() {
    let mut e = engine();
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();

    e.backend_mut().fail_next_commits(1);
    assert_eq!(show(&mut e, A), Err(PLATFORM));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));

    // The failed frame was never a submission: no drop, no release.
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.readiness_failed(T), Ok(0));
    assert!(drain(&mut e).is_empty());

    // The old frame is untouched; a retry is refused until A is rewritten.
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
    assert_eq!(show(&mut e, A), not_ready(A));

    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    let next = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [presented(next), DisplayEvent::Released { buffer: B }]
    );
}

#[test]
fn readiness_timeout_after_a_failed_commit_is_observable_once() {
    let mut e = engine();
    e.set_readiness_timeout(Some(100));
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();

    e.backend_mut().fail_next_commits(1);
    assert_eq!(show(&mut e, A), Err(PLATFORM));
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    e.advance_time(1100);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    // Never submitted: no Dropped and no Released, only the state.
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));

    // Later time and a late failure report change nothing.
    e.advance_time(9000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness_failed(T), Ok(0));
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert!(drain(&mut e).is_empty());
}
