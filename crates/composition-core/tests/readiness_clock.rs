//! The readiness timeout at the edges of the client's clock (host test).
//!
//! The engine has no clock: the client passes ticks to
//! `Engine::advance_time`, and a buffer finished with a token
//! (`Engine::finish_write_pending`) records the latest tick given before as
//! `since`. With a timeout set, the token times out once
//! `now.saturating_sub(since) >= timeout`. These tests drive that rule with
//! zero, huge and near-`u64::MAX` values, with a clock that stands still or
//! runs backwards, and with no timeout at all. They use only the public API
//! and a backend that does not wait for readiness, so a pending, failed or
//! timed-out buffer is refused by `present`. Nothing here ran on a board.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, Capabilities, DisplayBackend,
    Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, Plan,
    PlaneCaps, PlaneId, PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size,
    SubmissionId, Transform, Zpos,
};

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(64, 64);
const BUF: BufferId = BufferId(1);
const TOKEN: ReadyToken = ReadyToken(42);

struct Backend;

impl DisplayBackend for Backend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: SIZE,
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(0),
            kind: PlaneKind::Primary,
            outputs: 1,
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Fixed(0),
            full_output_only: true,
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
        caps.replace_pending = true;
    }

    fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn commit(&mut self, _: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        None
    }
}

fn engine() -> Engine<Backend> {
    let mut e = Engine::new(Backend);
    e.register_buffer(
        BUF,
        BufferInfo {
            size: SIZE,
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.begin_write(BUF).unwrap();
    e
}

/// An engine whose buffer was finished pending at tick `start` (`None`
/// leaves the clock untouched).
fn pending_at(start: Option<u64>, timeout: Option<u64>) -> Engine<Backend> {
    let mut e = engine();
    e.set_readiness_timeout(timeout);
    if let Some(t) = start {
        e.advance_time(t);
    }
    e.finish_write_pending(BUF, TOKEN).unwrap();
    e
}

fn submit(e: &mut Engine<Backend>) -> Result<SubmissionId, Error> {
    let full = Rect::new(0, 0, SIZE.width, SIZE.height);
    let layers = [Layer::new(BUF, full, full, 0)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn is_pending(e: &Engine<Backend>) -> bool {
    e.readiness(BUF) == Some(ReadinessState::Pending(TOKEN))
}

fn is_timed_out(e: &Engine<Backend>) -> bool {
    e.readiness(BUF) == Some(ReadinessState::TimedOut(TOKEN))
}

fn assert_refused(e: &mut Engine<Backend>) {
    assert_eq!(
        submit(e),
        Err(Error::Present(PresentError::BufferNotReady(BUF)))
    );
}

#[test]
fn pending_buffer_is_refused_before_any_clock() {
    let mut e = pending_at(None, Some(10));
    assert!(is_pending(&e));
    assert_refused(&mut e);
}

#[test]
fn timeout_zero_expires_at_the_next_advance_time() {
    let mut e = pending_at(Some(5), Some(0));
    // Nothing happens until the clock is advanced.
    assert!(is_pending(&e));
    // Even at the same tick: elapsed 0 >= timeout 0.
    e.advance_time(5);
    assert!(is_timed_out(&e));
    assert_refused(&mut e);
}

#[test]
fn timeout_zero_with_a_clock_that_never_ran() {
    let mut e = pending_at(None, Some(0));
    e.advance_time(0);
    assert!(is_timed_out(&e));
    assert_refused(&mut e);
}

#[test]
fn timeout_expires_exactly_at_the_limit_not_before() {
    let mut e = pending_at(Some(100), Some(50));
    e.advance_time(149);
    assert!(is_pending(&e));
    assert_refused(&mut e);
    e.advance_time(150);
    assert!(is_timed_out(&e));
    assert_refused(&mut e);
}

#[test]
fn very_large_timeout_never_expires_in_practice() {
    let mut e = pending_at(Some(1_000), Some(u64::MAX));
    e.advance_time(u64::MAX - 1);
    assert!(is_pending(&e));
    assert_refused(&mut e);
    // elapsed = u64::MAX - 1000 < u64::MAX
    e.advance_time(u64::MAX);
    assert!(is_pending(&e));
}

#[test]
fn very_large_timeout_from_tick_zero_expires_at_u64_max() {
    let mut e = pending_at(Some(0), Some(u64::MAX));
    e.advance_time(u64::MAX - 1);
    assert!(is_pending(&e));
    e.advance_time(u64::MAX);
    assert!(is_timed_out(&e));
    assert_refused(&mut e);
}

#[test]
fn ticks_near_u64_max_do_not_overflow() {
    let start = u64::MAX - 10;
    let mut e = pending_at(Some(start), Some(5));
    e.advance_time(u64::MAX - 6);
    assert!(is_pending(&e));
    e.advance_time(u64::MAX - 5);
    assert!(is_timed_out(&e));
    assert_refused(&mut e);
}

#[test]
fn ticks_at_u64_max_with_zero_and_small_timeouts() {
    let mut e = pending_at(Some(u64::MAX), Some(0));
    e.advance_time(u64::MAX);
    assert!(is_timed_out(&e));

    let mut e = pending_at(Some(u64::MAX), Some(1));
    e.advance_time(u64::MAX);
    assert!(is_pending(&e));
    assert_refused(&mut e);
}

#[test]
fn time_that_does_not_advance_never_times_out_a_positive_timeout() {
    let mut e = pending_at(Some(7), Some(1));
    for _ in 0..100 {
        e.advance_time(7);
    }
    assert!(is_pending(&e));
    assert_refused(&mut e);
}

#[test]
fn ticks_going_backwards_do_not_panic_or_expire() {
    let mut e = pending_at(Some(1_000), Some(10));
    // Earlier than `since`: elapsed saturates to zero.
    e.advance_time(500);
    assert!(is_pending(&e));
    e.advance_time(0);
    assert!(is_pending(&e));
    assert_refused(&mut e);
    // Once the clock catches up, the timeout counts from `since`.
    e.advance_time(1_010);
    assert!(is_timed_out(&e));
}

#[test]
fn ticks_going_backwards_before_finishing_set_since_to_the_latest_value() {
    // `since` is the latest value given, not the largest.
    let mut e = engine();
    e.set_readiness_timeout(Some(10));
    e.advance_time(1_000);
    e.advance_time(100);
    e.finish_write_pending(BUF, TOKEN).unwrap();
    e.advance_time(109);
    assert!(is_pending(&e));
    e.advance_time(110);
    assert!(is_timed_out(&e));
}

#[test]
fn clock_jump_from_max_back_to_zero_is_harmless() {
    let mut e = pending_at(Some(u64::MAX), Some(10));
    e.advance_time(0);
    assert!(is_pending(&e));
    assert_refused(&mut e);
}

#[test]
fn no_timeout_keeps_the_token_pending_forever() {
    let mut e = pending_at(Some(0), None);
    e.advance_time(1);
    e.advance_time(u64::MAX / 2);
    e.advance_time(u64::MAX);
    assert!(is_pending(&e));
    assert_refused(&mut e);
    // Only the client's signal makes it ready.
    assert_eq!(e.readiness_signalled(TOKEN), 1);
    assert_eq!(e.readiness(BUF), None);
    assert!(submit(&mut e).is_ok());
}

#[test]
fn timeout_set_later_applies_to_an_already_pending_buffer() {
    let mut e = pending_at(Some(10), None);
    e.advance_time(1_000);
    assert!(is_pending(&e));
    e.set_readiness_timeout(Some(100));
    e.advance_time(1_000);
    assert!(is_timed_out(&e));
}

#[test]
fn timeout_turned_off_again_stops_expiry() {
    let mut e = pending_at(Some(0), Some(10));
    e.set_readiness_timeout(None);
    e.advance_time(1_000);
    assert!(is_pending(&e));
}

#[test]
fn late_signal_after_timeout_changes_nothing() {
    let mut e = pending_at(Some(0), Some(0));
    e.advance_time(0);
    assert!(is_timed_out(&e));
    assert_eq!(e.readiness_signalled(TOKEN), 0);
    assert!(is_timed_out(&e));
    assert_refused(&mut e);
}

#[test]
fn writing_again_clears_a_timeout_and_restarts_the_clock() {
    let mut e = pending_at(Some(0), Some(10));
    e.advance_time(10);
    assert!(is_timed_out(&e));
    e.begin_write(BUF).unwrap();
    assert_eq!(e.readiness(BUF), None);
    e.advance_time(20);
    e.finish_write_pending(BUF, TOKEN).unwrap();
    e.advance_time(29);
    assert!(is_pending(&e));
    e.advance_time(30);
    assert!(is_timed_out(&e));
}
