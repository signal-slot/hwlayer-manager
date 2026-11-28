//! SoW §7 on the presentation state machine, without a backend.
//!
//! Covers three §7 bullets directly on `composition_core::Presentation`:
//!
//! * no scanout of a partially rendered or unready buffer,
//! * no reuse of a displayed or pending buffer before the backend reports
//!   it safe,
//! * accepted/submitted, latched/presented and released are distinct events.
//!
//! `TABLE` lists every start state against every operation with the exact
//! result, the resulting state, the readiness left behind and the events
//! emitted. It is the specification and reads as the §7 validation rule:
//! a buffer reaches a submission only from `Ready` (with its readiness
//! signalled, or pending for a backend that waits), is never writable while
//! `Submitted` or `Scanning`, and leaves `Submitted`/`Scanning` only through
//! `latched` (replaced frame) or `reset`, each reported by `Released`.
//!
//! `presentation_model.rs` already compares random sequences against a
//! model; this file is the readable, exhaustive counterpart.

use composition_core::{
    BufferId, BufferInfo, BufferState, DisplayEvent, OutputId, PresentError, Presentation,
    ReadinessState, ReadyToken, SubmissionId,
};

const OUT: OutputId = OutputId(0);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const T: ReadyToken = ReadyToken(7);
/// A submission identifier that never exists.
const BOGUS: SubmissionId = SubmissionId(99);

/// Where buffer `A` starts.
#[derive(Clone, Copy, Debug)]
enum Start {
    /// Registered only.
    Writable,
    /// Finished plainly.
    Ready,
    /// Finished with a token that has not signalled.
    ReadyPending,
    /// Finished with a token that failed (refused until rewritten).
    ReadyFailed,
    /// In a pending submission, readiness none.
    Submitted,
    /// In a pending submission accepted by a waiting backend, token pending.
    SubmittedAwaiting,
    /// Latched on screen, no pending submission.
    Scanning,
}

/// The operation applied to `A`.
#[derive(Clone, Copy, Debug)]
enum Op {
    BeginWrite,
    FinishWrite,
    FinishWritePending,
    /// `submit(OUT, [A], replace = false)`.
    Submit,
    /// `submit_with(OUT, [A], replace = false, await_readiness = true)`.
    SubmitAwait,
    /// `submit(OUT, [A], replace = true)`.
    SubmitReplace,
    /// `latched` for the pending submission, or for `BOGUS` if none.
    Latched,
    Reset,
    Unregister,
}

/// Kinds of event, ignoring identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ev {
    Presented,
    Dropped,
    Released,
}

struct Row {
    start: Start,
    op: Op,
    result: Result<(), PresentError>,
    /// State of `A` afterwards; `None` if unregistered.
    state: Option<BufferState>,
    /// Readiness of `A` afterwards.
    readiness: Option<ReadinessState>,
    events: &'static [Ev],
}

use BufferState::{Ready, Scanning, Submitted, Writable};
use Ev::{Dropped, Presented, Released};
use Op::*;
use Start as S;

const NOT_WRITABLE: Result<(), PresentError> = Err(PresentError::BufferNotWritable(A));
const NOT_READY: Result<(), PresentError> = Err(PresentError::BufferNotReady(A));
const IN_USE: Result<(), PresentError> = Err(PresentError::BufferInUse(A));
const BUSY: Result<(), PresentError> = Err(PresentError::Busy(OUT));
const UNEXPECTED: Result<(), PresentError> = Err(PresentError::UnexpectedLatch {
    output: OUT,
    submission: BOGUS,
});
const PENDING: Option<ReadinessState> = Some(ReadinessState::Pending(T));
const FAILED: Option<ReadinessState> = Some(ReadinessState::Failed(T));

const fn row(
    start: Start,
    op: Op,
    result: Result<(), PresentError>,
    state: Option<BufferState>,
    readiness: Option<ReadinessState>,
    events: &'static [Ev],
) -> Row {
    Row {
        start,
        op,
        result,
        state,
        readiness,
        events,
    }
}

#[rustfmt::skip]
const TABLE: &[Row] = &[
    // start               op                  result       state            readiness events
    // --- Writable: being drawn, must never be shown ---
    row(S::Writable,          BeginWrite,         Ok(()),      Some(Writable),  None,    &[]),
    row(S::Writable,          FinishWrite,        Ok(()),      Some(Ready),     None,    &[]),
    row(S::Writable,          FinishWritePending, Ok(()),      Some(Ready),     PENDING, &[]),
    row(S::Writable,          Submit,             NOT_READY,   Some(Writable),  None,    &[]),
    row(S::Writable,          SubmitAwait,        NOT_READY,   Some(Writable),  None,    &[]),
    row(S::Writable,          SubmitReplace,      NOT_READY,   Some(Writable),  None,    &[]),
    row(S::Writable,          Latched,            UNEXPECTED,  Some(Writable),  None,    &[]),
    row(S::Writable,          Reset,              Ok(()),      Some(Writable),  None,    &[]),
    row(S::Writable,          Unregister,         Ok(()),      None,            None,    &[]),
    // --- Ready: complete and idle ---
    row(S::Ready,             BeginWrite,         Ok(()),      Some(Writable),  None,    &[]),
    row(S::Ready,             FinishWrite,        NOT_WRITABLE, Some(Ready),    None,    &[]),
    row(S::Ready,             FinishWritePending, NOT_WRITABLE, Some(Ready),    None,    &[]),
    row(S::Ready,             Submit,             Ok(()),      Some(Submitted), None,    &[]),
    row(S::Ready,             SubmitAwait,        Ok(()),      Some(Submitted), None,    &[]),
    row(S::Ready,             SubmitReplace,      Ok(()),      Some(Submitted), None,    &[]),
    row(S::Ready,             Latched,            UNEXPECTED,  Some(Ready),     None,    &[]),
    row(S::Ready,             Reset,              Ok(()),      Some(Ready),     None,    &[]),
    row(S::Ready,             Unregister,         Ok(()),      None,            None,    &[]),
    // --- Ready, readiness pending: shown only to a backend that waits ---
    row(S::ReadyPending,      BeginWrite,         Ok(()),      Some(Writable),  None,    &[]),
    row(S::ReadyPending,      FinishWrite,        NOT_WRITABLE, Some(Ready),    PENDING, &[]),
    row(S::ReadyPending,      FinishWritePending, NOT_WRITABLE, Some(Ready),    PENDING, &[]),
    row(S::ReadyPending,      Submit,             NOT_READY,   Some(Ready),     PENDING, &[]),
    row(S::ReadyPending,      SubmitAwait,        Ok(()),      Some(Submitted), PENDING, &[]),
    row(S::ReadyPending,      SubmitReplace,      NOT_READY,   Some(Ready),     PENDING, &[]),
    row(S::ReadyPending,      Latched,            UNEXPECTED,  Some(Ready),     PENDING, &[]),
    row(S::ReadyPending,      Reset,              Ok(()),      Some(Ready),     PENDING, &[]),
    row(S::ReadyPending,      Unregister,         Ok(()),      None,            None,    &[]),
    // --- Ready, readiness failed: refused until rewritten ---
    row(S::ReadyFailed,       BeginWrite,         Ok(()),      Some(Writable),  None,    &[]),
    row(S::ReadyFailed,       FinishWrite,        NOT_WRITABLE, Some(Ready),    FAILED,  &[]),
    row(S::ReadyFailed,       FinishWritePending, NOT_WRITABLE, Some(Ready),    FAILED,  &[]),
    row(S::ReadyFailed,       Submit,             NOT_READY,   Some(Ready),     FAILED,  &[]),
    row(S::ReadyFailed,       SubmitAwait,        NOT_READY,   Some(Ready),     FAILED,  &[]),
    row(S::ReadyFailed,       SubmitReplace,      NOT_READY,   Some(Ready),     FAILED,  &[]),
    row(S::ReadyFailed,       Latched,            UNEXPECTED,  Some(Ready),     FAILED,  &[]),
    row(S::ReadyFailed,       Reset,              Ok(()),      Some(Ready),     FAILED,  &[]),
    row(S::ReadyFailed,       Unregister,         Ok(()),      None,            None,    &[]),
    // --- Submitted: accepted, not latched; must not be reused ---
    row(S::Submitted,         BeginWrite,         IN_USE,      Some(Submitted), None,    &[]),
    row(S::Submitted,         FinishWrite,        NOT_WRITABLE, Some(Submitted), None,   &[]),
    row(S::Submitted,         FinishWritePending, NOT_WRITABLE, Some(Submitted), None,   &[]),
    row(S::Submitted,         Submit,             BUSY,        Some(Submitted), None,    &[]),
    row(S::Submitted,         SubmitAwait,        BUSY,        Some(Submitted), None,    &[]),
    // The old submission is dropped; A is in the new one, so not released.
    row(S::Submitted,         SubmitReplace,      Ok(()),      Some(Submitted), None,    &[Dropped]),
    row(S::Submitted,         Latched,            Ok(()),      Some(Scanning),  None,    &[Presented]),
    row(S::Submitted,         Reset,              Ok(()),      Some(Ready),     None,    &[Dropped, Released]),
    row(S::Submitted,         Unregister,         IN_USE,      Some(Submitted), None,    &[]),
    // --- Submitted to a waiting backend, token pending ---
    row(S::SubmittedAwaiting, BeginWrite,         IN_USE,      Some(Submitted), PENDING, &[]),
    row(S::SubmittedAwaiting, FinishWrite,        NOT_WRITABLE, Some(Submitted), PENDING, &[]),
    row(S::SubmittedAwaiting, FinishWritePending, NOT_WRITABLE, Some(Submitted), PENDING, &[]),
    row(S::SubmittedAwaiting, Submit,             NOT_READY,   Some(Submitted), PENDING, &[]),
    row(S::SubmittedAwaiting, SubmitAwait,        BUSY,        Some(Submitted), PENDING, &[]),
    row(S::SubmittedAwaiting, SubmitReplace,      NOT_READY,   Some(Submitted), PENDING, &[]),
    // The backend waited for the token: plainly ready from the latch on.
    row(S::SubmittedAwaiting, Latched,            Ok(()),      Some(Scanning),  None,    &[Presented]),
    row(S::SubmittedAwaiting, Reset,              Ok(()),      Some(Ready),     PENDING, &[Dropped, Released]),
    row(S::SubmittedAwaiting, Unregister,         IN_USE,      Some(Submitted), PENDING, &[]),
    // --- Scanning: on screen; must not be reused ---
    row(S::Scanning,          BeginWrite,         IN_USE,      Some(Scanning),  None,    &[]),
    row(S::Scanning,          FinishWrite,        NOT_WRITABLE, Some(Scanning), None,    &[]),
    row(S::Scanning,          FinishWritePending, NOT_WRITABLE, Some(Scanning), None,    &[]),
    // Showing it again keeps it on screen; it stays in use.
    row(S::Scanning,          Submit,             Ok(()),      Some(Scanning),  None,    &[]),
    row(S::Scanning,          SubmitAwait,        Ok(()),      Some(Scanning),  None,    &[]),
    row(S::Scanning,          SubmitReplace,      Ok(()),      Some(Scanning),  None,    &[]),
    row(S::Scanning,          Latched,            UNEXPECTED,  Some(Scanning),  None,    &[]),
    row(S::Scanning,          Reset,              Ok(()),      Some(Ready),     None,    &[Released]),
    row(S::Scanning,          Unregister,         IN_USE,      Some(Scanning),  None,    &[]),
];

fn tracker(start: Start) -> Presentation {
    let mut p = Presentation::new();
    p.register(A, BufferInfo::default()).unwrap();
    match start {
        S::Writable => {}
        S::Ready | S::Submitted | S::Scanning => p.finish_write(A).unwrap(),
        S::ReadyPending | S::SubmittedAwaiting | S::ReadyFailed => {
            p.finish_write_pending(A, T).unwrap()
        }
    }
    match start {
        S::Submitted | S::SubmittedAwaiting => {
            p.submit_with(OUT, &[A], false, true).unwrap();
        }
        S::Scanning => {
            let id = p.submit(OUT, &[A], false).unwrap();
            p.latched(OUT, id).unwrap();
        }
        S::ReadyFailed => {
            // Failure before any submission: nothing is withdrawn.
            assert_eq!(p.readiness_failed(T, false), Ok(1));
        }
        _ => {}
    }
    drain(&mut p);
    p
}

fn drain(p: &mut Presentation) -> Vec<DisplayEvent> {
    std::iter::from_fn(|| p.poll_event()).collect()
}

fn kind(e: &DisplayEvent) -> Ev {
    match e {
        DisplayEvent::Presented { .. } => Presented,
        DisplayEvent::Dropped { .. } => Dropped,
        DisplayEvent::Released { .. } => Released,
        other => panic!("unexpected event {other:?}"),
    }
}

fn apply(p: &mut Presentation, op: Op) -> Result<(), PresentError> {
    match op {
        BeginWrite => p.begin_write(A),
        FinishWrite => p.finish_write(A),
        FinishWritePending => p.finish_write_pending(A, T),
        Submit => p.submit(OUT, &[A], false).map(drop),
        SubmitAwait => p.submit_with(OUT, &[A], false, true).map(drop),
        SubmitReplace => p.submit(OUT, &[A], true).map(drop),
        Latched => {
            let id = if p.has_pending(OUT) {
                // The pending submission is the one the next id replaced.
                SubmissionId(p.next_submission_id().0 - 1)
            } else {
                BOGUS
            };
            p.latched(OUT, id)
        }
        Reset => p.reset(),
        Unregister => p.unregister(A),
    }
}

#[test]
fn transition_table_is_exhaustive() {
    // Every start against every operation, exactly once.
    let starts = [
        "Writable",
        "Ready",
        "ReadyPending",
        "ReadyFailed",
        "Submitted",
        "SubmittedAwaiting",
        "Scanning",
    ];
    let ops = [
        "BeginWrite",
        "FinishWrite",
        "FinishWritePending",
        "Submit",
        "SubmitAwait",
        "SubmitReplace",
        "Latched",
        "Reset",
        "Unregister",
    ];
    assert_eq!(TABLE.len(), starts.len() * ops.len());
    for s in starts {
        for o in ops {
            let n = TABLE
                .iter()
                .filter(|r| format!("{:?}", r.start) == s && format!("{:?}", r.op) == o)
                .count();
            assert_eq!(n, 1, "{s} x {o}");
        }
    }
}

#[test]
fn every_state_and_operation_gives_the_tabled_outcome() {
    for r in TABLE {
        let mut p = tracker(r.start);
        let what = format!("{:?} --{:?}-->", r.start, r.op);
        let result = apply(&mut p, r.op);
        assert_eq!(result, r.result, "{what} result");
        assert_eq!(p.state(A), r.state, "{what} state");
        assert_eq!(p.readiness(A), r.readiness, "{what} readiness");
        let events: Vec<Ev> = drain(&mut p).iter().map(kind).collect();
        assert_eq!(events, r.events, "{what} events");
    }
}

#[test]
fn a_refused_operation_changes_nothing_else() {
    // A refusal on A must not disturb a second, unrelated buffer or output.
    for r in TABLE.iter().filter(|r| r.result.is_err()) {
        let mut p = tracker(r.start);
        p.register(B, BufferInfo::default()).unwrap();
        p.finish_write(B).unwrap();
        let before = (p.has_pending(OUT), p.on_screen(OUT), p.next_submission_id());
        let _ = apply(&mut p, r.op);
        assert_eq!(
            (p.has_pending(OUT), p.on_screen(OUT), p.next_submission_id()),
            before,
            "{:?} --{:?}-->",
            r.start,
            r.op
        );
        assert_eq!(p.state(B), Some(Ready));
    }
}

// ------------------------------------------------- §7.1 unready never shown

#[test]
fn submit_refuses_a_buffer_being_written() {
    let mut p = Presentation::new();
    p.register(A, BufferInfo::default()).unwrap();
    p.register(B, BufferInfo::default()).unwrap();
    p.finish_write(B).unwrap();
    // One unready buffer spoils a submission that is otherwise fine, and
    // nothing of it is recorded.
    assert_eq!(
        p.submit(OUT, &[B, A], false),
        Err(PresentError::BufferNotReady(A))
    );
    assert_eq!(
        p.check_submit(OUT, &[B, A], false),
        Err(PresentError::BufferNotReady(A))
    );
    assert!(!p.has_pending(OUT));
    assert_eq!(p.state(B), Some(Ready));
    assert!(drain(&mut p).is_empty());
    // Written again after a presentation: unready again.
    p.finish_write(A).unwrap();
    let id = p.submit(OUT, &[A, B], false).unwrap();
    p.latched(OUT, id).unwrap();
    let next = p.submit(OUT, &[B], false).unwrap();
    p.latched(OUT, next).unwrap();
    p.begin_write(A).unwrap();
    assert_eq!(
        p.submit(OUT, &[A], false),
        Err(PresentError::BufferNotReady(A))
    );
}

#[test]
fn submit_refuses_a_buffer_whose_readiness_is_not_signalled() {
    let mut p = Presentation::new();
    p.register(A, BufferInfo::default()).unwrap();
    p.finish_write_pending(A, T).unwrap();
    // Pending: refused for a backend that does not wait, accepted for one
    // that does.
    assert_eq!(
        p.check_submit(OUT, &[A], false),
        Err(PresentError::BufferNotReady(A))
    );
    assert_eq!(p.check_submit_with(OUT, &[A], false, true), Ok(()));
    // Signalled: plainly ready, accepted by both.
    assert_eq!(p.readiness_signalled(T), 1);
    assert_eq!(p.check_submit(OUT, &[A], false), Ok(()));

    // Failed or timed out: refused by both, until rewritten.
    for timed_out in [false, true] {
        let mut p = Presentation::new();
        p.register(A, BufferInfo::default()).unwrap();
        p.finish_write_pending(A, T).unwrap();
        assert_eq!(p.readiness_failed(T, timed_out), Ok(1));
        for wait in [false, true] {
            assert_eq!(
                p.check_submit_with(OUT, &[A], false, wait),
                Err(PresentError::BufferNotReady(A))
            );
        }
        p.begin_write(A).unwrap();
        p.finish_write(A).unwrap();
        assert_eq!(p.check_submit(OUT, &[A], false), Ok(()));
    }
}

#[test]
fn check_submit_agrees_with_submit_on_every_start() {
    for r in TABLE {
        for (replace, wait) in [(false, false), (false, true), (true, false)] {
            let mut p = tracker(r.start);
            let check = p.check_submit_with(OUT, &[A], replace, wait);
            let done = p.submit_with(OUT, &[A], replace, wait).map(drop);
            assert_eq!(check, done, "{:?} replace={replace} wait={wait}", r.start);
        }
    }
}

// ----------------------------------- §7.3 accepted vs latched vs released

#[test]
fn accepted_is_silent_latched_presents_then_releases_replaced_buffers() {
    let mut p = Presentation::new();
    for b in [A, B, BufferId(3)] {
        p.register(b, BufferInfo::default()).unwrap();
        p.finish_write(b).unwrap();
    }
    let first = p.submit(OUT, &[A, B], false).unwrap();
    // Accepted: no event, state Submitted, nothing on screen.
    assert!(drain(&mut p).is_empty());
    assert_eq!(p.state(A), Some(Submitted));
    assert_eq!(p.on_screen(OUT), None);

    p.latched(OUT, first).unwrap();
    // First frame replaces nothing: Presented alone.
    assert_eq!(
        drain(&mut p),
        [DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );
    assert_eq!(p.on_screen(OUT), Some(first));

    let second = p.submit(OUT, &[BufferId(3), B], false).unwrap();
    // Accepted again: A, B still on screen, nothing reported.
    assert!(drain(&mut p).is_empty());
    assert_eq!(p.state(A), Some(Scanning));
    p.latched(OUT, second).unwrap();
    // Presented first, then Released for A only: B is kept by the new frame.
    assert_eq!(
        drain(&mut p),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: second
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert_eq!(p.state(A), Some(Ready));
    assert_eq!(p.state(B), Some(Scanning));
    // A is reusable only now.
    p.begin_write(A).unwrap();
}

#[test]
fn latched_releases_every_replaced_buffer_in_submission_order() {
    let ids = [BufferId(1), BufferId(2), BufferId(3), BufferId(4)];
    let mut p = Presentation::new();
    for b in ids {
        p.register(b, BufferInfo::default()).unwrap();
        p.finish_write(b).unwrap();
    }
    let first = p.submit(OUT, &[ids[0], ids[1], ids[2]], false).unwrap();
    p.latched(OUT, first).unwrap();
    drain(&mut p);
    let second = p.submit(OUT, &[ids[3]], false).unwrap();
    p.latched(OUT, second).unwrap();
    assert_eq!(
        drain(&mut p),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: second
            },
            DisplayEvent::Released { buffer: ids[0] },
            DisplayEvent::Released { buffer: ids[1] },
            DisplayEvent::Released { buffer: ids[2] },
        ]
    );
}

#[test]
fn replaced_pending_submission_is_dropped_never_presented() {
    let mut p = Presentation::new();
    for b in [A, B] {
        p.register(b, BufferInfo::default()).unwrap();
        p.finish_write(b).unwrap();
    }
    let lost = p.submit(OUT, &[A], false).unwrap();
    let kept = p.submit(OUT, &[B], true).unwrap();
    assert_eq!(
        drain(&mut p),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: lost
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert_eq!(p.state(A), Some(Ready));
    p.latched(OUT, kept).unwrap();
    assert_eq!(
        drain(&mut p),
        [DisplayEvent::Presented {
            output: OUT,
            submission: kept
        }]
    );
}

#[test]
fn reset_emits_dropped_for_pending_then_released_once_per_buffer() {
    let other = OutputId(1);
    let mut p = Presentation::new();
    for b in [A, B] {
        p.register(b, BufferInfo::default()).unwrap();
        p.finish_write(b).unwrap();
    }
    // OUT shows A with B pending; `other` shows A as well.
    let shown = p.submit(OUT, &[A], false).unwrap();
    p.latched(OUT, shown).unwrap();
    let shown_other = p.submit(other, &[A], false).unwrap();
    p.latched(other, shown_other).unwrap();
    let pending = p.submit(OUT, &[B, A], false).unwrap();
    drain(&mut p);

    p.reset().unwrap();
    let events = drain(&mut p);
    // Dropped comes first and only for the pending submission; screens
    // that held a frame get no Dropped or Presented.
    assert_eq!(
        events[0],
        DisplayEvent::Dropped {
            output: OUT,
            submission: pending
        }
    );
    let released: Vec<BufferId> = events[1..]
        .iter()
        .map(|e| match e {
            DisplayEvent::Released { buffer } => *buffer,
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(released.len(), 2, "each buffer released exactly once");
    assert!(released.contains(&A) && released.contains(&B));
    // Nothing is on screen or pending, nothing is in use.
    assert_eq!(p.on_screen(OUT), None);
    assert_eq!(p.on_screen(other), None);
    assert!(!p.has_pending(OUT));
    assert_eq!(p.state(A), Some(Ready));
    assert_eq!(p.state(B), Some(Ready));
    // The dropped and the displayed submissions can no longer be latched.
    for (o, s) in [(OUT, pending), (OUT, shown), (other, shown_other)] {
        assert_eq!(
            p.latched(o, s),
            Err(PresentError::UnexpectedLatch {
                output: o,
                submission: s
            })
        );
    }
    // Reset on an idle tracker is silent.
    p.reset().unwrap();
    assert!(drain(&mut p).is_empty());
}

#[test]
fn readiness_failure_drops_a_waiting_submission_without_touching_the_screen() {
    let mut p = Presentation::new();
    p.register(B, BufferInfo::default()).unwrap();
    p.finish_write(B).unwrap();
    let shown = p.submit(OUT, &[B], false).unwrap();
    p.latched(OUT, shown).unwrap();
    p.register(A, BufferInfo::default()).unwrap();
    p.finish_write_pending(A, T).unwrap();
    let waiting = p.submit_with(OUT, &[A], false, true).unwrap();
    drain(&mut p);

    assert_eq!(p.readiness_failed(T, true), Ok(1));
    assert_eq!(
        drain(&mut p),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: waiting
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert_eq!(p.on_screen(OUT), Some(shown));
    assert_eq!(p.state(B), Some(Scanning));
    assert_eq!(p.readiness(A), Some(ReadinessState::TimedOut(T)));
}

#[test]
fn latch_timeout_leaves_the_buffer_protected() {
    let mut p = Presentation::new();
    p.register(A, BufferInfo::default()).unwrap();
    p.finish_write(A).unwrap();
    p.set_time(10);
    let id = p.submit(OUT, &[A], false).unwrap();
    p.set_time(30);
    p.report_overdue(20);
    assert_eq!(
        drain(&mut p),
        [DisplayEvent::LatchTimeout {
            output: OUT,
            submission: id
        }]
    );
    // The hardware may still latch: the buffer is not reusable.
    assert_eq!(p.begin_write(A), Err(PresentError::BufferInUse(A)));
    assert_eq!(p.unregister(A), Err(PresentError::BufferInUse(A)));
}

#[test]
fn foreign_events_keep_their_order_in_the_queue() {
    let mut p = Presentation::new();
    p.push_event(DisplayEvent::DeviceLost).unwrap();
    p.push_event(DisplayEvent::CapabilitiesChanged).unwrap();
    assert!(!p.events_empty());
    assert_eq!(p.poll_event(), Some(DisplayEvent::DeviceLost));
    assert_eq!(p.poll_event(), Some(DisplayEvent::CapabilitiesChanged));
    assert_eq!(p.poll_event(), None);
    assert!(p.events_empty());
}
