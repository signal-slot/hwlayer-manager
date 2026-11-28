//! A layer whose buffer has a pending readiness token is removed before the
//! token resolves (docs/sync-fences.md §3.1), on the fake backend.
//!
//! Host tests only, public APIs only.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const SMALL: Rect = Rect::new(0, 0, 64, 64);

/// Background buffer, always ready.
const BG: BufferId = BufferId(1);
/// Overlay buffer that is finished with a token.
const OV: BufferId = BufferId(2);
/// A second ready overlay buffer.
const OV2: BufferId = BufferId(3);

const T: ReadyToken = ReadyToken(41);

fn caps() -> Capabilities {
    let mut caps = Capabilities {
        replace_pending: true,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind, z) in [(1, PlaneKind::Primary, 0), (2, PlaneKind::Overlay, 1)] {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            zpos: Zpos::Fixed(z),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(640, 480),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// BG, OV and OV2 registered; BG and OV2 finished plainly, OV with token T.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for buffer in [BG, OV, OV2] {
        e.register_buffer(buffer, info()).unwrap();
    }
    e.finish_write(BG).unwrap();
    e.finish_write(OV2).unwrap();
    e.finish_write_pending(OV, T).unwrap();
    e
}

fn present(e: &mut Engine<FakeBackend>, buffers: &[BufferId]) -> Result<SubmissionId, Error> {
    let layers: Vec<Layer> = buffers
        .iter()
        .enumerate()
        .map(|(z, b)| {
            let r = if z == 0 { FULL } else { SMALL };
            Layer::new(*b, r, r, z as i32)
        })
        .collect();
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn scanned_buffers(e: &Engine<FakeBackend>) -> Vec<BufferId> {
    e.backend()
        .scanout(OUT)
        .map(|s| s.iter().map(|p| p.buffer).collect())
        .unwrap_or_default()
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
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

/// Signalling or failing a token nothing waits on is a no-op everywhere.
fn stale_token_is_harmless(e: &mut Engine<FakeBackend>) {
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness_failed(T), Ok(0));
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(e).is_empty());
}

#[test]
fn removed_from_the_next_frame_on_a_waiting_backend() {
    let mut e = engine(true);
    let both = present(&mut e, &[BG, OV]).unwrap();
    assert_eq!(e.buffer_state(OV), Some(BufferState::Submitted));
    e.backend_mut().vsync();
    assert!(
        drain(&mut e).is_empty(),
        "not latched with the token pending"
    );
    assert!(scanned_buffers(&e).is_empty());

    // The overlay layer is gone from the next frame; BG goes on.
    let only_bg = present(&mut e, &[BG]).unwrap();
    assert_eq!(
        drain(&mut e),
        [dropped(both), DisplayEvent::Released { buffer: OV }]
    );
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(only_bg)]);
    assert_eq!(scanned_buffers(&e), [BG]);
    assert_eq!(e.buffer_state(OV), Some(BufferState::Ready));
    // The engine keeps the token until it resolves.
    assert_eq!(e.readiness(OV), Some(ReadinessState::Pending(T)));

    // The stale token signals: nothing latches, BG stays.
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(OV), None);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(scanned_buffers(&e), [BG]);
}

#[test]
fn removed_then_token_fails_on_a_waiting_backend() {
    let mut e = engine(true);
    let both = present(&mut e, &[BG, OV]).unwrap();
    let only_bg = present(&mut e, &[BG]).unwrap();
    assert_eq!(
        drain(&mut e),
        [dropped(both), DisplayEvent::Released { buffer: OV }]
    );
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(only_bg)]);

    // No submission uses the buffer any more: nothing more to drop/release.
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(OV), Some(ReadinessState::Failed(T)));
    assert!(drain(&mut e).is_empty());
    assert_eq!(scanned_buffers(&e), [BG]);
    stale_token_is_harmless(&mut e);
    assert_eq!(present(&mut e, &[BG, OV]), not_ready(OV));
    // BG alone keeps presenting.
    let next = present(&mut e, &[BG]).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(next)));
}

#[test]
fn removed_on_a_non_waiting_backend_never_reaches_the_backend() {
    let mut e = engine(false);
    assert_eq!(present(&mut e, &[BG, OV]), not_ready(OV));
    assert_eq!(e.backend().commit_count(), 0);
    let sub = present(&mut e, &[BG]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
    assert_eq!(scanned_buffers(&e), [BG]);
    assert_eq!(e.buffer_state(OV), Some(BufferState::Ready));

    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness_signalled(T), 0);
    stale_token_is_harmless(&mut e);
    assert_eq!(scanned_buffers(&e), [BG]);
}

#[test]
fn replaced_by_another_overlay_the_stale_token_does_not_scan_out() {
    let mut e = engine(true);
    let first = present(&mut e, &[BG, OV]).unwrap();
    let second = present(&mut e, &[BG, OV2]).unwrap();
    assert_eq!(
        drain(&mut e),
        [dropped(first), DisplayEvent::Released { buffer: OV }]
    );
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second)]);
    assert_eq!(scanned_buffers(&e), [BG, OV2]);

    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(scanned_buffers(&e), [BG, OV2]);
}

#[test]
fn unregistering_or_rewriting_a_submitted_buffer_is_refused() {
    let mut e = engine(true);
    present(&mut e, &[BG, OV]).unwrap();
    assert!(e.unregister_buffer(OV).is_err());
    assert!(e.begin_write(OV).is_err());
    assert_eq!(e.buffer_state(OV), Some(BufferState::Submitted));
    assert_eq!(e.readiness(OV), Some(ReadinessState::Pending(T)));
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);
}

#[test]
fn unregistered_after_removal_forgets_the_token() {
    let mut e = engine(true);
    let both = present(&mut e, &[BG, OV]).unwrap();
    let only_bg = present(&mut e, &[BG]).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&dropped(both)));
    assert!(events.contains(&presented(only_bg)));

    e.unregister_buffer(OV).unwrap();
    assert_eq!(e.buffer_state(OV), None);
    assert_eq!(e.readiness(OV), None);
    stale_token_is_harmless(&mut e);
    assert_eq!(scanned_buffers(&e), [BG]);
    // A frame naming the unregistered buffer is refused; BG alone presents.
    assert!(present(&mut e, &[BG, OV]).is_err());
    present(&mut e, &[BG]).unwrap();
}

#[test]
fn reused_buffer_id_does_not_inherit_the_token() {
    let mut e = engine(true);
    present(&mut e, &[BG, OV]).unwrap();
    present(&mut e, &[BG]).unwrap();
    drain(&mut e);
    e.unregister_buffer(OV).unwrap();
    e.register_buffer(OV, info()).unwrap();
    e.finish_write(OV).unwrap();
    assert_eq!(e.readiness(OV), None);
    assert!(e.backend().waiting_tokens(OUT).is_empty());
    let sub = present(&mut e, &[BG, OV]).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(sub)));
    assert_eq!(scanned_buffers(&e), [BG, OV]);
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness_failed(T), Ok(0));
}

#[test]
fn token_timeout_after_removal_is_harmless() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    // The token was finished at time 0.
    e.advance_time(50);
    let both = present(&mut e, &[BG, OV]).unwrap();
    let only_bg = present(&mut e, &[BG]).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&dropped(both)));
    assert!(events.contains(&presented(only_bg)));

    e.advance_time(100);
    assert_eq!(e.readiness(OV), Some(ReadinessState::TimedOut(T)));
    // The removed layer's submission is long gone: no second drop.
    assert!(drain(&mut e).is_empty());
    assert_eq!(scanned_buffers(&e), [BG]);
    stale_token_is_harmless(&mut e);
}

#[test]
fn removed_layer_may_come_back_while_its_token_is_pending() {
    let mut e = engine(true);
    present(&mut e, &[BG, OV]).unwrap();
    present(&mut e, &[BG]).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    assert_eq!(scanned_buffers(&e), [BG]);

    let again = present(&mut e, &[BG, OV]).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(scanned_buffers(&e), [BG]);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(again)));
    assert_eq!(scanned_buffers(&e), [BG, OV]);
}
