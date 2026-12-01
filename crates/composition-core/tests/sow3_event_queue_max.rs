//! SoW §3.2 / §3.3: the event queue at exactly `MAX_EVENTS` and one past it.
//!
//! `Presentation` keeps events in a fixed queue of `limits::MAX_EVENTS`
//! (src/presentation.rs, `events`). The source defines overflow for events
//! raised through `Presentation::push_event`: event `MAX_EVENTS + 1` is
//! refused with `PresentError::EventQueueFull`, the queue is unchanged, and
//! nothing is dropped or overwritten. Overflow is therefore not silent, so no
//! `gap` test is needed here. (Lifecycle operations check their room first
//! and refuse with the same error; `readiness_queue_full.rs` covers that.)
//!
//! Host-only evidence; it says nothing about hardware.

#![forbid(unsafe_code)]

use composition_core::limits::MAX_EVENTS;
use composition_core::{DisplayEvent, OutputId, PresentError, Presentation, SubmissionId};

fn ev(n: usize) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OutputId(0),
        submission: SubmissionId(n as u64),
    }
}

fn fill(p: &mut Presentation, from: usize, count: usize) {
    for n in from..from + count {
        p.push_event(ev(n)).expect("room left");
    }
}

fn drain_in_order(p: &mut Presentation, from: usize, count: usize) {
    for n in from..from + count {
        assert_eq!(p.poll_event(), Some(ev(n)), "event {n}");
    }
}

#[test]
fn exactly_max_events_are_kept_in_order() {
    let mut p = Presentation::new();
    assert!(p.events_empty());
    assert_eq!(p.events_room(), MAX_EVENTS);
    fill(&mut p, 0, MAX_EVENTS);
    assert_eq!(p.events_room(), 0);
    assert!(!p.events_empty());
    drain_in_order(&mut p, 0, MAX_EVENTS);
    assert_eq!(p.poll_event(), None);
    assert!(p.events_empty());
}

#[test]
fn event_past_the_maximum_is_refused_and_nothing_is_lost() {
    let mut p = Presentation::new();
    fill(&mut p, 0, MAX_EVENTS);
    // Refused, repeatedly, with the documented error.
    for _ in 0..3 {
        assert_eq!(
            p.push_event(ev(MAX_EVENTS)),
            Err(PresentError::EventQueueFull)
        );
        assert_eq!(p.events_room(), 0);
    }
    // The oldest was not dropped and the refused event did not replace one.
    drain_in_order(&mut p, 0, MAX_EVENTS);
    assert_eq!(p.poll_event(), None);
}

#[test]
fn draining_frees_capacity() {
    let mut p = Presentation::new();
    fill(&mut p, 0, MAX_EVENTS);
    assert!(p.push_event(ev(MAX_EVENTS)).is_err());
    drain_in_order(&mut p, 0, 1);
    assert_eq!(p.events_room(), 1);
    p.push_event(ev(MAX_EVENTS)).expect("one slot freed");
    assert_eq!(
        p.push_event(ev(MAX_EVENTS + 1)),
        Err(PresentError::EventQueueFull)
    );
    // Draining everything restores the full capacity.
    drain_in_order(&mut p, 1, MAX_EVENTS);
    assert_eq!(p.poll_event(), None);
    assert_eq!(p.events_room(), MAX_EVENTS);
}

#[test]
fn order_is_kept_across_a_wrap() {
    let mut p = Presentation::new();
    let shift = MAX_EVENTS / 2 + 1;
    let (mut next_in, mut next_out) = (0, 0);
    // Each round moves the read position on by `shift`, then fills the queue
    // to the maximum, so the storage wraps several times over.
    for _ in 0..5 {
        let room = p.events_room();
        fill(&mut p, next_in, room);
        next_in += room;
        assert_eq!(p.events_room(), 0);
        assert_eq!(p.push_event(ev(next_in)), Err(PresentError::EventQueueFull));
        drain_in_order(&mut p, next_out, shift);
        next_out += shift;
    }
    drain_in_order(&mut p, next_out, next_in - next_out);
    assert_eq!(p.poll_event(), None);
    assert_eq!(p.events_room(), MAX_EVENTS);
}
