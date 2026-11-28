//! What the engine's trace shows for pending, signalled, failed and timed-out
//! readiness (docs/sync-fences.md §3.1) on the fake backend. Host tests only.
//!
//! These tests pin today's behaviour. No trace event kind is specific to
//! readiness.
//!
//! A frame refused because a buffer is not ready is traced as `Check`,
//! `Validate(Ok)` and `Commit(Err(Present(BufferNotReady(buffer))))`: the
//! refusal is visible, and only the error value tells it from another refusal.
//!
//! Gap, for the trace design: the trace has no entry for a readiness change
//! (pending, signalled, failed, timed out), and a withdrawn submission (failed
//! or timed-out token) is `Dropped(.., Replaced)`, the same as a submission
//! another frame replaced. A timeout cannot be told from an explicit failure.

#![forbid(unsafe_code)]

use composition_core::{
    BufferId, BufferInfo, Capabilities, DropReason, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadyToken, Rect, Size, SubmissionId, Trace, TraceEvent, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const T: ReadyToken = ReadyToken(5);
const U: ReadyToken = ReadyToken(6);

/// Owned copy of a [`TraceEvent`], reduced to its kind and key data.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Check,
    Validate(bool),
    Commit(Result<SubmissionId, Error>),
    Latched(SubmissionId),
    Released(BufferId, Option<SubmissionId>),
    Dropped(SubmissionId, DropReason),
    LatchTimeout(SubmissionId),
    Other,
}

#[derive(Default)]
struct Recorder(Vec<Ev>);

impl Trace for Recorder {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        self.0.push(match event {
            TraceEvent::Check { .. } => Ev::Check,
            TraceEvent::Validate { result, .. } => Ev::Validate(result.is_ok()),
            TraceEvent::Commit { result, .. } => Ev::Commit(result),
            TraceEvent::Latched { submission, .. } => Ev::Latched(submission),
            TraceEvent::Released { buffer, submission } => Ev::Released(buffer, submission),
            TraceEvent::Dropped {
                submission, reason, ..
            } => Ev::Dropped(submission, reason),
            TraceEvent::LatchTimeout { submission, .. } => Ev::LatchTimeout(submission),
            _ => Ev::Other,
        });
    }
}

type Eng = Engine<FakeBackend, Recorder>;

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

fn engine(waits: bool) -> Eng {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend).with_trace(Recorder::default());
    for b in [A, B] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        e.register_buffer(b, info).unwrap();
    }
    e
}

fn show(e: &mut Eng, b: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(b, FULL, FULL, 0)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(e: &mut Eng) {
    while e.poll_event().unwrap().is_some() {}
}

fn log(e: &Eng) -> Vec<Ev> {
    e.trace().0.clone()
}

fn count(log: &[Ev], f: impl Fn(&Ev) -> bool) -> usize {
    log.iter().filter(|e| f(e)).count()
}

/// The entries of one frame refused for `b`.
fn refused(b: BufferId) -> [Ev; 3] {
    [Ev::Check, Ev::Validate(true), Ev::Commit(not_ready(b))]
}

fn not_ready(b: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(b)))
}

#[test]
fn pending_refusal_is_a_commit_error_in_the_trace() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(show(&mut e, A), not_ready(A));
    drain(&mut e);
    assert_eq!(log(&e), refused(A));
    e.backend_mut().vsync();
    drain(&mut e);
    assert_eq!(log(&e), refused(A));
}

#[test]
fn signalled_token_allows_the_frame_and_it_traces_like_any_other() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert!(show(&mut e, A).is_err());
    assert_eq!(e.readiness_signalled(T), 1);
    // Signalling itself adds no entry.
    assert_eq!(log(&e), refused(A));
    let s = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    let all = log(&e);
    assert_eq!(all[..3], refused(A));
    let l = all[3..].to_vec();
    assert_eq!(
        count(&l, |x| matches!(x, Ev::Commit(Ok(id)) if *id == s)),
        1
    );
    assert_eq!(count(&l, |x| *x == Ev::Latched(s)), 1);
    assert_eq!(count(&l, |x| matches!(x, Ev::Dropped(..))), 0);
    assert_eq!(count(&l, |x| matches!(x, Ev::Validate(false))), 0);

    // The same frame without a token: identical trace.
    let mut plain = engine(false);
    plain.finish_write(A).unwrap();
    show(&mut plain, A).unwrap();
    plain.backend_mut().vsync();
    drain(&mut plain);
    assert_eq!(log(&plain), l);
}

#[test]
fn waiting_backend_commits_with_pending_token_then_failure_drops_it() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let s = show(&mut e, A).unwrap();
    assert!(matches!(log(&e).last(), Some(Ev::Commit(Ok(id))) if *id == s));
    let before = log(&e).len();

    assert_eq!(e.readiness_failed(T), Ok(1));
    drain(&mut e);
    let l = log(&e);
    // Gap: same reason as a replaced submission; no readiness marker.
    assert_eq!(
        &l[before..],
        [
            Ev::Dropped(s, DropReason::Replaced),
            Ev::Released(A, Some(s))
        ]
    );
    assert_eq!(count(&l, |x| matches!(x, Ev::Latched(_))), 0);

    // The failed buffer is refused again, still without a trace entry.
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(log(&e)[l.len()..], refused(A));
}

#[test]
fn failure_with_nothing_submitted_adds_no_entry() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));
    drain(&mut e);
    // The failure itself adds no entry; only the refused frame does.
    assert_eq!(log(&e), []);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(log(&e), refused(A));
    // An unknown token changes nothing either.
    assert_eq!(e.readiness_failed(U), Ok(0));
    assert_eq!(log(&e), refused(A));
}

#[test]
fn timeout_is_a_drop_identical_to_failure_in_the_trace() {
    let run = |timeout: bool| {
        let mut e = engine(true);
        e.set_readiness_timeout(Some(10));
        e.advance_time(0);
        e.finish_write_pending(A, T).unwrap();
        let s = show(&mut e, A).unwrap();
        if timeout {
            e.advance_time(9);
            assert_eq!(count(&log(&e), |x| matches!(x, Ev::Dropped(..))), 0);
            e.advance_time(10);
        } else {
            assert_eq!(e.readiness_failed(T), Ok(1));
        }
        drain(&mut e);
        (s, log(&e))
    };
    let (s, timed) = run(true);
    let (_, failed) = run(false);
    assert_eq!(
        count(&timed, |x| *x == Ev::Dropped(s, DropReason::Replaced)),
        1
    );
    assert_eq!(count(&timed, |x| matches!(x, Ev::LatchTimeout(_))), 0);
    // Gap: the trace cannot tell a timeout from an explicit failure.
    assert_eq!(timed, failed);
}

#[test]
fn signal_after_a_drop_adds_nothing() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    show(&mut e, A).unwrap();
    e.readiness_failed(T).unwrap();
    drain(&mut e);
    let n = log(&e).len();
    assert_eq!(e.readiness_signalled(T), 0);
    drain(&mut e);
    assert_eq!(log(&e).len(), n);
}

#[test]
fn only_the_submission_with_the_failed_token_is_dropped() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write_pending(B, U).unwrap();
    let sa = show(&mut e, A).unwrap();
    let sb = show(&mut e, B).unwrap();
    // The fake replaces the pending A when B is committed.
    let l = log(&e);
    assert_eq!(
        count(&l, |x| *x == Ev::Dropped(sa, DropReason::Replaced)),
        1
    );
    let before = l.len();
    assert_eq!(e.readiness_failed(U), Ok(1));
    drain(&mut e);
    let l = log(&e);
    assert_eq!(
        count(&l[before..], |x| *x
            == Ev::Dropped(sb, DropReason::Replaced)),
        1
    );
    assert_eq!(count(&l[before..], |x| matches!(x, Ev::Dropped(..))), 1);
    assert_eq!(count(&l, |x| matches!(x, Ev::Latched(_))), 0);
}
