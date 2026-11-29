//! SoW §3.3 "input readiness synchronization" on the fake backend.
//!
//! Readiness is defined by `ReadyToken` (crates/composition-core/src/readiness.rs:41),
//! `ReadinessState` (readiness.rs:45), `Engine::finish_write_pending`
//! (crates/composition-core/src/engine.rs:242), `Engine::readiness_signalled`
//! (engine.rs:269) and the backend side `DisplayBackend::set_readiness`
//! (crates/composition-core/src/backend.rs:123).
//!
//! These tests cover what `readiness.rs` does not: an unready frame is not
//! latched and the previous one stays; a signal after the commit lets the
//! latch go ahead; two layers of one frame latch only when the last token
//! signals; readiness on one output does not block another.
//!
//! Host tests only; never milestone evidence. Fences are owned by plan #474
//! (docs/sync-fences.md).
//!
//! Gaps recorded (no src change made here):
//! - Readiness is a `ReadyToken` handed to the engine by the client, not a
//!   file descriptor; the SoW does not name the form, and the DRM
//!   `IN_FENCE_FD` mapping is not exercised by host tests.
//! - The fake models the wait per commit; a single token covering buffers on
//!   two outputs is not asserted here.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, ReadyToken, Rect,
    Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const D: BufferId = BufferId(4);

const TA: ReadyToken = ReadyToken(11);
const TB: ReadyToken = ReadyToken(12);

fn plane(id: u32, kind: PlaneKind, outputs: u32, z: i32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        zpos: Zpos::Fixed(z),
        ..PlaneCaps::default()
    };
    p.formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    p
}

/// Two outputs, each with a primary and an overlay plane.
fn caps() -> Capabilities {
    let mut caps = Capabilities {
        replace_pending: true,
        ..Capabilities::default()
    };
    for id in [OUT0, OUT1] {
        caps.outputs
            .push(OutputCaps {
                id,
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    caps.planes
        .push(plane(1, PlaneKind::Primary, 0b01, 0))
        .unwrap();
    caps.planes
        .push(plane(2, PlaneKind::Overlay, 0b01, 1))
        .unwrap();
    caps.planes
        .push(plane(3, PlaneKind::Primary, 0b10, 0))
        .unwrap();
    caps.planes
        .push(plane(4, PlaneKind::Overlay, 0b10, 1))
        .unwrap();
    caps
}

fn engine() -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(true);
    let mut e = Engine::new(backend);
    for buffer in [A, B, C, D] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        e.register_buffer(buffer, info).unwrap();
    }
    e
}

fn show(e: &mut Engine<FakeBackend>, output: OutputId, buffers: &[BufferId]) -> SubmissionId {
    let layers: Vec<Layer> = buffers
        .iter()
        .enumerate()
        .map(|(i, b)| Layer::new(*b, FULL, FULL, i as i32))
        .collect();
    e.present(&Frame {
        output,
        layers: &layers,
    })
    .unwrap()
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

fn on_screen(e: &Engine<FakeBackend>, output: OutputId) -> Vec<BufferId> {
    e.backend()
        .scanout(output)
        .map(|s| s.iter().map(|p| p.buffer).collect())
        .unwrap_or_default()
}

/// Output 0 showing buffer D, written without a token.
fn with_d_on_screen(e: &mut Engine<FakeBackend>) {
    e.finish_write(D).unwrap();
    let shown = show(e, OUT0, &[D]);
    e.backend_mut().vsync();
    assert_eq!(drain(e), [presented(OUT0, shown)]);
}

#[test]
fn unready_input_is_not_latched_and_the_previous_frame_stays() {
    let mut e = engine();
    with_d_on_screen(&mut e);

    e.finish_write_pending(A, TA).unwrap();
    let waiting = show(&mut e, OUT0, &[A]);
    for _ in 0..5 {
        e.backend_mut().vsync();
    }
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e, OUT0), [D]);
    assert_eq!(e.backend().pending(OUT0), Some(waiting));
}

#[test]
fn readiness_after_the_commit_lets_the_latch_go_ahead() {
    let mut e = engine();
    with_d_on_screen(&mut e);

    e.finish_write_pending(A, TA).unwrap();
    let waiting = show(&mut e, OUT0, &[A]);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    // The signal arrives after the commit, through the engine.
    assert_eq!(e.readiness_signalled(TA), 1);
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&presented(OUT0, waiting)), "{events:?}");
    assert_eq!(on_screen(&e, OUT0), [A]);
}

#[test]
fn two_layers_latch_only_when_the_last_one_is_ready() {
    let mut e = engine();
    e.finish_write_pending(A, TA).unwrap();
    e.finish_write_pending(B, TB).unwrap();
    let sub = show(&mut e, OUT0, &[A, B]);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    // One of two ready: still not latched.
    assert_eq!(e.readiness_signalled(TA), 1);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e, OUT0), Vec::<BufferId>::new());
    assert_eq!(e.backend().waiting_tokens(OUT0), [TB]);

    // The last one ready: latch goes ahead with both layers.
    assert_eq!(e.readiness_signalled(TB), 1);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT0, sub)]);
    let mut shown = on_screen(&e, OUT0);
    shown.sort_by_key(|b| b.0);
    assert_eq!(shown, [A, B]);
}

#[test]
fn readiness_for_one_output_does_not_block_another() {
    let mut e = engine();
    e.finish_write_pending(A, TA).unwrap();
    e.finish_write(C).unwrap();
    let blocked = show(&mut e, OUT0, &[A]);
    let free = show(&mut e, OUT1, &[C]);

    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT1, free)]);
    assert_eq!(on_screen(&e, OUT1), [C]);
    assert_eq!(e.backend().pending(OUT0), Some(blocked));
    assert!(on_screen(&e, OUT0).is_empty());

    e.readiness_signalled(TA);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT0, blocked)]);
}
