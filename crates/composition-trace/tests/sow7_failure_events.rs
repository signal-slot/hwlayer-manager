//! SoW §7.4/§7.5: the trace events that report a failure or a loss survive
//! format then parse with their ids intact, and keep their order among
//! normal events.
//!
//! `TraceEvent` variants that carry a §7 failure or loss:
//! - `Dropped { reason: Replaced }`: a pending frame superseded before latch;
//! - `Dropped { reason: DeviceLost }`: a pending frame lost with the device;
//! - `LatchTimeout`: the latch / VSYNC did not arrive in time;
//! - `Commit { result: Err(..) }`: commit failure (busy, backend, device lost);
//! - `Validate { result: Err(..) }` and `Check { result: Err(..) }`: rejection
//!   and the unmet-constraint report (`NoPlane` with its reject reasons);
//! - `Released { submission: None }`: every buffer released by a device loss;
//! - `DeviceLost`: reset or loss of the display resources;
//! - `CapabilitiesChanged`: hotplug or modeset made earlier plans stale.
//!
//! Normal events used for ordering: `Commit` Ok, `Latched`, `Released`.
//!
//! Not traced at all: see the two `#[ignore = "gap: ..."]` tests.

use composition_core::{
    BackendError, BufferId, DropReason, Error, OutputId, PlanError, PresentError, RejectReasons,
    SubmissionId, TraceEvent,
};
use composition_trace::{parse_line, write_event, Event, Record, Stamp};

fn stamp(seq: u64) -> Stamp {
    Stamp {
        seq,
        t: 5_000_000_000 + seq,
        at: 16_000 * seq,
        tev: None,
        dur: None,
    }
}

fn line(seq: u64, event: &TraceEvent<'_>) -> String {
    let mut s = String::new();
    write_event(&mut s, &stamp(seq), event).unwrap();
    s
}

fn parse_back(line: &str) -> (Stamp, Event) {
    match parse_line(line).unwrap().unwrap() {
        Record::Event { stamp, event } => (stamp, event),
        _ => panic!("{line:?} parsed as a header"),
    }
}

fn check(seq: u64, event: TraceEvent<'_>) {
    let l = line(seq, &event);
    let (s, parsed) = parse_back(&l);
    assert_eq!(s, stamp(seq), "{l:?}");
    assert_eq!(parsed.as_trace_event(), event, "{l:?}");
    assert_eq!(line(seq, &parsed.as_trace_event()), l);
}

fn failure_events() -> Vec<TraceEvent<'static>> {
    let (o1, o2) = (OutputId(1), OutputId(7));
    let (s1, s2) = (SubmissionId(11), SubmissionId(u64::MAX - 1));
    vec![
        TraceEvent::Dropped {
            output: o1,
            submission: s1,
            reason: DropReason::Replaced,
        },
        TraceEvent::Dropped {
            output: o2,
            submission: s2,
            reason: DropReason::DeviceLost,
        },
        TraceEvent::LatchTimeout {
            output: o1,
            submission: s1,
        },
        TraceEvent::LatchTimeout {
            output: o2,
            submission: s2,
        },
        TraceEvent::Commit {
            output: o1,
            result: Err(Error::Present(PresentError::Busy(o1))),
        },
        TraceEvent::Commit {
            output: o2,
            result: Err(Error::Backend(BackendError::DeviceLost)),
        },
        TraceEvent::Commit {
            output: o2,
            result: Err(Error::Backend(BackendError::Platform(-16))),
        },
        TraceEvent::Commit {
            output: o1,
            result: Err(Error::Present(PresentError::BufferNotReady(BufferId(9)))),
        },
        TraceEvent::Validate {
            output: o1,
            layers: 4,
            result: Err(Error::Plan(PlanError::NoPlane {
                layer: 2,
                reasons: RejectReasons::FORMAT | RejectReasons::SCALING,
            })),
        },
        TraceEvent::Validate {
            output: o2,
            layers: 3,
            result: Err(Error::Plan(PlanError::BackendRejected { candidates: 8 })),
        },
        TraceEvent::Validate {
            output: o1,
            layers: 2,
            result: Err(Error::Plan(PlanError::UnknownBuffer {
                layer: 1,
                buffer: BufferId(77),
            })),
        },
        TraceEvent::Check {
            output: o1,
            assignments: &[],
            result: Err(BackendError::Rejected),
        },
        TraceEvent::Released {
            buffer: BufferId(5),
            submission: None,
        },
        TraceEvent::DeviceLost,
        TraceEvent::CapabilitiesChanged,
    ]
}

#[test]
fn every_failure_event_round_trips_with_ids_intact() {
    for (i, event) in failure_events().into_iter().enumerate() {
        check(i as u64 + 1, event);
    }
}

#[test]
fn failure_ids_are_preserved_in_the_parsed_event() {
    let event = TraceEvent::Dropped {
        output: OutputId(3),
        submission: SubmissionId(1234),
        reason: DropReason::Replaced,
    };
    let (_, parsed) = parse_back(&line(1, &event));
    match parsed.as_trace_event() {
        TraceEvent::Dropped {
            output,
            submission,
            reason,
        } => {
            assert_eq!(output, OutputId(3));
            assert_eq!(submission, SubmissionId(1234));
            assert_eq!(reason, DropReason::Replaced);
        }
        other => panic!("{other:?}"),
    }
    let event = TraceEvent::Released {
        buffer: BufferId(42),
        submission: None,
    };
    let (_, parsed) = parse_back(&line(2, &event));
    assert_eq!(parsed.as_trace_event(), event);
}

#[test]
fn mixed_sequence_keeps_its_order() {
    let o = OutputId(0);
    let (a, b, c) = (SubmissionId(1), SubmissionId(2), SubmissionId(3));
    let events = [
        TraceEvent::Commit {
            output: o,
            result: Ok(a),
        },
        TraceEvent::Latched {
            output: o,
            submission: a,
        },
        TraceEvent::Commit {
            output: o,
            result: Ok(b),
        },
        TraceEvent::LatchTimeout {
            output: o,
            submission: b,
        },
        TraceEvent::Commit {
            output: o,
            result: Err(Error::Present(PresentError::Busy(o))),
        },
        TraceEvent::Dropped {
            output: o,
            submission: b,
            reason: DropReason::Replaced,
        },
        TraceEvent::Released {
            buffer: BufferId(1),
            submission: Some(b),
        },
        TraceEvent::Commit {
            output: o,
            result: Ok(c),
        },
        TraceEvent::CapabilitiesChanged,
        TraceEvent::DeviceLost,
        TraceEvent::Dropped {
            output: o,
            submission: c,
            reason: DropReason::DeviceLost,
        },
        TraceEvent::Released {
            buffer: BufferId(2),
            submission: None,
        },
        TraceEvent::Latched {
            output: o,
            submission: a,
        },
    ];
    let text: String = events
        .iter()
        .enumerate()
        .map(|(i, e)| line(i as u64 + 1, e))
        .collect();
    let parsed: Vec<_> = text
        .lines()
        .map(|l| parse_back(&format!("{l}\n")))
        .collect();
    assert_eq!(parsed.len(), events.len());
    for (i, ((s, p), e)) in parsed.iter().zip(&events).enumerate() {
        assert_eq!(s.seq, i as u64 + 1, "order of stamps");
        assert_eq!(&p.as_trace_event(), e, "event {i}");
    }
}

#[test]
#[ignore = "gap: no trace event for a producer timeout / stale producer"]
fn gap_producer_timeout_has_no_trace_event() {
    // A buffer left in the Writing state is only visible as a later
    // `BufferNotReady` in a Validate/Commit error; nothing is traced when
    // it goes stale. Add a TraceEvent for it, then round-trip it here.
    unimplemented!("no TraceEvent represents a producer timeout");
}

#[test]
#[ignore = "gap: no trace event naming the output of a hotplug or reset"]
fn gap_per_output_hotplug_has_no_trace_event() {
    // CapabilitiesChanged and DeviceLost carry no OutputId, so a trace
    // cannot say which output was unplugged or reset.
    unimplemented!("no TraceEvent names the output of a hotplug or reset");
}
