//! SoW §7 missing latch: the latch timeout racing a late latch. As found,
//! `LatchTimeout` is only a report: the submission stays pending, so a latch
//! that arrives after the timeout is still `Presented`, never
//! `UnexpectedLatch`. Core level, with a stub backend defined here. Host
//! only; nothing about any kernel or board.

#![forbid(unsafe_code)]

use composition_core::planner::Plan;
use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, BufferState, Capabilities, DisplayBackend,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 64, 48);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    Check,
    Commit(SubmissionId),
}

/// Records every readiness call and commit; latches only when told to.
struct Backend {
    calls: Vec<Call>,
    events: Vec<BackendEvent>,
    pending: Option<SubmissionId>,
}

impl Backend {
    fn new() -> Self {
        Self {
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
}

/// An engine with A, B and C registered and writable.
fn engine() -> Engine<Backend> {
    let mut engine = Engine::new(Backend::new());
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

fn show(engine: &mut Engine<Backend>, buffer: BufferId) -> SubmissionId {
    engine.begin_write(buffer).unwrap();
    engine.finish_write(buffer).unwrap();
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine
        .present(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap()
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
            break;
        }
    }
    events
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn timeout(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::LatchTimeout {
        output: OUT,
        submission,
    }
}

/// Observed: `advance_time` does not pull backend events, so a latch queued
/// before the deadline is still reported after `LatchTimeout`; both are
/// reported, the submission ends up `Presented`, and the buffer is released
/// exactly once, by the next frame.
#[test]
fn latch_queued_before_deadline_is_presented_after_the_timeout_report() {
    let mut engine = engine();
    engine.set_latch_timeout(Some(10));
    let s1 = show(&mut engine, A);
    queue_latch(&mut engine, s1);
    engine.advance_time(50);
    assert_eq!(drain(&mut engine), vec![Ok(timeout(s1)), Ok(presented(s1))]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    let s2 = show(&mut engine, B);
    queue_latch(&mut engine, s2);
    assert_eq!(
        drain(&mut engine),
        vec![Ok(presented(s2)), Ok(DisplayEvent::Released { buffer: A })]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert!(drain(&mut engine).is_empty());
}

/// Observed: the timeout does not withdraw the submission. A latch after it
/// is `Presented` (not `UnexpectedLatch`), the timeout is reported once, no
/// buffer is released before the next frame, and the next submit works.
#[test]
fn late_latch_after_timeout_is_still_presented_and_next_submit_works() {
    let mut engine = engine();
    engine.set_latch_timeout(Some(10));
    let s1 = show(&mut engine, A);
    engine.advance_time(50);
    assert_eq!(drain(&mut engine), vec![Ok(timeout(s1))]);
    engine.advance_time(100);
    assert!(drain(&mut engine).is_empty(), "reported only once");
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));

    queue_latch(&mut engine, s1);
    assert_eq!(drain(&mut engine), vec![Ok(presented(s1))]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    let s2 = show(&mut engine, B);
    queue_latch(&mut engine, s2);
    assert_eq!(
        drain(&mut engine),
        vec![Ok(presented(s2)), Ok(DisplayEvent::Released { buffer: A })]
    );
    assert!(drain(&mut engine).is_empty());
    // A second latch for the old submission is the only unexpected one.
    queue_latch(&mut engine, s1);
    assert_eq!(
        drain(&mut engine),
        vec![Err(Error::Present(PresentError::UnexpectedLatch {
            output: OUT,
            submission: s1
        }))]
    );
}

/// Observed: with `None` no timeout is ever reported however far time
/// advances; the submission and its buffer stay pending until the latch.
#[test]
fn no_timeout_keeps_the_commit_pending() {
    let mut engine = engine();
    engine.set_latch_timeout(None);
    let s1 = show(&mut engine, A);
    engine.advance_time(u64::MAX / 2);
    engine.advance_time(u64::MAX);
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    queue_latch(&mut engine, s1);
    assert_eq!(drain(&mut engine), vec![Ok(presented(s1))]);
}
