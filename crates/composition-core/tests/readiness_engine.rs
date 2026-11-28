//! Readiness tokens (docs/sync-fences.md §3.1) at the core level, against a
//! minimal backend defined here (composition-core has no dev-dependencies).
//!
//! Host tests only: they pin the engine's bookkeeping of tokens and the
//! order of the backend calls. They say nothing about any kernel or board.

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
const C: BufferId = BufferId(3);

const T: ReadyToken = ReadyToken(17);
const U: ReadyToken = ReadyToken(18);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    SetReadiness(BufferId, ReadyToken),
    ClearReadiness(BufferId),
    ReadinessFailed(ReadyToken),
    Check,
    Commit(SubmissionId),
}

/// Records every readiness call and commit; latches only when told to.
struct Backend {
    waits: bool,
    calls: Vec<Call>,
    events: Vec<BackendEvent>,
    pending: Option<SubmissionId>,
}

impl Backend {
    fn new(waits: bool) -> Self {
        Self {
            waits,
            calls: Vec::new(),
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
        Ok(())
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        _: &Frame<'_>,
        _: &Plan,
    ) -> Result<(), BackendError> {
        self.calls.push(Call::Commit(submission));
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
        // A waiting backend never latches what waits on a failed token.
        self.pending = None;
    }
}

/// An engine with A, B and C registered and writable.
fn engine(waits: bool) -> Engine<Backend> {
    let mut engine = Engine::new(Backend::new(waits));
    for buffer in [A, B, C] {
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

fn not_ready(buffer: BufferId) -> Error {
    Error::Present(PresentError::BufferNotReady(buffer))
}

/// Finishes `buffer` with `token`, as a producer handing over early.
fn pend(engine: &mut Engine<Backend>, buffer: BufferId, token: ReadyToken) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write_pending(buffer, token).unwrap();
}

/// Finishes `buffer` plainly.
fn plain(engine: &mut Engine<Backend>, buffer: BufferId) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write(buffer).unwrap();
}

#[test]
fn readiness_signalled_unknown_token_returns_zero_and_changes_nothing() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    assert_eq!(engine.readiness_signalled(U), 0);
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    assert!(drain(&mut engine).is_empty());
    assert!(engine
        .backend()
        .calls
        .iter()
        .all(|c| !matches!(c, Call::ClearReadiness(_) | Call::ReadinessFailed(_))));
}

#[test]
fn readiness_signalled_twice_second_call_returns_zero() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.readiness(A), None);
    assert_eq!(engine.readiness_signalled(T), 0);
    assert_eq!(engine.readiness(A), None);
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn readiness_signalled_with_only_plain_buffers_returns_zero() {
    let mut engine = engine(false);
    plain(&mut engine, A);
    assert_eq!(engine.readiness_signalled(T), 0);
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn readiness_shared_token_makes_both_buffers_ready() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    pend(&mut engine, B, T);
    pend(&mut engine, C, U);
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    assert_eq!(show(&mut engine, B), Err(not_ready(B)));
    assert_eq!(engine.readiness_signalled(T), 2);
    assert_eq!(engine.readiness(A), None);
    assert_eq!(engine.readiness(B), None);
    // The other token is untouched.
    assert_eq!(engine.readiness(C), Some(ReadinessState::Pending(U)));
    assert_eq!(show(&mut engine, C), Err(not_ready(C)));
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn readiness_shared_token_failure_refuses_both_buffers() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    pend(&mut engine, B, T);
    assert_eq!(engine.readiness_failed(T), Ok(2));
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(engine.readiness(B), Some(ReadinessState::Failed(T)));
    assert!(show(&mut engine, A).is_err());
    // A late signal changes nothing.
    assert_eq!(engine.readiness_signalled(T), 0);
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
    assert!(show(&mut engine, B).is_err());
}

#[test]
fn readiness_timeout_one_tick_before_the_boundary_stays_pending() {
    let mut engine = engine(false);
    engine.set_readiness_timeout(Some(50));
    engine.advance_time(100);
    pend(&mut engine, A, T);
    engine.advance_time(149);
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    // Signalling in time still works.
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.readiness(A), None);
}

#[test]
fn readiness_timeout_at_the_boundary_tick_times_out() {
    let mut engine = engine(false);
    engine.set_readiness_timeout(Some(50));
    engine.advance_time(100);
    pend(&mut engine, A, T);
    engine.advance_time(149);
    engine.advance_time(150);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert!(show(&mut engine, A).is_err());
    // A signal after the timeout changes nothing.
    assert_eq!(engine.readiness_signalled(T), 0);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
}

#[test]
fn readiness_timeout_off_by_default_waits_forever() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    engine.advance_time(u64::MAX / 2);
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
}

#[test]
fn readiness_timeout_counts_from_the_time_of_finishing() {
    let mut engine = engine(false);
    engine.set_readiness_timeout(Some(10));
    engine.advance_time(0);
    pend(&mut engine, A, T);
    engine.advance_time(5);
    pend(&mut engine, B, U);
    engine.advance_time(10);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(engine.readiness(B), Some(ReadinessState::Pending(U)));
    engine.advance_time(14);
    assert_eq!(engine.readiness(B), Some(ReadinessState::Pending(U)));
    engine.advance_time(15);
    assert_eq!(engine.readiness(B), Some(ReadinessState::TimedOut(U)));
}

#[test]
fn readiness_timeout_with_a_waiting_backend_drops_the_submission() {
    let mut engine = engine(true);
    engine.set_readiness_timeout(Some(50));
    engine.advance_time(0);
    pend(&mut engine, A, T);
    let submission = show(&mut engine, A).unwrap();
    engine.advance_time(49);
    assert!(drain(&mut engine).is_empty());
    engine.advance_time(50);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert!(engine.backend().calls.contains(&Call::ReadinessFailed(T)));
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT,
        submission,
    }));
    assert!(events.contains(&DisplayEvent::Released { buffer: A }));
}

#[test]
fn readiness_rewrite_with_plain_finish_write_loses_the_token() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    engine.begin_write(A).unwrap();
    assert_eq!(engine.readiness(A), None);
    engine.finish_write(A).unwrap();
    assert_eq!(engine.readiness(A), None);
    assert!(show(&mut engine, A).is_ok());
    // The old token no longer names the buffer.
    assert_eq!(engine.readiness_signalled(T), 0);
}

#[test]
fn readiness_rewrite_clears_a_failed_token() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    engine.readiness_failed(T).unwrap();
    assert!(show(&mut engine, A).is_err());
    engine.begin_write(A).unwrap();
    engine.finish_write(A).unwrap();
    assert_eq!(engine.readiness(A), None);
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn readiness_buffer_released_by_the_display_has_no_token_when_rewritten() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    show(&mut engine, A).unwrap();
    latch(&mut engine);
    drain(&mut engine);
    plain(&mut engine, B);
    show(&mut engine, B).unwrap();
    latch(&mut engine);
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Released { buffer: A }));
    // A latch proves the content was complete: the token is gone.
    assert_eq!(engine.readiness(A), None);
    plain(&mut engine, A);
    assert_eq!(engine.readiness(A), None);
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn readiness_without_a_waiting_backend_never_calls_the_readiness_methods() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    engine.readiness_signalled(T);
    pend(&mut engine, B, U);
    engine.readiness_failed(U).unwrap();
    engine.begin_write(B).unwrap();
    assert!(engine.backend().calls.iter().all(|c| !matches!(
        c,
        Call::SetReadiness(..) | Call::ClearReadiness(_) | Call::ReadinessFailed(_)
    )));
}

#[test]
fn readiness_plain_buffers_behave_the_same_on_a_waiting_backend() {
    let mut engine = engine(true);
    plain(&mut engine, A);
    let submission = show(&mut engine, A).unwrap();
    latch(&mut engine);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
    assert_eq!(
        engine.backend().calls,
        vec![Call::Check, Call::Commit(submission)]
    );
}

#[test]
fn readiness_waiting_backend_gets_set_readiness_before_check_and_commit() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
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
fn readiness_waiting_backend_is_cleared_when_signalled() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    pend(&mut engine, B, T);
    engine.backend_mut().calls.clear();
    assert_eq!(engine.readiness_signalled(T), 2);
    let calls = &engine.backend().calls;
    assert_eq!(calls.len(), 2);
    assert!(calls.contains(&Call::ClearReadiness(A)));
    assert!(calls.contains(&Call::ClearReadiness(B)));
    // An unknown token tells the backend nothing.
    engine.backend_mut().calls.clear();
    assert_eq!(engine.readiness_signalled(T), 0);
    assert!(engine.backend().calls.is_empty());
}

#[test]
fn readiness_waiting_backend_is_cleared_when_the_buffer_is_rewritten() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    engine.backend_mut().calls.clear();
    engine.begin_write(A).unwrap();
    assert_eq!(engine.backend().calls, vec![Call::ClearReadiness(A)]);
    // Nothing left to clear the second time.
    engine.begin_write(A).unwrap();
    assert_eq!(engine.backend().calls.len(), 1);
}

#[test]
fn readiness_waiting_backend_is_told_of_failure_before_the_drop() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    let submission = show(&mut engine, A).unwrap();
    engine.backend_mut().calls.clear();
    assert_eq!(engine.readiness_failed(T), Ok(1));
    assert_eq!(engine.backend().calls, vec![Call::ReadinessFailed(T)]);
    let events = drain(&mut engine);
    assert_eq!(
        events[0],
        DisplayEvent::Dropped {
            output: OUT,
            submission
        }
    );
    assert!(events.contains(&DisplayEvent::Released { buffer: A }));
    assert!(!events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Presented { .. })));
}
