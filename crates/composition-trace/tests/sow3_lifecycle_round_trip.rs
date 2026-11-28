//! SoW §3.1 bullets 4-5: a full frame lifecycle survives CETRACE
//! serialisation.
//!
//! Builds the trace entries of one lifecycle with the trace types directly
//! (no engine): validate, commit, latch, release, plus a rejected validate,
//! a refused commit, a latch timeout, a drop and a device loss. They are
//! written as one log (header first), parsed back line by line, and the
//! parsed records must equal the originals, in order, with the lifecycle
//! states (desired / submitted / latched / released) distinguishable by the
//! parsed variant.
//!
//! State mapping, read from `composition_core::TraceEvent`:
//! desired = `Validate` (the planned assignment), submitted = `Commit` with
//! `Ok(SubmissionId)`, latched = `Latched`, released = `Released`.
//!
//! Gap (read from source): the trace model has no entry for buffer
//! registration, `begin_write` or `finish_write`, so those lifecycle steps
//! cannot be represented; see the `#[ignore]` test. Closing it needs a new
//! `TraceEvent` variant, i.e. an owner decision about the format.
//!
//! Host-only: says nothing about hardware.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlanError, PlaneId, Rect,
    SubmissionId, TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, Event, Header, Record, Source, Stamp,
};

const OUT: OutputId = OutputId(0);
const SUB: SubmissionId = SubmissionId(1);
const SUB2: SubmissionId = SubmissionId(2);
const BUF: BufferId = BufferId(7);

const HEADER: Header<'static> = Header {
    src: Source::Linux,
    clock: Clock::MonotonicNs,
    freq_hz: 1_000_000_000,
    t0: 0,
    at_unit: "same",
    build: "test",
    board: "fake",
};

static ASSIGNMENTS: [Assignment; 1] = [Assignment {
    layer: 0,
    plane: PlaneId(31),
    plane_index: 0,
    zpos: 0,
    source: Rect::new(0, 0, 1280, 720),
    destination: Rect::new(0, 0, 1280, 720),
}];

fn lifecycle() -> Vec<TraceEvent<'static>> {
    vec![
        // 0: desired
        TraceEvent::Validate {
            output: OUT,
            layers: 1,
            result: Ok(&ASSIGNMENTS),
        },
        // 1: submitted
        TraceEvent::Commit {
            output: OUT,
            result: Ok(SUB),
        },
        // 2: latched
        TraceEvent::Latched {
            output: OUT,
            submission: SUB,
        },
        // 3: released
        TraceEvent::Released {
            buffer: BUF,
            submission: Some(SUB),
        },
        // 4, 5: a rejected validate and a refused commit
        TraceEvent::Validate {
            output: OUT,
            layers: 3,
            result: Err(Error::Plan(PlanError::TooManyLayers { count: 3 })),
        },
        TraceEvent::Commit {
            output: OUT,
            result: Err(Error::StalePlan),
        },
        // 6-8: a second submission that times out and is then dropped
        TraceEvent::Commit {
            output: OUT,
            result: Ok(SUB2),
        },
        TraceEvent::LatchTimeout {
            output: OUT,
            submission: SUB2,
        },
        TraceEvent::Dropped {
            output: OUT,
            submission: SUB2,
            reason: DropReason::Replaced,
        },
        // 9-12: device loss, buffers released at once, capabilities, refusal
        TraceEvent::DeviceLost,
        TraceEvent::Released {
            buffer: BUF,
            submission: None,
        },
        TraceEvent::CapabilitiesChanged,
        TraceEvent::Commit {
            output: OUT,
            result: Err(Error::Backend(BackendError::DeviceLost)),
        },
    ]
}

fn stamp(seq: u64) -> Stamp {
    Stamp {
        seq,
        t: 100 + seq,
        at: 10 * seq,
        tev: None,
        dur: None,
    }
}

fn write_log(events: &[TraceEvent<'_>]) -> String {
    let mut log = String::new();
    write_header(&mut log, 0, &HEADER).unwrap();
    for (i, e) in events.iter().enumerate() {
        write_event(&mut log, &stamp(i as u64 + 1), e).unwrap();
    }
    log
}

fn parse(line: &str) -> Record<'_> {
    parse_line(line).unwrap().unwrap()
}

#[test]
fn lifecycle_round_trips_in_order() {
    let events = lifecycle();
    let log = write_log(&events);
    let mut lines = log.split_inclusive('\n');
    assert!(matches!(
        parse(lines.next().unwrap()),
        Record::Header { seq: 0, header } if header == HEADER
    ));
    let mut n = 0;
    for (i, line) in lines.enumerate() {
        let Record::Event { stamp: s, event } = parse(line) else {
            panic!("{line:?} is not an event");
        };
        assert_eq!(s, stamp(i as u64 + 1), "{line:?}: order or stamp changed");
        assert_eq!(event.as_trace_event(), events[i], "{line:?}");
        n += 1;
    }
    assert_eq!(n, events.len());
}

#[test]
fn states_are_distinguishable_after_parsing() {
    let log = write_log(&lifecycle());
    let parsed: Vec<Event> = log
        .split_inclusive('\n')
        .skip(1)
        .map(|l| match parse(l) {
            Record::Event { event, .. } => event,
            Record::Header { .. } => panic!("second header"),
        })
        .collect();

    // desired: the planned assignment of a validate.
    assert!(matches!(&parsed[0], Event::Validate { result: Ok(a), .. } if a.len() == 1));
    // submitted: an accepted commit carries the submission id.
    assert!(matches!(parsed[1], Event::Commit { result: Ok(s), .. } if s == SUB));
    // latched.
    assert!(matches!(parsed[2], Event::Latched { submission, .. } if submission == SUB));
    // released, with and without a submission.
    assert!(matches!(
        parsed[3],
        Event::Released { buffer, submission: Some(s) } if buffer == BUF && s == SUB
    ));
    assert!(matches!(
        parsed[10],
        Event::Released {
            submission: None,
            ..
        }
    ));
    // Rejections stay errors, not mistaken for accepted ones.
    assert!(matches!(
        parsed[4],
        Event::Validate {
            result: Err(Error::Plan(PlanError::TooManyLayers { count: 3 })),
            ..
        }
    ));
    assert!(matches!(
        parsed[5],
        Event::Commit {
            result: Err(Error::StalePlan),
            ..
        }
    ));
    // timeout, drop, device loss, capability change.
    assert!(matches!(parsed[7], Event::LatchTimeout { submission, .. } if submission == SUB2));
    assert!(matches!(parsed[8], Event::Dropped { submission, .. } if submission == SUB2));
    assert!(matches!(parsed[9], Event::DeviceLost));
    assert!(matches!(parsed[11], Event::CapabilitiesChanged));
    assert!(matches!(
        parsed[12],
        Event::Commit {
            result: Err(Error::Backend(BackendError::DeviceLost)),
            ..
        }
    ));

    let count = |f: fn(&Event) -> bool| parsed.iter().filter(|e| f(e)).count();
    assert_eq!(count(|e| matches!(e, Event::Latched { .. })), 1);
    assert_eq!(count(|e| matches!(e, Event::Released { .. })), 2);
    assert_eq!(
        count(|e| matches!(e, Event::Commit { result: Ok(_), .. })),
        2
    );
}

#[test]
#[ignore = "gap: TraceEvent has no entry for register_buffer, begin_write or finish_write, so the register / write steps of the lifecycle cannot be traced or serialised; needs a new TraceEvent variant (owner decision on the CETRACE format)"]
fn register_and_write_steps_are_traced() {
    unreachable!("no TraceEvent variant exists for buffer registration or write begin/finish");
}
