//! Compile-time guard: every `TraceEvent` variant and every `DropReason`
//! formats and parses back to itself. `slot` and `drop_slot` match without a
//! wildcard arm, so a variant added to composition-core stops this file from
//! compiling until the crate and `docs/trace-format.md` handle it.

use composition_core::{
    Assignment, BackendError, BlendError, BufferId, DropReason, Error, OutputId, PlaneId, Rect,
    SubmissionId, TraceEvent,
};
use composition_trace::{parse_line, write_event, Record, Stamp};

/// The index of each `TraceEvent` variant. No wildcard arm.
fn slot(event: &TraceEvent<'_>) -> usize {
    match event {
        TraceEvent::Check { .. } => 0,
        TraceEvent::Validate { .. } => 1,
        TraceEvent::Commit { .. } => 2,
        TraceEvent::Latched { .. } => 3,
        TraceEvent::Compose { .. } => 9,
        TraceEvent::Fill { .. } => 10,
        TraceEvent::Released { .. } => 4,
        TraceEvent::Dropped { .. } => 5,
        TraceEvent::LatchTimeout { .. } => 6,
        TraceEvent::DeviceLost => 7,
        TraceEvent::CapabilitiesChanged => 8,
    }
}
const EVENT_VARIANTS: usize = 11;

/// The index of each `DropReason`. No wildcard arm.
fn drop_slot(reason: DropReason) -> usize {
    match reason {
        DropReason::Replaced => 0,
        DropReason::DeviceLost => 1,
    }
}
const DROP_REASONS: [DropReason; 2] = [DropReason::Replaced, DropReason::DeviceLost];

fn round_trip(event: TraceEvent<'_>) {
    let stamp = Stamp {
        seq: 1,
        t: 2,
        at: 3,
        tev: None,
        dur: None,
    };
    let mut line = String::new();
    write_event(&mut line, &stamp, &event).unwrap();
    let Some(Record::Event {
        stamp: parsed_stamp,
        event: parsed,
    }) = parse_line(&line).unwrap_or_else(|e| panic!("{line:?}: {e}"))
    else {
        panic!("{line:?} did not parse as an event");
    };
    assert_eq!(parsed_stamp, stamp, "{line:?}");
    assert_eq!(parsed.as_trace_event(), event, "{line:?}");
}

#[test]
fn every_variant_round_trips() {
    let assignments = [Assignment {
        layer: 0,
        plane: PlaneId(31),
        plane_index: 0,
        zpos: 0,
        source: Rect::new(0, 0, 64, 64),
        destination: Rect::new(0, 0, 64, 64),
    }];
    let output = OutputId(1);
    let submission = SubmissionId(5);
    let mut events = vec![
        TraceEvent::Check {
            output,
            assignments: &assignments,
            result: Err(BackendError::Rejected),
        },
        TraceEvent::Validate {
            output,
            layers: 1,
            result: Ok(&assignments),
        },
        TraceEvent::Commit {
            output,
            result: Ok(submission),
        },
        TraceEvent::Latched { output, submission },
        TraceEvent::Released {
            buffer: BufferId(7),
            submission: Some(submission),
        },
        TraceEvent::LatchTimeout { output, submission },
        TraceEvent::DeviceLost,
        TraceEvent::CapabilitiesChanged,
        TraceEvent::Compose {
            output,
            submission,
            destination: 2,
            blended: 0b1001,
            pixels: 1920 * 1200,
            blend_time: Some(250),
        },
        TraceEvent::Compose {
            output,
            submission,
            destination: 0,
            blended: 0,
            pixels: 0,
            blend_time: None,
        },
        TraceEvent::Fill {
            spare: BufferId(8),
            background: BufferId(9),
            result: Ok(1920 * 1200),
            blend_time: Some(120),
        },
        TraceEvent::Fill {
            spare: BufferId(8),
            background: BufferId(9),
            result: Err(Error::Blend(BlendError::Platform(5))),
            blend_time: Some(3),
        },
        TraceEvent::Fill {
            spare: BufferId(8),
            background: BufferId(9),
            result: Err(Error::Blend(BlendError::NoBlender)),
            blend_time: None,
        },
    ];
    events.extend(DROP_REASONS.map(|reason| TraceEvent::Dropped {
        output,
        submission,
        reason,
    }));
    events.push(TraceEvent::Commit {
        output,
        result: Err(Error::StalePlan),
    });

    let mut seen = [false; EVENT_VARIANTS];
    let mut seen_drop = [false; DROP_REASONS.len()];
    for event in events {
        seen[slot(&event)] = true;
        if let TraceEvent::Dropped { reason, .. } = event {
            seen_drop[drop_slot(reason)] = true;
        }
        round_trip(event);
    }
    assert!(seen.iter().all(|&s| s), "a TraceEvent variant is not built");
    assert!(seen_drop.iter().all(|&s| s), "a DropReason is not built");
}
