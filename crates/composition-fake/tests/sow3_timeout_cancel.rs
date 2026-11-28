//! SoW §3.3 timeout and cancellation (readiness and latch timeouts) on the
//! fake backend. Host-only results; nothing here is a hardware claim or
//! milestone evidence. Complements readiness.rs, which pins the default and
//! single-buffer cases.
//!
//! gap: no explicit cancel; owner decision. The API has no call that
//! withdraws a submitted frame. What exists, and is asserted below: a token
//! failure or timeout withdraws waiting submissions, a newer commit replaces
//! a pending one (backends with replace_pending), and unregistering is
//! refused while a buffer is in use.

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
const C: BufferId = BufferId(3);

const T: ReadyToken = ReadyToken(17);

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

fn engine(waits: bool, replace_pending: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(replace_pending));
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, C] {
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

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

fn latch_timeout(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::LatchTimeout {
        output: OUT,
        submission,
    }
}

#[test]
fn readiness_timeout_fires_at_the_limit_not_one_tick_before() {
    let mut e = engine(false, false);
    e.set_readiness_timeout(Some(10));
    e.advance_time(5);
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(14);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    e.advance_time(15);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
}

#[test]
fn readiness_timeout_counts_from_the_write_finish_not_from_the_submit() {
    let mut e = engine(true, false);
    e.set_readiness_timeout(Some(10));
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(9);
    let sub = show(&mut e, A).unwrap();
    // 10 ticks after the write finished, only 1 after the submit.
    e.advance_time(10);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(drain(&mut e), [dropped(sub), released(A)]);
}

#[test]
fn readiness_timeout_of_zero_fires_on_the_next_advance() {
    let mut e = engine(false, false);
    e.set_readiness_timeout(Some(0));
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    e.advance_time(0);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
}

#[test]
fn disabled_timeouts_never_fire_even_near_u64_max() {
    let mut e = engine(true, false);
    e.set_readiness_timeout(None);
    e.set_latch_timeout(None);
    e.finish_write_pending(A, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    for now in [1, 1 << 40, u64::MAX - 1, u64::MAX] {
        e.advance_time(now);
        assert!(drain(&mut e).is_empty(), "now {now}");
        assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    }
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    // Still alive: the signal and the flip complete it normally.
    e.readiness_signalled(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
}

#[test]
fn timeouts_near_u64_max_do_not_overflow() {
    let mut e = engine(false, false);
    e.set_readiness_timeout(Some(10));
    e.advance_time(u64::MAX - 5);
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(u64::MAX - 1);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    e.advance_time(u64::MAX);
    // 5 ticks elapsed: below the limit, and no wrap-around.
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    // A limit of u64::MAX is reached only by the full span.
    let mut e = engine(false, false);
    e.set_readiness_timeout(Some(u64::MAX));
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(u64::MAX - 1);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    e.advance_time(u64::MAX);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
}

#[test]
fn latch_timeout_fires_at_the_limit_once_and_leaves_buffers_submitted() {
    let mut e = engine(false, false);
    e.set_latch_timeout(Some(20));
    e.advance_time(100);
    e.finish_write(A).unwrap();
    let sub = show(&mut e, A).unwrap();

    e.advance_time(119);
    assert!(drain(&mut e).is_empty());
    e.advance_time(120);
    assert_eq!(drain(&mut e), [latch_timeout(sub)]);
    // Exactly once, however long it stays overdue.
    for now in [121, 500, u64::MAX] {
        e.advance_time(now);
        assert!(drain(&mut e).is_empty());
    }
    // Defined state: the report is advisory; nothing was dropped or released.
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(e.backend().pending(OUT).is_some());

    // The late flip still presents it, without a second report.
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn latch_timeout_is_not_reported_for_a_frame_latched_in_time() {
    let mut e = engine(false, false);
    e.set_latch_timeout(Some(20));
    e.finish_write(A).unwrap();
    let sub = show(&mut e, A).unwrap();
    e.advance_time(19);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
    e.advance_time(1000);
    assert!(drain(&mut e).is_empty());
}

#[test]
fn readiness_failed_on_a_shared_token_fails_both_buffers_and_drops_the_frame() {
    let mut e = engine(true, false);
    e.finish_write_pending(A, T).unwrap();
    e.finish_write_pending(C, T).unwrap();
    // One frame shows A; C shares the token but is not submitted.
    let sub = show(&mut e, A).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(2));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::Failed(T)));
    assert_eq!(drain(&mut e), [dropped(sub), released(A)]);
    assert_eq!(show(&mut e, A), not_ready(A));
    assert_eq!(show(&mut e, C), not_ready(C));
    assert_eq!(e.readiness_failed(T), Ok(0));
}

#[test]
fn readiness_timeout_on_a_shared_token_times_out_both_buffers() {
    let mut e = engine(true, false);
    e.set_readiness_timeout(Some(5));
    e.finish_write_pending(A, T).unwrap();
    e.finish_write_pending(C, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    e.advance_time(5);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::TimedOut(T)));
    assert_eq!(drain(&mut e), [dropped(sub), released(A)]);
}

#[test]
fn a_waiting_frame_replaced_by_a_newer_commit_is_dropped_and_its_token_stays_live() {
    let mut e = engine(true, true);
    e.finish_write_pending(A, T).unwrap();
    let old = show(&mut e, A).unwrap();
    e.finish_write(C).unwrap();
    let new = show(&mut e, C).unwrap();
    assert_eq!(drain(&mut e), [dropped(old), released(A)]);
    // The replaced frame's buffer keeps its pending token; failing it later
    // finds no submission to withdraw.
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(new)]);
}

#[test]
fn a_waiting_frame_is_not_replaced_without_replace_pending() {
    let mut e = engine(true, false);
    e.finish_write_pending(A, T).unwrap();
    let old = show(&mut e, A).unwrap();
    e.finish_write(C).unwrap();
    // gap: no explicit cancel; owner decision. The only way to withdraw the
    // waiting frame here is its token failing or timing out.
    assert!(show(&mut e, C).is_err());
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(drain(&mut e).is_empty());
    assert!(e.unregister_buffer(A).is_err());
    e.readiness_failed(T).unwrap();
    assert_eq!(drain(&mut e), [dropped(old), released(A)]);
    assert!(show(&mut e, C).is_ok());
}

#[test]
fn a_late_signal_after_a_timeout_does_not_resurrect_the_frame() {
    let mut e = engine(true, false);
    e.set_readiness_timeout(Some(5));
    e.finish_write_pending(A, T).unwrap();
    let sub = show(&mut e, A).unwrap();
    e.advance_time(5);
    assert_eq!(drain(&mut e), [dropped(sub), released(A)]);
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    e.advance_time(50);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().scanout(OUT), None);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(show(&mut e, A), not_ready(A));
    // Only a rewrite revives the buffer.
    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    assert!(show(&mut e, A).is_ok());
}
