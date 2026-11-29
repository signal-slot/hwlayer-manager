//! Readiness tokens (docs/sync-fences.md §3.1) while layers are reordered,
//! moved or resized between frames, against the fake backend.
//!
//! Pinned behaviour: readiness belongs to the buffer, not to a layer slot, a
//! z-order value or a rectangle. The first offender named in a refusal
//! is found in ascending `z_order`, not by slice position (pinned below).
//! Host tests only: nothing here is a statement about hardware.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const SMALL: Rect = Rect::new(10, 20, 100, 80);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

const TB: ReadyToken = ReadyToken(20);
const TC: ReadyToken = ReadyToken(30);

type Entry = (BufferId, i32, Rect);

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

/// An engine with A, B and C registered; A and C are plain-ready.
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
    engine.finish_write(C).unwrap();
    engine
}

/// Presents the entries in slice order.
fn show(engine: &mut Engine<FakeBackend>, entries: &[Entry]) -> Result<SubmissionId, Error> {
    let layers: Vec<Layer> = entries
        .iter()
        // Source follows the destination size: a crop, never a scale.
        .map(|&(buffer, z, dst)| Layer::new(buffer, Rect::new(0, 0, dst.width, dst.height), dst, z))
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

/// B and C both pending, each with its own token.
fn both_pending(e: &mut Engine<FakeBackend>) {
    e.finish_write_pending(B, TB).unwrap();
    e.begin_write(C).unwrap();
    e.finish_write_pending(C, TC).unwrap();
}

// (a) z-order changes between frames.

#[test]
fn refusal_follows_the_pending_buffer_when_z_order_values_swap() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    assert_eq!(show(&mut e, &[(A, 0, FULL), (B, 1, FULL)]), not_ready(B));
    assert_eq!(show(&mut e, &[(A, 1, FULL), (B, 0, FULL)]), not_ready(B));
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(TB)));
}

#[test]
fn refusal_names_the_first_pending_layer_under_the_new_order() {
    let mut e = engine(false);
    both_pending(&mut e);

    assert_eq!(
        show(&mut e, &[(A, 0, FULL), (B, 1, FULL), (C, 2, FULL)]),
        not_ready(B)
    );
    assert_eq!(
        show(&mut e, &[(A, 0, FULL), (C, 1, FULL), (B, 2, FULL)]),
        not_ready(C)
    );
    assert_eq!(
        show(&mut e, &[(C, 0, FULL), (B, 1, FULL), (A, 2, FULL)]),
        not_ready(C)
    );
    // Signalling the first offender moves the refusal to the other one.
    assert_eq!(e.readiness_signalled(TB), 1);
    assert_eq!(
        show(&mut e, &[(B, 0, FULL), (C, 1, FULL), (A, 2, FULL)]),
        not_ready(C)
    );
    assert_eq!(e.backend().commit_count(), 0);
}

#[test]
fn z_order_value_decides_which_layer_is_named_not_the_slice_position() {
    let mut e = engine(false);
    both_pending(&mut e);
    // Pinned: the first offender is found in ascending z_order, so the slice
    // position is irrelevant: the lower z value is named.
    assert_eq!(
        show(&mut e, &[(B, 5, FULL), (C, 1, FULL), (A, 0, FULL)]),
        not_ready(C)
    );
    assert_eq!(
        show(&mut e, &[(C, 5, FULL), (B, 1, FULL), (A, 0, FULL)]),
        not_ready(B)
    );
    assert_eq!(e.backend().commit_count(), 0);
}

// (b) moving or resizing.

#[test]
fn moving_or_resizing_a_pending_layer_does_not_bypass_readiness() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    for dst in [
        FULL,
        SMALL,
        Rect::new(0, 0, 1, 1),
        Rect::new(300, 200, 320, 240),
    ] {
        assert_eq!(show(&mut e, &[(A, 0, FULL), (B, 1, dst)]), not_ready(B));
    }
    // Position and z change at once.
    assert_eq!(show(&mut e, &[(B, 0, SMALL), (A, 1, FULL)]), not_ready(B));
    assert_eq!(e.backend().commit_count(), 0);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness(B), Some(ReadinessState::Pending(TB)));
}

#[test]
fn moving_ready_layers_around_a_pending_one_still_names_the_pending_one() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    assert_eq!(
        show(&mut e, &[(A, 0, SMALL), (B, 1, FULL), (C, 2, SMALL)]),
        not_ready(B)
    );
    assert_eq!(e.backend().commit_count(), 0);
}

// (c) after the signal.

#[test]
fn reordered_frame_presents_after_signal_with_the_events_of_a_plain_frame() {
    let mut e = engine(false);
    e.finish_write_pending(B, TB).unwrap();
    assert!(show(&mut e, &[(A, 0, FULL), (B, 1, FULL)]).is_err());
    assert!(show(&mut e, &[(B, 0, FULL), (A, 1, FULL)]).is_err());
    assert!(drain(&mut e).is_empty());

    assert_eq!(e.readiness_signalled(TB), 1);
    let first = show(&mut e, &[(B, 0, SMALL), (A, 1, FULL)]).unwrap();
    // Submitted: nothing is latched yet.
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);
    assert_eq!(e.readiness(B), None);

    // A later frame without A and B releases them, as in a plain flow.
    let second = show(&mut e, &[(C, 0, FULL)]).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events[0], presented(second));
    assert_eq!(events.len(), 3);
    for buffer in [A, B] {
        assert!(events.contains(&DisplayEvent::Released { buffer }));
    }
}

#[test]
fn waiting_backend_latches_a_reordered_frame_only_after_the_signal() {
    let mut e = engine(true);
    e.finish_write_pending(B, TB).unwrap();
    // Accepted while pending. Pinned: a second frame, reordered, is Busy
    // while the first is held, so it cannot overtake the pending one.
    let first = show(&mut e, &[(A, 0, FULL), (B, 1, FULL)]).unwrap();
    assert!(matches!(
        show(&mut e, &[(B, 0, FULL), (A, 1, FULL)]),
        Err(Error::Present(PresentError::Busy(OUT)))
    ));
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    e.backend_mut().signal_token(TB);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);

    // Now the reordered frame is accepted and latches as usual.
    let second = show(&mut e, &[(B, 0, FULL), (A, 1, FULL)]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second)]);
}

// (d) no tokens: reordering changes nothing.

#[test]
fn reordering_buffers_without_tokens_is_unchanged() {
    let mut e = engine(false);
    e.finish_write(B).unwrap();
    let orders: [&[Entry]; 3] = [
        &[(A, 0, FULL), (B, 1, SMALL), (C, 2, SMALL)],
        &[(C, 0, FULL), (B, 1, SMALL), (A, 2, SMALL)],
        &[(B, 2, FULL), (A, 1, SMALL), (C, 0, SMALL)],
    ];
    for entries in orders {
        let sub = show(&mut e, entries).unwrap();
        assert!(drain(&mut e).is_empty());
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e)[0], presented(sub));
        for buffer in [A, B, C] {
            assert_eq!(e.readiness(buffer), None);
        }
    }
}
