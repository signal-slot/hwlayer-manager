//! The caller's promise (`Engine::finish_write`) and the readiness token
//! (`Engine::finish_write_pending`, docs/sync-fences.md §3.1) together, at
//! the core level, against a minimal backend defined here.
//!
//! What the code does today, as these tests pin it:
//!
//! * A buffer is shown only if it is not writable (`finish_write*` was
//!   called) and has no pending, failed or timed-out token. There is no way
//!   to attach a token without finishing the write, so "token signalled but
//!   `finish_write` never called" can only arise when the buffer was handed
//!   back with `begin_write`; it is still refused.
//! * Every one of these refusals is the same variant,
//!   `PresentError::BufferNotReady(buffer)`. They are told apart by
//!   `Engine::readiness` and `Engine::buffer_state`, not by the error.
//!   Calling `finish_write` on a buffer that is already finished is the
//!   one distinct error: `BufferNotWritable`.
//!
//! Host tests only: they say nothing about any kernel or board.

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
const T: ReadyToken = ReadyToken(17);

/// Commits and latches on request; `waits` selects the readiness mode.
struct Backend {
    waits: bool,
    events: Vec<BackendEvent>,
    pending: Option<SubmissionId>,
    readiness_calls: usize,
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

    fn set_readiness(&mut self, _: BufferId, _: ReadyToken) -> Result<(), BackendError> {
        self.readiness_calls += 1;
        Ok(())
    }

    fn clear_readiness(&mut self, _: BufferId) {
        self.readiness_calls += 1;
    }

    fn readiness_failed(&mut self, _: ReadyToken) {
        self.readiness_calls += 1;
        self.pending = None;
    }
}

/// An engine with A and B registered (so both start writable).
fn engine(waits: bool) -> Engine<Backend> {
    let mut engine = Engine::new(Backend {
        waits,
        events: Vec::new(),
        pending: None,
        readiness_calls: 0,
    });
    for buffer in [A, B] {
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

#[test]
fn never_finished_buffer_is_refused_and_a_token_cannot_change_that() {
    let mut engine = engine(false);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Writable));
    assert_eq!(engine.readiness(A), None);
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    // A signal for a token that no buffer is pending on changes nothing.
    assert_eq!(engine.readiness_signalled(T), 0);
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    assert!(drain(&mut engine).is_empty());
}

#[test]
fn buffer_handed_back_for_writing_is_refused_though_its_token_signalled() {
    let mut engine = engine(false);
    engine.finish_write_pending(A, T).unwrap();
    assert_eq!(engine.readiness_signalled(T), 1);
    // A new draw starts and finish_write is not called again: the earlier
    // signal does not make the buffer showable.
    engine.begin_write(A).unwrap();
    assert_eq!(engine.readiness_signalled(T), 0);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Writable));
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
}

#[test]
fn finish_write_while_the_token_is_pending_is_refused_as_pending() {
    let mut engine = engine(false);
    engine.finish_write_pending(A, T).unwrap();
    // The buffer is finished, so a second finish_write has its own error
    // and does not clear the token.
    assert_eq!(
        engine.finish_write(A),
        Err(Error::Present(PresentError::BufferNotWritable(A)))
    );
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    // Showing it is refused: the same variant as a never-finished buffer.
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
}

#[test]
fn refusals_share_one_error_and_differ_by_state() {
    let mut engine = engine(false);
    engine.finish_write_pending(A, T).unwrap(); // pending
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    assert_eq!(show(&mut engine, B), Err(not_ready(B))); // never finished
    assert_eq!(engine.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(engine.readiness(B), None);
    assert_eq!(engine.buffer_state(B), Some(BufferState::Writable));
}

#[test]
fn finished_and_signalled_is_accepted() {
    let mut engine = engine(false);
    engine.finish_write_pending(A, T).unwrap();
    assert_eq!(engine.readiness_signalled(T), 1);
    assert_eq!(engine.readiness(A), None);
    assert!(show(&mut engine, A).is_ok());
    // No readiness call reaches a backend that does not wait.
    assert_eq!(engine.backend().readiness_calls, 0);
}

#[test]
fn failed_token_after_finish_write_is_refused_even_after_a_late_signal() {
    let mut engine = engine(false);
    engine.finish_write_pending(A, T).unwrap();
    assert_eq!(engine.readiness_failed(T), Ok(1));
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    assert_eq!(engine.readiness_signalled(T), 0);
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    // Writing it again with a plain promise is the way out.
    engine.begin_write(A).unwrap();
    engine.finish_write(A).unwrap();
    assert!(show(&mut engine, A).is_ok());
}

#[test]
fn timed_out_token_without_a_submission_is_refused() {
    let mut engine = engine(false);
    engine.set_readiness_timeout(Some(10));
    engine.advance_time(0);
    engine.finish_write_pending(A, T).unwrap();
    engine.advance_time(10);
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(show(&mut engine, A), Err(not_ready(A)));
}

#[test]
fn failed_or_timed_out_token_on_a_waiting_backend_drops_the_submission() {
    for timed_out in [false, true] {
        let mut engine = engine(true);
        engine.set_readiness_timeout(Some(10));
        engine.advance_time(0);
        engine.finish_write_pending(A, T).unwrap();
        let submission = show(&mut engine, A).unwrap();
        if timed_out {
            engine.advance_time(10);
            assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(T)));
        } else {
            assert_eq!(engine.readiness_failed(T), Ok(1));
            assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(T)));
        }
        let events = drain(&mut engine);
        assert!(events.contains(&DisplayEvent::Dropped {
            output: OUT,
            submission,
        }));
        assert!(events.contains(&DisplayEvent::Released { buffer: A }));
        assert!(!events
            .iter()
            .any(|e| matches!(e, DisplayEvent::Presented { .. })));
        assert_eq!(show(&mut engine, A), Err(not_ready(A)));
    }
}

#[test]
fn finish_write_only_caller_sees_the_old_behaviour() {
    for waits in [false, true] {
        let mut engine = engine(waits);
        engine.set_readiness_timeout(Some(1));
        // Not finished: refused. Finished: accepted.
        assert_eq!(show(&mut engine, A), Err(not_ready(A)));
        engine.finish_write(A).unwrap();
        assert_eq!(engine.readiness(A), None);
        assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
        let submission = show(&mut engine, A).unwrap();
        engine.advance_time(1_000);
        let pending = engine.backend_mut().pending.take().unwrap();
        assert_eq!(pending, submission);
        engine.backend_mut().events.push(BackendEvent::Latched {
            output: OUT,
            submission,
        });
        let events = drain(&mut engine);
        assert!(events
            .iter()
            .any(|e| matches!(e, DisplayEvent::Presented { .. })));
        assert!(!events
            .iter()
            .any(|e| matches!(e, DisplayEvent::Dropped { .. })));
        // Never a readiness call, even on a backend that waits.
        assert_eq!(engine.backend().readiness_calls, 0);
        // Finishing twice is the old error.
        assert_eq!(
            engine.finish_write(A),
            Err(Error::Present(PresentError::BufferNotWritable(A)))
        );
    }
}
