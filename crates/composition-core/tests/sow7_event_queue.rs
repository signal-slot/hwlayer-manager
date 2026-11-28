//! SoW §7 bullet 4: the bounded event queue never hides a drop.
//!
//! Behaviour as found in `presentation.rs` / `engine.rs` (read from source,
//! then pinned here); no board is involved:
//!
//! - The queue holds `MAX_EVENTS` events. `push_event` on a full queue
//!   returns `PresentError::EventQueueFull` and stores nothing.
//! - Every operation that emits events (`submit` replacing a pending
//!   submission, `latched`, `reset`) first checks the room it may need and,
//!   if it is lacking, fails with `EventQueueFull` and changes nothing. No
//!   event is overwritten and the oldest event is never discarded, so a
//!   `Dropped` or `Released` is either queued or the operation that would
//!   have caused it was refused with an error.
//! - `report_overdue` is the exception that is not an error: with a full
//!   queue it queues nothing and does not mark the submission reported, so
//!   the `LatchTimeout` comes with a later call.
//! - Polling frees room again.
//! - `Engine` leaves backend events with the backend while the queue lacks
//!   room and delivers them from `poll_event`; `present` fails with
//!   `Error::Present(EventQueueFull)` before the backend is asked to commit.

#![forbid(unsafe_code)]

use composition_core::limits::MAX_EVENTS;
use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError,
    Presentation, Rect, Size, SubmissionId, Transform, Zpos,
};
use std::collections::VecDeque;

const OUT: OutputId = OutputId(0);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

fn tracker(ready: &[BufferId]) -> Presentation {
    let mut p = Presentation::new();
    for buffer in ready {
        p.register(*buffer, BufferInfo::default()).unwrap();
        p.finish_write(*buffer).unwrap();
    }
    p
}

fn fill(p: &mut Presentation) -> usize {
    let mut pushed = 0;
    while p.push_event(DisplayEvent::CapabilitiesChanged).is_ok() {
        pushed += 1;
    }
    pushed
}

fn drain(p: &mut Presentation) -> Vec<DisplayEvent> {
    std::iter::from_fn(|| p.poll_event()).collect()
}

#[test]
fn push_event_holds_exactly_max_events_then_refuses() {
    let mut p = Presentation::new();
    assert!(p.events_empty());
    assert_eq!(p.events_room(), MAX_EVENTS);
    for i in 0..MAX_EVENTS {
        // Distinct events so that FIFO order and integrity can be checked.
        let event = DisplayEvent::Released {
            buffer: BufferId(i as u32),
        };
        assert_eq!(p.push_event(event), Ok(()));
        assert_eq!(p.events_room(), MAX_EVENTS - i - 1);
    }
    assert!(!p.events_empty());
    // Full: an error, not a silent loss and not an eviction of the oldest.
    for _ in 0..3 {
        assert_eq!(
            p.push_event(DisplayEvent::DeviceLost),
            Err(PresentError::EventQueueFull)
        );
    }
    assert_eq!(p.events_room(), 0);
    let all = drain(&mut p);
    assert_eq!(all.len(), MAX_EVENTS);
    for (i, event) in all.iter().enumerate() {
        assert_eq!(
            *event,
            DisplayEvent::Released {
                buffer: BufferId(i as u32)
            }
        );
    }
    assert!(p.events_empty());
    assert_eq!(p.events_room(), MAX_EVENTS);
}

#[test]
fn polling_frees_room_one_event_at_a_time() {
    let mut p = Presentation::new();
    fill(&mut p);
    assert_eq!(p.events_room(), 0);
    assert_eq!(p.poll_event(), Some(DisplayEvent::CapabilitiesChanged));
    assert_eq!(p.events_room(), 1);
    assert_eq!(p.push_event(DisplayEvent::DeviceLost), Ok(()));
    assert_eq!(
        p.push_event(DisplayEvent::DeviceLost),
        Err(PresentError::EventQueueFull)
    );
    // The new event is last; the older ones kept their order.
    let all = drain(&mut p);
    assert_eq!(all.len(), MAX_EVENTS);
    assert_eq!(all.last(), Some(&DisplayEvent::DeviceLost));
    assert_eq!(p.poll_event(), None);
}

/// Replacing pending submissions without ever polling: the queue fills
/// through real operations, the operation that would overflow it is refused,
/// and every replacement that was accepted is visible as `Dropped`.
#[test]
fn replacements_fill_the_queue_and_overflow_is_refused() {
    let mut p = tracker(&[A, B]);
    let mut accepted = vec![p.submit(OUT, &[A], true).unwrap()];
    let mut next = B;
    let refusal = loop {
        match p.submit(OUT, &[next], true) {
            Ok(id) => {
                accepted.push(id);
                next = if next == A { B } else { A };
            }
            Err(e) => break e,
        }
        assert!(accepted.len() < MAX_EVENTS, "queue never filled");
    };
    assert_eq!(refusal, PresentError::EventQueueFull);
    assert!(accepted.len() > 2);
    // The refused submit changed nothing: the last accepted one is pending.
    assert!(p.has_pending(OUT));
    assert_eq!(p.on_screen(OUT), None);
    assert_eq!(
        p.next_submission_id(),
        SubmissionId(accepted.len() as u64 + 1)
    );

    let events = drain(&mut p);
    let dropped: Vec<SubmissionId> = events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Dropped { submission, .. } => Some(*submission),
            _ => None,
        })
        .collect();
    // Every replaced submission is reported, in order; the pending one is not.
    assert_eq!(dropped, accepted[..accepted.len() - 1].to_vec());
    // Every replacement also released the buffer nothing else uses.
    let released = events
        .iter()
        .filter(|e| matches!(e, DisplayEvent::Released { .. }))
        .count();
    assert_eq!(released, accepted.len() - 1);

    // With room again the refused operation goes through.
    assert!(p.submit(OUT, &[next], true).is_ok());
}

#[test]
fn latch_on_a_full_queue_is_refused_and_changes_nothing() {
    let mut p = tracker(&[A, B]);
    let first = p.submit(OUT, &[A], false).unwrap();
    p.latched(OUT, first).unwrap();
    let second = p.submit(OUT, &[B], false).unwrap();
    drain(&mut p);
    fill(&mut p);
    assert_eq!(p.latched(OUT, second), Err(PresentError::EventQueueFull));
    // Still pending, the old frame is still on screen and A still in use.
    assert!(p.has_pending(OUT));
    assert_eq!(p.on_screen(OUT), Some(first));
    assert_eq!(p.state(A), Some(BufferState::Scanning));
    assert_eq!(p.state(B), Some(BufferState::Submitted));
    // Free the room and the same latch succeeds, with Released for A.
    assert_eq!(drain(&mut p).len(), MAX_EVENTS);
    p.latched(OUT, second).unwrap();
    assert_eq!(
        drain(&mut p),
        vec![
            DisplayEvent::Presented {
                output: OUT,
                submission: second
            },
            DisplayEvent::Released { buffer: A },
        ]
    );
}

#[test]
fn reset_needs_room_for_every_drop_and_release() {
    // One pending submission of one buffer: Dropped + Released = 2 events.
    let mut p = tracker(&[A]);
    let id = p.submit(OUT, &[A], false).unwrap();
    fill(&mut p);
    p.poll_event();
    assert_eq!(p.events_room(), 1);
    assert_eq!(p.reset(), Err(PresentError::EventQueueFull));
    assert!(p.has_pending(OUT));
    assert_eq!(p.state(A), Some(BufferState::Submitted));
    p.poll_event();
    assert_eq!(p.events_room(), 2);
    p.reset().unwrap();
    let events = drain(&mut p);
    let tail = &events[events.len() - 2..];
    assert_eq!(
        tail,
        &[
            DisplayEvent::Dropped {
                output: OUT,
                submission: id
            },
            DisplayEvent::Released { buffer: A },
        ]
    );
}

#[test]
fn overdue_report_is_deferred_not_lost_on_a_full_queue() {
    let mut p = tracker(&[A]);
    let id = p.submit(OUT, &[A], false).unwrap();
    fill(&mut p);
    p.set_time(100);
    p.report_overdue(10);
    let events = drain(&mut p);
    assert!(events
        .iter()
        .all(|e| *e == DisplayEvent::CapabilitiesChanged));
    // Not marked as reported, so the next call delivers it, once.
    p.report_overdue(10);
    p.report_overdue(10);
    assert_eq!(
        drain(&mut p),
        vec![DisplayEvent::LatchTimeout {
            output: OUT,
            submission: id
        }]
    );
}

// ------------------------------------------------------------------ engine

const W: u32 = 64;
const H: u32 = 64;

#[derive(Default)]
struct Stub {
    events: VecDeque<BackendEvent>,
    commits: u32,
}

impl DisplayBackend for Stub {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(W, H),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(1),
            kind: PlaneKind::Primary,
            outputs: 1,
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Fixed(0),
            full_output_only: true,
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
        caps.replace_pending = true;
    }

    fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn commit(&mut self, _: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        self.commits += 1;
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }
}

fn engine() -> Engine<Stub> {
    let mut e = Engine::new(Stub::default());
    for id in [A, B] {
        e.register_buffer(
            id,
            BufferInfo {
                size: Size::new(W, H),
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
        e.finish_write(id).unwrap();
    }
    e
}

fn layer(buffer: BufferId) -> [Layer; 1] {
    [Layer::new(
        buffer,
        Rect::new(0, 0, W, H),
        Rect::new(0, 0, W, H),
        0,
    )]
}

fn engine_drain(e: &mut Engine<Stub>) -> Vec<DisplayEvent> {
    std::iter::from_fn(|| e.poll_event().unwrap()).collect()
}

#[test]
fn engine_keeps_backend_events_it_has_no_room_for() {
    let total = MAX_EVENTS + 20;
    let mut e = engine();
    let layers = layer(A);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let id = e.present(&frame).unwrap();
    // More backend events than the queue holds, then the latch.
    for _ in 0..total {
        e.backend_mut()
            .events
            .push_back(BackendEvent::CapabilitiesChanged);
    }
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission: id,
    });
    let events = engine_drain(&mut e);
    assert_eq!(events.len(), total + 1);
    assert!(events[..total]
        .iter()
        .all(|e| *e == DisplayEvent::CapabilitiesChanged));
    assert_eq!(
        events[total],
        DisplayEvent::Presented {
            output: OUT,
            submission: id
        }
    );
    assert!(e.backend().events.is_empty());
}

#[test]
fn engine_present_on_a_full_queue_fails_before_the_backend_commits() {
    let mut e = engine();
    let layers = layer(A);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    for _ in 0..MAX_EVENTS + 5 {
        e.backend_mut()
            .events
            .push_back(BackendEvent::CapabilitiesChanged);
    }
    // Present collects backend events until the queue lacks room for more,
    // then cannot record a commit and refuses it.
    assert_eq!(
        e.present(&frame),
        Err(Error::Present(PresentError::EventQueueFull))
    );
    assert_eq!(e.backend().commits, 0);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert!(e.backend().events.len() >= 5);
    // Nothing was lost: draining yields every event, and then it works.
    let events = engine_drain(&mut e);
    assert_eq!(events.len(), MAX_EVENTS + 5);
    assert!(events
        .iter()
        .all(|e| *e == DisplayEvent::CapabilitiesChanged));
    assert!(e.present(&frame).is_ok());
    assert_eq!(e.backend().commits, 1);
}
