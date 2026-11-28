//! Readiness tokens (docs/sync-fences.md §3.1) combined with a nonblocking
//! commit that is still in flight or a backend that answers busy.
//!
//! Fake-backend, host-only results. Nothing here is a hardware or vkms claim
//! and none of it counts toward a milestone. The tests pin what the engine
//! does today: which frame is submitted, which events are emitted, and that
//! a buffer whose readiness is pending or failed is never scanned out.

use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, BufferState, Capabilities, DisplayBackend,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError, ReadinessState, ReadyToken,
    Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const T: ReadyToken = ReadyToken(21);
const U: ReadyToken = ReadyToken(22);

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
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

/// Wraps a waiting fake and answers the next `busy` commits that arrive
/// while a frame is pending with `BackendError::Busy`, as a driver would with
/// `-EBUSY`. Readiness calls are forwarded so the token path stays real.
struct BusyBackend {
    inner: FakeBackend,
    busy: u32,
}

impl DisplayBackend for BusyBackend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.inner.capabilities(caps);
    }
    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.inner.check(frame, plan)
    }
    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        if self.busy > 0 && self.inner.pending(frame.output).is_some() {
            self.busy -= 1;
            return Err(BackendError::Busy);
        }
        self.inner.commit(submission, frame, plan)
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.inner.poll_event()
    }
    fn waits_for_readiness(&self) -> bool {
        self.inner.waits_for_readiness()
    }
    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.inner.set_readiness(buffer, token)
    }
    fn clear_readiness(&mut self, buffer: BufferId) {
        self.inner.clear_readiness(buffer);
    }
    fn readiness_failed(&mut self, token: ReadyToken) {
        self.inner.readiness_failed(token);
    }
}

fn fake(replace_pending: bool) -> FakeBackend {
    let mut backend = FakeBackend::new(caps(replace_pending));
    backend.set_waits_for_readiness(true);
    backend
}

fn engine_with<D: DisplayBackend>(backend: D) -> Engine<D> {
    let mut engine = Engine::new(backend);
    for buffer in [A, B, C] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine
}

fn show<D: DisplayBackend>(
    engine: &mut Engine<D>,
    buffer: BufferId,
) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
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

fn dropped(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn busy() -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::Busy(OUT)))
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

/// Buffer B finished plainly and submitted; its commit is in flight.
fn with_b_in_flight<D: DisplayBackend>(engine: &mut Engine<D>) -> SubmissionId {
    engine.finish_write(B).unwrap();
    show(engine, B).unwrap()
}

#[test]
fn busy_is_reported_before_a_pending_buffer_is_considered() {
    // B's commit is in flight; A is marked pending. Presenting A is refused as
    // busy (the engine checks the output first), not as not ready; nothing
    // is committed. docs/sync-fences.md does not order the two refusals.
    let mut e = engine_with(fake(false));
    let first = with_b_in_flight(&mut e);
    e.finish_write_pending(A, T).unwrap();
    let commits = e.backend().commit_count();

    assert_eq!(show(&mut e, A), busy());
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().pending(OUT), Some(first));
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert!(drain(&mut e).is_empty());

    // The in-flight frame is unaffected and latches at its flip.
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
}

#[test]
fn token_signalled_while_busy_makes_the_retry_succeed_after_the_flip() {
    let mut e = engine_with(fake(false));
    let first = with_b_in_flight(&mut e);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(show(&mut e, A), busy());

    // The signal arrives while B's commit is still in flight. The refusal
    // stays busy, and A stays ready for the retry.
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(A), None);
    assert_eq!(show(&mut e, A), busy());
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.backend().pending(OUT), Some(first));
    assert!(drain(&mut e).is_empty());

    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    let second = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second), released(B)]);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, A);
}

#[test]
fn backend_busy_for_a_second_frame_leaves_the_token_wait_alone() {
    // The engine may replace, the backend says busy. A is pending (accepted by
    // a waiting backend and submitted first); then B is refused as busy by the
    // backend, and the first frame is untouched.
    let backend = BusyBackend {
        inner: fake(true),
        busy: 1,
    };
    let mut e = engine_with(backend);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    e.finish_write(B).unwrap();

    assert_eq!(show(&mut e, B), Err(Error::Backend(BackendError::Busy)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(e.backend().inner.pending(OUT), Some(waiting));
    assert_eq!(e.backend().inner.waiting_tokens(OUT), [T]);
    assert!(drain(&mut e).is_empty());

    // Still waiting: a flip does not latch an unsignalled frame.
    e.backend_mut().inner.vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().inner.scanout(OUT), None);

    // Signalled: the frame latches.
    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().inner.vsync();
    assert_eq!(drain(&mut e), [presented(waiting)]);
    assert_eq!(e.backend().inner.scanout(OUT).unwrap()[0].buffer, A);
}

#[test]
fn signal_while_in_flight_latches_that_frame_and_busy_frame_waits() {
    // The engine refuses a second frame (replace_pending false) while the
    // waiting frame is in flight; the signal lets the first one latch, then
    // the second goes through.
    let mut e = engine_with(fake(false));
    e.finish_write_pending(A, T).unwrap();
    let first = show(&mut e, A).unwrap();
    e.finish_write(B).unwrap();
    assert_eq!(show(&mut e, B), busy());
    assert_eq!(e.backend().commit_count(), 1);

    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(show(&mut e, B), busy());
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);

    let second = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second), released(A)]);
}

#[test]
fn failure_while_busy_drops_the_waiting_frame_and_frees_the_output() {
    let mut e = engine_with(fake(false));
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    e.finish_write(B).unwrap();
    assert_eq!(show(&mut e, B), busy());

    assert_eq!(e.readiness_failed(T), Ok(1));
    // Observable drop, buffer released, nothing scanned out.
    assert_eq!(drain(&mut e), [dropped(waiting), released(A)]);
    assert_eq!(e.backend().failed_tokens(), [T]);
    assert_eq!(e.backend().pending(OUT), None);
    assert_eq!(e.backend().scanout(OUT), None);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(show(&mut e, A), not_ready(A));

    // The output is no longer busy: B goes through.
    let second = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second)]);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
}

#[test]
fn failure_while_a_plain_frame_is_in_flight_refuses_the_failed_buffer_only() {
    let mut e = engine_with(fake(false));
    let first = with_b_in_flight(&mut e);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));

    // Nothing of A was submitted: no drop event. The in-flight frame is intact.
    assert!(drain(&mut e).is_empty());
    assert_eq!(show(&mut e, A), not_ready(A));
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
}

#[test]
fn replacing_a_waiting_frame_drops_it_and_a_late_signal_changes_nothing() {
    let mut e = engine_with(fake(true));
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    e.finish_write(C).unwrap();
    let replacement = show(&mut e, C).unwrap();
    assert_eq!(drain(&mut e), [dropped(waiting), released(A)]);

    e.readiness_signalled(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(replacement)]);
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, C);
}

#[test]
fn two_tokens_one_fails_while_the_other_frame_is_busy() {
    // A waits on T and is in flight; B waits on U and is refused as busy.
    // Failing U does not touch the output (B was never submitted); failing T
    // drops A.
    let mut e = engine_with(fake(false));
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    e.finish_write_pending(B, U).unwrap();
    assert!(show(&mut e, B).is_err());
    assert_eq!(e.backend().commit_count(), 1);

    assert_eq!(e.readiness_failed(U), Ok(1));
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().pending(OUT), Some(waiting));

    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(drain(&mut e), [dropped(waiting), released(A)]);
    assert_eq!(e.backend().scanout(OUT), None);
}
