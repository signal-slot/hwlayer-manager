//! SoW §7 bullet 4 at engine level: a pending frame replaced while the
//! bounded event queue is full. Host only, stub backend, no fake backend.
//!
//! Verdict (observable, no defect): the replacement is refused with
//! `EventQueueFull` and changes nothing, so the pending frame is not
//! dropped silently; after the queue is drained the retried replacement
//! queues exactly one `Dropped`.

#![forbid(unsafe_code)]

use composition_core::limits::MAX_EVENTS;
use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect,
    Size, SubmissionId, Transform, Zpos,
};
use std::collections::VecDeque;

const OUT: OutputId = OutputId(0);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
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
        let info = BufferInfo {
            size: Size::new(W, H),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        e.register_buffer(id, info).unwrap();
        e.finish_write(id).unwrap();
    }
    e
}

fn show(e: &mut Engine<Stub>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(
        buffer,
        Rect::new(0, 0, W, H),
        Rect::new(0, 0, W, H),
        0,
    )];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(e: &mut Engine<Stub>) -> Vec<DisplayEvent> {
    std::iter::from_fn(|| e.poll_event().unwrap()).collect()
}

/// Present A, then flood the backend so the next present fills the queue.
/// Returns the pending submission of A.
fn pending_with_full_queue(e: &mut Engine<Stub>) -> SubmissionId {
    let s1 = show(e, A).unwrap();
    for _ in 0..MAX_EVENTS + 5 {
        e.backend_mut()
            .events
            .push_back(BackendEvent::CapabilitiesChanged);
    }
    s1
}

/// (a) With the queue full, replacing the pending frame is refused loudly;
/// the pending frame is neither dropped nor reported dropped, and the
/// backend is not asked to commit.
#[test]
fn replacement_on_a_full_queue_is_refused_not_silently_dropped() {
    let mut e = engine();
    let s1 = pending_with_full_queue(&mut e);
    assert_eq!(
        show(&mut e, B),
        Err(Error::Present(PresentError::EventQueueFull))
    );
    assert_eq!(e.backend().commits, 1);
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    let events = drain(&mut e);
    assert!(!events
        .iter()
        .any(|ev| matches!(ev, DisplayEvent::Dropped { .. })));
    // s1 is still the pending submission: its latch is accepted.
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission: s1,
    });
    assert_eq!(
        drain(&mut e),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: s1
        }]
    );
}

/// (b) After the queue is drained the retried replacement succeeds and the
/// drop is reported exactly once, after the events that filled the queue.
#[test]
fn drop_is_reported_once_after_the_queue_is_drained() {
    let mut e = engine();
    let s1 = pending_with_full_queue(&mut e);
    assert!(show(&mut e, B).is_err());
    assert!(!drain(&mut e).is_empty());
    let s2 = show(&mut e, B).unwrap();
    assert_ne!(s1, s2);
    assert_eq!(
        drain(&mut e),
        vec![
            DisplayEvent::Dropped {
                output: OUT,
                submission: s1
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(B), Some(BufferState::Submitted));
}

/// Pins the flood itself: every queued backend event is delivered, none
/// lost, ahead of the later drop.
#[test]
fn flood_events_are_all_delivered_before_the_drop() {
    let mut e = engine();
    let s1 = pending_with_full_queue(&mut e);
    assert!(show(&mut e, B).is_err());
    let flood = drain(&mut e);
    assert_eq!(flood.len(), MAX_EVENTS + 5);
    assert!(flood
        .iter()
        .all(|ev| *ev == DisplayEvent::CapabilitiesChanged));
    show(&mut e, B).unwrap();
    assert_eq!(
        drain(&mut e),
        vec![
            DisplayEvent::Dropped {
                output: OUT,
                submission: s1
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
}
