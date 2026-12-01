//! SoW §3.3 "input readiness synchronization": one `ReadyToken` covering
//! buffers shown on two outputs, on the fake backend. Closes gap 2 recorded
//! in sow3_readiness_sync.rs. Host-only results; nothing here is a hardware
//! claim or milestone evidence.
//!
//! Pins today's behaviour: the engine keys readiness by token, so
//! `Engine::finish_write_pending` may give the same token to buffers used by
//! different outputs (engine.rs `readiness_signalled` / `fail_readiness`
//! work on every buffer pending on the token); the fake backend holds each
//! output's commit separately (`waiting_tokens`, per output). The readiness
//! form (token vs fence fd) belongs to plan #474 (docs/sync-fences.md);
//! nothing here decides it.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, ReadinessState,
    ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const D: BufferId = BufferId(4);

const T: ReadyToken = ReadyToken(11);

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

fn two_outputs_gated_by_one_token() -> (Engine<FakeBackend>, SubmissionId, SubmissionId) {
    let mut e = engine();
    e.finish_write_pending(A, T).unwrap();
    e.finish_write_pending(C, T).unwrap();
    let s0 = show(&mut e, OUT0, &[A]);
    let s1 = show(&mut e, OUT1, &[C]);
    (e, s0, s1)
}

#[test]
fn commits_on_both_outputs_wait_on_the_one_token() {
    let (e, s0, s1) = two_outputs_gated_by_one_token();
    assert_eq!(e.backend().waiting_tokens(OUT0), [T]);
    assert_eq!(e.backend().waiting_tokens(OUT1), [T]);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(T)));
    assert_eq!(e.backend().pending(OUT0), Some(s0));
    assert_eq!(e.backend().pending(OUT1), Some(s1));
}

#[test]
fn neither_output_latches_before_the_token_signals() {
    let (mut e, s0, s1) = two_outputs_gated_by_one_token();
    for _ in 0..5 {
        e.backend_mut().vsync();
    }
    assert!(drain(&mut e).is_empty());
    assert!(on_screen(&e, OUT0).is_empty());
    assert!(on_screen(&e, OUT1).is_empty());
    assert_eq!(e.backend().pending(OUT0), Some(s0));
    assert_eq!(e.backend().pending(OUT1), Some(s1));
}

#[test]
fn signalling_the_token_releases_both_outputs() {
    let (mut e, s0, s1) = two_outputs_gated_by_one_token();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    // One call reports both buffers pending on the token.
    assert_eq!(e.readiness_signalled(T), 2);
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.readiness(C), None);
    assert!(e.backend().waiting_tokens(OUT0).is_empty());
    assert!(e.backend().waiting_tokens(OUT1).is_empty());

    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&presented(OUT0, s0)), "{events:?}");
    assert!(events.contains(&presented(OUT1, s1)), "{events:?}");
    assert_eq!(on_screen(&e, OUT0), [A]);
    assert_eq!(on_screen(&e, OUT1), [C]);

    // A second signal matches nothing.
    assert_eq!(e.readiness_signalled(T), 0);
}

#[test]
fn a_token_never_signalled_times_out_on_both_outputs() {
    let (mut e, s0, s1) = two_outputs_gated_by_one_token();
    e.set_readiness_timeout(Some(10));
    e.advance_time(0);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    e.advance_time(10);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::TimedOut(T)));
    let events = drain(&mut e);
    let has_dropped = |output, submission| {
        events.iter().any(|ev| {
            matches!(ev, DisplayEvent::Dropped { output: o, submission: s, .. }
                if *o == output && *s == submission)
        })
    };
    assert!(has_dropped(OUT0, s0), "{events:?}");
    assert!(has_dropped(OUT1, s1), "{events:?}");
    for buffer in [A, C] {
        assert!(
            events.contains(&DisplayEvent::Released { buffer }),
            "{events:?}"
        );
    }
    assert!(on_screen(&e, OUT0).is_empty());
    assert!(on_screen(&e, OUT1).is_empty());
    assert_eq!(e.backend().pending(OUT0), None);
    assert_eq!(e.backend().pending(OUT1), None);

    // A late signal does not revive either buffer.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
}

#[test]
fn a_failed_token_drops_both_outputs_without_a_timeout() {
    let (mut e, s0, s1) = two_outputs_gated_by_one_token();
    assert_eq!(e.readiness_failed(T).unwrap(), 2);
    let events = drain(&mut e);
    let n = events
        .iter()
        .filter(|ev| matches!(ev, DisplayEvent::Dropped { .. }))
        .count();
    assert_eq!(n, 2, "{events:?}");
    assert_eq!(e.backend().pending(OUT0), None);
    assert_eq!(e.backend().pending(OUT1), None);
    let _ = (s0, s1);
}
