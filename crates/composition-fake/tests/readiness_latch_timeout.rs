//! How the readiness timeout and the latch timeout interact
//! (docs/sync-fences.md §3.1) on the fake backend.
//!
//! Host tests only. `advance_time` runs the latch report first, then the
//! readiness expiry; a submission withdrawn by a readiness timeout is no
//! longer pending, so it gets no latch report afterwards. Readiness is
//! timed from the latest time given before the write was finished, a
//! submission from the latest time given before it was submitted. The
//! readiness timeout alone is covered by `readiness_timeout.rs`.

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
const U: ReadyToken = ReadyToken(8);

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

/// Buffers A and B registered; the backend waits for tokens if `waits`.
fn engine(waits: bool, latch: Option<u64>, readiness: Option<u64>) -> Engine<FakeBackend> {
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
    e.set_latch_timeout(latch);
    e.set_readiness_timeout(readiness);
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

fn overdue(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::LatchTimeout {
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

const RELEASED_A: DisplayEvent = DisplayEvent::Released { buffer: A };

/// At t=1000: A finished with token T and shown; the backend waits for T.
fn waiting_at_1000(
    latch: Option<u64>,
    readiness: Option<u64>,
) -> (Engine<FakeBackend>, SubmissionId) {
    let mut e = engine(true, latch, readiness);
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();
    let s = show(&mut e, A).unwrap();
    (e, s)
}

fn assert_refused(e: &mut Engine<FakeBackend>, buffer: BufferId) {
    assert_eq!(
        show(e, buffer),
        Err(Error::Present(PresentError::BufferNotReady(buffer)))
    );
}

#[test]
fn readiness_timeout_first_withdraws_the_submission_before_any_latch_report() {
    let (mut e, s) = waiting_at_1000(Some(200), Some(100));

    e.advance_time(1099);
    assert!(drain(&mut e).is_empty());

    e.advance_time(1100);
    assert_eq!(drain(&mut e), [dropped(s), RELEASED_A]);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);

    // The latch deadline passes for a submission that is gone: no report.
    e.advance_time(1200);
    e.advance_time(100_000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().failed_tokens(), [T]);
    assert_refused(&mut e, A);
}

#[test]
fn latch_timeout_first_reports_overdue_then_readiness_drops() {
    let (mut e, s) = waiting_at_1000(Some(50), Some(100));

    e.advance_time(1049);
    assert!(drain(&mut e).is_empty());

    // Overdue only: the submission still waits, still protected.
    e.advance_time(1050);
    assert_eq!(drain(&mut e), [overdue(s)]);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(e.backend().failed_tokens().is_empty());

    // Not reported again while it waits.
    e.advance_time(1099);
    assert!(drain(&mut e).is_empty());

    // Then the readiness timeout withdraws it; no second overdue report.
    e.advance_time(1100);
    assert_eq!(drain(&mut e), [dropped(s), RELEASED_A]);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    e.advance_time(9999);
    assert!(drain(&mut e).is_empty());
}

#[test]
fn both_expiring_in_one_call_report_overdue_before_the_drop() {
    let (mut e, s) = waiting_at_1000(Some(100), Some(100));

    e.advance_time(1099);
    assert!(drain(&mut e).is_empty());

    e.advance_time(1100);
    assert_eq!(drain(&mut e), [overdue(s), dropped(s), RELEASED_A]);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);

    e.advance_time(1101);
    assert!(drain(&mut e).is_empty());
}

#[test]
fn one_jump_past_both_deadlines_gives_the_same_events_once() {
    let (mut e, s) = waiting_at_1000(Some(10), Some(20));

    e.advance_time(1_000_000);
    assert_eq!(drain(&mut e), [overdue(s), dropped(s), RELEASED_A]);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);

    e.advance_time(2_000_000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().failed_tokens(), [T]);
}

#[test]
fn no_latch_timeout_leaves_only_the_readiness_drop() {
    let (mut e, s) = waiting_at_1000(None, Some(100));

    e.advance_time(1099);
    assert!(drain(&mut e).is_empty());
    e.advance_time(1100);
    assert_eq!(drain(&mut e), [dropped(s), RELEASED_A]);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
}

#[test]
fn no_readiness_timeout_leaves_only_the_overdue_report() {
    let (mut e, s) = waiting_at_1000(Some(50), None);

    e.advance_time(1050);
    assert_eq!(drain(&mut e), [overdue(s)]);
    // However late, the token stays pending and the frame stays submitted.
    e.advance_time(u64::MAX);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(e.backend().failed_tokens().is_empty());
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
}

#[test]
fn neither_timeout_set_reports_nothing() {
    let (mut e, _s) = waiting_at_1000(None, None);
    e.advance_time(u64::MAX);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
}

#[test]
fn turning_the_readiness_timeout_off_after_the_latch_report_keeps_waiting() {
    let (mut e, s) = waiting_at_1000(Some(50), Some(100));
    e.advance_time(1050);
    assert_eq!(drain(&mut e), [overdue(s)]);

    e.set_readiness_timeout(None);
    e.advance_time(5000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    // Setting it again counts from the original time of the write.
    e.set_readiness_timeout(Some(100));
    e.advance_time(5001);
    assert_eq!(drain(&mut e), [dropped(s), RELEASED_A]);
}

#[test]
fn readiness_is_timed_from_the_write_and_the_latch_from_the_submission() {
    let mut e = engine(true, Some(50), Some(100));
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(1060);
    let s = show(&mut e, A).unwrap();

    // Readiness (from 1000) is due at 1100, the latch (from 1060) at 1110.
    e.advance_time(1100);
    assert_eq!(drain(&mut e), [dropped(s), RELEASED_A]);
    // The latch report never comes: the submission is gone.
    e.advance_time(1110);
    assert!(drain(&mut e).is_empty());
}

#[test]
fn without_a_waiting_backend_only_readiness_expires_and_no_latch_report_exists() {
    // The frame is refused, so nothing is ever submitted to time.
    let mut e = engine(false, Some(10), Some(10));
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();
    assert_refused(&mut e, A);

    e.advance_time(1010);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_refused(&mut e, A);
}

#[test]
fn two_waiting_frames_on_different_tokens_expire_independently() {
    let mut e = engine(true, Some(30), Some(100));
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();
    let a = show(&mut e, A).unwrap();

    // B finishes later with its own token and replaces A's frame.
    e.advance_time(1040);
    assert_eq!(drain(&mut e), [overdue(a)]);
    e.finish_write_pending(B, U).unwrap();
    let b = show(&mut e, B).unwrap();
    assert_eq!(drain(&mut e), [dropped(a), RELEASED_A]);

    // A's token expires at 1100 with nothing left to withdraw; B's frame
    // is overdue at 1070 and its token expires at 1140.
    e.advance_time(1070);
    assert_eq!(drain(&mut e), [overdue(b)]);
    e.advance_time(1100);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(U)));
    e.advance_time(1140);
    assert_eq!(
        drain(&mut e),
        [dropped(b), DisplayEvent::Released { buffer: B }]
    );
    assert_eq!(e.readiness(B), Some(ReadinessState::TimedOut(U)));
}
