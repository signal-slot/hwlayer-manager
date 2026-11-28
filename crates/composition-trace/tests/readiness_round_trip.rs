//! Readiness outcomes through the trace format: format then parse gives the
//! same value.
//!
//! Pending, failed and timed-out readiness all surface as
//! `PresentError::BufferNotReady` (a refused frame) or as
//! `DisplayEvent::Dropped` (a held submission). Readiness has no event of
//! its own and `DropReason` has no readiness variant, so a drop caused by a
//! failed or timed-out token is written exactly like a replaced one. The
//! last tests pin down that gap.

use composition_core::{
    BufferId, DropReason, Error, OutputId, PlanError, PresentError, SubmissionId, TraceEvent,
};
use composition_trace::{parse_line, write_event, Record, Stamp};

const BUFFERS: [u32; 6] = [0, 1, 7, 4096, u32::MAX - 1, u32::MAX];

fn stamp() -> Stamp {
    Stamp {
        seq: 3,
        t: 1_000_000_003,
        at: 1_000,
        tev: None,
        dur: None,
    }
}

fn format(event: &TraceEvent<'_>) -> String {
    let mut s = String::new();
    write_event(&mut s, &stamp(), event).unwrap();
    s
}

fn round_trip(event: TraceEvent<'_>) -> String {
    let line = format(&event);
    let record = parse_line(&line)
        .unwrap_or_else(|e| panic!("{line:?}: {e}"))
        .unwrap();
    let Record::Event {
        stamp: s,
        event: parsed,
    } = record
    else {
        panic!("{line:?} parsed as a header");
    };
    assert_eq!(s, stamp(), "{line:?}");
    assert_eq!(parsed.as_trace_event(), event, "{line:?}");
    line
}

#[test]
fn buffer_not_ready_commit_refusal_round_trips() {
    for b in BUFFERS {
        for out in [0, 1, u32::MAX] {
            let line = round_trip(TraceEvent::Commit {
                output: OutputId(out),
                result: Err(Error::Present(PresentError::BufferNotReady(BufferId(b)))),
            });
            assert!(
                line.contains(&format!("present.buffer_not_ready buf={b}")),
                "{line}"
            );
        }
    }
}

#[test]
fn buffer_not_ready_in_validate_round_trips() {
    for b in BUFFERS {
        round_trip(TraceEvent::Validate {
            output: OutputId(2),
            layers: 1,
            result: Err(Error::Present(PresentError::BufferNotReady(BufferId(b)))),
        });
        round_trip(TraceEvent::Commit {
            output: OutputId(2),
            result: Err(Error::Plan(PlanError::UnknownBuffer {
                layer: 0,
                buffer: BufferId(b),
            })),
        });
    }
}

#[test]
fn not_ready_is_distinct_from_neighbouring_refusals() {
    let b = BufferId(9);
    let lines: Vec<String> = [
        PresentError::BufferNotReady(b),
        PresentError::BufferNotWritable(b),
        PresentError::BufferInUse(b),
    ]
    .into_iter()
    .map(|e| {
        round_trip(TraceEvent::Commit {
            output: OutputId(0),
            result: Err(Error::Present(e)),
        })
    })
    .collect();
    assert_ne!(lines[0], lines[1]);
    assert_ne!(lines[0], lines[2]);
}

#[test]
fn dropped_events_round_trip_at_id_edges() {
    let ids = [0u64, 1, 12_345, u64::MAX - 1, u64::MAX];
    for out in [0, 1, u32::MAX] {
        for sub in ids {
            for reason in [DropReason::Replaced, DropReason::DeviceLost] {
                round_trip(TraceEvent::Dropped {
                    output: OutputId(out),
                    submission: SubmissionId(sub),
                    reason,
                });
            }
        }
    }
}

/// Gap: failed and timed-out readiness drop a held submission, but the core
/// has no readiness `DropReason`, so the trace line carries no hint that
/// readiness caused it. Documented by asserting what is written.
#[test]
fn readiness_drop_has_no_distinct_representation() {
    let line = round_trip(TraceEvent::Dropped {
        output: OutputId(1),
        submission: SubmissionId(5),
        reason: DropReason::Replaced,
    });
    assert!(line.contains("reason=replaced"), "{line}");
    assert!(!line.contains("ready") && !line.contains("fence") && !line.contains("timeout"));
}

/// Gap: pending, signalled, failed and timed-out readiness leave no trace
/// events of their own. Failed and timed-out are not distinguishable in the
/// trace; only the resulting refusal is visible, and it is the same
/// `present.buffer_not_ready` line for all of them.
#[test]
fn readiness_states_share_one_refusal_line() {
    let line = format(&TraceEvent::Commit {
        output: OutputId(0),
        result: Err(Error::Present(PresentError::BufferNotReady(BufferId(3)))),
    });
    assert!(line.contains("present.buffer_not_ready buf=3"), "{line}");
    assert!(
        !line.contains("failed") && !line.contains("timed_out"),
        "{line}"
    );
}
