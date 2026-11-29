//! A replaced buffer whose token fails or times out late (docs/sync-fences.md
//! §3.1) on the fake backend.
//!
//! Host tests only: nothing here runs on a board or on vkms. The fake waits
//! for a token the way a kernel waits on an `IN_FENCE_FD`, nothing more.
//! Public APIs of composition-core and composition-fake only.
//!
//! Setup: C is on screen, A (token T) is submitted and waited for, then a
//! newer buffer B replaces A on the layer. A stays `Ready` with `Pending(T)`
//! and its readiness timer keeps counting from when it was finished. These
//! tests pin what happens when T then fails or times out. They assert what the
//! engine does today. None contradicts §3.1 ("a submission a waiting backend
//! still holds for it is reported as Dropped"; "a signal that arrives after
//! the failure or timeout changes nothing"): A's submission was already
//! dropped when B replaced it, so nothing is left to drop when T fails.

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

const TIMEOUT: u64 = 100;

fn caps() -> Capabilities {
    let mut caps = Capabilities {
        replace_pending: true,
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

/// C on screen; A, pending on T (finished at time 0), submitted and waited
/// for by the backend. The readiness timeout is set but time is still 0.
fn a_waiting() -> (Engine<FakeBackend>, SubmissionId) {
    let mut e = engine();
    e.set_readiness_timeout(Some(TIMEOUT));
    e.advance_time(0);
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

/// A replaced by a ready B, which latches. Returns B's submission.
fn b_latched(e: &mut Engine<FakeBackend>, a: SubmissionId) -> SubmissionId {
    e.finish_write(B).unwrap();
    let b = show(e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(e),
        [dropped(a), released(A), presented(b), released(C)]
    );
    assert_eq!(on_screen(e), B);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    b
}

fn assert_b_untouched(e: &mut Engine<FakeBackend>) {
    for _ in 0..3 {
        e.backend_mut().vsync();
    }
    assert!(drain(e).is_empty(), "no event may follow for A or B");
    assert_eq!(on_screen(e), B);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
}

#[test]
fn late_failure_of_replaced_a_leaves_latched_b_alone() {
    let (mut e, a) = a_waiting();
    b_latched(&mut e, a);

    // T fails: A is the only buffer pending on it.
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    // A's submission was dropped long ago: no second Dropped, no new Released.
    assert!(drain(&mut e).is_empty());
    assert_b_untouched(&mut e);
    assert_eq!(e.readiness(B), None);

    // A is refused until written again; B is not affected by that refusal.
    assert!(show(&mut e, A).is_err());
    assert!(drain(&mut e).is_empty());
    assert_b_untouched(&mut e);

    // A second failure report and a late signal change nothing.
    assert_eq!(e.readiness_failed(T), Ok(0));
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_b_untouched(&mut e);
}

#[test]
fn late_timeout_of_replaced_a_leaves_latched_b_alone() {
    let (mut e, a) = a_waiting();
    // B is submitted and latched at time 50, before A's timer ends.
    e.advance_time(50);
    b_latched(&mut e, a);
    e.advance_time(TIMEOUT - 1);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(drain(&mut e).is_empty());

    // The timer counts from when A was finished (time 0), not from when it
    // was replaced.
    e.advance_time(TIMEOUT);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert!(drain(&mut e).is_empty(), "A has no submission left to drop");
    assert_b_untouched(&mut e);
    assert_eq!(e.readiness(B), None);

    // Later ticks do not expire anything twice, and a late signal is moot.
    e.advance_time(10 * TIMEOUT);
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_b_untouched(&mut e);
    assert!(show(&mut e, A).is_err());
}

#[test]
fn late_signal_of_replaced_a_after_b_latched_scans_out_nothing() {
    let (mut e, a) = a_waiting();
    b_latched(&mut e, a);

    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness(A), None);
    assert_b_untouched(&mut e);
    // A is plainly ready now, but only a new submission would show it.
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert!(e.backend().waiting_tokens(OUT).is_empty());
}

#[test]
fn failure_of_replaced_a_while_b_is_pending_keeps_last_latched_buffer() {
    let (mut e, a) = a_waiting();
    e.finish_write_pending(B, U).unwrap();
    let b = show(&mut e, B).unwrap();
    assert_eq!(drain(&mut e), [dropped(a), released(A)]);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), C);

    // T fails while B waits for U: only A is affected. B's own submission is
    // not dropped, and the layer keeps showing C, the last latched buffer.
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(U)));
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), C);
    assert_eq!(e.backend().waiting_tokens(OUT), [U]);

    // B still presents once U signals.
    e.backend_mut().signal_token(U);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(b), released(C)]);
    assert_eq!(on_screen(&e), B);
}

#[test]
fn timeout_of_replaced_a_while_b_is_pending_keeps_last_latched_buffer() {
    let (mut e, a) = a_waiting();
    e.advance_time(10);
    e.finish_write_pending(B, U).unwrap();
    let b = show(&mut e, B).unwrap();
    assert_eq!(drain(&mut e), [dropped(a), released(A)]);

    // At time 100 A (finished at 0) times out; B (finished at 10) is not yet
    // due. Nothing is dropped and C stays.
    e.advance_time(TIMEOUT);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(U)));
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), C);

    // B's own timeout later drops B's submission, never the other way round,
    // and C remains on screen: the layer never goes blank.
    e.advance_time(10 + TIMEOUT);
    assert_eq!(e.readiness(B), Some(ReadinessState::TimedOut(U)));
    assert_eq!(drain(&mut e), [dropped(b), released(B)]);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), C);
    assert_eq!(e.buffer_state(C), Some(BufferState::Scanning));
}
