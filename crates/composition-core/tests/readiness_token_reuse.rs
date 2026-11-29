//! Reusing a readiness token value (docs/sync-fences.md §3.1) after it
//! signalled, failed or timed out, at the core level, against a minimal
//! backend defined here (composition-core has no dev-dependencies).
//!
//! Host tests only: they pin today's engine bookkeeping of a token value
//! that names a second buffer once it finished for the first one. They say
//! nothing about any kernel, vkms or board.
//!
//! The engine keys readiness by buffer, not by token: a token value only
//! matches buffers whose entry is still `Pending` on it. A finished
//! (signalled, failed or timed-out) entry is never matched again, so the
//! value can be reused freely; reusing a value that is still pending is
//! not refused but shares the token, as §3.1 describes for one fence over
//! several uses.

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    SetReadiness(BufferId, ReadyToken),
    ClearReadiness(BufferId),
    ReadinessFailed(ReadyToken),
}

/// One primary plane; records readiness calls; latches only when told to.
struct Backend {
    waits: bool,
    calls: Vec<Call>,
    events: Vec<BackendEvent>,
    pending: Option<SubmissionId>,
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
        Ok(())
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        _: &Frame<'_>,
        _: &Plan,
    ) -> Result<(), BackendError> {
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
    let mut engine = Engine::new(Backend {
        waits,
        calls: Vec::new(),
        events: Vec::new(),
        pending: None,
    });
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

fn latch(engine: &mut Engine<Backend>) -> SubmissionId {
    let submission = engine.backend_mut().pending.take().unwrap();
    engine.backend_mut().events.push(BackendEvent::Latched {
        output: OUT,
        submission,
    });
    submission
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

fn pend(engine: &mut Engine<Backend>, buffer: BufferId, token: ReadyToken) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write_pending(buffer, token).unwrap();
}

/// (a) T signals for A, A is shown; T then gates B, which waits for a new
/// signal of T. Neither the first signal nor one sent between the two uses
/// carries over to B.
#[test]
fn reused_after_signal_needs_a_new_signal() {
    let mut engine = engine(false);
    pend(&mut engine, A, T);
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    assert_eq!(engine.readiness_signalled(T), 1);
    let first = show(&mut engine, A).unwrap();
    latch(&mut engine);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );

    // A signal of T while nothing is pending on it is not remembered.
    assert_eq!(engine.readiness_signalled(T), 0);

    pend(&mut engine, B, T);
    assert_eq!(engine.readiness(B), Some(ReadinessState::Pending(T)));
    assert_eq!(show(&mut engine, B), Err(not_ready(B)));
    // The refused frame left A on screen and touched nothing.
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.readiness(A), None);

    // The second signal counts only B: A's entry ended with the first one.
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.readiness(B), None);
    let second = show(&mut engine, B).unwrap();
    latch(&mut engine);
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: second
    }));
    assert!(events.contains(&DisplayEvent::Released { buffer: A }));
}

/// (b) T fails for A while a waiting backend holds A's submission; T then
/// gates B and signals. B is shown, A stays failed and its failure (the
/// drop, the backend call) is not reported a second time.
#[test]
fn reused_after_failure_allows_the_new_buffer_only() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    let dropped = show(&mut engine, A).unwrap();
    assert_eq!(engine.readiness_failed(T), Ok(1));
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT,
        submission: dropped
    }));
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
    engine.backend_mut().calls.clear();

    pend(&mut engine, B, T);
    let shown = show(&mut engine, B).unwrap();
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.readiness(B), None);
    assert_eq!(latch(&mut engine), shown);
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: shown
    }));
    assert!(!events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Dropped { .. })));
    assert!(!events.contains(&DisplayEvent::Released { buffer: A }));

    // The backend heard about B only; no second failure of T.
    assert!(!engine
        .backend()
        .calls
        .iter()
        .any(|c| matches!(c, Call::ReadinessFailed(_))));
    assert!(engine.backend().calls.contains(&Call::SetReadiness(B, T)));
    assert!(engine.backend().calls.contains(&Call::ClearReadiness(B)));
    assert!(!engine.backend().calls.contains(&Call::ClearReadiness(A)));

    // A keeps its failure and stays refused until written again.
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    // Failing T now finds nothing pending: A is not failed again.
    assert_eq!(engine.readiness_failed(T), Ok(0));
}

/// (c) T times out for A; T then gates B at the same tick (before the clock
/// moves) and C later (after it moved). Each timeout counts from its own
/// finish_write_pending, not from A's.
#[test]
fn reused_after_timeout_counts_from_the_new_finish() {
    let mut engine = engine(false);
    engine.set_readiness_timeout(Some(10));
    engine.advance_time(100);
    pend(&mut engine, A, T);
    engine.advance_time(110);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));

    // Before the clock moves: B finishes at 110, the tick A timed out.
    pend(&mut engine, B, T);
    engine.advance_time(110);
    assert_eq!(engine.readiness(B), Some(ReadinessState::Pending(T)));
    engine.advance_time(119);
    assert_eq!(engine.readiness(B), Some(ReadinessState::Pending(T)));
    assert_eq!(show(&mut engine, B), Err(not_ready(B)));
    engine.advance_time(120);
    assert_eq!(engine.readiness(B), Some(ReadinessState::TimedOut(T)));

    // After the clock moved: C finishes at 200.
    engine.advance_time(200);
    pend(&mut engine, C, T);
    engine.advance_time(209);
    assert_eq!(engine.readiness(C), Some(ReadinessState::Pending(T)));
    // A signal in time lets C through and leaves the timed-out ones alone.
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.readiness(C), None);
    assert!(show(&mut engine, C).is_ok());
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(engine.readiness(B), Some(ReadinessState::TimedOut(T)));
    engine.advance_time(1_000);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
}

/// (d) Reusing T while A is still pending on it is not refused: the API has
/// no such check. B shares T with A; one signal ends both, one failure
/// fails both. The timeout of each still counts from its own finish.
#[test]
fn reused_while_pending_is_shared_without_panic() {
    let mut engine = engine(false);
    engine.set_readiness_timeout(Some(10));
    engine.advance_time(0);
    pend(&mut engine, A, T);
    engine.advance_time(5);
    pend(&mut engine, B, T);
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(engine.readiness(B), Some(ReadinessState::Pending(T)));

    // TODAY'S BEHAVIOUR, not stated by §3.1: A times out at 10 and takes B
    // with it. The timeout fails the token value, so every buffer pending
    // on it fails, B's own deadline (15) notwithstanding. Unlike case (c),
    // a shared token's timeout counts from its earliest pending finish.
    engine.advance_time(10);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(engine.readiness(B), Some(ReadinessState::TimedOut(T)));

    // Without a timeout, one signal ends both.
    engine.set_readiness_timeout(None);
    pend(&mut engine, A, T);
    pend(&mut engine, B, T);
    assert_eq!(engine.readiness_signalled(T), 2);
    assert!(show(&mut engine, A).is_ok());
    latch(&mut engine);
    assert!(show(&mut engine, B).is_ok());
}
