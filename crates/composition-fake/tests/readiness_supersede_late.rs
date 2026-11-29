//! A buffer replaced on its layer while its readiness is pending, whose token
//! then fails or times out after the replacement is latched
//! (docs/sync-fences.md §3.1). Host tests only on the fake backend; nothing
//! here is a hardware or vkms claim.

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
const B: BufferId = BufferId(2);

const T: ReadyToken = ReadyToken(17);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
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

/// An engine with buffers A and B registered and writable.
fn engine() -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(true);
    let mut engine = Engine::new(backend);
    for buffer in [A, B] {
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

/// A pends on T, B (no token) replaces it on the layer, B is latched.
fn replaced_and_latched(e: &mut Engine<FakeBackend>) {
    e.finish_write_pending(A, T).unwrap();
    e.finish_write(B).unwrap();
    let sub = show(e, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: sub
        }]
    );
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
}

/// B stays shown, no event is emitted, nothing is committed, A stays refused.
fn assert_b_untouched(e: &mut Engine<FakeBackend>, scanout: String) {
    assert_eq!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(e.readiness(B), None);
    assert_eq!(format!("{:?}", e.backend().scanout(OUT)), scanout);
    e.backend_mut().vsync();
    assert_eq!(drain(e), Vec::<DisplayEvent>::new());
    assert_eq!(
        show(e, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
}

#[test]
fn late_failure_of_a_replaced_buffer_leaves_the_replacement_on_screen() {
    let mut e = engine();
    replaced_and_latched(&mut e);
    let scanout = format!("{:?}", e.backend().scanout(OUT));
    let commits = e.backend().commit_count();

    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_b_untouched(&mut e, scanout);
    assert_eq!(e.backend().commit_count(), commits);
}

#[test]
fn late_timeout_of_a_replaced_buffer_leaves_the_replacement_on_screen() {
    let mut e = engine();
    e.set_readiness_timeout(Some(10));
    replaced_and_latched(&mut e);
    let scanout = format!("{:?}", e.backend().scanout(OUT));
    let commits = e.backend().commit_count();

    e.advance_time(10);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_b_untouched(&mut e, scanout);
    assert_eq!(e.backend().commit_count(), commits);
}
