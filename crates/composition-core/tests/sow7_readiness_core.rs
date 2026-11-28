//! SoW §7.8 at core level: "Provide a deterministic fallback policy on
//! producer failure", for buffers finished with a readiness token.
//!
//! `Presentation` is driven directly, and `Engine` through a minimal stub
//! `DisplayBackend` defined here (one output, one plane; no composition-fake).
//! Every scenario is run twice and its observations compared, so that the
//! fallback is the same each time. Behaviour recorded 'as found' is marked.
//! Nothing here was observed on hardware.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError,
    Presentation, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Transform, Zpos,
};
use std::collections::VecDeque;

const OUT: OutputId = OutputId(0);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const T: ReadyToken = ReadyToken(7);
const U: ReadyToken = ReadyToken(8);
const W: u32 = 64;
const H: u32 = 64;

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(W, H),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

// ---------------------------------------------------------------- stub ---

#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    Check,
    SetReadiness(BufferId, ReadyToken),
    Commit(SubmissionId),
    ClearReadiness(BufferId),
    ReadinessFailed(ReadyToken),
}

struct Stub {
    waits: bool,
    events: VecDeque<BackendEvent>,
    calls: Vec<Call>,
}

impl Stub {
    fn new(waits: bool) -> Self {
        Self {
            waits,
            events: VecDeque::new(),
            calls: Vec::new(),
        }
    }

    fn commits(&self) -> usize {
        self.calls
            .iter()
            .filter(|c| matches!(c, Call::Commit(_)))
            .count()
    }
}

impl DisplayBackend for Stub {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(W, H),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(1),
            kind: PlaneKind::Primary,
            outputs: 1,
            scaling: None,
            plane_alpha: false,
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Fixed(0),
            full_output_only: true,
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
        caps.replace_pending = true;
    }

    fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        self.calls.push(Call::Check);
        Ok(())
    }

    fn commit(&mut self, s: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        self.calls.push(Call::Commit(s));
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }

    fn waits_for_readiness(&self) -> bool {
        self.waits
    }

    fn set_readiness(&mut self, b: BufferId, t: ReadyToken) -> Result<(), BackendError> {
        self.calls.push(Call::SetReadiness(b, t));
        Ok(())
    }

    fn clear_readiness(&mut self, b: BufferId) {
        self.calls.push(Call::ClearReadiness(b));
    }

    fn readiness_failed(&mut self, t: ReadyToken) {
        self.calls.push(Call::ReadinessFailed(t));
    }
}

fn engine(waits: bool) -> Engine<Stub> {
    let mut e = Engine::new(Stub::new(waits));
    e.register_buffer(A, info()).unwrap();
    e.register_buffer(B, info()).unwrap();
    e
}

fn present(e: &mut Engine<Stub>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(
        buffer,
        Rect::new(0, 0, W, H),
        Rect::new(0, 0, W, H),
        0,
    )];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    e.present(&frame)
}

fn drain(e: &mut Engine<Stub>) -> Vec<DisplayEvent> {
    let mut out = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        out.push(ev);
    }
    out
}

/// Shows `buffer` plainly (no token) and latches it, then clears events.
fn show(e: &mut Engine<Stub>, buffer: BufferId) -> SubmissionId {
    e.begin_write(buffer).unwrap();
    e.finish_write(buffer).unwrap();
    let id = present(e, buffer).unwrap();
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission: id,
    });
    assert_eq!(
        drain(e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: id
        }]
    );
    id
}

// ------------------------------------------------- Presentation level ---

fn pres() -> Presentation {
    let mut p = Presentation::new();
    p.register(A, info()).unwrap();
    p.register(B, info()).unwrap();
    p
}

fn pdrain(p: &mut Presentation) -> Vec<DisplayEvent> {
    std::iter::from_fn(|| p.poll_event()).collect()
}

/// §7.8: a buffer with a pending token is not submitted (the submission is
/// refused and nothing is queued) until the token signals; after the signal
/// it is submitted normally.
#[test]
fn sow7_8_pending_buffer_is_not_submitted_before_signal() {
    let mut p = pres();
    p.begin_write(A).unwrap();
    p.finish_write_pending(A, T).unwrap();
    assert_eq!(p.state(A), Some(BufferState::Ready));
    assert_eq!(p.readiness(A), Some(ReadinessState::Pending(T)));
    for _ in 0..2 {
        assert_eq!(
            p.submit(OUT, &[A], false),
            Err(PresentError::BufferNotReady(A))
        );
        assert!(!p.has_pending(OUT));
        assert_eq!(p.on_screen(OUT), None);
    }
    assert!(pdrain(&mut p).is_empty());
    assert_eq!(p.readiness_signalled(T), 1);
    let id = p.submit(OUT, &[A], false).unwrap();
    p.latched(OUT, id).unwrap();
    assert_eq!(p.on_screen(OUT), Some(id));
}

/// One failure scenario at presentation level; returns every observation.
fn presentation_failure_run(timed_out: bool) -> Vec<String> {
    let mut p = pres();
    let mut log = Vec::new();
    // B is on screen.
    p.finish_write(B).unwrap();
    let shown = p.submit(OUT, &[B], false).unwrap();
    p.latched(OUT, shown).unwrap();
    pdrain(&mut p);
    // A waits for T, submitted for a waiting backend.
    p.finish_write_pending(A, T).unwrap();
    let waiting = p.submit_with(OUT, &[A], false, true).unwrap();
    log.push(format!("fail -> {:?}", p.readiness_failed(T, timed_out)));
    log.push(format!("events {:?}", pdrain(&mut p)));
    log.push(format!("on_screen {:?}", p.on_screen(OUT)));
    log.push(format!("pending {}", p.has_pending(OUT)));
    log.push(format!("A {:?} {:?}", p.state(A), p.readiness(A)));
    log.push(format!("B {:?} {:?}", p.state(B), p.readiness(B)));
    assert_eq!(p.on_screen(OUT), Some(shown));
    assert_ne!(waiting, shown);
    log
}

/// §7.8: a failed token yields the same events and states every time: the
/// waiting submission is Dropped, its buffer Released, the displayed frame
/// stays, and the buffer is Failed/TimedOut and refused until rewritten.
#[test]
fn sow7_8_failed_token_is_deterministic_at_presentation_level() {
    let first = presentation_failure_run(false);
    assert_eq!(first, presentation_failure_run(false));
    assert!(first[0].contains("Ok(1)"));
    assert!(first[1].contains("Dropped") && first[1].contains("Released"));
    assert!(first[4].contains("Failed(ReadyToken(7))"));
    let timed = presentation_failure_run(true);
    assert_eq!(timed, presentation_failure_run(true));
    assert!(timed[4].contains("TimedOut(ReadyToken(7))"));
    // As found: the failure and the timeout differ only in the recorded state.
    assert_eq!(first[..4], timed[..4]);
}

/// §7.8: unknown and already-resolved tokens. As found: signalling or failing
/// them is a no-op returning 0 (no error, no event); a signal after a failure
/// does not revive the buffer; a second failure does not re-report.
#[test]
fn sow7_8_unknown_or_resolved_token_is_a_noop_at_presentation_level() {
    let mut p = pres();
    assert_eq!(p.readiness_signalled(U), 0);
    assert_eq!(p.readiness_failed(U, false), Ok(0));
    p.finish_write_pending(A, T).unwrap();
    let id = p.submit_with(OUT, &[A], false, true).unwrap();
    assert_eq!(p.readiness_failed(T, false), Ok(1));
    assert_eq!(
        pdrain(&mut p),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: id
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    // Already resolved.
    assert_eq!(p.readiness_failed(T, false), Ok(0));
    assert_eq!(p.readiness_failed(T, true), Ok(0));
    assert_eq!(p.readiness_signalled(T), 0);
    assert!(pdrain(&mut p).is_empty());
    assert_eq!(p.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(
        p.check_submit(OUT, &[A], false),
        Err(PresentError::BufferNotReady(A))
    );
    // A signalled token cannot fail afterwards either.
    p.begin_write(A).unwrap();
    p.finish_write_pending(A, U).unwrap();
    assert_eq!(p.readiness_signalled(U), 1);
    assert_eq!(p.readiness_failed(U, false), Ok(0));
    assert_eq!(p.readiness(A), None);
    assert!(p.check_submit(OUT, &[A], false).is_ok());
}

/// §7.8: one token shared by several buffers fails them all at once; with no
/// submission waiting on it, only the buffers are marked and no event is
/// queued.
#[test]
fn sow7_8_shared_token_fails_every_buffer() {
    let mut p = pres();
    p.finish_write_pending(A, T).unwrap();
    p.finish_write_pending(B, T).unwrap();
    assert_eq!(p.readiness_failed(T, false), Ok(2));
    assert!(pdrain(&mut p).is_empty());
    assert_eq!(p.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(p.readiness(B), Some(ReadinessState::Failed(T)));
}

// -------------------------------------------------------- Engine level ---

/// Observations of one engine scenario.
fn engine_failure_run(waits: bool, timeout: bool) -> Vec<String> {
    let mut e = engine(waits);
    let mut log = Vec::new();
    show(&mut e, B);
    e.begin_write(A).unwrap();
    e.advance_time(100);
    e.finish_write_pending(A, T).unwrap();
    let calls_before = e.backend().calls.len();
    let submitted = present(&mut e, A);
    log.push(format!("present -> {submitted:?}"));
    if timeout {
        e.set_readiness_timeout(Some(50));
        e.advance_time(149);
        log.push(format!("t149 {:?}", e.readiness(A)));
        e.advance_time(150);
    } else {
        log.push(format!("fail -> {:?}", e.readiness_failed(T)));
    }
    log.push(format!("events {:?}", drain(&mut e)));
    log.push(format!("A {:?} {:?}", e.buffer_state(A), e.readiness(A)));
    log.push(format!("B {:?}", e.buffer_state(B)));
    log.push(format!("calls {:?}", &e.backend().calls[calls_before..]));
    // The displayed frame stays: B is still scanning and not reusable.
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.begin_write(B), Err(PresentError::BufferInUse(B).into()));
    log
}

/// §7.8: without a waiting backend a pending buffer is refused by the engine
/// and never committed, nor is the token given to the backend, until the
/// token signals.
#[test]
fn sow7_8_engine_never_commits_a_pending_buffer_for_a_non_waiting_backend() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    let r = present(&mut e, A);
    assert_eq!(r, Err(PresentError::BufferNotReady(A).into()));
    assert_eq!(e.backend().commits(), 0);
    assert!(!e
        .backend()
        .calls
        .iter()
        .any(|c| matches!(c, Call::SetReadiness(..))));
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness_signalled(T), 1);
    // A non-waiting backend is never told about readiness.
    assert!(!e
        .backend()
        .calls
        .iter()
        .any(|c| matches!(c, Call::ClearReadiness(_))));
    present(&mut e, A).unwrap();
    assert_eq!(e.backend().commits(), 1);
}

/// §7.8: a waiting backend gets the token before check and commit and may
/// hold the commit; the buffer is not scanned until the backend reports the
/// latch.
#[test]
fn sow7_8_waiting_backend_holds_the_commit_until_latch() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let id = present(&mut e, A).unwrap();
    assert!(e.backend().calls.contains(&Call::SetReadiness(A, T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(
        drain(&mut e).is_empty(),
        "nothing is scanned before a latch"
    );
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission: id,
    });
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: id
        }]
    );
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(e.readiness(A), None, "the latch proves readiness");
}

/// §7.8: the same failure run twice gives the same events, states and
/// backend calls, for a waiting backend, via `readiness_failed` and via the
/// readiness timeout. The displayed buffer stays on screen and the failed
/// submission is never reported as presented.
#[test]
fn sow7_8_engine_failure_is_deterministic() {
    for timeout in [false, true] {
        let first = engine_failure_run(true, timeout);
        assert_eq!(
            first,
            engine_failure_run(true, timeout),
            "timeout={timeout}"
        );
        assert!(first.iter().any(|l| l.contains("Dropped")));
        assert!(first
            .iter()
            .any(|l| l.contains("ReadinessFailed(ReadyToken(7))")));
        assert!(!first.iter().any(|l| l.contains("Presented")));
    }
}

/// §7.8: as found, a readiness timeout behaves like a failure (same events
/// and backend calls) and differs only in the state it leaves: `TimedOut`
/// instead of `Failed`. Not expired one tick early.
#[test]
fn sow7_8_timeout_behaves_like_failure() {
    let failed = engine_failure_run(true, false);
    let timed = engine_failure_run(true, true);
    assert!(timed[1].contains("t149 Some(Pending(ReadyToken(7)))"));
    let tail = |l: &[String]| -> Vec<String> {
        l[l.len() - 4..]
            .iter()
            .map(|s| s.replace("TimedOut", "X").replace("Failed", "X"))
            .collect()
    };
    assert_eq!(tail(&failed), tail(&timed));
    assert!(failed[failed.len() - 3].contains("Failed("));
    assert!(timed[timed.len() - 3].contains("TimedOut("));
}

/// §7.8: as found, with a non-waiting backend a failed token makes no backend
/// call and queues no event (nothing was submitted); the buffer is refused
/// until rewritten, and a later signal is a no-op.
#[test]
fn sow7_8_failure_with_non_waiting_backend_only_marks_the_buffer() {
    let mut e = engine(false);
    show(&mut e, B);
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    let calls = e.backend().calls.len();
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().calls.len(), calls);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(
        present(&mut e, A),
        Err(PresentError::BufferNotReady(A).into())
    );
    // Rewriting recovers.
    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    present(&mut e, A).unwrap();
}

/// §7.8: unknown or already-resolved tokens at engine level are no-ops that
/// return 0 and never call the backend or queue events; the readiness
/// timeout does not fire again on a failed token.
#[test]
fn sow7_8_engine_unknown_or_resolved_token_is_a_noop() {
    for waits in [false, true] {
        let mut e = engine(waits);
        assert_eq!(e.readiness_signalled(U), 0);
        assert_eq!(e.readiness_failed(U), Ok(0));
        e.finish_write_pending(A, T).unwrap();
        assert_eq!(e.readiness_failed(T), Ok(1));
        let calls = e.backend().calls.len();
        assert_eq!(e.readiness_failed(T), Ok(0));
        assert_eq!(e.readiness_signalled(T), 0);
        assert_eq!(e.backend().calls.len(), calls);
        assert!(drain(&mut e).is_empty());
        e.set_readiness_timeout(Some(1));
        e.advance_time(1_000);
        assert!(drain(&mut e).is_empty());
        assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    }
}

/// §7.8: `finish_write_pending` on an unknown or not-writable buffer is an
/// error and leaves no token (as found).
#[test]
fn sow7_8_finish_write_pending_on_unknown_or_unwritable_buffer_is_an_error() {
    let mut e = engine(false);
    assert_eq!(
        e.finish_write_pending(BufferId(99), T),
        Err(PresentError::UnknownBuffer(BufferId(99)).into())
    );
    e.finish_write(A).unwrap();
    assert_eq!(
        e.finish_write_pending(A, T),
        Err(PresentError::BufferNotWritable(A).into())
    );
    assert_eq!(e.readiness(A), None);
}
