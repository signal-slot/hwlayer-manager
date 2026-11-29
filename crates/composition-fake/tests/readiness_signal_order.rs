//! Two buffers with their own readiness tokens, signalled out of order
//! (docs/sync-fences.md §3.1), on the fake backend. Host tests only.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const ALL: [BufferId; 3] = [A, B, BufferId(3)];

const TA: ReadyToken = ReadyToken(41);
const TB: ReadyToken = ReadyToken(42);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for n in 0..3u32 {
        let mut plane = PlaneCaps {
            id: PlaneId(n + 1),
            kind: if n == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: Zpos::Fixed(n as i32),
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

fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in ALL {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine
}

fn present(engine: &mut Engine<FakeBackend>, buffers: &[BufferId]) -> Result<SubmissionId, Error> {
    let layers: Vec<Layer> = buffers
        .iter()
        .enumerate()
        .map(|(z, b)| Layer::new(*b, FULL, FULL, z as i32))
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

/// The refusal names one buffer of `among`, whichever the engine checks first.
fn assert_refused(r: Result<SubmissionId, Error>, among: &[BufferId]) {
    match r {
        Err(Error::Present(PresentError::BufferNotReady(b))) => {
            assert!(among.contains(&b), "{b:?} not in {among:?}")
        }
        other => panic!("expected a readiness refusal, got {other:?}"),
    }
}

fn pending_ab() -> Engine<FakeBackend> {
    let mut e = engine(false);
    e.finish_write_pending(A, TA).unwrap();
    e.finish_write_pending(B, TB).unwrap();
    e
}

fn show_b(e: &mut Engine<FakeBackend>) {
    let sub = present(e, &[B]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(e), [presented(sub)]);
}

#[test]
fn signalling_b_first_lets_only_b_through() {
    let mut e = pending_ab();
    assert_refused(present(&mut e, &[A, B]), &[A, B]);
    assert_eq!(e.readiness_signalled(TB), 1);
    assert_eq!(e.readiness(B), None);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(TA)));
    assert_eq!(
        present(&mut e, &[A]),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert_refused(present(&mut e, &[A, B]), &[A]);
    assert_eq!(e.backend().commit_count(), 0);
    assert!(drain(&mut e).is_empty());
    show_b(&mut e);
}

#[test]
fn signalling_a_afterwards_lets_a_through() {
    let mut e = pending_ab();
    assert_eq!(e.readiness_signalled(TB), 1);
    show_b(&mut e);
    assert_eq!(e.readiness_signalled(TA), 1);
    assert_eq!(e.readiness(A), None);
    let sub = present(&mut e, &[A, B]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
}

#[test]
fn failing_a_after_b_signalled_drops_only_a() {
    let mut e = pending_ab();
    assert_eq!(e.readiness_signalled(TB), 1);
    show_b(&mut e);
    assert_eq!(e.readiness_failed(TA), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(TA)));
    assert_eq!(e.readiness(B), None);
    assert_eq!(
        present(&mut e, &[A]),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert!(drain(&mut e).is_empty());
    // B stays shown and can be presented again.
    assert!(e.backend().scanout(OUT).is_some());
    show_b(&mut e);
    assert_eq!(e.readiness_signalled(TA), 0);
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(TA)));
}
