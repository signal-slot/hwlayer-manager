//! Baseline of today's readiness behaviour (docs/sync-fences.md §1.1).
//!
//! Readiness is a promise from the caller: `Engine::finish_write` declares a
//! buffer drawn, and a frame that uses a buffer not declared so is refused
//! with `PresentError::BufferNotReady`. These tests pin that behaviour down
//! on the fake backend before a readiness token changes the submit path.
//! They use no fences; they are host tests only.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

fn engine() -> Engine<FakeBackend> {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::RGB565))
        .unwrap();
    caps.planes.push(plane).unwrap();
    let mut engine = Engine::new(FakeBackend::new(caps));
    for buffer in [A, B] {
        engine
            .register_buffer(
                buffer,
                BufferInfo {
                    size: Size::new(640, 480),
                    format: PixelFormat::RGB565,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
    }
    engine
}

fn present(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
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

/// Shows `buffer` as the current frame and returns its submission.
fn show(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> SubmissionId {
    engine.finish_write(buffer).unwrap();
    let submission = present(engine, buffer).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(
        drain(engine),
        [DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
    submission
}

#[test]
fn unwritten_buffer_is_refused_and_previous_frame_stays() {
    let mut engine = engine();
    show(&mut engine, A);
    let commits = engine.backend().commit_count();
    let scanout = engine.backend().scanout(OUT).map(<[_]>::to_vec);
    assert!(scanout.is_some());

    // B was registered but finish_write was never called.
    assert_eq!(engine.buffer_state(B), Some(BufferState::Writable));
    assert_eq!(
        present(&mut engine, B),
        Err(Error::Present(PresentError::BufferNotReady(B)))
    );

    // Nothing reached the hardware; A is still on screen and still held.
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.backend().scanout(OUT).map(<[_]>::to_vec), scanout);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Writable));
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).is_empty());
}

#[test]
fn begun_write_is_also_not_ready() {
    let mut engine = engine();
    engine.finish_write(A).unwrap();
    engine.begin_write(A).unwrap();
    assert_eq!(
        present(&mut engine, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    assert_eq!(engine.backend().commit_count(), 0);
}

#[test]
fn same_frame_is_accepted_after_finish_write() {
    let mut engine = engine();
    assert_eq!(
        present(&mut engine, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    engine.finish_write(A).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    let submission = present(&mut engine, A).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.backend().pending(OUT), Some(submission));
}

#[test]
fn refused_frame_emits_no_event_and_consumes_no_submission() {
    let mut engine = engine();
    assert!(present(&mut engine, A).is_err());
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.backend().commit_count(), 0);

    // The next accepted frame gets the first submission id, as if the
    // refusal had never happened.
    engine.finish_write(A).unwrap();
    let after = present(&mut engine, A).unwrap();
    let mut fresh = self::engine();
    fresh.finish_write(A).unwrap();
    assert_eq!(after, present(&mut fresh, A).unwrap());
}

#[test]
fn normal_frame_event_order_is_presented_then_release_of_the_old_buffer() {
    let mut engine = engine();
    let first = show(&mut engine, A);

    engine.finish_write(B).unwrap();
    let second = present(&mut engine, B).unwrap();
    assert_ne!(first, second);
    // Accepted: no event before the hardware latches.
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: second
            },
            DisplayEvent::Released { buffer: A },
        ]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Scanning));
}
