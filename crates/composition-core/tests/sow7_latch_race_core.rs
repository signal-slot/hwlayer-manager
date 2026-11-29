//! SoW §7 missing latch: a latch the backend already queued wins over a
//! readiness failure of a token its submission waited on; a latch that
//! arrives after the withdrawal is `UnexpectedLatch`. Core level, with a
//! stub backend defined here. Host only; nothing about any kernel or board.

#![forbid(unsafe_code)]

use composition_core::planner::Plan;
use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, BufferState, Capabilities, DisplayBackend,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError, ReadinessState, ReadyToken, Rect,
    Size, SubmissionId, Zpos,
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

fn queue_latch(engine: &mut Engine<Backend>, submission: SubmissionId) {
    engine.backend_mut().events.push(BackendEvent::Latched {
        output: OUT,
        submission,
    });
}

fn drain(engine: &mut Engine<Backend>) -> Vec<Result<DisplayEvent, Error>> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().transpose() {
        let stop = event.is_err();
        events.push(event);
        if stop {
            // Stop at the first error; the caller polls again to see the rest.
            break;
        }
    }
    events
}

fn pend(engine: &mut Engine<Backend>, buffer: BufferId, token: ReadyToken) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write_pending(buffer, token).unwrap();
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

/// A latch queued before the readiness failure is applied: the frame is
/// presented, never dropped, and its buffer is released once, by the next
/// frame.
#[test]
fn queued_latch_wins_over_readiness_failure() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    let s1 = show(&mut engine, A).unwrap();
    queue_latch(&mut engine, s1);
    assert_eq!(engine.readiness_failed(T), Ok(0));
    assert!(!engine.backend().calls.contains(&Call::ReadinessFailed(T)));
    assert_eq!(drain(&mut engine), vec![Ok(presented(s1))]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    engine.begin_write(B).unwrap();
    engine.finish_write(B).unwrap();
    let s2 = show(&mut engine, B).unwrap();
    queue_latch(&mut engine, s2);
    assert_eq!(
        drain(&mut engine),
        vec![Ok(presented(s2)), Ok(DisplayEvent::Released { buffer: A })]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert!(drain(&mut engine).is_empty());
}

/// A latch that arrives after the drop is `UnexpectedLatch`, and the
/// buffer is not released a second time.
#[test]
fn latch_after_the_drop_is_unexpected_and_releases_nothing_twice() {
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    let s1 = show(&mut engine, A).unwrap();
    assert_eq!(engine.readiness_failed(T), Ok(1));
    queue_latch(&mut engine, s1);
    let events = drain(&mut engine);
    let released = DisplayEvent::Released { buffer: A };
    assert_eq!(
        events,
        vec![
            Ok(DisplayEvent::Dropped {
                output: OUT,
                submission: s1
            }),
            Ok(released),
            Err(Error::Present(PresentError::UnexpectedLatch {
                output: OUT,
                submission: s1
            })),
        ]
    );
    assert!(drain(&mut engine).is_empty());
}

/// Buffer states stay consistent in both orders.
#[test]
fn buffer_states_are_consistent_after_either_order() {
    // Latch first.
    let mut engine = engine(true);
    pend(&mut engine, A, T);
    let s1 = show(&mut engine, A).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    queue_latch(&mut engine, s1);
    engine.readiness_failed(T).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Writable));

    // Failure first.
    let mut engine = self::engine(true);
    pend(&mut engine, A, T);
    show(&mut engine, A).unwrap();
    engine.readiness_failed(T).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
    assert!(show(&mut engine, A).is_err());
}
