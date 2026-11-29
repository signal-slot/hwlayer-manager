//! Unregistering a buffer that carries a readiness token
//! (docs/sync-fences.md §3.1) against the fake backend.
//!
//! This is about destroying a buffer, not removing its layer. Host tests
//! only; the fake models a backend that waits for a token the way a kernel
//! waits on an `IN_FENCE_FD`, nothing more.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const PRIMARY: PlaneId = PlaneId(1);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

const T: ReadyToken = ReadyToken(17);
const U: ReadyToken = ReadyToken(18);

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

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(640, 480),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// An engine with buffers A and B registered and writable.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B] {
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

fn unknown(buffer: BufferId) -> Result<SubmissionId, Error> {
    // The planner looks the buffer up first, so a present sees a plan error.
    Err(Error::Plan(PlanError::UnknownBuffer { layer: 0, buffer }))
}

fn in_use(buffer: BufferId) -> Result<(), Error> {
    Err(Error::Present(PresentError::BufferInUse(buffer)))
}

#[test]
fn unregister_with_a_pending_token_forgets_it() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    e.unregister_buffer(A).unwrap();
    assert_eq!(e.buffer_state(A), None);
    assert_eq!(e.readiness(A), None);

    // The late signal finds no buffer: nothing changes, nothing panics,
    // and no event appears.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness_failed(T), Ok(0));
    e.set_readiness_timeout(Some(1));
    e.advance_time(1000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(show(&mut e, A), unknown(A));
    assert_eq!(e.backend().commit_count(), 0);
}

#[test]
fn unregister_frees_the_slot_of_a_full_table() {
    // 64 is the number of buffers the engine tracks. Every one of them
    // carries a token, so a leaked readiness slot would show here.
    const N: u32 = 64;
    let mut e = Engine::new(FakeBackend::new(caps()));
    for id in 0..N {
        e.register_buffer(BufferId(id), info()).unwrap();
        e.finish_write_pending(BufferId(id), ReadyToken(u64::from(id)))
            .unwrap();
    }
    assert!(e.register_buffer(BufferId(N), info()).is_err());

    for round in 0..3 * N {
        let id = BufferId(round % N);
        e.unregister_buffer(id).unwrap();
        e.register_buffer(id, info()).unwrap();
        assert_eq!(e.readiness(id), None);
        let token = ReadyToken(u64::from(1000 + round));
        e.finish_write_pending(id, token).unwrap();
        assert_eq!(e.readiness(id), Some(ReadinessState::Pending(token)));
    }
}

#[test]
fn unregister_after_signal_before_present() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));

    e.unregister_buffer(A).unwrap();
    assert_eq!(e.buffer_state(A), None);
    assert_eq!(show(&mut e, A), unknown(A));
    // A second signal finds nothing.
    assert_eq!(e.readiness_signalled(T), 0);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().commit_count(), 0);
}

#[test]
fn unregister_while_submitted_on_a_waiting_backend_is_refused() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);

    // The buffer is part of an accepted submission: refused, and the
    // refusal changes neither the state, the token nor the backend wait.
    assert_eq!(e.unregister_buffer(A), in_use(A));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    // Once the token fails the engine drops the submission and releases the
    // buffer; only then can it be unregistered.
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(
        drain(&mut e),
        [dropped(waiting), DisplayEvent::Released { buffer: A }]
    );
    e.unregister_buffer(A).unwrap();
    assert_eq!(e.readiness(A), None);
    // Late signals, at the engine or the backend, change nothing.
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().scanout(OUT), None);
}

#[test]
fn unregister_after_latch_of_a_signalled_token() {
    let mut e = engine(true);
    e.finish_write_pending(A, T).unwrap();
    let first = show(&mut e, A).unwrap();
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);

    // On screen is in use too.
    assert_eq!(e.unregister_buffer(A), in_use(A));
    e.finish_write(B).unwrap();
    let next = show(&mut e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [presented(next), DisplayEvent::Released { buffer: A }]
    );
    e.unregister_buffer(A).unwrap();
    assert_eq!(e.buffer_state(A), None);
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
}

#[test]
fn reregistered_buffer_starts_without_stale_readiness() {
    for waits in [false, true] {
        let mut e = engine(waits);
        e.set_readiness_timeout(Some(10));
        e.finish_write_pending(A, T).unwrap();
        e.unregister_buffer(A).unwrap();

        e.register_buffer(A, info()).unwrap();
        assert_eq!(e.buffer_state(A), Some(BufferState::Writable));
        assert_eq!(e.readiness(A), None);

        // The old token neither fails nor times out the new A.
        e.advance_time(1000);
        assert_eq!(e.readiness_failed(T), Ok(0));
        assert_eq!(e.readiness_signalled(T), 0);
        assert_eq!(e.readiness(A), None);
        assert!(drain(&mut e).is_empty());

        // Plain finish: shown at once, with no token given to the backend.
        e.finish_write(A).unwrap();
        let first = show(&mut e, A).unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(first)]);
        assert!(e.backend().readiness_log().is_empty());
        assert!(e.backend().waiting_tokens(OUT).is_empty());
    }
}

#[test]
fn reregistered_buffer_takes_a_new_token_independently() {
    let mut e = engine(false);
    e.finish_write_pending(A, T).unwrap();
    e.unregister_buffer(A).unwrap();
    e.register_buffer(A, info()).unwrap();
    e.finish_write_pending(A, U).unwrap();

    // The old token does nothing to the new pending one.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(U)));
    assert_eq!(e.readiness_signalled(U), 1);
    assert_eq!(e.readiness(A), None);
    show(&mut e, A).unwrap();
}

#[test]
fn without_tokens_unregister_behaves_as_before() {
    for waits in [false, true] {
        let mut e = engine(waits);
        assert_eq!(
            e.unregister_buffer(BufferId(99)),
            Err(Error::Present(PresentError::UnknownBuffer(BufferId(99))))
        );

        // A writable buffer can go.
        e.unregister_buffer(B).unwrap();
        e.finish_write(A).unwrap();
        let first = show(&mut e, A).unwrap();
        // Submitted: refused.
        assert_eq!(e.unregister_buffer(A), in_use(A));
        assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(first)]);
        // Scanning: refused.
        assert_eq!(e.unregister_buffer(A), in_use(A));

        e.register_buffer(B, info()).unwrap();
        e.finish_write(B).unwrap();
        let next = show(&mut e, B).unwrap();
        e.backend_mut().vsync();
        assert_eq!(
            drain(&mut e),
            [presented(next), DisplayEvent::Released { buffer: A }]
        );
        e.unregister_buffer(A).unwrap();
        assert_eq!(e.buffer_state(A), None);
        assert_eq!(show(&mut e, A), unknown(A));
        assert!(e.backend().readiness_log().is_empty());
    }
}
