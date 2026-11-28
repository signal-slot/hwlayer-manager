//! A pending buffer replaced by a newer one (docs/sync-fences.md §3.1) on the
//! fake backend.
//!
//! Host tests only: the fake waits for a token the way a kernel waits on an
//! `IN_FENCE_FD`, nothing more. Public APIs only.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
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
const U: ReadyToken = ReadyToken(18);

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

/// A waiting backend with buffers A, B and C registered and writable.
fn engine(replace_pending: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(replace_pending));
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

fn dropped(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn on_screen(e: &Engine<FakeBackend>) -> BufferId {
    e.backend().scanout(OUT).unwrap()[0].buffer
}

/// C on screen; A, pending on T, submitted and waited for by the backend.
fn a_waiting() -> (Engine<FakeBackend>, SubmissionId) {
    let mut e = engine(true);
    e.finish_write(C).unwrap();
    let c = show(&mut e, C).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(c)]);
    e.finish_write_pending(A, T).unwrap();
    let a = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty(), "A must not latch while pending");
    (e, a)
}

#[test]
fn supersede_b_ready_while_a_pending_drops_a_and_latches_b() {
    let (mut e, a) = a_waiting();
    e.finish_write(B).unwrap();
    let b = show(&mut e, B).unwrap();
    // A's waiting submission is replaced: dropped, and A released once.
    let mut events = drain(&mut e);
    assert_eq!(events, [dropped(a), released(A)]);

    e.backend_mut().vsync();
    events.extend(drain(&mut e));
    assert_eq!(events[2..], [presented(b), released(C)]);
    assert!(!events.contains(&presented(a)));
    assert_eq!(on_screen(&e), B);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    // Being replaced does not fail A's token.
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    // A signals late: nothing is scanned out and nothing is reported.
    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), B);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
}

#[test]
fn supersede_b_pending_signals_before_a() {
    let (mut e, a) = a_waiting();
    e.finish_write_pending(B, U).unwrap();
    let b = show(&mut e, B).unwrap();
    assert_eq!(drain(&mut e), [dropped(a), released(A)]);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty(), "B must wait for U");
    assert_eq!(on_screen(&e), C);

    e.backend_mut().signal_token(U);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(b), released(C)]);
    assert_eq!(on_screen(&e), B);
    assert_eq!(e.readiness(B), None);

    // A signals after B was latched: still not scanned out, no event.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), B);
}

#[test]
fn supersede_a_signals_while_b_is_still_pending_does_not_show_a() {
    let (mut e, a) = a_waiting();
    e.finish_write_pending(B, U).unwrap();
    let b = show(&mut e, B).unwrap();
    assert_eq!(drain(&mut e), [dropped(a), released(A)]);

    // A's token signals first; A's submission is already gone.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), C);

    e.backend_mut().signal_token(U);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(b), released(C)]);
    assert_eq!(on_screen(&e), B);
}

#[test]
fn supersede_a_signals_after_b_latched_changes_nothing() {
    let (mut e, a) = a_waiting();
    e.finish_write(B).unwrap();
    let b = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [dropped(a), released(A), presented(b), released(C)]
    );

    // Late signal of A at the backend and at the engine, then more vsyncs.
    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness_signalled(T), 1);
    for _ in 0..3 {
        e.backend_mut().vsync();
    }
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), B);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));

    // A is plainly ready and may be shown afresh; B is then released once.
    let again = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(again), released(B)]);
}

#[test]
fn supersede_without_replace_pending_refuses_b_and_keeps_a_waiting() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    let a = show(&mut e, A).unwrap();
    e.finish_write(B).unwrap();
    assert!(show(&mut e, B).is_err());
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));

    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(a)]);
    assert_eq!(on_screen(&e), A);
}
