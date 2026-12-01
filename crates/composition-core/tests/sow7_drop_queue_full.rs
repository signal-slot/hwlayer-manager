//! SoW §7 bullet 4, part (b): a full event queue while frames are dropped.
//!
//! `presentation_model::full_queue_never_loses_a_latch` covers latches; this
//! file covers the `Dropped` and `Released` events, at core level.
//!
//! Behaviour as found in `presentation.rs` (read from source, then pinned):
//!
//! - The three operations that drop frames check the room first and, if it
//!   is lacking, fail with `PresentError::EventQueueFull` and change nothing:
//!   `submit` replacing a pending submission (conservative worst-case room
//!   check in `check_submit_with`), `readiness_failed` (exact: one `Dropped`
//!   plus one `Released` per buffer of each withdrawn submission) and
//!   `reset` (exact: a `Dropped` per pending submission, a `Released` per
//!   distinct buffer in use).
//! - After the queue is drained the retried operation succeeds and its
//!   `Dropped` / `Released` events come out in the order the source emits
//!   them, behind the events that were already queued.
//! - A buffer gets a `Released` exactly when it is no longer in use; a
//!   buffer still shown by another submission does not.
//!
//! No silently lost event was found, so there is no `#[ignore]` case here.

#![forbid(unsafe_code)]

use composition_core::{
    BufferId, BufferInfo, BufferState, DisplayEvent, OutputId, PresentError, Presentation,
    ReadyToken,
};

const OUT: OutputId = OutputId(0);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

fn ready(buffers: &[BufferId]) -> Presentation {
    let mut p = Presentation::new();
    for buffer in buffers {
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
    assert_eq!(p.events_room(), 0);
    pushed
}

fn drain(p: &mut Presentation) -> Vec<DisplayEvent> {
    std::iter::from_fn(|| p.poll_event()).collect()
}

/// Everything after the filler events.
fn tail(events: &[DisplayEvent], filler: usize) -> &[DisplayEvent] {
    assert!(events[..filler]
        .iter()
        .all(|e| *e == DisplayEvent::CapabilitiesChanged));
    &events[filler..]
}

fn released(events: &[DisplayEvent], buffer: BufferId) -> bool {
    events.contains(&DisplayEvent::Released { buffer })
}

/// A buffer got a `Released` exactly when it is no longer in use.
fn assert_state_agrees(p: &Presentation, events: &[DisplayEvent], buffers: &[BufferId]) {
    for b in buffers {
        let in_use = matches!(
            p.state(*b),
            Some(BufferState::Submitted | BufferState::Scanning)
        );
        assert_eq!(released(events, *b), !in_use, "buffer {b:?}");
    }
}

#[test]
fn replacement_on_a_full_queue_is_refused_then_dropped_and_released_arrive() {
    let mut p = ready(&[A, B]);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    let filler = fill(&mut p);

    assert_eq!(p.submit(OUT, &[B], true), Err(PresentError::EventQueueFull));
    // Nothing changed.
    assert!(p.has_pending(OUT));
    assert_eq!(p.state(A), Some(BufferState::Submitted));
    assert_eq!(p.state(B), Some(BufferState::Ready));
    assert_eq!(p.events_room(), 0);

    // Partly drained: still refused while the worst case does not fit,
    // accepted as soon as it does. Never an overflow.
    let mut s2 = None;
    while s2.is_none() {
        match p.submit(OUT, &[B], true) {
            Ok(id) => s2 = Some(id),
            Err(PresentError::EventQueueFull) => {
                assert!(p.poll_event().is_some(), "refused with an empty queue");
                assert_eq!(p.state(A), Some(BufferState::Submitted));
            }
            Err(e) => panic!("unexpected {e:?}"),
        }
    }
    let s2 = s2.unwrap();
    assert!(s2 > s1);
    let events = drain(&mut p);
    // The remaining filler stays ahead; Dropped then Released come last.
    let rest = events.len() - 2;
    assert_eq!(
        tail(&events, rest),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: s1
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert!(rest <= filler);
    assert_state_agrees(&p, &events, &[A, B]);
    assert_eq!(p.state(A), Some(BufferState::Ready));
    assert_eq!(p.state(B), Some(BufferState::Submitted));
}

#[test]
fn readiness_failure_on_a_full_queue_is_refused_then_dropped_and_released_arrive() {
    let token = ReadyToken(7);
    let mut p = Presentation::new();
    p.register(A, BufferInfo::default()).unwrap();
    p.finish_write_pending(A, token).unwrap();
    let s1 = p.submit_with(OUT, &[A], false, true).unwrap();
    let filler = fill(&mut p);

    // Needs a Dropped and a Released; the queue has no room for either.
    assert_eq!(
        p.readiness_failed(token, false),
        Err(PresentError::EventQueueFull)
    );
    assert!(p.has_pending(OUT));
    assert_eq!(p.state(A), Some(BufferState::Submitted));
    assert!(p.readiness(A).is_some_and(|r| r.is_pending()));

    // Exact room: one event short is still refused, two are enough.
    assert!(p.poll_event().is_some());
    assert_eq!(
        p.readiness_failed(token, false),
        Err(PresentError::EventQueueFull)
    );
    assert!(p.poll_event().is_some());
    assert_eq!(p.readiness_failed(token, false), Ok(1));
    let events = drain(&mut p);
    assert_eq!(
        tail(&events, filler - 2),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: s1
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert!(!p.has_pending(OUT));
    assert_state_agrees(&p, &events, &[A]);
    // The failed buffer is refused until it is written again.
    assert_eq!(
        p.check_submit(OUT, &[A], false),
        Err(PresentError::BufferNotReady(A))
    );
}

#[test]
fn device_loss_on_a_full_queue_is_refused_until_every_event_fits() {
    let mut p = ready(&[A, B]);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    p.latched(OUT, s1).unwrap();
    let s2 = p.submit(OUT, &[B], false).unwrap();
    drain(&mut p);
    let filler = fill(&mut p);

    // Needs Dropped(s2), Released(B), Released(A): three events.
    for _ in 0..2 {
        assert_eq!(p.reset(), Err(PresentError::EventQueueFull));
        assert!(p.has_pending(OUT));
        assert_eq!(p.on_screen(OUT), Some(s1));
        assert_eq!(p.state(A), Some(BufferState::Scanning));
        assert_eq!(p.state(B), Some(BufferState::Submitted));
        assert!(p.poll_event().is_some());
    }
    assert_eq!(p.reset(), Err(PresentError::EventQueueFull));
    assert!(p.poll_event().is_some());
    assert_eq!(p.events_room(), 3);
    assert_eq!(p.reset(), Ok(()));
    let events = drain(&mut p);
    assert_eq!(
        tail(&events, filler - 3),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: s2
            },
            DisplayEvent::Released { buffer: B },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert_state_agrees(&p, &events, &[A, B]);
    assert_eq!(p.on_screen(OUT), None);
}

#[test]
fn a_buffer_still_on_screen_gets_no_released_when_its_pending_frame_is_dropped() {
    let mut p = ready(&[A, B, C]);
    let s1 = p.submit(OUT, &[A], false).unwrap();
    p.latched(OUT, s1).unwrap();
    // Pending frame shows the on-screen A again plus B.
    let s2 = p.submit(OUT, &[A, B], false).unwrap();
    drain(&mut p);
    let filler = fill(&mut p);

    assert_eq!(p.submit(OUT, &[C], true), Err(PresentError::EventQueueFull));
    assert_eq!(p.state(A), Some(BufferState::Scanning));
    assert_eq!(p.state(B), Some(BufferState::Submitted));

    drain(&mut p);
    let _ = filler;
    let s3 = p.submit(OUT, &[C], true).unwrap();
    let events = drain(&mut p);
    // Only B is free; A stays on screen, so it must not be reported.
    assert_eq!(
        events,
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: s2
            },
            DisplayEvent::Released { buffer: B }
        ]
    );
    assert_state_agrees(&p, &events, &[A, B, C]);
    assert_eq!(p.state(A), Some(BufferState::Scanning));
    assert_eq!(p.state(B), Some(BufferState::Ready));
    assert_eq!(p.state(C), Some(BufferState::Submitted));
    assert!(s3 > s2);
}
