//! Readiness cases (docs/sync-fences.md §3.1) that a review of the
//! `composition-core` token found untested at engine level.
//!
//! Host tests only, on the fake backend. They make no vkms, hardware or
//! M1-M3 claim.
//!
//! §3.1 statements covered here, and not by `readiness.rs`,
//! `sow7_stale_producer.rs` or `sow7_unready_scanout.rs`:
//!
//! * "the core stores one token per registered buffer": a token cannot be
//!   attached to a buffer the engine does not know, nor to one that is not
//!   writable (a second `finish_write_pending` does not replace the token);
//!   the failed call changes nothing (`unknown_buffer_*`,
//!   `finishing_twice_*`).
//! * "the token is opaque, the core compares it for equality and nothing
//!   else": `ReadyToken(0)`, the sketch's "already complete" value, is an
//!   ordinary pending token (`token_zero_is_an_ordinary_token`).
//! * "it does not interpret it": signalling or failing a token that no
//!   buffer waits for changes nothing and never reaches the backend; one
//!   token of several is independent of the others
//!   (`unknown_token_*`, `one_token_of_two_*`).
//! * "the same buffer ... shares one fence": failing a shared token touches
//!   only the buffers still pending on it (`shared_token_*`).
//! * "readiness is a property of the content": rewriting a buffer
//!   (`begin_write`) or unregistering it forgets its token and withdraws it
//!   from a waiting backend, so the next frame carries none
//!   (`rewrite_*`, `unregister_*`).
//! * timeout (engine-level policy on the token): it counts from the time of
//!   finishing, per buffer; a new token restarts the clock; a signalled
//!   buffer never times out; `None` turns it off again (`timeout_*`).
//!
//! Already covered elsewhere, so not repeated: pending refuses a submit,
//! signalled allows it, failed and timed-out buffers are refused or
//! dropped once, late signals change nothing, a shared token signals all
//! buffers (`readiness.rs`); stale producers and exact event logs
//! (`sow7_stale_producer.rs`); random sequences (`sow7_unready_scanout.rs`).
//! The core's own unit tests cover the table itself.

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
const UNKNOWN: BufferId = BufferId(99);

const T: ReadyToken = ReadyToken(17);
const U: ReadyToken = ReadyToken(18);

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

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(640, 480),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// An engine with buffers A, B and C registered and writable.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B, C] {
        engine.register_buffer(buffer, info()).unwrap();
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
fn unknown_buffer_cannot_get_a_token() {
    let mut e = engine(false);
    assert_eq!(
        e.finish_write_pending(UNKNOWN, T),
        Err(Error::Present(PresentError::UnknownBuffer(UNKNOWN)))
    );
    assert_eq!(e.readiness(UNKNOWN), None);
    assert_eq!(e.buffer_state(UNKNOWN), None);
    // Nothing is pending on the token, so a signal finds nothing.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness_failed(T), Ok(0));
}

#[test]
fn finishing_twice_does_not_replace_the_token() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(
        e.finish_write_pending(A, U),
        Err(Error::Present(PresentError::BufferNotWritable(A)))
    );
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    // A plain finish does not turn the pending buffer into a ready one.
    assert!(e.finish_write(A).is_err());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.readiness_signalled(U), 0);
    assert_eq!(e.readiness_signalled(T), 1);

    // A failed token is not replaced by finishing either.
    e.finish_write_pending(B, T).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert!(e.finish_write(B).is_err());
    assert!(e.finish_write_pending(B, U).is_err());
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(T)));
    assert_eq!(show(&mut e, B), not_ready(B));
}

#[test]
fn token_zero_is_an_ordinary_token() {
    let mut e = engine(false);
    let zero = ReadyToken(0);
    e.finish_write_pending(A, zero).unwrap();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(zero)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.readiness_signalled(zero), 1);
    show(&mut e, A).unwrap();
}

#[test]
fn unknown_token_changes_nothing_and_never_reaches_the_backend() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();

    assert_eq!(e.readiness_signalled(U), 0);
    assert_eq!(e.readiness_failed(U), Ok(0));
    assert!(e.backend().failed_tokens().is_empty());
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(drain(&mut e).is_empty());

    e.readiness_signalled(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(waiting)]);
}

#[test]
fn one_token_of_two_is_independent_of_the_other() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write_pending(B, U).unwrap();

    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(U)));
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(show(&mut e, B), not_ready(B));

    assert_eq!(e.readiness_signalled(U), 1);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(B), None);
    show(&mut e, B).unwrap();
}

#[test]
fn shared_token_failure_touches_only_buffers_still_pending_on_it() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write_pending(B, T).unwrap();
    e.finish_write_pending(C, T).unwrap();
    // C was rewritten with another token before the failure.
    e.begin_write(C).unwrap();
    e.finish_write_pending(C, U).unwrap();

    assert_eq!(e.readiness_failed(T), Ok(2));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(U)));
    // Reported once: the buffers are no longer pending on T.
    assert_eq!(e.readiness_failed(T), Ok(0));
}

#[test]
fn rewrite_withdraws_the_token_from_a_waiting_backend() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    // The backend learns the token when the buffer is checked in a frame.
    let first = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);

    // Replace the waiting frame with a plain one; A is released and may be
    // rewritten as an ordinary buffer.
    e.finish_write(B).unwrap();
    let second = show(&mut e, B).unwrap();
    assert_eq!(
        drain(&mut e),
        [dropped(first), DisplayEvent::Released { buffer: A }]
    );
    e.begin_write(A).unwrap();
    assert_eq!(e.readiness(A), None);
    e.finish_write(A).unwrap();
    // The old token, signalled late at the backend, changes nothing.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second)]);

    let third = show(&mut e, A).unwrap();
    // No token travels with the rewritten buffer.
    assert!(e.backend().waiting_tokens(OUT).is_empty());
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [presented(third), DisplayEvent::Released { buffer: B }]
    );
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn unregister_forgets_the_token_and_a_new_registration_starts_clean() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    e.unregister_buffer(A).unwrap();
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.buffer_state(A), None);
    // Nothing is pending on the token any more.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness_failed(T), Ok(0));
    assert!(e.backend().failed_tokens().is_empty());

    e.register_buffer(A, info()).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Writable));
    assert_eq!(e.readiness(A), None);
    e.finish_write(A).unwrap();
    show(&mut e, A).unwrap();
    assert!(e.backend().waiting_tokens(OUT).is_empty());
}

#[test]
fn unregister_of_a_failed_buffer_forgets_the_failure() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));
    e.unregister_buffer(A).unwrap();
    assert_eq!(e.readiness(A), None);
    e.register_buffer(A, info()).unwrap();
    e.finish_write(A).unwrap();
    show(&mut e, A).unwrap();
}

#[test]
fn timeout_counts_from_each_buffers_own_finish_time() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(100));
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(1050);
    e.finish_write_pending(B, U).unwrap();

    e.advance_time(1099);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    e.advance_time(1100);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(U)));
    e.advance_time(1149);
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(U)));
    e.advance_time(1150);
    assert_eq!(e.readiness(B), Some(ReadinessState::TimedOut(U)));
}

#[test]
fn timeout_restarts_with_a_new_token_after_a_rewrite() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(100));
    e.advance_time(1000);
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(1100);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));

    e.begin_write(A).unwrap();
    e.finish_write_pending(A, U).unwrap();
    // The clock starts at the new finish time, not at the old one.
    e.advance_time(1199);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(U)));
    e.advance_time(1200);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(U)));
}

#[test]
fn timeout_does_not_touch_a_signalled_buffer_on_a_waiting_backend() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    e.finish_write_pending(A, T).unwrap();
    let first = show(&mut e, A).unwrap();
    assert_eq!(e.readiness_signalled(T), 1);
    e.advance_time(10_000);
    assert!(drain(&mut e).is_empty());
    assert!(e.backend().failed_tokens().is_empty());
    assert_eq!(e.readiness(A), None);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
}

#[test]
fn timeout_can_be_turned_off_again() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(10));
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(5);
    e.set_readiness_timeout(None);
    e.advance_time(1_000_000);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.readiness_signalled(T), 1);
    show(&mut e, A).unwrap();
}
