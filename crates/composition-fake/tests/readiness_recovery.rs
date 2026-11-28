//! Readiness tokens (docs/sync-fences.md §3.1) through device loss, recovery
//! and capability changes on the fake backend.
//!
//! Host tests only (no vkms, no hardware). The fake has no modeset; a modeset
//! is `set_capabilities` and a recovery is `lose_device` + `restore`, as in
//! `rk3588_scenarios.rs`.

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

const T: ReadyToken = ReadyToken(17);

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

/// An engine with buffers A and B registered.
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

/// `buffer` finished without a token and on screen.
fn on_screen(engine: &mut Engine<FakeBackend>, buffer: BufferId) {
    engine.finish_write(buffer).unwrap();
    let shown = show(engine, buffer).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(engine), [presented(shown)]);
}

/// Device loss and recovery on the same topology; returns the events seen.
fn lose_and_restore(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    e.backend_mut().lose_device();
    let mut events = drain(e);
    assert!(events.contains(&DisplayEvent::DeviceLost), "{events:?}");
    e.backend_mut().restore(caps());
    events.extend(drain(e));
    events
}

/// (a) A pending buffer is still pending after recovery and is not shown.
#[test]
fn pending_buffer_stays_pending_and_refused_through_recovery() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(show(&mut e, A), not_ready(A));

    lose_and_restore(&mut e);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.backend().scanout(OUT), None);
}

/// (a) After a capability change (the fake's modeset) the pending frame is
/// refused and the previous content stays on screen.
#[test]
fn pending_buffer_after_modeset_keeps_previous_content() {
    let mut e = engine(false);
    on_screen(&mut e, B);
    e.finish_write_pending(A, T).unwrap();

    e.backend_mut().set_capabilities(caps());
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
}

/// (a) A waiting backend loses its held commit with the device: after
/// recovery nothing latches and the buffer is not scanned out.
#[test]
fn waiting_submission_lost_with_device_is_not_scanned_out_after_recovery() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let held = show(&mut e, A).unwrap();

    lose_and_restore(&mut e);
    assert_eq!(e.backend().pending(OUT), None);
    e.backend_mut().vsync();
    assert!(!drain(&mut e).contains(&presented(held)));
    assert_eq!(e.backend().scanout(OUT), None);
    assert_ne!(e.buffer_state(A), Some(BufferState::Scanning));
}

/// (b) Signalled after recovery: the next present takes the buffer.
#[test]
fn token_signalled_after_recovery_lets_the_next_present_through() {
    let mut e = engine(false);
    on_screen(&mut e, B);
    e.finish_write_pending(A, T).unwrap();
    lose_and_restore(&mut e);
    assert_eq!(show(&mut e, A), not_ready(A));

    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(A), None);
    let next = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&presented(next)), "{events:?}");
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, A);
}

/// (b) Waiting backend: after recovery the frame is submitted again with
/// the token and latches once the backend learns the signal.
#[test]
fn waiting_backend_gets_the_token_again_after_recovery() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    lose_and_restore(&mut e);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    let next = show(&mut e, A).unwrap();
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
    e.backend_mut().vsync();
    assert_eq!(e.backend().scanout(OUT), None);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(next)));
}

/// (c) The token fails while the device is lost: the buffer is refused
/// after recovery until it is written again; a late signal changes nothing.
#[test]
fn token_failing_while_the_device_is_lost_refuses_the_frame() {
    let mut e = engine(false);
    on_screen(&mut e, B);
    e.finish_write_pending(A, T).unwrap();

    e.backend_mut().lose_device();
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    e.backend_mut().restore(caps());
    drain(&mut e);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(show(&mut e, A), not_ready(A));

    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    show(&mut e, A).unwrap();
}

/// (c) The readiness timeout expires during the outage: TimedOut, refused.
#[test]
fn readiness_timeout_across_recovery_is_a_refusal() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(50));
    e.advance_time(10);
    e.finish_write_pending(A, T).unwrap();
    e.backend_mut().lose_device();
    drain(&mut e);
    e.advance_time(60);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    e.backend_mut().restore(caps());
    drain(&mut e);
    assert_eq!(show(&mut e, A), not_ready(A));
}

/// (c) Waiting backend: the frame submitted again after recovery is dropped
/// when the token then fails, and nothing reaches the screen.
#[test]
fn failure_after_recovery_drops_the_resubmitted_frame() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    lose_and_restore(&mut e);
    let held = show(&mut e, A).unwrap();

    assert_eq!(e.readiness_failed(T), Ok(1));
    let events = drain(&mut e);
    assert!(events.contains(&dropped(held)), "{events:?}");
    assert_eq!(e.backend().scanout(OUT), None);
    assert_eq!(show(&mut e, A), not_ready(A));
}

/// (d) Frames without tokens recover as in the existing recovery tests.
#[test]
fn frames_without_tokens_recover_as_before() {
    let mut e = engine(false);
    e.finish_write(A).unwrap();
    show(&mut e, A).unwrap();

    e.backend_mut().lose_device();
    assert_eq!(drain(&mut e).last(), Some(&DisplayEvent::DeviceLost));
    let commits = e.backend().commit_count();
    assert_eq!(
        show(&mut e, A),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(e.backend().commit_count(), commits);

    e.backend_mut().restore(caps());
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.readiness(A), None);
    let next = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(next)));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, A);
    assert!(e.backend().readiness_log().is_empty());
}
