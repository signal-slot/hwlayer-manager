//! SoW §3.3, "device loss": what the engine API does after the display
//! device is lost, on the fake backend.
//!
//! Event ORDER across a loss is covered by `sow3_event_order.rs` and
//! `lifecycle.rs`; this file asserts the API surface: the result of every
//! engine call after a loss, the buffer states, recovery and idempotence.
//! Host result only; nothing here is evidence about a real device (the DRM
//! view is in `crates/composition-drm/tests/lost_master.rs`).
//!
//! Gaps found (current behaviour is asserted, the design is the owner's):
//! - gap: after a loss the engine keeps planning against the capabilities it
//!   had before; owner decision whether it should report an empty set.
//! - gap: `probe()` alone does not recover: the loss is a backend state, and
//!   only the backend's `restore` (backend-specific) ends it; there is no
//!   engine-level "reopen"; owner decision.
//! - gap: buffers are `BufferState::Ready` after a loss, not `Writable`;
//!   they are reusable (`begin_write` works) but the producer must call it;
//!   owner decision whether the loss should hand them back as writable.
//! - gap: a repeated `DeviceLost` is reported again as another
//!   `DisplayEvent::DeviceLost` (not coalesced); owner decision.

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError, ReadyToken, Rect, Size, SubmissionId,
    Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const LOST: Error = Error::Backend(BackendError::DeviceLost);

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
        size: Size::new(640, 480),
        format: PixelFormat::ARGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    for buffer in [A, B, C] {
        engine.register_buffer(buffer, info()).unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layer(buffer: BufferId) -> [Layer; 1] {
    [Layer::new(buffer, FULL, FULL, 0)]
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn states(engine: &Engine<FakeBackend>) -> Vec<Option<BufferState>> {
    [A, B, C].iter().map(|b| engine.buffer_state(*b)).collect()
}

/// `A` on screen, `B` pending, then the device lost; events not polled.
fn lost_with_pending(engine: &mut Engine<FakeBackend>) {
    let la = layer(A);
    engine.present(&frame(&la)).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(engine).len(), 1);
    let lb = layer(B);
    engine.present(&frame(&lb)).unwrap();
    engine.backend_mut().lose_device();
}

fn assert_all_reusable(engine: &mut Engine<FakeBackend>) {
    for buffer in [A, B, C] {
        let state = engine.buffer_state(buffer);
        assert!(
            matches!(state, Some(BufferState::Ready | BufferState::Writable)),
            "{buffer:?} is {state:?}"
        );
        engine.begin_write(buffer).unwrap();
        assert_eq!(engine.buffer_state(buffer), Some(BufferState::Writable));
        engine.finish_write(buffer).unwrap();
    }
}

#[test]
fn every_call_after_a_polled_loss_fails_cleanly_or_works_without_panic() {
    let mut engine = engine();
    lost_with_pending(&mut engine);
    assert_eq!(drain(&mut engine).last(), Some(&DisplayEvent::DeviceLost));

    let la = layer(A);
    let f = frame(&la);
    assert_eq!(engine.validate(&f), Err(LOST));
    assert_eq!(engine.present(&f), Err(LOST));

    // A plan made before the loss: committed before the loss was polled it
    // fails with the loss ...
    let mut early = self::engine();
    let plan = early.validate(&f).unwrap();
    early.backend_mut().lose_device();
    assert_eq!(early.commit(&f, &plan), Err(LOST));
    // ... committed after the loss was polled it is stale.
    let mut late = self::engine();
    let plan = late.validate(&f).unwrap();
    late.backend_mut().lose_device();
    drain(&mut late);
    assert_eq!(late.commit(&f, &plan), Err(Error::StalePlan));

    // Buffer bookkeeping keeps working.
    engine.register_buffer(BufferId(9), info()).unwrap();
    assert_eq!(
        engine.buffer_state(BufferId(9)),
        Some(BufferState::Writable)
    );
    engine.finish_write(BufferId(9)).unwrap();
    engine.unregister_buffer(BufferId(9)).unwrap();
    assert_eq!(engine.buffer_state(BufferId(9)), None);
    engine.unregister_buffer(C).unwrap();
    assert_eq!(engine.buffer_state(C), None);
    // Misuse is an error, not a panic.
    assert!(engine.unregister_buffer(C).is_err());
    assert!(engine.begin_write(C).is_err());
    assert!(engine.finish_write(C).is_err());

    // Readiness calls.
    assert_eq!(engine.readiness(A), None);
    assert_eq!(engine.readiness_signalled(ReadyToken(1)), 0);
    assert_eq!(engine.readiness_failed(ReadyToken(1)), Ok(0));
    engine.begin_write(A).unwrap();
    engine.finish_write_pending(A, ReadyToken(7)).unwrap();
    assert!(engine.readiness(A).is_some());
    assert_eq!(engine.readiness_signalled(ReadyToken(7)), 1);
    assert_eq!(engine.readiness(A), None);
    engine.begin_write(A).unwrap();
    engine.finish_write_pending(A, ReadyToken(8)).unwrap();
    assert!(engine.present(&f).is_err());
    assert_eq!(engine.readiness_failed(ReadyToken(8)), Ok(1));
    engine.advance_time(1000);
    assert!(engine.poll_event().unwrap().is_none());
}

#[test]
fn a_waiting_backend_reports_the_loss_from_validate_and_present() {
    let mut engine = engine();
    engine.backend_mut().set_waits_for_readiness(true);
    engine.begin_write(A).unwrap();
    engine.finish_write_pending(A, ReadyToken(5)).unwrap();
    engine.backend_mut().lose_device();
    drain(&mut engine);
    let la = layer(A);
    assert_eq!(engine.validate(&frame(&la)), Err(LOST));
    assert_eq!(engine.present(&frame(&la)), Err(LOST));
}

#[test]
fn buffers_are_reusable_after_loss_whether_polled_or_not() {
    let mut polled = engine();
    lost_with_pending(&mut polled);
    drain(&mut polled);
    assert_all_reusable(&mut polled);

    // Not polled: the loss is still queued in the backend, so the states
    // have not moved yet; the first call that pulls events applies it.
    let mut unpolled = engine();
    lost_with_pending(&mut unpolled);
    assert_eq!(unpolled.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(unpolled.buffer_state(B), Some(BufferState::Submitted));
    let lc = layer(C);
    assert_eq!(unpolled.present(&frame(&lc)), Err(LOST));
    assert_all_reusable(&mut unpolled);
}

#[test]
fn nothing_is_on_screen_or_pending_after_loss() {
    let mut engine = engine();
    lost_with_pending(&mut engine);
    drain(&mut engine);
    assert_eq!(engine.backend().scanout(OUT), None);
    assert_eq!(engine.backend().pending(OUT), None);
    engine.unregister_buffer(A).unwrap();
    engine.unregister_buffer(B).unwrap();
}

#[test]
fn loss_during_commit_and_loss_found_by_poll_event_end_the_same() {
    let la = layer(A);

    let mut by_poll = engine();
    by_poll.present(&frame(&la)).unwrap();
    by_poll.backend_mut().lose_device();
    let events_poll = drain(&mut by_poll);

    let mut by_commit = engine();
    by_commit
        .backend_mut()
        .inject_event_in_next_commit(BackendEvent::DeviceLost);
    assert_eq!(by_commit.present(&frame(&la)), Err(LOST));
    let events_commit = drain(&mut by_commit);

    assert_eq!(states(&by_poll), states(&by_commit));
    for events in [&events_poll, &events_commit] {
        assert_eq!(
            events
                .iter()
                .filter(|e| **e == DisplayEvent::DeviceLost)
                .count(),
            1
        );
        assert_eq!(events.last(), Some(&DisplayEvent::DeviceLost));
    }
    // The engine-side end state is the same: nothing queued, buffers reusable.
    for engine in [&mut by_poll, &mut by_commit] {
        assert!(drain(engine).is_empty());
        assert_all_reusable(engine);
    }
    // gap: the injected event does not put the fake backend itself into the
    // lost state (only `lose_device` does), so a later present is not
    // refused with DeviceLost there but reaches the backend (here: Busy,
    // since the fake's lost-event commit left its own frame pending). The
    // engine treats a DeviceLost event as the end of the frame, but does not
    // remember "lost" itself: refusing later calls is the backend's job;
    // owner decision whether the engine should latch a lost state.
    let lc = layer(C);
    assert_eq!(by_poll.present(&frame(&lc)), Err(LOST));
    assert_eq!(
        by_commit.present(&frame(&lc)),
        Err(Error::Backend(BackendError::Busy))
    );
}

#[test]
fn a_loss_found_by_commit_fails_it_without_a_submission() {
    let mut engine = engine();
    let la = layer(A);
    let f = frame(&la);
    let plan = engine.validate(&f).unwrap();
    engine.backend_mut().lose_device();
    let commits = engine.backend().commit_count();
    assert_eq!(engine.commit(&f, &plan), Err(LOST));
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(drain(&mut engine), [DisplayEvent::DeviceLost]);
}

#[test]
fn repeated_loss_events_leave_the_state_unchanged() {
    let mut engine = engine();
    lost_with_pending(&mut engine);
    drain(&mut engine);
    let before = states(&engine);
    for _ in 0..4 {
        engine.backend_mut().inject_event(BackendEvent::DeviceLost);
    }
    // gap: each repeat is reported again; owner decision whether to coalesce.
    assert_eq!(drain(&mut engine), [DisplayEvent::DeviceLost; 4]);
    assert_eq!(before, states(&engine));
    let la = layer(A);
    assert_eq!(engine.present(&frame(&la)), Err(LOST));
    assert_all_reusable(&mut engine);
}

#[test]
fn a_latch_reported_after_the_loss_is_an_error_not_a_panic() {
    let mut engine = engine();
    lost_with_pending(&mut engine);
    drain(&mut engine);
    engine.backend_mut().inject_event(BackendEvent::Latched {
        output: OUT,
        submission: SubmissionId(1),
    });
    assert!(matches!(
        engine.poll_event(),
        Err(Error::Present(PresentError::UnexpectedLatch { .. }))
    ));
    assert_all_reusable(&mut engine);
}

#[test]
fn probe_alone_does_not_recover_but_restore_does() {
    let mut engine = engine();
    lost_with_pending(&mut engine);
    drain(&mut engine);
    // gap: capabilities are not cleared by a loss; owner decision.
    let before = *engine.capabilities();
    // gap: probe() cannot end a loss, only the backend's restore() can.
    engine.probe();
    assert_eq!(*engine.capabilities(), before);
    let la = layer(A);
    let f = frame(&la);
    assert_eq!(engine.validate(&f), Err(LOST));
    assert_eq!(engine.present(&f), Err(LOST));

    engine.backend_mut().restore(caps());
    // present collects the queued CapabilitiesChanged first, so it works.
    let sub = engine.present(&f).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::Presented {
            output: OUT,
            submission: sub
        }]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn plans_from_before_the_loss_stay_stale_after_recovery() {
    let mut engine = engine();
    let la = layer(A);
    let f = frame(&la);
    let old = engine.validate(&f).unwrap();
    engine.backend_mut().lose_device();
    drain(&mut engine);
    engine.backend_mut().restore(caps());
    engine.probe();
    assert_eq!(engine.commit(&f, &old), Err(Error::StalePlan));
    // The queued CapabilitiesChanged is collected by commit and stales a
    // plan made before it was applied.
    let plan = engine.validate(&f).unwrap();
    assert_eq!(engine.commit(&f, &plan), Err(Error::StalePlan));
    let plan = engine.validate(&f).unwrap();
    assert!(engine.commit(&f, &plan).is_ok());
}
