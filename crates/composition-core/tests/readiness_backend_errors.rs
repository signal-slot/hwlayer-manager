//! Backend `check` and `commit` errors on frames whose buffers carry
//! readiness tokens (docs/sync-fences.md §3.1), at the core level.
//!
//! The backend is defined here and records every call (composition-core has
//! no dev-dependencies). On a backend that waits for readiness the engine
//! calls SetReadiness, Check, SetReadiness, Commit (see
//! `readiness_engine.rs`); these tests pin what the engine does when Check or
//! Commit then fails. Host tests only: nothing here says anything about a
//! kernel or a board.

#![forbid(unsafe_code)]

use composition_core::planner::Plan;
use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, Capabilities, DisplayBackend, DisplayEvent,
    Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size,
    SubmissionId, Zpos,
};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 64, 48);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

const T: ReadyToken = ReadyToken(17);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    SetReadiness(BufferId, ReadyToken),
    ClearReadiness(BufferId),
    ReadinessFailed(ReadyToken),
    Check,
    Commit(SubmissionId),
}

/// Records every call; `check` and `commit` fail with the errors queued.
struct Backend {
    waits: bool,
    calls: Vec<Call>,
    check_errors: Vec<BackendError>,
    commit_errors: Vec<BackendError>,
    events: Vec<BackendEvent>,
    pending: Option<SubmissionId>,
}

impl Backend {
    fn new(waits: bool) -> Self {
        Self {
            waits,
            calls: Vec::new(),
            check_errors: Vec::new(),
            commit_errors: Vec::new(),
            events: Vec::new(),
            pending: None,
        }
    }
}

impl DisplayBackend for Backend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(64, 48),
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
    }

    fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        self.calls.push(Call::Check);
        if self.check_errors.is_empty() {
            Ok(())
        } else {
            Err(self.check_errors.remove(0))
        }
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        _: &Frame<'_>,
        _: &Plan,
    ) -> Result<(), BackendError> {
        self.calls.push(Call::Commit(submission));
        if !self.commit_errors.is_empty() {
            return Err(self.commit_errors.remove(0));
        }
        self.pending = Some(submission);
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        if self.events.is_empty() {
            None
        } else {
            Some(self.events.remove(0))
        }
    }

    fn waits_for_readiness(&self) -> bool {
        self.waits
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.calls.push(Call::SetReadiness(buffer, token));
        Ok(())
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        self.calls.push(Call::ClearReadiness(buffer));
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.calls.push(Call::ReadinessFailed(token));
        self.pending = None;
    }
}

fn engine(waits: bool) -> Engine<Backend> {
    let mut engine = Engine::new(Backend::new(waits));
    for buffer in [A, B] {
        let info = BufferInfo {
            size: Size::new(64, 48),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine
}

fn show(engine: &mut Engine<Backend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn latch(engine: &mut Engine<Backend>) {
    let submission = engine.backend_mut().pending.take().unwrap();
    engine.backend_mut().events.push(BackendEvent::Latched {
        output: OUT,
        submission,
    });
}

fn drain(engine: &mut Engine<Backend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn pend(engine: &mut Engine<Backend>, buffer: BufferId, token: ReadyToken) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write_pending(buffer, token).unwrap();
}

fn plain(engine: &mut Engine<Backend>, buffer: BufferId) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write(buffer).unwrap();
}

fn sets(engine: &Engine<Backend>) -> usize {
    engine
        .backend()
        .calls
        .iter()
        .filter(|c| matches!(c, Call::SetReadiness(..)))
        .count()
}

fn commits(engine: &Engine<Backend>) -> usize {
    engine
        .backend()
        .calls
        .iter()
        .filter(|c| matches!(c, Call::Commit(_)))
        .count()
}

// (a) check() fails after set_readiness.

#[test]
fn check_error_reaches_the_caller_and_commit_is_never_called() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine
        .backend_mut()
        .check_errors
        .push(BackendError::Platform(5));
    assert_eq!(
        show(&mut engine, A),
        Err(Error::Backend(BackendError::Platform(5)))
    );
    assert_eq!(
        engine.backend().calls,
        vec![Call::SetReadiness(A, T), Call::Check]
    );
    assert!(drain(&mut engine).is_empty());
}

#[test]
fn check_error_leaves_the_readiness_given_to_the_backend() {
    // Observed: the engine does not take the token back when validation
    // fails. It issues no ClearReadiness and the buffer stays Pending(T) in
    // the engine, so the backend's copy and the engine's agree. The token is
    // still live: the producer will signal it, and the signal then clears
    // both.
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine
        .backend_mut()
        .check_errors
        .push(BackendError::DeviceLost);
    assert_eq!(
        show(&mut engine, A),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert!(!engine.backend().calls.contains(&Call::ClearReadiness(A)));
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    engine.backend_mut().calls.clear();
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.backend().calls, vec![Call::ClearReadiness(A)]);
    assert_eq!(engine.readiness(A), None);
}

#[test]
fn check_error_then_retry_gives_the_token_again_and_succeeds() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine.backend_mut().check_errors.push(BackendError::Busy);
    assert_eq!(
        show(&mut engine, A),
        Err(Error::Backend(BackendError::Busy))
    );
    engine.backend_mut().calls.clear();
    let submission = show(&mut engine, A).unwrap();
    assert_eq!(
        engine.backend().calls,
        vec![
            Call::SetReadiness(A, T),
            Call::Check,
            Call::SetReadiness(A, T),
            Call::Commit(submission),
        ]
    );
}

#[test]
fn check_rejected_everywhere_is_a_plan_failure_not_a_backend_error() {
    // Observed: Rejected is not fatal at check; the planner tries other
    // assignments and, with none left, fails with its own error. The token
    // stays pending and commit is never called.
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine
        .backend_mut()
        .check_errors
        .extend([BackendError::Rejected; 8]);
    let result = show(&mut engine, A);
    assert!(result.is_err());
    assert_ne!(result, Err(Error::Backend(BackendError::Rejected)));
    assert_eq!(commits(&engine), 0);
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
}

// (b) commit() fails on a frame with tokens.

#[test]
fn commit_error_reaches_the_caller_and_nothing_is_presented() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine
        .backend_mut()
        .commit_errors
        .push(BackendError::Platform(22));
    let result = show(&mut engine, A);
    assert_eq!(result, Err(Error::Backend(BackendError::Platform(22))));
    assert_eq!(sets(&engine), 2);
    assert!(drain(&mut engine).is_empty());
    // The token is unchanged and nothing was taken back from the backend.
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(!engine
        .backend()
        .calls
        .iter()
        .any(|c| matches!(c, Call::ClearReadiness(_) | Call::ReadinessFailed(_))));
}

#[test]
fn commit_error_then_same_buffer_is_submitted_again() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine
        .backend_mut()
        .commit_errors
        .push(BackendError::DeviceLost);
    assert!(show(&mut engine, A).is_err());
    engine.backend_mut().calls.clear();
    // The buffer is not marked as submitted: it can be shown again, with
    // the token handed to the backend again.
    let submission = show(&mut engine, A).unwrap();
    assert_eq!(
        engine.backend().calls,
        vec![
            Call::SetReadiness(A, T),
            Call::Check,
            Call::SetReadiness(A, T),
            Call::Commit(submission),
        ]
    );
    latch(&mut engine);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
}

#[test]
fn commit_error_keeps_the_previous_frame_on_screen() {
    let mut engine = engine(true);
    plain(&mut engine, A);
    let first = show(&mut engine, A).unwrap();
    latch(&mut engine);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );
    pend(&mut engine, B, T);
    engine
        .backend_mut()
        .commit_errors
        .push(BackendError::Platform(5));
    assert!(show(&mut engine, B).is_err());
    // A is still shown: it is not released by the failed commit.
    assert!(drain(&mut engine).is_empty());
    let second = show(&mut engine, B).unwrap();
    latch(&mut engine);
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: second
    }));
    assert!(events.contains(&DisplayEvent::Released { buffer: A }));
}

#[test]
fn commit_error_then_signal_clears_the_backend() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine
        .backend_mut()
        .commit_errors
        .push(BackendError::Platform(5));
    assert!(show(&mut engine, A).is_err());
    engine.backend_mut().calls.clear();
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.backend().calls, vec![Call::ClearReadiness(A)]);
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn commit_error_then_failed_token_drops_no_submission_that_never_existed() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine
        .backend_mut()
        .commit_errors
        .push(BackendError::Platform(5));
    assert!(show(&mut engine, A).is_err());
    assert_eq!(engine.readiness_failed(T), Ok(1));
    // The backend is told, but no submission is dropped or released.
    assert!(engine.backend().calls.contains(&Call::ReadinessFailed(T)));
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
    assert!(show(&mut engine, A).is_err());
}

// (c) busy commit with pending readiness.

#[test]
fn busy_commit_with_pending_readiness_is_reported_and_retryable() {
    // The core has Busy ("a previous commit has not been latched and cannot
    // be replaced"); the engine adds no handling, so it is surfaced as is.
    // There is no separate would-block error in the core.
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine.backend_mut().commit_errors.push(BackendError::Busy);
    assert_eq!(
        show(&mut engine, A),
        Err(Error::Backend(BackendError::Busy))
    );
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn busy_commit_after_an_earlier_submission_leaves_it_intact() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    let first = show(&mut engine, A).unwrap();
    pend(&mut engine, B, ReadyToken(18));
    engine.backend_mut().commit_errors.push(BackendError::Busy);
    let result = show(&mut engine, B);
    // Observed: whether the engine or the backend refuses, the first
    // submission is neither dropped nor presented by the failure.
    assert!(result.is_err());
    assert!(drain(&mut engine).is_empty());
    latch(&mut engine);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );
}

// (d) the same errors on a frame without tokens.

#[test]
fn plain_frame_check_error_is_the_same_on_either_kind_of_backend() {
    for waits in [false, true] {
        let mut engine = engine(waits);
        plain(&mut engine, A);
        engine
            .backend_mut()
            .check_errors
            .push(BackendError::Platform(5));
        assert_eq!(
            show(&mut engine, A),
            Err(Error::Backend(BackendError::Platform(5)))
        );
        // No token, so no SetReadiness; commit is not reached.
        assert_eq!(engine.backend().calls, vec![Call::Check]);
        assert!(show(&mut engine, A).is_ok());
    }
}

#[test]
fn plain_frame_commit_error_is_the_same_on_either_kind_of_backend() {
    for waits in [false, true] {
        let mut engine = engine(waits);
        plain(&mut engine, A);
        engine.backend_mut().commit_errors.push(BackendError::Busy);
        assert_eq!(
            show(&mut engine, A),
            Err(Error::Backend(BackendError::Busy))
        );
        assert_eq!(sets(&engine), 0);
        assert!(drain(&mut engine).is_empty());
        let submission = show(&mut engine, A).unwrap();
        latch(&mut engine);
        assert_eq!(
            drain(&mut engine),
            vec![DisplayEvent::Presented {
                output: OUT,
                submission
            }]
        );
    }
}

#[test]
fn non_waiting_backend_refuses_a_pending_buffer_before_any_backend_error() {
    // A backend that does not wait never sees the frame to commit: the
    // engine's refusal comes first, whatever errors the backend has queued.
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    engine.backend_mut().commit_errors.push(BackendError::Busy);
    assert_eq!(
        show(&mut engine, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert_eq!(engine.backend().commit_errors.len(), 1);
    assert_eq!(commits(&engine), 0);
}
