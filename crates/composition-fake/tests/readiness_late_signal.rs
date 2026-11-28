//! Late, repeated and unknown readiness signals on the fake backend
//! (docs/sync-fences.md §3.1): "a signal that arrives after the failure or
//! timeout changes nothing", and a signal that names no pending buffer finds
//! nothing. Host tests only; nothing here is a hardware or vkms claim.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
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
const UNKNOWN: ReadyToken = ReadyToken(999);

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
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
fn engine(waits: bool, replace_pending: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(replace_pending));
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

#[test]
fn late_signal_after_failure_changes_nothing() {
    for waits in [false, true] {
        let mut e = engine(waits, false);
        e.finish_write_pending(A, T).unwrap();
        assert_eq!(e.readiness_failed(T), Ok(1));
        let commits = e.backend().commit_count();
        assert!(drain(&mut e).is_empty());

        assert_eq!(e.readiness_signalled(T), 0);
        e.backend_mut().signal_token(T);
        e.backend_mut().vsync();
        assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
        assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
        assert_eq!(show(&mut e, A), not_ready(A));
        assert_eq!(e.backend().commit_count(), commits);
        assert!(drain(&mut e).is_empty());
    }
}

#[test]
fn late_signal_after_failure_of_a_submitted_frame_adds_no_event() {
    let mut e = engine(true, false);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(
        drain(&mut e),
        [dropped(waiting), DisplayEvent::Released { buffer: A }]
    );

    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.backend().scanout(OUT), None);
    assert_eq!(show(&mut e, A), not_ready(A));
}

#[test]
fn late_signal_after_timeout_changes_nothing() {
    for waits in [false, true] {
        let mut e = engine(waits, false);
        e.set_readiness_timeout(Some(10));
        e.finish_write_pending(A, T).unwrap();
        e.advance_time(10);
        assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
        assert!(drain(&mut e).is_empty());
        let commits = e.backend().commit_count();

        assert_eq!(e.readiness_signalled(T), 0);
        e.backend_mut().signal_token(T);
        e.backend_mut().vsync();
        e.advance_time(1000);
        assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
        assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
        assert_eq!(show(&mut e, A), not_ready(A));
        assert_eq!(e.backend().commit_count(), commits);
        assert!(drain(&mut e).is_empty());
    }
}

#[test]
fn signal_of_a_token_no_buffer_uses_changes_nothing() {
    let mut e = engine(false, false);
    // Nothing pending at all.
    assert_eq!(e.readiness_signalled(UNKNOWN), 0);

    e.finish_write_pending(A, T).unwrap();
    e.finish_write(B).unwrap();
    assert_eq!(e.readiness_signalled(UNKNOWN), 0);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.readiness(B), None);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(show(&mut e, A), not_ready(A));
    // A plainly ready buffer is still allowed.
    let b = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(b)]);
}

#[test]
fn signal_of_an_unknown_token_does_not_release_a_waiting_backend() {
    let mut e = engine(true, false);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();

    assert_eq!(e.readiness_signalled(UNKNOWN), 0);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));

    // The real token still works afterwards.
    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(waiting)]);
}

#[test]
fn signal_of_an_old_token_after_a_rewrite_changes_nothing() {
    let mut e = engine(false, false);
    e.finish_write_pending(A, T).unwrap();
    e.begin_write(A).unwrap();
    assert_eq!(e.readiness(A), None);
    e.finish_write_pending(A, U).unwrap();

    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(U)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert!(drain(&mut e).is_empty());

    // The new token still gates it, then allows it.
    assert_eq!(e.readiness_signalled(U), 1);
    let first = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
}

#[test]
fn signal_of_an_old_token_after_a_rewrite_leaves_a_waiting_submission_alone() {
    let mut e = engine(true, false);
    e.finish_write_pending(A, T).unwrap();
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, U).unwrap();
    let waiting = show(&mut e, A).unwrap();

    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(U)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));

    // A late failure of the old token does not drop the new submission.
    assert_eq!(e.readiness_failed(T), Ok(0));
    assert!(drain(&mut e).is_empty());

    assert_eq!(e.readiness_signalled(U), 1);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(waiting)]);
}

#[test]
fn the_same_token_signalled_twice_changes_nothing_the_second_time() {
    let mut e = engine(false, false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_signalled(T), 1);
    let first = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);

    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
    assert!(drain(&mut e).is_empty());
    // Still allowed, as before the second signal.
    e.finish_write(B).unwrap();
    show(&mut e, B).unwrap();
    assert_eq!(e.readiness_signalled(T), 0);
}

#[test]
fn the_same_token_signalled_twice_on_a_waiting_backend_adds_no_event() {
    let mut e = engine(true, false);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(waiting)]);
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
}
