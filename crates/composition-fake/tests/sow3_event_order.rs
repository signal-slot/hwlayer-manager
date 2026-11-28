//! SoW §3.1 / §3.3: event order across outputs and across device loss.
//!
//! `event_order.rs` checks random sequences against a model. This file pins
//! three directed, deterministic (no randomness) cases:
//!
//! * with several outputs and interleaved commits, the events of each output
//!   come out in submission order, a buffer is `Released` only after the
//!   `Presented` of the frame that replaced it, and outputs may interleave;
//! * a successful commit, or a latch the backend has queued but the engine has
//!   not polled, never makes the old buffers reusable (SoW §3.1: submitted is
//!   not released);
//! * on device loss in the middle of a sequence every pending submission gets
//!   exactly one `Dropped`, every held buffer exactly one `Released`, and
//!   `DeviceLost` comes after all of them, with nothing about a submission
//!   after its terminal event, and the queue never overflows.

use composition_core::{
    BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const O0: OutputId = OutputId(0);
const O1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
/// The engine's queue holds `limits::MAX_EVENTS` events and refuses more with
/// `PresentError::EventQueueFull`; `drain` fails on any poll error, so an
/// overflow shows. This bound only stops a poll loop that never runs dry.
const POLL_BOUND: usize = 10_000;

fn plane(id: u32, output: usize) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Primary,
        outputs: 1 << output,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    caps.formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    caps
}

fn caps() -> Capabilities {
    let mut caps = Capabilities {
        replace_pending: true,
        ..Capabilities::default()
    };
    for (index, id) in [O0, O1].into_iter().enumerate() {
        caps.outputs
            .push(OutputCaps {
                id,
                size: Size::new(1280, 720),
                refresh_mhz: 60_000,
            })
            .unwrap();
        caps.planes
            .push(plane(10 * (index as u32 + 1), index))
            .unwrap();
    }
    caps
}

fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    for id in 1..=8 {
        let info = BufferInfo {
            size: Size::new(1280, 720),
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(BufferId(id), info).unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn b(id: u32) -> BufferId {
    BufferId(id)
}

fn show(engine: &mut Engine<FakeBackend>, output: OutputId, buffer: u32) -> SubmissionId {
    let mut layer = Layer::new(b(buffer), FULL, FULL, 0);
    layer.blend = BlendMode::Premultiplied;
    let layers = [layer];
    engine
        .present(&Frame {
            output,
            layers: &layers,
        })
        .unwrap()
}

/// Takes every event; a poll error (queue overflow, unexpected latch) fails.
fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    for _ in 0..POLL_BOUND {
        match engine.poll_event() {
            Ok(Some(event)) => events.push(event),
            Ok(None) => return events,
            Err(error) => panic!("poll_event failed: {error:?} after {events:?}"),
        }
    }
    panic!("poll_event never ran dry");
}

fn position(events: &[DisplayEvent], wanted: DisplayEvent) -> usize {
    let found: Vec<_> = events
        .iter()
        .enumerate()
        .filter(|(_, e)| **e == wanted)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{wanted:?} must occur exactly once in {events:?}"
    );
    found[0].0
}

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

fn dropped(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped { output, submission }
}

fn released(buffer: u32) -> DisplayEvent {
    DisplayEvent::Released { buffer: b(buffer) }
}

#[test]
fn events_of_each_output_keep_submission_order_while_outputs_interleave() {
    let mut engine = engine();
    let s1 = show(&mut engine, O0, 1);
    let s2 = show(&mut engine, O1, 2);
    engine.backend_mut().vsync();
    let s3 = show(&mut engine, O0, 3);
    let s4 = show(&mut engine, O1, 4);
    // Replaces the pending s3 on O0.
    let s5 = show(&mut engine, O0, 5);
    assert!(s1 < s2 && s2 < s3 && s3 < s4 && s4 < s5, "ids increase");
    engine.backend_mut().vsync();
    let events = drain(&mut engine);

    // The events of one output, in order of appearance (buffers odd on O0,
    // even on O1).
    let of = |output: OutputId| -> Vec<DisplayEvent> {
        events
            .iter()
            .copied()
            .filter(|e| match e {
                DisplayEvent::Presented { output: o, .. }
                | DisplayEvent::Dropped { output: o, .. } => *o == output,
                DisplayEvent::Released { buffer } => (buffer.0 % 2 == 1) == (output == O0),
                _ => false,
            })
            .collect()
    };
    let o0 = of(O0);
    let latches: Vec<_> = o0
        .iter()
        .filter(|e| matches!(e, DisplayEvent::Presented { .. }))
        .copied()
        .collect();
    assert_eq!(
        latches,
        [presented(O0, s1), presented(O0, s5)],
        "latches of O0 in submission order: {o0:?}"
    );
    assert!(
        position(&o0, dropped(O0, s3)) < position(&o0, presented(O0, s5)),
        "the replaced submission is dropped before the replacing one latches: {o0:?}"
    );
    assert!(
        position(&o0, presented(O0, s5)) < position(&o0, released(1)),
        "B1 is released only after the frame that replaced it latched: {o0:?}"
    );
    // O1: s2 latched earlier, s4 now, which releases B2.
    let o1 = of(O1);
    assert_eq!(o1, [presented(O1, s2), presented(O1, s4), released(2)]);
    // Each released buffer exactly once; B4 and B5 are on screen.
    for id in [1, 2, 3] {
        position(&events, released(id));
    }
    assert!(!events.contains(&released(4)) && !events.contains(&released(5)));
    assert_eq!(engine.buffer_state(b(4)), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(b(5)), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(b(1)), Some(BufferState::Ready));
}

#[test]
fn submission_is_not_release() {
    let mut engine = engine();
    show(&mut engine, O0, 1);
    show(&mut engine, O1, 2);
    engine.backend_mut().vsync();
    drain(&mut engine);
    assert_eq!(engine.buffer_state(b(1)), Some(BufferState::Scanning));

    // A successful commit of the replacements: the old buffers are still on
    // screen, the new ones merely submitted, nothing is released.
    let s3 = show(&mut engine, O0, 3);
    let s4 = show(&mut engine, O1, 4);
    assert_eq!(engine.buffer_state(b(1)), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(b(2)), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(b(3)), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(b(4)), Some(BufferState::Submitted));
    for old in [1, 2] {
        assert_eq!(
            engine.begin_write(b(old)),
            Err(Error::Present(PresentError::BufferInUse(b(old)))),
            "a buffer on screen cannot be written"
        );
        assert!(engine.unregister_buffer(b(old)).is_err());
    }

    // The hardware latched, but the engine has not polled: still no release.
    engine.backend_mut().vsync();
    assert_eq!(engine.buffer_state(b(1)), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(b(3)), Some(BufferState::Submitted));

    // A buffer is reusable only with its own Released, which follows the
    // Presented of the frame that replaced it.
    let mut seen = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        if event == released(1) {
            assert!(seen.contains(&presented(O0, s3)));
        }
        if event == released(2) {
            assert!(seen.contains(&presented(O1, s4)));
        }
        seen.push(event);
    }
    assert_eq!(seen.len(), 4, "two Presented and two Released: {seen:?}");
    assert_eq!(engine.buffer_state(b(1)), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(b(2)), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(b(3)), Some(BufferState::Scanning));
    engine.begin_write(b(1)).unwrap();
}

/// Defined order, `Engine::device_lost` in
/// crates/composition-core/src/engine.rs (`fn device_lost`):
/// `presentation.reset()` queues the `Dropped` of every pending submission and
/// the `Released` of every buffer, and only then
/// `push_event(DisplayEvent::DeviceLost)`, so `DeviceLost` is the last event
/// of the loss.
#[test]
fn device_loss_gives_each_submission_and_buffer_one_terminal_event() {
    let mut engine = engine();
    let s1 = show(&mut engine, O0, 1);
    let s2 = show(&mut engine, O1, 2);
    engine.backend_mut().vsync();
    let s3 = show(&mut engine, O0, 3);
    let s4 = show(&mut engine, O1, 4);
    assert_eq!(drain(&mut engine), [presented(O0, s1), presented(O1, s2)]);

    engine.backend_mut().lose_device();
    let events = drain(&mut engine);

    // Pending submissions: exactly one Dropped, never Presented.
    for (output, id) in [(O0, s3), (O1, s4)] {
        position(&events, dropped(output, id));
        assert!(!events.contains(&presented(output, id)));
    }
    // Displayed submissions get neither a Dropped nor a second Presented.
    for id in [s1, s2] {
        assert!(!events.iter().any(|e| matches!(
            e,
            DisplayEvent::Dropped { submission, .. }
                | DisplayEvent::Presented { submission, .. } if *submission == id
        )));
    }
    // Every held buffer: exactly one Released, and no other.
    for id in 1..=4 {
        position(&events, released(id));
    }
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, DisplayEvent::Released { .. }))
            .count(),
        4
    );
    // DeviceLost once, after every one of them.
    let lost = position(&events, DisplayEvent::DeviceLost);
    assert_eq!(lost, events.len() - 1, "DeviceLost is last: {events:?}");
    // Observed order (read from the code, not a contract): per output, the
    // Dropped comes first, then the Released of the pending buffer, then the
    // Released of the displayed one. The order between outputs is not asserted.
    for (output, pending, sub, shown) in [(O0, 3, s3, 1), (O1, 4, s4, 2)] {
        let dropped_at = position(&events, dropped(output, sub));
        let pending_at = position(&events, released(pending));
        let shown_at = position(&events, released(shown));
        assert!(
            dropped_at < pending_at && pending_at < shown_at,
            "{events:?}"
        );
    }
    assert!(events.len() < POLL_BOUND, "queue stayed bounded");

    // Nothing is held any more.
    for id in 1..=4 {
        assert_eq!(engine.buffer_state(b(id)), Some(BufferState::Ready));
    }

    // A late latch of what was lost is an error and adds no display event.
    engine.backend_mut().inject_event(BackendEvent::Latched {
        output: O0,
        submission: s3,
    });
    assert!(matches!(engine.poll_event(), Err(Error::Present(_))));
    assert_eq!(engine.poll_event(), Ok(None));

    // Recovery: new ids keep increasing across the loss.
    engine.backend_mut().restore(caps());
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    let s5 = show(&mut engine, O0, 1);
    let s6 = show(&mut engine, O1, 2);
    assert!(
        s4 < s5 && s5 < s6,
        "ids after recovery: {s4:?} {s5:?} {s6:?}"
    );
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(O0, s5), presented(O1, s6)]);
}
