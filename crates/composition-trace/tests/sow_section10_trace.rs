//! SoW §10 bullet 4: structured traces of validate, commit, latched,
//! released, dropped frames and resource assignments.
//!
//! This is a host test only. It shows that each kind the SoW names can be
//! built through the public API, formatted as a `CETRACE` line and parsed
//! back. It says nothing about which events a board emits or when (open-issues
//! X-03).

use composition_core::{
    Assignment, BufferId, DropReason, Error, OutputId, PlaneId, Rect, SubmissionId, TraceEvent,
};
use composition_trace::{parse_line, write_event, Record, Stamp};

fn stamp() -> Stamp {
    Stamp {
        seq: 3,
        t: 1_000_300_000,
        at: 1_000_200_000,
        tev: None,
        dur: None,
    }
}

/// Formats, parses, asserts the parsed entry equals the original and
/// re-formats to the same line. Returns the line without its newline.
fn round_trip(stamp: Stamp, event: TraceEvent<'_>) -> String {
    let mut line = String::new();
    write_event(&mut line, &stamp, &event).unwrap();
    assert!(line.ends_with('\n'));
    let Some(Record::Event {
        stamp: parsed_stamp,
        event: parsed,
    }) = parse_line(&line).unwrap()
    else {
        panic!("{line:?} did not parse as an event");
    };
    assert_eq!(parsed_stamp, stamp);
    assert_eq!(parsed.as_trace_event(), event);
    let mut again = String::new();
    write_event(&mut again, &parsed_stamp, &parsed.as_trace_event()).unwrap();
    assert_eq!(again, line);
    line.trim_end().to_string()
}

const ASSIGNMENT: Assignment = Assignment {
    layer: 0,
    plane: PlaneId(31),
    plane_index: 0,
    zpos: 0,
    source: Rect::new(0, 0, 1920, 1200),
    destination: Rect::new(0, 0, 1920, 1200),
};

#[test]
fn sow10_trace_validate() {
    let assignments = [ASSIGNMENT];
    let line = round_trip(
        stamp(),
        TraceEvent::Validate {
            output: OutputId(0),
            layers: 1,
            result: Ok(&assignments),
        },
    );
    assert!(line.contains("ev=validate"), "{line}");
    assert!(line.contains("result=ok"), "{line}");
    // A refused validation is represented by the same event.
    let line = round_trip(
        stamp(),
        TraceEvent::Validate {
            output: OutputId(0),
            layers: 1,
            result: Err(Error::StalePlan),
        },
    );
    assert!(
        line.contains("ev=validate") && !line.contains("result=ok"),
        "{line}"
    );
}

#[test]
fn sow10_trace_commit() {
    let line = round_trip(
        Stamp {
            dur: Some(80_000),
            ..stamp()
        },
        TraceEvent::Commit {
            output: OutputId(0),
            result: Ok(SubmissionId(1)),
        },
    );
    assert!(line.contains("ev=commit"), "{line}");
    assert!(line.contains("result=ok sub=1"), "{line}");
    assert!(line.contains("dur=80000"), "{line}");
}

#[test]
fn sow10_trace_latched() {
    let line = round_trip(
        Stamp {
            tev: Some(1_016_667_000),
            ..stamp()
        },
        TraceEvent::Latched {
            output: OutputId(0),
            submission: SubmissionId(1),
        },
    );
    assert!(line.contains("ev=latched"), "{line}");
    assert!(
        line.contains("sub=1") && line.contains("tev=1016667000"),
        "{line}"
    );
}

#[test]
fn sow10_trace_released() {
    let line = round_trip(
        stamp(),
        TraceEvent::Released {
            buffer: BufferId(7),
            submission: Some(SubmissionId(1)),
        },
    );
    assert!(
        line.contains("ev=released") && line.contains("buf=7 sub=1"),
        "{line}"
    );
    // Device loss releases every buffer with no submission.
    let line = round_trip(
        stamp(),
        TraceEvent::Released {
            buffer: BufferId(7),
            submission: None,
        },
    );
    assert!(line.contains("sub=-"), "{line}");
}

#[test]
fn sow10_trace_dropped() {
    for (reason, text) in [
        (DropReason::Replaced, "reason=replaced"),
        (DropReason::DeviceLost, "reason=device_lost"),
    ] {
        let line = round_trip(
            stamp(),
            TraceEvent::Dropped {
                output: OutputId(0),
                submission: SubmissionId(2),
                reason,
            },
        );
        assert!(line.contains("ev=dropped") && line.contains(text), "{line}");
    }
}

#[test]
fn sow10_trace_resource_assignment() {
    // Current behaviour: there is no event of its own for a resource
    // assignment. The layer-to-plane assignment is carried by `validate`
    // (`result=ok n=.. assign=layer:plane:index:zpos:src:dst,..`) and by
    // `check`, one per candidate the planner tried. `commit`, `latched`,
    // `released` and `dropped` carry no assignment.
    let assignments = [ASSIGNMENT];
    let validate = round_trip(
        stamp(),
        TraceEvent::Validate {
            output: OutputId(0),
            layers: 1,
            result: Ok(&assignments),
        },
    );
    assert!(
        validate.contains("n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200"),
        "{validate}"
    );
    let check = round_trip(
        stamp(),
        TraceEvent::Check {
            output: OutputId(0),
            assignments: &assignments,
            result: Ok(()),
        },
    );
    assert!(
        check.contains("ev=check") && check.contains("assign=0:31:0:0:"),
        "{check}"
    );
    let commit = round_trip(
        stamp(),
        TraceEvent::Commit {
            output: OutputId(0),
            result: Ok(SubmissionId(1)),
        },
    );
    assert!(!commit.contains("assign="), "{commit}");
}
