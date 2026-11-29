//! Buffer reuse across readiness tokens (docs/sync-fences.md §3.1, SoW §7).
//!
//! Host tests only, on the fake backend. A buffer goes through several cycles
//! (finish with a token, submit, latch, release, write again); a token of an
//! earlier cycle must not touch the next one, and `Released` is never
//! reported for a buffer that was still waiting on its token and shown.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

const TOKEN_A: ReadyToken = ReadyToken(17);
const TOKEN_B: ReadyToken = ReadyToken(18);
const TOKEN_C: ReadyToken = ReadyToken(19);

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

/// Buffers A and B registered, both still unwritten.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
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

#[test]
fn reuse_after_signal_latch_and_release_uses_the_new_token() {
    let mut e = engine(true);

    // Cycle 1: A with token A.
    e.finish_write_pending(A, TOKEN_A).unwrap();
    let first = show(&mut e, A).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    e.backend_mut().signal_token(TOKEN_A);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(e.readiness(A), None);

    // B replaces A on screen: A is released and handed back.
    e.finish_write(B).unwrap();
    let second = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second), released(A)]);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));

    // Cycle 2: the producer writes A again and finishes with token B.
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, TOKEN_B).unwrap();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(TOKEN_B)));
    let third = show(&mut e, A).unwrap();

    // Token A's late signal finds nothing and does not make A ready.
    assert_eq!(e.readiness_signalled(TOKEN_A), 0);
    e.backend_mut().signal_token(TOKEN_A);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(TOKEN_B)));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, B);

    // Token B signals: the new cycle latches and releases B.
    e.backend_mut().signal_token(TOKEN_B);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(third), released(B)]);
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn late_failure_and_timeout_of_the_old_token_leave_the_new_cycle_alone() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));

    e.finish_write_pending(A, TOKEN_A).unwrap();
    let first = show(&mut e, A).unwrap();
    e.backend_mut().signal_token(TOKEN_A);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    e.finish_write(B).unwrap();
    let second = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second), released(A)]);

    e.begin_write(A).unwrap();
    e.finish_write_pending(A, TOKEN_B).unwrap();
    let third = show(&mut e, A).unwrap();

    // The old token fails late: nothing to fail, nothing dropped.
    assert_eq!(e.readiness_failed(TOKEN_A), Ok(0));
    assert!(e.backend().failed_tokens().is_empty());
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(TOKEN_B)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));

    // The new token still signals and latches.
    e.backend_mut().signal_token(TOKEN_B);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(third), released(B)]);
    // Latched: the timeout no longer applies to either cycle.
    e.advance_time(10_000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(A), None);
    assert!(e.backend().failed_tokens().is_empty());
}

#[test]
fn failed_cycle_then_rewrite_ignores_the_failed_token_forever() {
    let mut e = engine(true);
    e.finish_write(B).unwrap();
    let on_screen = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(on_screen)]);

    // Cycle 1 of A fails while submitted: dropped, released unshown.
    e.finish_write_pending(A, TOKEN_A).unwrap();
    let waiting = show(&mut e, A).unwrap();
    assert_eq!(e.readiness_failed(TOKEN_A), Ok(1));
    assert_eq!(drain(&mut e), [dropped(waiting), released(A)]);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(TOKEN_A)));

    // Cycle 2 with a new token: the old failure state is gone.
    e.begin_write(A).unwrap();
    assert_eq!(e.readiness(A), None);
    e.finish_write_pending(A, TOKEN_B).unwrap();
    let next = show(&mut e, A).unwrap();

    // The old token signals late, at the engine and at the backend.
    assert_eq!(e.readiness_signalled(TOKEN_A), 0);
    e.backend_mut().signal_token(TOKEN_A);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(TOKEN_B)));

    e.backend_mut().signal_token(TOKEN_B);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(next), released(B)]);
}

#[test]
fn timed_out_cycle_then_rewrite_ignores_the_old_timeout_and_signal() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(10));
    e.finish_write_pending(A, TOKEN_A).unwrap();
    e.advance_time(10);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(TOKEN_A)));

    e.begin_write(A).unwrap();
    e.finish_write_pending(A, TOKEN_B).unwrap();
    assert_eq!(e.readiness_signalled(TOKEN_A), 0);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(TOKEN_B)));
    // The new cycle times out on its own clock, from its own start.
    e.advance_time(19);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(TOKEN_B)));
    e.advance_time(20);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(TOKEN_B)));
}

#[test]
fn events_arrive_in_order_for_each_cycle_of_a_reused_buffer() {
    let mut e = engine(true);
    let mut submissions = Vec::new();

    e.finish_write(B).unwrap();
    let base = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(base)]);
    submissions.push(base);

    // A (new token each cycle) and B alternate on screen.
    for (cycle, token) in [TOKEN_A, TOKEN_B, TOKEN_C].into_iter().enumerate() {
        e.finish_write_pending(A, token).unwrap();
        let submitted = show(&mut e, A).unwrap();
        submissions.push(submitted);
        // Pending: nothing latches and nothing is released.
        e.backend_mut().vsync();
        assert!(drain(&mut e).is_empty(), "cycle {cycle}");
        e.backend_mut().signal_token(token);
        e.backend_mut().vsync();
        assert_eq!(
            drain(&mut e),
            [presented(submitted), released(B)],
            "cycle {cycle}"
        );

        // Swap back: B shown again, A released and writable.
        e.begin_write(B).unwrap();
        e.finish_write(B).unwrap();
        let back = show(&mut e, B).unwrap();
        submissions.push(back);
        e.backend_mut().vsync();
        assert_eq!(
            drain(&mut e),
            [presented(back), released(A)],
            "cycle {cycle}"
        );
        assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
        e.begin_write(A).unwrap();
    }
    // Submission ids grow monotonically over reuse.
    assert!(submissions.windows(2).all(|w| w[0].0 < w[1].0));
}

#[test]
fn a_pending_buffer_is_never_released_as_if_shown() {
    let mut e = engine(true);
    e.finish_write(B).unwrap();
    let base = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(base)]);

    e.finish_write_pending(A, TOKEN_A).unwrap();
    show(&mut e, A).unwrap();
    for _ in 0..5 {
        e.backend_mut().vsync();
        assert!(drain(&mut e).is_empty());
    }
    // Still held by the engine: not free, not writable, not unregistrable.
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(
        e.begin_write(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(
        e.unregister_buffer(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
}

#[test]
fn a_pending_buffer_refused_by_a_non_waiting_backend_is_not_released() {
    let mut e = engine(false);
    e.finish_write_pending(A, TOKEN_A).unwrap();
    assert_eq!(
        show(&mut e, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    // After the signal the buffer shows, is replaced, released and reused.
    assert_eq!(e.readiness_signalled(TOKEN_A), 1);
    let first = show(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    e.finish_write(B).unwrap();
    let second = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second), released(A)]);

    e.begin_write(A).unwrap();
    e.finish_write_pending(A, TOKEN_B).unwrap();
    // The old token's signal does not make the new cycle show.
    assert_eq!(e.readiness_signalled(TOKEN_A), 0);
    assert_eq!(
        show(&mut e, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert!(drain(&mut e).is_empty());
}
