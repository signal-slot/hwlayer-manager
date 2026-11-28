//! Readiness timeout on the fake backend (docs/sync-fences.md §3.1).
//!
//! Host tests only, public APIs only. A frame whose buffer is finished with
//! a token that never signals must never be scanned out, and with a timeout
//! set the stall becomes an observable drop (waiting backend) or refusal.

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
const T: ReadyToken = ReadyToken(7);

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

/// Buffers A and B registered; B shown and latched. A is left to the test.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for buffer in [A, B] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        e.register_buffer(buffer, info).unwrap();
    }
    e.finish_write(B).unwrap();
    let shown = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: shown
        }]
    );
    e
}

fn show(e: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn on_screen(e: &Engine<FakeBackend>) -> BufferId {
    e.backend().scanout(OUT).unwrap()[0].buffer
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

#[test]
fn no_timeout_pending_token_stays_pending_and_is_never_scanned_out() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    show(&mut e, A).unwrap();
    for now in 1..=1000u64 {
        e.advance_time(now * 1000);
        e.backend_mut().vsync();
    }
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), B);
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(e.backend().failed_tokens().is_empty());

    // Non-waiting backend: refused every time, nothing committed.
    let mut e = engine(false);
    let commits = e.backend().commit_count();
    e.finish_write_pending(A, T).unwrap();
    for now in 1..=100u64 {
        e.advance_time(now * 1000);
        assert_eq!(show(&mut e, A), not_ready(A));
    }
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.backend().commit_count(), commits);
}

#[test]
fn timeout_drops_the_waiting_submission_and_keeps_the_latched_buffer() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();

    e.advance_time(1099);
    e.backend_mut().vsync();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(drain(&mut e).is_empty());

    e.advance_time(1100);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: waiting
            },
            DisplayEvent::Released { buffer: A }
        ]
    );

    // Nothing partial reached the screen: B stays latched, even if the
    // token signals late and the output gets more vsyncs.
    assert_eq!(on_screen(&e), B);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    e.advance_time(9000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), B);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
}

#[test]
fn timeout_on_a_non_waiting_backend_is_a_refusal() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(10));
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(show(&mut e, A), not_ready(A));
    e.advance_time(10);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), B);
}

#[test]
fn clearing_the_timeout_restores_the_default_behaviour() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    e.advance_time(50);

    e.set_readiness_timeout(None);
    e.advance_time(1_000_000);
    e.backend_mut().vsync();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), B);

    // It still completes normally once the token signals.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: waiting
            },
            DisplayEvent::Released { buffer: B }
        ]
    );
    assert_eq!(on_screen(&e), A);
}
