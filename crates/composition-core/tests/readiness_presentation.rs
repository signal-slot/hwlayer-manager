//! Readiness tokens at the level of the presentation model (host tests).
//!
//! Only the `composition-core` public API is used. These tests cover the
//! difference between a plain "not ready" buffer and one that is pending on
//! a token, the `ReadinessState` accessors, tokens that are reused or
//! unknown, and buffers finished without a token.

use composition_core::{
    BufferId, BufferInfo, BufferState, DisplayEvent, OutputId, PresentError, Presentation,
    ReadinessState, ReadyToken,
};

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const OUT: OutputId = OutputId(0);
const T: ReadyToken = ReadyToken(7);
const U: ReadyToken = ReadyToken(8);

fn tracker(buffers: &[BufferId]) -> Presentation {
    let mut p = Presentation::new();
    for b in buffers {
        p.register(*b, BufferInfo::default()).unwrap();
    }
    p
}

fn drain(p: &mut Presentation) -> Vec<DisplayEvent> {
    let mut v = Vec::new();
    while let Some(e) = p.poll_event() {
        v.push(e);
    }
    v
}

#[test]
fn unfinished_buffer_and_pending_token_are_told_apart() {
    let mut p = tracker(&[A, B]);
    p.finish_write_pending(B, T).unwrap();

    // A was never finished: refused, and it has no readiness at all.
    assert_eq!(p.state(A), Some(BufferState::Writable));
    assert_eq!(p.readiness(A), None);
    assert_eq!(
        p.submit(OUT, &[A], false),
        Err(PresentError::BufferNotReady(A))
    );

    // B is Ready but pending: refused by plain submit with the same error.
    assert_eq!(p.state(B), Some(BufferState::Ready));
    assert_eq!(p.readiness(B), Some(ReadinessState::Pending(T)));
    assert_eq!(
        p.submit(OUT, &[B], false),
        Err(PresentError::BufferNotReady(B))
    );
    assert_eq!(
        p.check_submit(OUT, &[B], false),
        Err(PresentError::BufferNotReady(B))
    );
    // A refusal changes nothing.
    assert_eq!(p.state(B), Some(BufferState::Ready));
    assert!(!p.has_pending(OUT));
    assert!(drain(&mut p).is_empty());
}

#[test]
fn awaiting_submit_accepts_pending_but_not_unfinished() {
    let mut p = tracker(&[A, B]);
    p.finish_write_pending(B, T).unwrap();
    assert_eq!(
        p.check_submit_with(OUT, &[A], false, true),
        Err(PresentError::BufferNotReady(A))
    );
    assert_eq!(p.check_submit_with(OUT, &[B], false, true), Ok(()));
    let id = p.submit_with(OUT, &[B], false, true).unwrap();
    assert!(p.has_pending(OUT));
    assert_eq!(p.state(B), Some(BufferState::Submitted));
    // Still pending on the token while submitted.
    assert_eq!(p.readiness(B), Some(ReadinessState::Pending(T)));
    p.latched(OUT, id).unwrap();
    assert_eq!(p.readiness(B), None);
}

#[test]
fn signalled_token_allows_plain_submit() {
    let mut p = tracker(&[A]);
    p.finish_write_pending(A, T).unwrap();
    assert_eq!(p.readiness_signalled(T), 1);
    assert_eq!(p.readiness(A), None);
    assert!(p.submit(OUT, &[A], false).is_ok());
}

#[test]
fn readiness_state_accessors() {
    let pending = ReadinessState::Pending(T);
    let failed = ReadinessState::Failed(U);
    let timed_out = ReadinessState::TimedOut(T);
    assert_eq!(pending.token(), T);
    assert_eq!(failed.token(), U);
    assert_eq!(timed_out.token(), T);
    assert!(pending.is_pending());
    assert!(!failed.is_pending());
    assert!(!timed_out.is_pending());

    // The accessors agree with what the model reports.
    let mut p = tracker(&[A, B]);
    p.finish_write_pending(A, T).unwrap();
    p.finish_write_pending(B, U).unwrap();
    assert_eq!(p.readiness_failed(T, false), Ok(1));
    assert_eq!(p.readiness_failed(U, true), Ok(1));
    let a = p.readiness(A).unwrap();
    let b = p.readiness(B).unwrap();
    assert_eq!(a, ReadinessState::Failed(T));
    assert_eq!((a.token(), a.is_pending()), (T, false));
    assert_eq!(b, ReadinessState::TimedOut(U));
    assert_eq!((b.token(), b.is_pending()), (U, false));
}

#[test]
fn failed_and_timed_out_buffers_are_refused_even_when_awaiting() {
    let mut p = tracker(&[A, B]);
    p.finish_write_pending(A, T).unwrap();
    p.finish_write_pending(B, U).unwrap();
    p.readiness_failed(T, false).unwrap();
    p.readiness_failed(U, true).unwrap();
    for b in [A, B] {
        for await_readiness in [false, true] {
            assert_eq!(
                p.check_submit_with(OUT, &[b], false, await_readiness),
                Err(PresentError::BufferNotReady(b))
            );
        }
    }
    // Writing again forgets the token and the buffer can be finished anew.
    p.begin_write(A).unwrap();
    assert_eq!(p.readiness(A), None);
    p.finish_write(A).unwrap();
    assert!(p.submit(OUT, &[A], false).is_ok());
}

#[test]
fn unknown_token_changes_nothing() {
    let mut p = tracker(&[A]);
    p.finish_write_pending(A, T).unwrap();
    assert_eq!(p.readiness_signalled(U), 0);
    assert_eq!(p.readiness_failed(U, false), Ok(0));
    assert_eq!(p.readiness_failed(U, true), Ok(0));
    assert_eq!(p.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(drain(&mut p).is_empty());

    // On a model with no token at all, too.
    let mut empty = Presentation::new();
    assert_eq!(empty.readiness_signalled(T), 0);
    assert_eq!(empty.readiness_failed(T, false), Ok(0));
    assert_eq!(empty.check_readiness_failed(T), Ok(()));
    assert!(drain(&mut empty).is_empty());
}

#[test]
fn reused_token_after_signal_is_ignored() {
    let mut p = tracker(&[A, B]);
    p.finish_write_pending(A, T).unwrap();
    assert_eq!(p.readiness_signalled(T), 1);
    // Signalling again, or failing a token that already signalled, is a no-op.
    assert_eq!(p.readiness_signalled(T), 0);
    assert_eq!(p.readiness_failed(T, false), Ok(0));
    assert_eq!(p.readiness(A), None);

    // The same token value used for a new buffer starts pending again.
    p.finish_write_pending(B, T).unwrap();
    assert_eq!(p.readiness(B), Some(ReadinessState::Pending(T)));
    assert_eq!(p.readiness_signalled(T), 1);
    assert_eq!(p.readiness(B), None);
}

#[test]
fn reused_token_after_failure_does_not_revive_the_buffer() {
    let mut p = tracker(&[A]);
    p.finish_write_pending(A, T).unwrap();
    assert_eq!(p.readiness_failed(T, false), Ok(1));
    assert_eq!(p.readiness(A), Some(ReadinessState::Failed(T)));
    // Neither a late signal nor a second failure or timeout changes it.
    assert_eq!(p.readiness_signalled(T), 0);
    assert_eq!(p.readiness_failed(T, false), Ok(0));
    assert_eq!(p.readiness_failed(T, true), Ok(0));
    assert_eq!(p.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(
        p.submit(OUT, &[A], false),
        Err(PresentError::BufferNotReady(A))
    );
}

#[test]
fn one_token_covers_every_buffer_pending_on_it() {
    let mut p = tracker(&[A, B]);
    p.finish_write_pending(A, T).unwrap();
    p.finish_write_pending(B, T).unwrap();
    assert_eq!(p.readiness_signalled(T), 2);
    assert_eq!(p.readiness(A), None);
    assert_eq!(p.readiness(B), None);
}

#[test]
fn plain_finish_write_has_no_token() {
    let mut p = tracker(&[A]);
    assert_eq!(p.readiness(A), None);
    p.finish_write(A).unwrap();
    assert_eq!(p.readiness(A), None);
    // Tokens have nothing to act on.
    assert_eq!(p.readiness_signalled(T), 0);
    assert_eq!(p.readiness_failed(T, true), Ok(0));
    assert_eq!(p.readiness(A), None);
    assert_eq!(p.state(A), Some(BufferState::Ready));
    // Plain submit and awaiting submit behave the same.
    assert_eq!(p.check_submit_with(OUT, &[A], false, true), Ok(()));
    let id = p.submit(OUT, &[A], false).unwrap();
    assert_eq!(p.readiness(A), None);
    p.latched(OUT, id).unwrap();
    assert_eq!(p.readiness(A), None);
}

#[test]
fn unregistered_and_unknown_buffers_have_no_readiness() {
    let mut p = tracker(&[A]);
    assert_eq!(p.readiness(B), None);
    assert_eq!(
        p.finish_write_pending(B, T),
        Err(PresentError::UnknownBuffer(B))
    );
    assert_eq!(p.readiness(B), None);
    p.finish_write_pending(A, T).unwrap();
    p.unregister(A).unwrap();
    assert_eq!(p.readiness(A), None);
    assert_eq!(p.readiness_signalled(T), 0);
}
