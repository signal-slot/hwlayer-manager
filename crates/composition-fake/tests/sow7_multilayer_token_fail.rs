//! SoW §7.8 (host test): a readiness token fails on one layer of a frame that
//! is already pending with two tokens, while the other layer's token signals.
//!
//! Policy pinned (waiting backend): the whole pending submission is dropped
//! once, every buffer of it is released exactly once, the previous frame stays
//! on screen, and the event log is the same on every run. Behaviour as found;
//! nothing here is a statement about hardware.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const PREV: BufferId = BufferId(9);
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

type E = Engine<FakeBackend>;

/// PREV is on screen; A (ready), B and C (pending on TB, TC) are pending as
/// one three-layer submission, which is returned.
fn setup() -> (E, SubmissionId) {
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
    let mut backend = FakeBackend::new(caps);
    backend.set_waits_for_readiness(true);
    let mut e = Engine::new(backend);
    for buffer in [PREV, A, B, C] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        };
        e.register_buffer(buffer, info).unwrap();
    }
    e.finish_write(PREV).unwrap();
    e.finish_write(A).unwrap();
    let first = show(&mut e, &[PREV]);
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );
    e.finish_write_pending(B, TB).unwrap();
    e.finish_write_pending(C, TC).unwrap();
    let sub = show(&mut e, &[A, B, C]);
    (e, sub)
}

fn show(e: &mut E, buffers: &[BufferId]) -> SubmissionId {
    let layers: Vec<Layer> = buffers
        .iter()
        .enumerate()
        .map(|(z, b)| Layer::new(*b, FULL, FULL, z as i32))
        .collect();
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
    .unwrap()
}

fn drain(e: &mut E) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn count(events: &[DisplayEvent], wanted: DisplayEvent) -> usize {
    events.iter().filter(|e| **e == wanted).count()
}

/// Checks the policy on the events after the failure; `events` holds
/// everything drained since the failure.
fn assert_dropped_once(e: &mut E, sub: SubmissionId, events: &[DisplayEvent]) {
    let dropped = DisplayEvent::Dropped {
        output: OUT,
        submission: sub,
    };
    assert_eq!(count(events, dropped), 1, "{events:?}");
    for buffer in [A, B, C] {
        assert_eq!(
            count(events, DisplayEvent::Released { buffer }),
            1,
            "{buffer:?}: {events:?}"
        );
        assert_eq!(e.buffer_state(buffer), Some(BufferState::Ready));
    }
    assert_eq!(count(events, DisplayEvent::Released { buffer: PREV }), 0);
    assert!(!events
        .iter()
        .any(|ev| matches!(ev, DisplayEvent::Presented { .. })));
    // The previous frame stays on screen and nothing latches later.
    assert_eq!(e.buffer_state(PREV), Some(BufferState::Scanning));
    assert!(e.backend().scanout(OUT).is_some());
    e.backend_mut().vsync();
    assert!(drain(e).is_empty());
    assert_eq!(e.buffer_state(PREV), Some(BufferState::Scanning));
}

#[test]
fn failing_layer_one_before_the_healthy_token_signals() {
    let (mut e, sub) = setup();
    let before = format!("{:?}", e.backend().scanout(OUT));
    assert_eq!(e.readiness_failed(TB), Ok(1));
    let events = drain(&mut e);
    assert_dropped_once(&mut e, sub, &events);
    assert_eq!(format!("{:?}", e.backend().scanout(OUT)), before);
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(TB)));

    // C's token signalling afterwards revives nothing and drops nothing more.
    assert_eq!(e.readiness_signalled(TC), 1);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(TB)));
    assert_eq!(e.readiness(C), None);
}

#[test]
fn failing_layer_one_after_the_healthy_token_signalled() {
    let (mut e, sub) = setup();
    assert_eq!(e.readiness_signalled(TC), 1);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty(), "no latch while TB is pending");
    assert_eq!(e.readiness_failed(TB), Ok(1));
    let events = drain(&mut e);
    assert_dropped_once(&mut e, sub, &events);
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(TB)));
    assert_eq!(e.readiness(C), None);
}

#[test]
fn a_second_failure_adds_no_second_drop() {
    let (mut e, sub) = setup();
    assert_eq!(e.readiness_failed(TC), Ok(1));
    assert_eq!(e.readiness_failed(TB), Ok(1));
    let events = drain(&mut e);
    assert_dropped_once(&mut e, sub, &events);
    assert_eq!(e.readiness_failed(TB), Ok(0));
    assert!(drain(&mut e).is_empty());
}

#[test]
fn a_failure_after_the_latch_changes_nothing() {
    let (mut e, sub) = setup();
    assert_eq!(e.readiness_signalled(TB), 1);
    assert_eq!(e.readiness_signalled(TC), 1);
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: sub
            },
            DisplayEvent::Released { buffer: PREV },
        ]
    );
    // Both tokens are spent: a late failure is not pending on anything.
    assert_eq!(e.readiness_failed(TB), Ok(0));
    assert_eq!(e.readiness_failed(TC), Ok(0));
    assert!(drain(&mut e).is_empty());
    for buffer in [A, B, C] {
        assert_eq!(e.buffer_state(buffer), Some(BufferState::Scanning));
    }
}

#[test]
fn the_event_log_is_the_same_on_every_run() {
    let run = |fail_first: bool| {
        let (mut e, _) = setup();
        let mut log = Vec::new();
        if fail_first {
            e.readiness_failed(TB).unwrap();
            e.readiness_signalled(TC);
        } else {
            e.readiness_signalled(TC);
            e.readiness_failed(TB).unwrap();
        }
        e.backend_mut().vsync();
        log.extend(drain(&mut e));
        log
    };
    for order in [true, false] {
        let first = run(order);
        for _ in 0..3 {
            assert_eq!(run(order), first);
        }
    }
}
