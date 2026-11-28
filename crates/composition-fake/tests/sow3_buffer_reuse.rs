//! SoW §3.1 bullet 4 (buffer state model writable -> submitted ->
//! queued/latched/scanning -> released; a successful submission proves
//! neither display nor that old buffers are reusable) and SoW §1 Objective 4
//! (safe buffer reuse without premature overwrite).
//!
//! Fake-backend, host-only results. Nothing here is a hardware claim and none
//! of it counts toward a milestone.
//!
//! What the API does, as pinned below:
//!
//! * the engine's states are `Writable`, `Ready`, `Submitted`, `Scanning`;
//!   "released" is the `DisplayEvent::Released` event plus the buffer going
//!   back to `Ready` (idle, content complete), not back to `Writable`;
//! * a buffer in flight (`Submitted` or `Scanning`) cannot be re-registered
//!   (`PresentError::DuplicateBuffer`), unregistered, or handed back to the
//!   producer with `begin_write` (`PresentError::BufferInUse`), and
//!   `finish_write` on it fails with `BufferNotWritable`;
//! * re-submitting a buffer that is already `Submitted` is refused as busy at
//!   the output level (`PresentError::Busy`), not as a per-buffer error;
//!   re-submitting a `Scanning` buffer in the next frame is allowed.
//!
//! Gap: the API has no distinct "queued" state between `Submitted` and
//! `Scanning`; the SoW's "queued/latched/scanning" is expressed by two states
//! (a latch event moves Submitted to Scanning). Not changed here.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(1280, 720),
        format: PixelFormat::ARGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn setup() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    for buffer in [A, B] {
        engine.register_buffer(buffer, info()).unwrap();
        assert_eq!(engine.buffer_state(buffer), Some(BufferState::Writable));
        engine.finish_write(buffer).unwrap();
        assert_eq!(engine.buffer_state(buffer), Some(BufferState::Ready));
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

fn state(engine: &Engine<FakeBackend>, buffer: BufferId) -> BufferState {
    engine.buffer_state(buffer).unwrap()
}

fn has_release(events: &[DisplayEvent]) -> bool {
    events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Released { .. }))
}

fn in_use(buffer: BufferId) -> Result<(), Error> {
    Err(Error::Present(PresentError::BufferInUse(buffer)))
}

#[test]
fn successful_commit_is_not_display_and_nothing_is_reusable_yet() {
    let mut engine = setup();
    let first = present(&mut engine, A).unwrap();
    assert_eq!(state(&engine, A), BufferState::Submitted);
    assert!(drain(&mut engine).is_empty(), "accepted is not displayed");
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );
    assert_eq!(state(&engine, A), BufferState::Scanning);

    // Frame two: both the old (on screen) and the new buffer are in flight.
    let second = present(&mut engine, B).unwrap();
    assert_eq!(state(&engine, A), BufferState::Scanning);
    assert_eq!(state(&engine, B), BufferState::Submitted);
    let events = drain(&mut engine);
    assert!(
        !has_release(&events),
        "no release before the latch: {events:?}"
    );
    assert_eq!(engine.begin_write(A), in_use(A));
    assert_eq!(engine.begin_write(B), in_use(B));

    // Only the latch of frame two releases the old buffer.
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: second
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert_eq!(state(&engine, A), BufferState::Ready);
    assert_eq!(state(&engine, B), BufferState::Scanning);
    // Now, and only now, the producer may take A back.
    engine.begin_write(A).unwrap();
    assert_eq!(state(&engine, A), BufferState::Writable);
}

#[test]
fn in_flight_buffers_cannot_be_reregistered_removed_or_rewritten() {
    let mut engine = setup();
    present(&mut engine, A).unwrap();
    for _ in 0..2 {
        // Submitted, then (after the latch) Scanning.
        assert_eq!(
            engine.register_buffer(A, info()),
            Err(Error::Present(PresentError::DuplicateBuffer(A)))
        );
        assert_eq!(engine.unregister_buffer(A), in_use(A));
        assert_eq!(engine.begin_write(A), in_use(A));
        assert_eq!(
            engine.finish_write(A),
            Err(Error::Present(PresentError::BufferNotWritable(A)))
        );
        assert_ne!(state(&engine, A), BufferState::Ready);
        engine.backend_mut().vsync();
        drain(&mut engine);
    }
    assert_eq!(state(&engine, A), BufferState::Scanning);
}

#[test]
fn resubmitting_a_submitted_buffer_is_busy_but_a_scanning_one_may_be_shown_again() {
    let mut engine = setup();
    let first = present(&mut engine, A).unwrap();
    // Output level busy, for the same buffer and for another one; state kept.
    for buffer in [A, B] {
        assert_eq!(
            present(&mut engine, buffer),
            Err(Error::Present(PresentError::Busy(OUT)))
        );
    }
    assert_eq!(state(&engine, A), BufferState::Submitted);
    assert_eq!(state(&engine, B), BufferState::Ready);
    assert_eq!(engine.backend().commit_count(), 1);
    engine.backend_mut().vsync();
    drain(&mut engine);
    assert_eq!(engine.backend().pending(OUT), None);

    // The scanning buffer is submitted again: allowed, and never released
    // while it stays on screen.
    let again = present(&mut engine, A).unwrap();
    assert_ne!(first, again);
    // Still on screen from the first submission, so reported as Scanning.
    assert_eq!(state(&engine, A), BufferState::Scanning);
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert!(!has_release(&events), "{events:?}");
    assert_eq!(state(&engine, A), BufferState::Scanning);
}

#[test]
fn state_order_of_one_buffer_over_three_frames() {
    use BufferState::{Ready, Scanning, Submitted, Writable};
    let mut engine = setup();
    let mut a_states = vec![state(&engine, A)];
    let mut b_states = vec![state(&engine, B)];
    let note = |engine: &Engine<FakeBackend>, a: &mut Vec<_>, b: &mut Vec<_>| {
        a.push(state(engine, A));
        b.push(state(engine, B));
    };

    // Frame 1: A. Frame 2: B. Frame 3: A again, after the producer redrew it.
    present(&mut engine, A).unwrap();
    note(&engine, &mut a_states, &mut b_states);
    engine.backend_mut().vsync();
    drain(&mut engine);
    note(&engine, &mut a_states, &mut b_states);

    present(&mut engine, B).unwrap();
    note(&engine, &mut a_states, &mut b_states);
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Released { buffer: A }));
    note(&engine, &mut a_states, &mut b_states);

    engine.begin_write(A).unwrap();
    note(&engine, &mut a_states, &mut b_states);
    engine.finish_write(A).unwrap();
    note(&engine, &mut a_states, &mut b_states);
    present(&mut engine, A).unwrap();
    note(&engine, &mut a_states, &mut b_states);
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert!(events.contains(&DisplayEvent::Released { buffer: B }));
    note(&engine, &mut a_states, &mut b_states);

    assert_eq!(
        a_states,
        [
            Ready, Submitted, Scanning, // frame 1
            Scanning, Ready, // frame 2: on screen until its latch, then released
            Writable, Ready, // producer redraws
            Submitted, Scanning, // frame 3
        ]
    );
    assert_eq!(
        b_states,
        [
            Ready, Ready, Ready, // idle during frame 1
            Submitted, Scanning, // frame 2
            Scanning, Scanning, Scanning, Ready, // released by frame 3's latch
        ]
    );
}
