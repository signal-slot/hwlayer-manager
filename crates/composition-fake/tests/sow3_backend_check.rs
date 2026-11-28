//! SoW §3.1 bullet 3: backend-specific final validation.
//!
//! A wrapper backend delegates to the fake and records the order of `check`
//! and `commit` calls, rejecting `check` on demand.

use composition_core::{
    Assignment, BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState,
    Capabilities, DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind,
    Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Call {
    /// Output and assignments of the candidate; the engine stamps the plan's
    /// generation only after the check passed, so it is not compared.
    Check(OutputId, Vec<Assignment>),
    Commit(SubmissionId, Box<Plan>),
}

fn check_of(plan: &Plan) -> Call {
    Call::Check(plan.output(), plan.assignments().to_vec())
}

struct Wrapper {
    inner: FakeBackend,
    /// Error returned by `check` while set.
    reject_with: Option<BackendError>,
    calls: Vec<Call>,
}

impl DisplayBackend for Wrapper {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.inner.capabilities(caps);
    }
    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.calls.push(check_of(plan));
        if let Some(error) = self.reject_with {
            return Err(error);
        }
        self.inner.check(frame, plan)
    }
    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        self.calls.push(Call::Commit(submission, Box::new(*plan)));
        self.inner.commit(submission, frame, plan)
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.inner.poll_event()
    }
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(31),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::RGB565))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine() -> Engine<Wrapper> {
    let mut engine = Engine::new(Wrapper {
        inner: FakeBackend::new(caps()),
        reject_with: None,
        calls: Vec::new(),
    });
    for buffer in [A, B] {
        engine
            .register_buffer(
                buffer,
                BufferInfo {
                    size: Size::new(1280, 720),
                    format: PixelFormat::RGB565,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layer(buffer: BufferId) -> [Layer; 1] {
    [Layer::new(buffer, FULL, FULL, 0)]
}

fn drain(engine: &mut Engine<Wrapper>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

#[test]
fn backend_error_from_check_fails_validate_and_is_carried() {
    let mut engine = engine();
    let layers = layer(A);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    // The core planner alone accepts this frame.
    engine.validate(&frame).unwrap();

    engine.backend_mut().reject_with = Some(BackendError::Platform(-22));
    assert_eq!(
        engine.validate(&frame),
        Err(Error::Backend(BackendError::Platform(-22)))
    );
    // A plain rejection is not fatal: the planner finds no other candidate.
    engine.backend_mut().reject_with = Some(BackendError::Rejected);
    assert_eq!(
        engine.validate(&frame),
        Err(Error::Plan(PlanError::BackendRejected { candidates: 1 }))
    );
}

#[test]
fn rejected_check_leaves_no_state_behind() {
    let mut engine = engine();
    let layers = layer(A);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    engine.backend_mut().reject_with = Some(BackendError::Platform(-22));
    assert!(engine.validate(&frame).is_err());
    assert!(engine.present(&frame).is_err());

    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.backend().inner.commit_count(), 0);
    assert!(engine.backend().inner.pending(OUT).is_none());

    // The next valid frame validates and commits, with the first identifier.
    engine.backend_mut().reject_with = None;
    let other = layer(B);
    let frame = Frame {
        output: OUT,
        layers: &other,
    };
    let plan = engine.validate(&frame).unwrap();
    let submission = engine.commit(&frame, &plan).unwrap();
    assert_eq!(submission, SubmissionId(1));
    assert_ne!(engine.buffer_state(B), Some(BufferState::Ready));
}

#[test]
fn check_runs_once_per_validate_and_commit_is_never_reached_on_rejection() {
    let mut engine = engine();
    let layers = layer(A);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    engine.backend_mut().reject_with = Some(BackendError::Platform(-22));
    assert!(engine.validate(&frame).is_err());
    assert!(engine.present(&frame).is_err());
    let calls = &engine.backend().calls;
    assert_eq!(calls.len(), 2, "one check per attempt: {calls:?}");
    assert!(calls.iter().all(|c| matches!(c, Call::Check(..))));

    engine.backend_mut().reject_with = None;
    engine.backend_mut().calls.clear();
    let plan = engine.validate(&frame).unwrap();
    assert_eq!(engine.backend().calls, [check_of(&plan)]);
}

#[test]
fn passing_check_is_followed_by_a_commit_of_the_same_plan() {
    let mut engine = engine();
    let layers = layer(A);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    let submission = engine.commit(&frame, &plan).unwrap();
    assert_eq!(
        engine.backend().calls,
        [check_of(&plan), Call::Commit(submission, Box::new(plan))]
    );
    assert_eq!(engine.backend().inner.check_count(), 1);
    assert_eq!(engine.backend().inner.commit_count(), 1);
}
