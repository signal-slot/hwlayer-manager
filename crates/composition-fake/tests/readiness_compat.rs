//! Callers that never use readiness tokens see today's behaviour on the fake
//! backend (sync-fences §3.1, plan criterion c2).
//!
//! Every sequence here uses only the pre-readiness API: `register_buffer`,
//! `begin_write`, `finish_write`, `present`, `poll_event`, `vsync`. It pins the
//! event stream, the commit count, the errors and the buffer states, and
//! checks that the engine reports no readiness state for such callers and the
//! backend is never handed a token.
//!
//! Host-only, fake-backend results. Nothing here is a hardware or vkms claim.

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect,
    Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const ALL: [BufferId; 3] = [A, B, C];

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(1280, 720),
        format: PixelFormat::ARGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// Registers A, B and C and finishes writing each, with no token.
fn setup<D: DisplayBackend>(backend: D) -> Engine<D> {
    let mut engine = Engine::new(backend);
    for buffer in ALL {
        engine.register_buffer(buffer, info()).unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layers(buffer: BufferId) -> [Layer; 1] {
    [Layer::new(buffer, FULL, FULL, 0)]
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain<D: DisplayBackend>(engine: &mut Engine<D>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

/// No readiness state anywhere: the engine reports none for any buffer, the
/// fake backend was never told a token, never saw a failed one.
fn assert_no_readiness(engine: &Engine<FakeBackend>) {
    for buffer in ALL {
        assert_eq!(engine.readiness(buffer), None, "{buffer:?}");
    }
    assert_eq!(engine.readiness(BufferId(99)), None);
    assert!(engine.backend().readiness_log().is_empty());
    assert!(engine.backend().failed_tokens().is_empty());
    assert!(engine.backend().waiting_tokens(OUT).is_empty());
}

#[test]
fn normal_frames_report_only_presented_and_released() {
    let mut engine = setup(FakeBackend::new(caps(false)));
    assert_no_readiness(&engine);
    let (la, lb, lc) = (layers(A), layers(B), layers(C));

    let s1 = engine.present(&frame(&la)).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert!(drain(&mut engine).is_empty());
    assert_no_readiness(&engine);

    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(s1)]);

    let s2 = engine.present(&frame(&lb)).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [presented(s2), DisplayEvent::Released { buffer: A }]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));

    let s3 = engine.present(&frame(&lc)).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [presented(s3), DisplayEvent::Released { buffer: B }]
    );
    assert!(s1 != s2 && s2 != s3);
    assert_eq!(engine.backend().commit_count(), 3);
    assert_no_readiness(&engine);
}

#[test]
fn finish_write_gates_present_and_leaves_no_token() {
    let mut engine = Engine::new(FakeBackend::new(caps(false)));
    engine.register_buffer(A, info()).unwrap();
    let la = layers(A);

    // Still being drawn: refused before the backend is asked.
    assert_eq!(
        engine.present(&frame(&la)),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert_eq!(engine.backend().commit_count(), 0);
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.readiness(A), None);

    // Finishing a write that is not open is refused too.
    engine.finish_write(A).unwrap();
    assert_eq!(
        engine.finish_write(A),
        Err(Error::Present(PresentError::BufferNotWritable(A)))
    );
    assert_eq!(engine.readiness(A), None);

    // Now ready: presents, commits once, and is reported normally.
    let s = engine.present(&frame(&la)).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(s)]);

    // begin_write on a buffer on screen is refused; no token appears.
    assert_eq!(
        engine.begin_write(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(engine.readiness(A), None);
    assert!(engine.backend().readiness_log().is_empty());
}

#[test]
fn begin_write_makes_a_ready_buffer_not_ready_again() {
    let mut engine = setup(FakeBackend::new(caps(false)));
    engine.begin_write(A).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Writable));
    let la = layers(A);
    assert_eq!(
        engine.present(&frame(&la)),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert_eq!(engine.backend().commit_count(), 0);
    engine.finish_write(A).unwrap();
    engine.present(&frame(&la)).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
    assert_no_readiness(&engine);
}

#[test]
fn nonblocking_busy_is_unchanged() {
    let mut engine = setup(FakeBackend::new(caps(false)));
    let (la, lb) = (layers(A), layers(B));
    let first = engine.present(&frame(&la)).unwrap();
    assert_eq!(
        engine.present(&frame(&lb)),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.backend().pending(OUT), Some(first));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    assert!(drain(&mut engine).is_empty());
    assert_no_readiness(&engine);

    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);
    let second = engine.present(&frame(&lb)).unwrap();
    assert_eq!(engine.backend().commit_count(), 2);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [presented(second), DisplayEvent::Released { buffer: A }]
    );
    assert_no_readiness(&engine);
}

#[test]
fn replacing_a_pending_frame_drops_it_without_readiness_events() {
    let mut engine = setup(FakeBackend::new(caps(true)));
    let (la, lb) = (layers(A), layers(B));
    let first = engine.present(&frame(&la)).unwrap();
    let second = engine.present(&frame(&lb)).unwrap();
    assert_eq!(engine.backend().commit_count(), 2);
    let events = drain(&mut engine);
    assert!(
        events.iter().all(|e| matches!(
            e,
            DisplayEvent::Dropped { .. } | DisplayEvent::Released { .. }
        )),
        "{events:?}"
    );
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT,
        submission: first
    }));
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(second)]);
    assert_no_readiness(&engine);
}

#[test]
fn layer_removal_releases_the_old_buffer_at_the_next_latch() {
    let mut engine = setup(FakeBackend::new(caps(false)));
    let (la, lb) = (layers(A), layers(B));
    let s1 = engine.present(&frame(&la)).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(s1)]);

    // An empty frame removes the only layer.
    let s2 = engine.present(&frame(&[])).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert!(drain(&mut engine).is_empty());
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [presented(s2), DisplayEvent::Released { buffer: A }]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));

    // The released buffer can be shown again and a different one swapped in.
    let s3 = engine.present(&frame(&lb)).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(s3)]);
    assert_eq!(engine.backend().commit_count(), 3);

    // Unregistering a released buffer is silent.
    engine.unregister_buffer(A).unwrap();
    assert!(drain(&mut engine).is_empty());
    assert_no_readiness(&engine);
}

#[test]
fn device_loss_reports_no_readiness_events() {
    let mut engine = setup(FakeBackend::new(caps(false)));
    let la = layers(A);
    let _ = engine.present(&frame(&la)).unwrap();
    engine.backend_mut().lose_device();
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::DeviceLost), "{events:?}");
    for event in &events {
        assert!(
            matches!(
                event,
                DisplayEvent::Dropped { .. }
                    | DisplayEvent::Released { .. }
                    | DisplayEvent::DeviceLost
            ),
            "{event:?}"
        );
    }
    assert_no_readiness(&engine);
}

/// A backend that refuses every commit: the error is the backend's own,
/// nothing is submitted, and the buffer stays usable.
struct Refusing(FakeBackend);

impl DisplayBackend for Refusing {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.0.capabilities(caps);
    }
    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.0.check(frame, plan)
    }
    fn commit(
        &mut self,
        _submission: SubmissionId,
        _frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        Err(BackendError::Busy)
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.0.poll_event()
    }
}

#[test]
fn backend_error_is_passed_through_unchanged() {
    let mut engine = setup(Refusing(FakeBackend::new(caps(false))));
    let la = layers(A);
    assert_eq!(
        engine.present(&frame(&la)),
        Err(Error::Backend(BackendError::Busy))
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.readiness(A), None);
    assert!(drain(&mut engine).is_empty());
}
