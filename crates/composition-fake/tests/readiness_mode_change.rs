//! Readiness tokens (docs/sync-fences.md §3.1) across an output mode change
//! on the fake backend.
//!
//! Host tests only (no vkms, no hardware). The fake has no mode-change call
//! of its own. The closest reconfiguration the API offers is
//! `FakeBackend::set_capabilities` with a different `OutputCaps::size`, which
//! queues `CapabilitiesChanged`; that is what `mode_change` does here, as in
//! `sow3_reconfiguration.rs`. The 640x480 layers stay valid in both modes
//! used.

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
const T: ReadyToken = ReadyToken(23);

const MODE_SMALL: Size = Size::new(640, 480);
const MODE_BIG: Size = Size::new(1024, 768);

fn caps(mode: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: mode,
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

fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(MODE_SMALL));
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

/// The fake's closest thing to a mode change.
fn mode_change(e: &mut Engine<FakeBackend>, mode: Size) {
    e.backend_mut().set_capabilities(caps(mode));
    assert_eq!(drain(e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs[0].size, mode);
}

/// `buffer` finished without a token and on screen.
fn on_screen(e: &mut Engine<FakeBackend>, buffer: BufferId) {
    e.finish_write(buffer).unwrap();
    let shown = show(e, buffer).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(e), [presented(shown)]);
}

/// The pending buffer is never scanned out across the mode change, with the
/// previous content staying on screen.
#[test]
fn pending_buffer_is_refused_and_not_scanned_out_after_mode_change() {
    let mut e = engine(false);
    on_screen(&mut e, B);
    let commits = e.backend().commit_count();
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(show(&mut e, A), not_ready(A));

    mode_change(&mut e, MODE_BIG);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
}

/// Refusal does not depend on the mode: two changes, there and back.
#[test]
fn pending_stays_refused_through_two_mode_changes() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    mode_change(&mut e, MODE_BIG);
    mode_change(&mut e, MODE_SMALL);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.backend().scanout(OUT), None);
}

/// A signal after the change lets submit through and the frame latches.
#[test]
fn signal_after_mode_change_lets_submit_through() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    mode_change(&mut e, MODE_BIG);
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(A), None);
    let sub = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, A);
}

/// A signal sent before the change still counts after it.
#[test]
fn signal_before_mode_change_still_counts() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_signalled(T), 1);
    mode_change(&mut e, MODE_BIG);
    let sub = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
}

/// A failure after the change is a refusal naming the buffer.
#[test]
fn failure_after_mode_change_is_a_refusal() {
    let mut e = engine(false);
    on_screen(&mut e, B);
    e.finish_write_pending(A, T).unwrap();
    mode_change(&mut e, MODE_BIG);
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    // A late signal does not revive it.
    e.readiness_signalled(T);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
}

/// A timeout after the change is the same refusal with its own state.
#[test]
fn timeout_after_mode_change_is_a_refusal() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(5));
    e.finish_write_pending(A, T).unwrap();
    mode_change(&mut e, MODE_BIG);
    e.advance_time(4);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    // `advance_time` takes the current time, not a step.
    e.advance_time(5);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.backend().commit_count(), 0);
}

/// Waiting backend: a held commit is not latched by the change or by vsync,
/// and latches after the signal.
#[test]
fn waiting_commit_survives_mode_change_and_latches_after_signal() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    mode_change(&mut e, MODE_BIG);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().scanout(OUT), None);

    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, A);
}

/// Waiting backend: failure or timeout after the change drops the held frame
/// and releases the buffer, never scanning it out.
#[test]
fn waiting_commit_failure_or_timeout_after_mode_change_is_a_drop() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    mode_change(&mut e, MODE_BIG);
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(
        drain(&mut e),
        [dropped(sub), DisplayEvent::Released { buffer: A }]
    );
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().scanout(OUT), None);

    let mut e = engine(true);
    e.set_readiness_timeout(Some(5));
    e.finish_write_pending(A, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    mode_change(&mut e, MODE_BIG);
    e.advance_time(5);
    assert_eq!(
        drain(&mut e),
        [dropped(sub), DisplayEvent::Released { buffer: A }]
    );
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.backend().scanout(OUT), None);
}

/// Callers that never use tokens see no change from a mode change.
#[test]
fn callers_without_tokens_are_unaffected_by_mode_change() {
    for waits in [false, true] {
        let mut e = engine(waits);
        e.finish_write(A).unwrap();
        e.finish_write(B).unwrap();
        let first = show(&mut e, A).unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(first)]);

        mode_change(&mut e, MODE_BIG);
        assert_eq!(e.readiness(A), None);
        assert_eq!(e.readiness(B), None);
        let second = show(&mut e, B).unwrap();
        e.backend_mut().vsync();
        let events = drain(&mut e);
        assert!(events.contains(&presented(second)), "{events:?}");
        assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
        assert!(e.backend().readiness_log().is_empty());
        assert!(e.backend().failed_tokens().is_empty());
    }
}
