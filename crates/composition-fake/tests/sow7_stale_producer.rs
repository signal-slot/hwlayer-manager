//! SoW §7 host tests: stale producers and the deterministic fallback.
//!
//! A producer may stall, never finish a frame, fail its readiness token,
//! stop submitting or come back with a buffer it no longer owns. In every
//! case the engine must keep the last good frame on screen, never scan out
//! an unready buffer, and behave the same on every run. These tests
//! complement `readiness.rs` and `lifecycle.rs`, which cover the single
//! operations, by following whole sequences.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const PRIMARY: PlaneId = PlaneId(1);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

const T: ReadyToken = ReadyToken(17);

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(640, 480),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PRIMARY,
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

/// An engine with buffers A, B and C registered and writable.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B, C] {
        engine.register_buffer(buffer, info()).unwrap();
    }
    engine
}

fn show(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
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

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

/// B finished, submitted and latched: the "last good frame".
fn with_b_on_screen(engine: &mut Engine<FakeBackend>) -> SubmissionId {
    engine.finish_write(B).unwrap();
    let shown = show(engine, B).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(engine), [presented(shown)]);
    shown
}

/// The buffer the fake scans out on the output, if any.
fn scanout_buffer(engine: &Engine<FakeBackend>) -> Option<BufferId> {
    engine.backend().scanout(OUT).map(|planes| planes[0].buffer)
}

// Case 1: begin_write without finish_write.

#[test]
fn stale_begin_write_without_finish_cannot_be_presented() {
    let mut e = engine(false);
    with_b_on_screen(&mut e);
    let commits = e.backend().commit_count();

    // The producer takes A and stalls: it stays Writable.
    e.begin_write(A).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Writable));
    assert_eq!(show(&mut e, A), not_ready(A));
    // Refused before the backend saw a commit.
    assert_eq!(e.backend().commit_count(), commits);

    // Time passing does not make it presentable, even with timeouts set.
    e.set_readiness_timeout(Some(1));
    e.set_latch_timeout(Some(1));
    e.advance_time(1_000_000);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(e.buffer_state(A), Some(BufferState::Writable));

    // The previous frame stays, and nothing was reported.
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(scanout_buffer(&e), Some(B));
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
}

#[test]
fn stale_unwritten_buffer_blocks_only_itself() {
    let mut e = engine(false);
    with_b_on_screen(&mut e);
    e.begin_write(A).unwrap();
    assert_eq!(show(&mut e, A), not_ready(A));

    // Another, finished buffer is still presentable.
    e.finish_write(C).unwrap();
    let next = show(&mut e, C).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(next), released(B)]);
    assert_eq!(scanout_buffer(&e), Some(C));
    assert_eq!(e.buffer_state(A), Some(BufferState::Writable));
}

// Case 2: finish_write_pending with a token that never signals.

#[test]
fn stale_unsignalled_token_waits_and_keeps_the_old_frame() {
    let mut e = engine(true);
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
    assert_eq!(e.backend().pending(OUT), Some(waiting));

    for _ in 0..10 {
        e.backend_mut().vsync();
    }
    assert!(drain(&mut e).is_empty());
    assert_eq!(scanout_buffer(&e), Some(B));
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
}

#[test]
fn stale_unsignalled_token_without_timeouts_waits_forever_silently() {
    // No readiness timeout and no latch timeout: no event, ever.
    let mut e = engine(true);
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();
    show(&mut e, A).unwrap();
    e.advance_time(u64::MAX);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(scanout_buffer(&e), Some(B));
}

#[test]
fn stale_unsignalled_token_past_the_readiness_timeout_drops_the_frame_once() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    e.advance_time(10);
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();

    e.advance_time(109);
    assert!(drain(&mut e).is_empty());
    e.advance_time(110);
    // As found: the token counts as failed (TimedOut), the commit is
    // withdrawn, the submission is Dropped and its buffer Released.
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(drain(&mut e), [dropped(waiting), released(A)]);
    assert_eq!(e.backend().failed_tokens(), [T]);
    assert_eq!(e.backend().pending(OUT), None);
    assert!(e.backend().waiting_tokens(OUT).is_empty());
    assert_eq!(scanout_buffer(&e), Some(B));
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));

    // Reported once; the unready buffer stays refused.
    e.advance_time(1_000_000);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(scanout_buffer(&e), Some(B));
}

// Case 3: readiness_failed, deterministic across runs.

/// A frame that depends on a failing token, then a recovery frame.
/// Returns the event log, the final scanout and the commit count.
fn failed_token_run(waits: bool) -> (Vec<DisplayEvent>, Option<BufferId>, u32) {
    let mut e = engine(waits);
    let mut log = Vec::new();
    with_b_on_screen(&mut e);

    e.finish_write_pending(A, T).unwrap();
    if waits {
        // Submitted and waiting for the token.
        show(&mut e, A).unwrap();
        e.backend_mut().vsync();
    }
    log.extend(drain(&mut e));
    assert_eq!(e.readiness_failed(T), Ok(1));
    log.extend(drain(&mut e));

    // The failed buffer is never scanned out, even after the token signals.
    assert_eq!(show(&mut e, A), not_ready(A));
    e.backend_mut().vsync();
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    log.extend(drain(&mut e));
    assert_eq!(scanout_buffer(&e), Some(B));
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_ne!(e.buffer_state(A), Some(BufferState::Scanning));

    // Recovery with a good buffer.
    e.finish_write(C).unwrap();
    show(&mut e, C).unwrap();
    e.backend_mut().vsync();
    log.extend(drain(&mut e));
    (log, scanout_buffer(&e), e.backend().commit_count())
}

#[test]
fn stale_failed_token_is_deterministic_across_runs() {
    for waits in [false, true] {
        let first = failed_token_run(waits);
        let second = failed_token_run(waits);
        assert_eq!(first, second, "waits={waits}");
        assert_eq!(first.1, Some(C), "waits={waits}");
    }
}

#[test]
fn stale_failed_token_event_log_is_exact() {
    // Submission ids start at 1: B is 1, the waiting A is 2, C is 3.
    let (log, last, _) = failed_token_run(true);
    assert_eq!(last, Some(C));
    assert_eq!(
        log,
        [
            dropped(SubmissionId(2)),
            released(A),
            presented(SubmissionId(3)),
            released(B),
        ]
    );
    // A backend that cannot wait never sees A: the engine refuses it, so
    // the log holds only the recovery frame (B is 1, C is 2).
    let (log, last, _) = failed_token_run(false);
    assert_eq!(last, Some(C));
    assert_eq!(log, [presented(SubmissionId(2)), released(B)]);
}

// Case 4: a producer that stops submitting.

#[test]
fn stale_producer_that_stops_leaves_the_last_frame_with_no_events() {
    let mut e = engine(false);
    with_b_on_screen(&mut e);
    e.set_latch_timeout(Some(10));
    e.set_readiness_timeout(Some(10));
    let commits = e.backend().commit_count();

    for now in (1..=100u64).map(|n| n * 1000) {
        e.advance_time(now);
        e.backend_mut().vsync();
        assert_eq!(e.poll_event(), Ok(None), "at {now}");
    }
    assert_eq!(scanout_buffer(&e), Some(B));
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.backend().pending(OUT), None);
    assert_eq!(e.backend().commit_count(), commits);
}

// Case 5: a stale BufferId after unregister.

#[test]
fn stale_buffer_id_after_unregister_is_refused_everywhere() {
    let mut e = engine(false);
    with_b_on_screen(&mut e);
    e.finish_write(A).unwrap();
    e.unregister_buffer(A).unwrap();
    assert_eq!(e.buffer_state(A), None);

    let unknown = Err(Error::Present(PresentError::UnknownBuffer(A)));
    assert_eq!(e.finish_write(A), unknown);
    assert_eq!(e.begin_write(A), unknown);
    assert_eq!(e.unregister_buffer(A), unknown);
    // Presenting it is refused too; the exact error is the planner's, so
    // only the refusal is recorded.
    assert!(show(&mut e, A).is_err());

    assert_eq!(scanout_buffer(&e), Some(B));
    assert!(drain(&mut e).is_empty());
}

#[test]
fn stale_buffer_id_registered_again_starts_writable_without_old_state() {
    let mut e = engine(false);
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();
    e.unregister_buffer(A).unwrap();
    // The token went with the buffer.
    assert_eq!(e.readiness(A), None);

    e.register_buffer(A, info()).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Writable));
    assert_eq!(e.readiness(A), None);
    // The old "finished" state does not carry over.
    assert_eq!(show(&mut e, A), not_ready(A));
    // A late signal of the old token finds nothing.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(show(&mut e, A), not_ready(A));
    e.finish_write(A).unwrap();
    show(&mut e, A).unwrap();
}

#[test]
fn stale_buffer_id_cannot_be_unregistered_while_on_screen_or_submitted() {
    let mut e = engine(false);
    with_b_on_screen(&mut e);
    let in_use = |buffer| Err(Error::Present(PresentError::BufferInUse(buffer)));
    assert_eq!(e.unregister_buffer(B), in_use(B));
    e.finish_write(A).unwrap();
    show(&mut e, A).unwrap();
    assert_eq!(e.unregister_buffer(A), in_use(A));
    // The refusals changed nothing.
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
}
