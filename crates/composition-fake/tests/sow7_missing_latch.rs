//! SoW §7 "Handle VSYNC, missing interrupts": a latch that never arrives.
//!
//! The engine has no clock. [`Engine::advance_time`] is the only source of
//! time, and a latch timeout is reported only when one was configured with
//! [`Engine::set_latch_timeout`]. The report is advisory: the submission stays
//! pending and its buffers stay in use, because the hardware may still latch
//! it. Recovery is the client's decision.
//!
//! Requirement status: the "missing interrupt" half of §7 is met on the host
//! by `LatchTimeout` (reported once, nothing else changes) plus the late-latch
//! path. A real missed interrupt on hardware is not measured here; the fake
//! backend simply withholds `vsync`.
//!
//! Basic latch/timeout bookkeeping is also unit-tested in `presentation.rs`
//! and covered at random in `event_order.rs`; this file pins the engine-level
//! behaviour end to end.

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 64, 64);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const TIMEOUT: u64 = 16;

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(64, 64),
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

fn engine(replace_pending: bool, timeout: Option<u64>) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(replace_pending)));
    for buffer in [A, B] {
        engine
            .register_buffer(
                buffer,
                BufferInfo {
                    size: Size::new(64, 64),
                    format: PixelFormat::ARGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine.set_latch_timeout(timeout);
    engine
}

fn present(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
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

fn timeout_event(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::LatchTimeout {
        output: OUT,
        submission,
    }
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

#[test]
fn overdue_submission_is_reported_once_and_stays_pending() {
    let mut engine = engine(false, Some(TIMEOUT));
    engine.advance_time(1000);
    let first = present(&mut engine, A).unwrap();

    // Not overdue yet: one tick short of the timeout.
    engine.advance_time(1000 + TIMEOUT - 1);
    assert!(drain(&mut engine).is_empty());

    engine.advance_time(1000 + TIMEOUT);
    assert_eq!(drain(&mut engine), [timeout_event(first)]);

    // Time keeps moving and no vsync ever comes: still exactly one report.
    for now in [1100, 5000, u64::MAX] {
        engine.advance_time(now);
        assert!(drain(&mut engine).is_empty(), "no repeat at {now}");
    }

    // The submission is still pending in the backend and in the engine.
    assert_eq!(engine.backend().pending(OUT), Some(first));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));

    // Its buffer is protected: no redraw, no unregister.
    assert_eq!(
        engine.begin_write(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(
        engine.unregister_buffer(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
}

#[test]
fn without_a_configured_timeout_nothing_is_ever_reported() {
    let mut engine = engine(false, None);
    engine.advance_time(0);
    let first = present(&mut engine, A).unwrap();
    for now in [1, 16, 1_000, u64::MAX] {
        engine.advance_time(now);
        assert!(drain(&mut engine).is_empty(), "no report at {now}");
    }
    assert_eq!(engine.backend().pending(OUT), Some(first));

    // Turning it on later reports the long-overdue submission once.
    engine.set_latch_timeout(Some(TIMEOUT));
    engine.advance_time(u64::MAX);
    assert_eq!(drain(&mut engine), [timeout_event(first)]);

    // Turning it off again stops reports for new submissions.
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);
    engine.set_latch_timeout(None);
    engine.begin_write(B).unwrap();
    engine.finish_write(B).unwrap();
    let _second = present(&mut engine, B).unwrap();
    engine.advance_time(u64::MAX);
    assert!(drain(&mut engine).is_empty());
}

#[test]
fn late_vsync_after_timeout_presents_then_releases_replaced_buffers() {
    let mut engine = engine(false, Some(TIMEOUT));
    engine.advance_time(0);

    // Get A on screen, then B pending and overdue.
    let first = present(&mut engine, A).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);

    engine.advance_time(100);
    let second = present(&mut engine, B).unwrap();
    engine.advance_time(100 + TIMEOUT);
    assert_eq!(drain(&mut engine), [timeout_event(second)]);

    // The latch finally arrives. Documented order: Presented first, then
    // Released for the buffer it replaced on screen; no second LatchTimeout.
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [presented(second), DisplayEvent::Released { buffer: A }]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(engine.backend().pending(OUT), None);

    engine.advance_time(10_000);
    assert!(drain(&mut engine).is_empty(), "no timeout after the latch");
    // A can be redrawn now.
    engine.begin_write(A).unwrap();
}

/// Recorded as found: with a backend that cannot replace a pending commit
/// (`replace_pending: false`), a second submit while the first is overdue is
/// refused. The first stays pending (not dropped), keeps its buffers and can
/// still latch. Being overdue does not make it replaceable.
#[test]
fn second_submit_while_overdue_is_refused_when_the_backend_cannot_replace() {
    let mut engine = engine(false, Some(TIMEOUT));
    engine.advance_time(0);
    let first = present(&mut engine, A).unwrap();
    engine.advance_time(TIMEOUT);
    assert_eq!(drain(&mut engine), [timeout_event(first)]);

    let refused = present(&mut engine, B);
    assert!(
        matches!(
            refused,
            Err(Error::Present(PresentError::Busy(OUT))) | Err(Error::Backend(BackendError::Busy))
        ),
        "found: {refused:?}"
    );
    assert!(drain(&mut engine).is_empty(), "no Dropped for the first");
    assert_eq!(engine.backend().pending(OUT), Some(first));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    // The refused frame's buffer is untouched.
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));

    // The first latches late and the retry then goes through.
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);
    let second = present(&mut engine, B).unwrap();
    assert!(second > first);
}

/// Recorded as found: with a backend that can replace a pending commit, the
/// overdue first submission is `Dropped` (it was reported `LatchTimeout`
/// before, and is never `Presented`), and its buffer is released. The second
/// gets a fresh deadline counted from its own submit time.
#[test]
fn second_submit_while_overdue_drops_the_first_when_the_backend_can_replace() {
    let mut engine = engine(true, Some(TIMEOUT));
    engine.advance_time(0);
    let first = present(&mut engine, A).unwrap();
    engine.advance_time(TIMEOUT);
    assert_eq!(drain(&mut engine), [timeout_event(first)]);

    engine.advance_time(TIMEOUT + 5);
    let second = present(&mut engine, B).unwrap();
    assert_eq!(
        drain(&mut engine),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: first
            },
            DisplayEvent::Released { buffer: A },
        ]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.backend().pending(OUT), Some(second));

    // New deadline: not overdue one tick short, overdue at the timeout.
    engine.advance_time(TIMEOUT + 5 + TIMEOUT - 1);
    assert!(drain(&mut engine).is_empty());
    engine.advance_time(TIMEOUT + 5 + TIMEOUT);
    assert_eq!(drain(&mut engine), [timeout_event(second)]);

    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(second)]);
}

#[test]
fn time_going_backwards_or_standing_still_does_not_fire() {
    let mut engine = engine(false, Some(TIMEOUT));
    engine.advance_time(1000);
    let first = present(&mut engine, A).unwrap();

    // Zero advance, repeated.
    for _ in 0..3 {
        engine.advance_time(1000);
        assert!(drain(&mut engine).is_empty());
    }
    // Backwards, including to zero (saturating, no underflow panic).
    for now in [999, 500, 0] {
        engine.advance_time(now);
        assert!(drain(&mut engine).is_empty(), "no report at {now}");
    }
    // Still not overdue just under the deadline.
    engine.advance_time(1000 + TIMEOUT - 1);
    assert!(drain(&mut engine).is_empty());
    engine.advance_time(1000 + TIMEOUT);
    assert_eq!(drain(&mut engine), [timeout_event(first)]);
}

/// Recorded as found: with timeout 0 the check `elapsed < timeout` is never
/// true, so a pending submission is reported at the first `advance_time`,
/// even with the same time value. Not a defect, but worth knowing for clients.
#[test]
fn a_zero_timeout_fires_on_the_next_advance_without_elapsed_time() {
    let mut engine = engine(false, Some(0));
    engine.advance_time(50);
    let first = present(&mut engine, A).unwrap();
    engine.advance_time(50);
    assert_eq!(drain(&mut engine), [timeout_event(first)]);
}
