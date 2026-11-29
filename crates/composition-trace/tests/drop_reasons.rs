//! Every `DropReason` appears in a `dropped` line that formats, parses back
//! to the same event, and an unknown reason token is rejected.

use composition_core::{DropReason, OutputId, SubmissionId, TraceEvent};
use composition_trace::{parse_line, write_event, ErrorKind, Record, Stamp};

/// The index of each `DropReason`. No wildcard arm: a new variant stops this
/// file from compiling until the list below covers it.
fn covered(reason: DropReason) -> usize {
    match reason {
        DropReason::Replaced => 0,
        DropReason::DeviceLost => 1,
    }
}
const REASONS: [(DropReason, &str); 2] = [
    (DropReason::Replaced, "replaced"),
    (DropReason::DeviceLost, "device_lost"),
];

const STAMP: Stamp = Stamp {
    seq: 7,
    t: 11,
    at: 13,
    tev: None,
    dur: None,
};

fn dropped(reason: DropReason) -> TraceEvent<'static> {
    TraceEvent::Dropped {
        output: OutputId(2),
        submission: SubmissionId(5),
        reason,
    }
}

#[test]
fn every_reason_round_trips() {
    for (i, (reason, token)) in REASONS.into_iter().enumerate() {
        assert_eq!(covered(reason), i);
        let event = dropped(reason);
        let mut line = String::new();
        write_event(&mut line, &STAMP, &event).unwrap();
        assert!(line.contains(&format!("reason={token}")), "{line:?}");
        let Some(Record::Event { stamp, event: got }) =
            parse_line(&line).unwrap_or_else(|e| panic!("{line:?}: {e}"))
        else {
            panic!("{line:?} did not parse as an event");
        };
        assert_eq!(stamp, STAMP, "{line:?}");
        assert_eq!(got.as_trace_event(), event, "{line:?}");
    }
}

#[test]
fn unknown_reason_is_rejected() {
    let mut line = String::new();
    write_event(&mut line, &STAMP, &dropped(DropReason::Replaced)).unwrap();
    for bad in ["Replaced", "lost", "", "replaced2", "device-lost", "0"] {
        let bad_line = line.replace("reason=replaced", &format!("reason={bad}"));
        let err = parse_line(&bad_line).expect_err(&bad_line);
        assert!(
            matches!(err.kind, ErrorKind::BadValue("reason") | ErrorKind::Syntax),
            "{bad_line:?}: {err}"
        );
    }
    let err = parse_line(&line.replace("reason=replaced", "reason=nonsense")).unwrap_err();
    assert_eq!(err.kind, ErrorKind::BadValue("reason"));
}
