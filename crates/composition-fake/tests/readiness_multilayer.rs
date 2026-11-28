//! Readiness tokens (docs/sync-fences.md §3.1) across several layers of one
//! frame, against the fake backend.
//!
//! What the core documents: a frame is accepted or refused as a whole. On a
//! backend that does not wait for readiness, one pending layer refuses the
//! frame with `BufferNotReady` naming the first offending layer in frame
//! order; no layer is dropped silently. On a backend that waits, the frame is
//! accepted and a token failure drops the whole submission. Per-buffer
//! readiness state is never shared between buffers, except through a shared
//! token.
//!
//! Host tests only: nothing here is a statement about hardware.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

const TB: ReadyToken = ReadyToken(20);
const TC: ReadyToken = ReadyToken(30);

fn plane(id: u32, kind: PlaneKind, zpos: i32) -> PlaneCaps {
    let mut plane = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    plane
}

/// One primary and two overlay planes, so a frame can hold three layers.
fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes.push(plane(1, PlaneKind::Primary, 0)).unwrap();
    caps.planes.push(plane(2, PlaneKind::Overlay, 1)).unwrap();
    caps.planes.push(plane(3, PlaneKind::Overlay, 2)).unwrap();
    caps
}

/// An engine with A, B and C registered; A is finished plainly.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B, C] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine.finish_write(A).unwrap();
    engine
}

/// Presents `buffers` as layers from the bottom up.
fn show(engine: &mut Engine<FakeBackend>, buffers: &[BufferId]) -> Result<SubmissionId, Error> {
    let layers: Vec<Layer> = buffers
        .iter()
        .enumerate()
        .map(|(z, buffer)| Layer::new(*buffer, FULL, FULL, z as i32))
        .collect();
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

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

#[test]
fn one_pending_layer_refuses_the_whole_frame() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write(C).unwrap();

    // A and C are ready, B is not: nothing is dropped, nothing is shown.
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(B));
    assert_eq!(e.backend().commit_count(), 0);
    assert!(drain(&mut e).is_empty());
    for ready in [A, C] {
        assert_eq!(e.buffer_state(ready), Some(BufferState::Ready));
        assert_eq!(e.readiness(ready), None);
    }
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(TB)));

    // The same holds wherever the pending layer sits in the frame.
    assert_eq!(show(&mut e, &[B, A, C]), not_ready(B));
    assert_eq!(show(&mut e, &[A, C, B]), not_ready(B));
    assert_eq!(e.backend().commit_count(), 0);

    // The caller may choose to present without it: the ready layers are fine.
    let sub = show(&mut e, &[A, C]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e)[0], presented(sub));
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(TB)));
}

#[test]
fn first_pending_layer_in_frame_order_is_named() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TC).unwrap();
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(B));
    assert_eq!(show(&mut e, &[A, C, B]), not_ready(C));
}

#[test]
fn signalling_the_last_pending_buffer_allows_submit() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TC).unwrap();
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(B));

    // One of two signalled: the other still refuses the frame.
    assert_eq!(e.readiness_signalled(TB), 1);
    assert_eq!(e.readiness(B), None);
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(TC)));
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(C));
    assert_eq!(e.backend().commit_count(), 0);

    // The last one signalled: the frame goes through.
    assert_eq!(e.readiness_signalled(TC), 1);
    let sub = show(&mut e, &[A, B, C]).unwrap();
    assert_eq!(e.backend().commit_count(), 1);
    for buffer in [A, B, C] {
        assert_eq!(e.buffer_state(buffer), Some(BufferState::Submitted));
    }
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
    for buffer in [A, B, C] {
        assert_eq!(e.buffer_state(buffer), Some(BufferState::Scanning));
    }
}

#[test]
fn a_shared_token_releases_all_its_layers_at_once() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TB).unwrap();
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(B));
    assert_eq!(e.readiness_signalled(TB), 2);
    show(&mut e, &[A, B, C]).unwrap();
}

#[test]
fn a_failed_layer_leaves_the_other_layers_untouched() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TC).unwrap();

    assert_eq!(e.readiness_failed(TB), Ok(1));
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(TB)));
    // C keeps its own pending state and its own token.
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(TC)));
    assert_eq!(e.readiness(A), None);
    for buffer in [A, B, C] {
        assert_eq!(e.buffer_state(buffer), Some(BufferState::Ready));
    }

    // C signals normally; B stays refused, and a late signal of its token
    // does not revive it.
    assert_eq!(e.readiness_signalled(TC), 1);
    assert_eq!(e.readiness_signalled(TB), 0);
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(TB)));
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(B));
    assert_eq!(e.backend().commit_count(), 0);

    // Without the failed layer the frame is fine.
    show(&mut e, &[A, C]).unwrap();
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(TB)));
}

#[test]
fn rewriting_the_failed_layer_makes_the_full_frame_presentable() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TC).unwrap();
    e.readiness_failed(TB).unwrap();
    e.readiness_signalled(TC);

    e.begin_write(B).unwrap();
    assert_eq!(e.readiness(B), None);
    assert_eq!(e.readiness(C), None);
    e.finish_write(B).unwrap();
    show(&mut e, &[A, B, C]).unwrap();
}

#[test]
fn a_timeout_fails_only_the_expired_token() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(100));
    e.advance_time(0);
    e.finish_write_pending(B, TB).unwrap();
    e.advance_time(60);
    e.finish_write_pending(C, TC).unwrap();

    e.advance_time(100);
    assert_eq!(e.readiness(B), Some(ReadinessState::TimedOut(TB)));
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(TC)));
    assert_eq!(e.readiness_signalled(TC), 1);
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(B));
    show(&mut e, &[A, C]).unwrap();
}

#[test]
fn a_waiting_backend_accepts_the_frame_and_waits_on_every_pending_token() {
    let mut e = engine(true);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TC).unwrap();
    let sub = show(&mut e, &[A, B, C]).unwrap();

    let mut waiting = e.backend().waiting_tokens(OUT);
    waiting.sort();
    assert_eq!(waiting, [TB, TC]);

    // Latching needs both tokens: the last pending one decides.
    e.backend_mut().signal_token(TB);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    e.backend_mut().signal_token(TC);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
    for buffer in [A, B, C] {
        assert_eq!(e.buffer_state(buffer), Some(BufferState::Scanning));
        assert_eq!(e.readiness(buffer), None);
    }
}

#[test]
fn a_waiting_backend_drops_the_whole_submission_when_one_layer_fails() {
    let mut e = engine(true);
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TC).unwrap();
    let sub = show(&mut e, &[A, B, C]).unwrap();
    e.backend_mut().signal_token(TC);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    assert_eq!(e.readiness_failed(TB), Ok(1));
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT,
        submission: sub
    }));
    for buffer in [A, B, C] {
        assert!(events.contains(&DisplayEvent::Released { buffer }));
        assert_eq!(e.buffer_state(buffer), Some(BufferState::Ready));
    }
    assert_eq!(e.backend().scanout(OUT), None);

    // Only the failed layer carries a failure; the others are reusable.
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(TB)));
    assert_eq!(e.readiness(A), None);
    assert_ne!(e.readiness(C).map(ReadinessState::is_pending), Some(false));
    assert_eq!(show(&mut e, &[A, B, C]), not_ready(B));
    e.readiness_signalled(TC);
    let again = show(&mut e, &[A, C]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(again)]);
}
