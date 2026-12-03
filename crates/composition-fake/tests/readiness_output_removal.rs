//! A readiness token that finishes after its output was removed, on the fake
//! backend (docs/sync-fences.md §3.1). The fake removes an output by
//! announcing capabilities without it. Host tests only; nothing here is a
//! hardware or vkms claim.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, ReadyToken, Rect,
    Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const T: ReadyToken = ReadyToken(17);

fn caps(outputs: &[OutputId]) -> Capabilities {
    let mut caps = Capabilities::default();
    for (i, &id) in outputs.iter().enumerate() {
        caps.outputs
            .push(OutputCaps {
                id,
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(id.0 + 1),
            kind: PlaneKind::Primary,
            outputs: 1 << i,
            zpos: Zpos::Fixed(0),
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

fn engine() -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(&[OUT0, OUT1]));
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

fn show(e: &mut Engine<FakeBackend>, output: OutputId, buffer: BufferId) -> Result<(), Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    e.present(&Frame {
        output,
        layers: &layers,
    })
    .map(|_| ())
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

/// Removes OUT0 while A (pending on T) is submitted there.
fn removed_with_pending() -> Engine<FakeBackend> {
    let mut e = engine();
    e.finish_write_pending(A, T).unwrap();
    show(&mut e, OUT0, A).unwrap();
    e.backend_mut().set_capabilities(caps(&[OUT1]));
    e
}

fn presented_on_out0(events: &[DisplayEvent]) -> bool {
    events.iter().any(|ev| {
        matches!(
            ev,
            DisplayEvent::Presented { output, .. } if *output == OUT0
        )
    })
}

fn assert_other_output_works(e: &mut Engine<FakeBackend>) {
    e.finish_write(B).unwrap();
    show(e, OUT1, B).unwrap();
    e.backend_mut().vsync();
    assert!(drain(e).iter().any(|ev| matches!(
        ev,
        DisplayEvent::Presented { output, .. } if *output == OUT1
    )));
}

/// The engine drops the submission when its output goes away and returns its
/// buffer before reporting the change. The signal and the latch the fake
/// still delivers for the old flip present nothing on the removed output.
/// Nothing panics and the other output keeps working.
#[test]
fn signal_after_output_removal_presents_nothing_on_the_removed_output() {
    let mut e = removed_with_pending();
    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: OUT0,
                submission: SubmissionId(1)
            },
            DisplayEvent::Released { buffer: A },
            DisplayEvent::CapabilitiesChanged,
        ]
    );
    assert_other_output_works(&mut e);
}

#[test]
fn failure_after_output_removal_drops_and_presents_nothing() {
    let mut e = removed_with_pending();
    assert_eq!(e.readiness_failed(T), Ok(1));
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(!presented_on_out0(&events));
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT0,
        submission: SubmissionId(1)
    }));
    assert!(e.backend().scanout(OUT0).is_none());
    assert_other_output_works(&mut e);
}
