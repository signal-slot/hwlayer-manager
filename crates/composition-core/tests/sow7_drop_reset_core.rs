//! SoW §7 bullets 4 and 5 at core level: dropped/replaced pending
//! submissions, latch, reset and overdue latch, on `Presentation` alone.
//!
//! No backend and no fake: the tracker is driven directly and every event it
//! queues is drained and compared. Fake-level counterparts live in
//! `composition-fake/tests` (`sow7_missing_latch.rs`, `sow7_backend_reset.rs`).

use composition_core::{
    BufferId, BufferInfo, BufferState, DisplayEvent, OutputId, Presentation, SubmissionId,
};

const OUT: OutputId = OutputId(0);
const OUT2: OutputId = OutputId(1);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

fn tracker(ready: &[BufferId]) -> Presentation {
    let mut p = Presentation::new();
    for b in ready {
        p.register(*b, BufferInfo::default()).unwrap();
        p.finish_write(*b).unwrap();
    }
    p
}

fn drain(p: &mut Presentation) -> Vec<DisplayEvent> {
    core::iter::from_fn(|| p.poll_event()).collect()
}

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

fn dropped(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped { output, submission }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn timeout(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::LatchTimeout { output, submission }
}

/// SoW §7.4: replacing a pending submission reports `Dropped` for the
/// replaced id, releases its buffer, and that id is never `Presented`.
#[test]
fn replaced_pending_is_dropped_and_never_presented() {
    let mut p = tracker(&[A, B]);
    let s1 = p.submit_with(OUT, &[A], false, false).unwrap();
    let s2 = p.submit_with(OUT, &[B], true, false).unwrap();
    assert_ne!(s1, s2);
    assert_eq!(drain(&mut p), vec![dropped(OUT, s1), released(A)]);
    assert!(p.has_pending(OUT));
    assert_eq!(p.on_screen(OUT), None);
    assert_eq!(p.state(A), Some(BufferState::Ready));
    assert_eq!(p.state(B), Some(BufferState::Submitted));

    // The dropped id can no longer be latched.
    assert!(p.latched(OUT, s1).is_err());
    assert!(drain(&mut p).is_empty());

    p.latched(OUT, s2).unwrap();
    assert_eq!(drain(&mut p), vec![presented(OUT, s2)]);
    assert_eq!(p.on_screen(OUT), Some(s2));
    assert!(!p.has_pending(OUT));
}

/// SoW §7.4: a replacement that shares a buffer with the dropped submission
/// does not release the shared buffer (still in use), only the unshared one.
#[test]
fn replacement_sharing_a_buffer_releases_only_the_unshared_one() {
    let mut p = tracker(&[A, B, C]);
    let s1 = p.submit(OUT, &[A, B], false).unwrap();
    let _s2 = p.submit(OUT, &[B, C], true).unwrap();
    assert_eq!(drain(&mut p), vec![dropped(OUT, s1), released(A)]);
    assert_eq!(p.state(B), Some(BufferState::Submitted));
}

/// SoW §7.4: without `replace_pending` a second submission is refused, and
/// nothing is dropped silently.
#[test]
fn busy_submit_drops_nothing() {
    let mut p = tracker(&[A, B]);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    assert!(p.submit(OUT, &[B], false).is_err());
    assert!(drain(&mut p).is_empty());
    assert!(p.has_pending(OUT));
    assert_eq!(p.state(B), Some(BufferState::Ready));
    p.latched(OUT, s1).unwrap();
    assert_eq!(drain(&mut p), vec![presented(OUT, s1)]);
}

/// SoW §7.4: submissions that were never latched are `Dropped`, so the
/// event stream never implies every submission reached the screen.
#[test]
fn every_submission_ends_presented_or_dropped() {
    let mut p = tracker(&[A, B, C]);
    let s1 = p.submit(OUT, &[A], true).unwrap();
    let s2 = p.submit(OUT, &[B], true).unwrap();
    let s3 = p.submit(OUT, &[C], true).unwrap();
    p.latched(OUT, s3).unwrap();
    let events = drain(&mut p);
    for id in [s1, s2] {
        assert!(events.contains(&dropped(OUT, id)));
        assert!(!events.contains(&presented(OUT, id)));
    }
    assert!(events.contains(&presented(OUT, s3)));
    assert!(!events.contains(&dropped(OUT, s3)));
}

/// SoW §7.4: `latched` moves pending to on-screen, emits `Presented`, and
/// releases the previous on-screen buffer exactly once.
#[test]
fn latched_moves_buffers_and_releases_previous() {
    let mut p = tracker(&[A, B]);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    assert_eq!(p.state(A), Some(BufferState::Submitted));
    p.latched(OUT, s1).unwrap();
    assert_eq!(drain(&mut p), vec![presented(OUT, s1)]);
    assert_eq!(p.state(A), Some(BufferState::Scanning));
    assert_eq!(p.on_screen(OUT), Some(s1));
    assert!(!p.has_pending(OUT));

    let s2 = p.submit(OUT, &[B], false).unwrap();
    assert_eq!(p.state(A), Some(BufferState::Scanning));
    assert_eq!(p.on_screen(OUT), Some(s1));
    assert!(p.has_pending(OUT));
    p.latched(OUT, s2).unwrap();
    assert_eq!(drain(&mut p), vec![presented(OUT, s2), released(A)]);
    assert_eq!(p.state(A), Some(BufferState::Ready));
    assert_eq!(p.state(B), Some(BufferState::Scanning));
    assert_eq!(p.on_screen(OUT), Some(s2));
    assert!(!p.has_pending(OUT));
}

/// SoW §7.4: a buffer shown again by the next frame is not released at latch.
#[test]
fn latched_keeps_a_buffer_the_next_frame_still_uses() {
    let mut p = tracker(&[A, B]);
    let s1 = p.submit(OUT, &[A, B], false).unwrap();
    p.latched(OUT, s1).unwrap();
    drain(&mut p);
    let s2 = p.submit(OUT, &[B], false).unwrap();
    p.latched(OUT, s2).unwrap();
    assert_eq!(drain(&mut p), vec![presented(OUT, s2), released(A)]);
    assert_eq!(p.state(B), Some(BufferState::Scanning));
}

/// SoW §7.4: a latch for an unknown output or a stale/unknown id is
/// refused and changes nothing.
#[test]
fn unexpected_latch_changes_nothing() {
    let mut p = tracker(&[A]);
    assert!(p.latched(OUT, SubmissionId(99)).is_err());
    let s1 = p.submit(OUT, &[A], false).unwrap();
    assert!(p.latched(OUT2, s1).is_err());
    assert!(p.latched(OUT, SubmissionId(99)).is_err());
    assert!(drain(&mut p).is_empty());
    assert!(p.has_pending(OUT));
    assert_eq!(p.on_screen(OUT), None);
    assert_eq!(p.state(A), Some(BufferState::Submitted));
}

/// SoW §7.5: `reset` with a pending and an on-screen buffer emits `Dropped`
/// for the pending submission, then `Released` for every buffer in use, and
/// leaves every buffer reusable.
#[test]
fn reset_drops_pending_and_releases_all() {
    let mut p = tracker(&[A, B]);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    p.latched(OUT, s1).unwrap();
    let s2 = p.submit(OUT, &[B], false).unwrap();
    drain(&mut p);

    p.reset().unwrap();
    assert_eq!(
        drain(&mut p),
        vec![dropped(OUT, s2), released(B), released(A)]
    );
    assert_eq!(p.on_screen(OUT), None);
    assert!(!p.has_pending(OUT));
    assert_eq!(p.state(A), Some(BufferState::Ready));
    assert_eq!(p.state(B), Some(BufferState::Ready));

    // Reusable: writable again, and submittable again.
    p.begin_write(A).unwrap();
    p.finish_write(A).unwrap();
    let s3 = p.submit(OUT, &[A, B], false).unwrap();
    assert_ne!(s3, s2);
    // The pre-reset pending id cannot be latched afterwards.
    assert!(p.latched(OUT, s2).is_err());
    p.latched(OUT, s3).unwrap();
    assert_eq!(drain(&mut p), vec![presented(OUT, s3)]);
}

/// SoW §7.5: with several outputs, `reset` drops every pending submission,
/// releases each buffer exactly once, and does not report an on-screen
/// submission as dropped.
#[test]
fn reset_covers_every_output_and_releases_each_buffer_once() {
    let mut p = tracker(&[A, B, C]);
    let s1 = p.submit(OUT, &[A, B], false).unwrap();
    p.latched(OUT, s1).unwrap();
    let s2 = p.submit(OUT, &[B], false).unwrap();
    let s3 = p.submit(OUT2, &[C], false).unwrap();
    drain(&mut p);
    p.reset().unwrap();
    let events = drain(&mut p);
    for b in [A, B, C] {
        assert_eq!(events.iter().filter(|e| **e == released(b)).count(), 1);
    }
    assert!(events.contains(&dropped(OUT, s2)));
    assert!(events.contains(&dropped(OUT2, s3)));
    assert!(!events.contains(&dropped(OUT, s1)));
    assert!(!p.has_pending(OUT) && !p.has_pending(OUT2));
    assert_eq!(p.on_screen(OUT), None);
    assert_eq!(p.on_screen(OUT2), None);
    for b in [A, B, C] {
        assert_eq!(p.state(b), Some(BufferState::Ready));
    }
}

/// SoW §7.5: `reset` on an idle tracker emits nothing.
#[test]
fn reset_when_idle_emits_nothing() {
    let mut p = tracker(&[A]);
    p.reset().unwrap();
    assert!(drain(&mut p).is_empty());
    assert_eq!(p.state(A), Some(BufferState::Ready));
}

/// SoW §7.5: an overdue latch is reported once as `LatchTimeout` and
/// releases nothing; the submission stays pending and can still latch.
#[test]
fn overdue_latch_reports_once_and_releases_nothing() {
    let mut p = tracker(&[A]);
    p.set_time(100);
    let s1 = p.submit(OUT, &[A], false).unwrap();

    p.set_time(109);
    p.report_overdue(10);
    assert!(drain(&mut p).is_empty(), "not yet overdue");

    p.set_time(110);
    p.report_overdue(10);
    assert_eq!(drain(&mut p), vec![timeout(OUT, s1)]);
    // Nothing released or dropped; state unchanged.
    assert!(p.has_pending(OUT));
    assert_eq!(p.on_screen(OUT), None);
    assert_eq!(p.state(A), Some(BufferState::Submitted));

    // Reported once per submission.
    p.set_time(500);
    p.report_overdue(10);
    assert!(drain(&mut p).is_empty());

    // The late latch still works.
    p.latched(OUT, s1).unwrap();
    assert_eq!(drain(&mut p), vec![presented(OUT, s1)]);
    assert_eq!(p.state(A), Some(BufferState::Scanning));
}

/// SoW §7.5: a replacement submission gets its own timeout, and a
/// timed-out submission that is replaced is still reported `Dropped`.
#[test]
fn overdue_then_replaced_is_dropped_and_new_one_has_own_timeout() {
    let mut p = tracker(&[A, B]);
    p.set_time(0);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    p.set_time(50);
    p.report_overdue(10);
    assert_eq!(drain(&mut p), vec![timeout(OUT, s1)]);

    let s2 = p.submit(OUT, &[B], true).unwrap();
    assert_eq!(drain(&mut p), vec![dropped(OUT, s1), released(A)]);
    p.report_overdue(10);
    assert!(drain(&mut p).is_empty(), "new submission stamped at 50");
    p.set_time(60);
    p.report_overdue(10);
    assert_eq!(drain(&mut p), vec![timeout(OUT, s2)]);
}

/// SoW §7.5: nothing pending means nothing to report overdue; an on-screen
/// frame is never overdue.
#[test]
fn no_timeout_without_pending_submission() {
    let mut p = tracker(&[A]);
    p.set_time(0);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    p.latched(OUT, s1).unwrap();
    drain(&mut p);
    p.set_time(1_000_000);
    p.report_overdue(1);
    assert!(drain(&mut p).is_empty());
    assert_eq!(p.on_screen(OUT), Some(s1));
}

/// SoW §7.5: after an overdue report, `reset` still drops the submission
/// and releases its buffer.
#[test]
fn reset_after_overdue_drops_and_releases() {
    let mut p = tracker(&[A]);
    p.set_time(0);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    p.set_time(10);
    p.report_overdue(5);
    drain(&mut p);
    p.reset().unwrap();
    assert_eq!(drain(&mut p), vec![dropped(OUT, s1), released(A)]);
    assert_eq!(p.state(A), Some(BufferState::Ready));
    assert!(!p.has_pending(OUT));
}
