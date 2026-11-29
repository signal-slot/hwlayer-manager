//! The any-order rule: after `v=` and `ev=` the fields of a line may come in
//! any order. For every event type, a permuted line parses to the same
//! `Record` as the formatter's canonical line, a duplicated field is refused
//! with `DuplicateKey`, and a missing required field is refused with
//! `MissingField`. Lines come from `write_event` and `write_header`.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlaneId, Rect, SubmissionId,
    TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, ErrorKind, Header, Source, Stamp,
};

/// Fields that may be absent.
const OPTIONAL: [&str; 2] = ["tev", "dur"];

fn key(field: &str) -> &str {
    field.split('=').next().unwrap()
}

fn canonical_events() -> Vec<(Stamp, TraceEvent<'static>)> {
    static ASSIGNMENTS: [Assignment; 2] = [
        Assignment {
            layer: 0,
            plane: PlaneId(31),
            plane_index: 0,
            zpos: 0,
            source: Rect::new(0, 0, 64, 64),
            destination: Rect::new(0, 0, 64, 64),
        },
        Assignment {
            layer: 1,
            plane: PlaneId(32),
            plane_index: 1,
            zpos: 1,
            source: Rect::new(0, 0, 32, 32),
            destination: Rect::new(8, 8, 32, 32),
        },
    ];
    let stamp = Stamp {
        seq: 4,
        t: 100,
        at: 200,
        tev: None,
        dur: None,
    };
    let with_dur = Stamp {
        dur: Some(55),
        ..stamp
    };
    let with_tev = Stamp {
        tev: Some(300),
        ..stamp
    };
    let output = OutputId(1);
    let sub = SubmissionId(5);
    let latched = TraceEvent::Latched {
        output,
        submission: sub,
    };
    vec![
        (
            stamp,
            TraceEvent::Check {
                output,
                assignments: &ASSIGNMENTS,
                result: Ok(()),
            },
        ),
        (
            stamp,
            TraceEvent::Check {
                output,
                assignments: &ASSIGNMENTS,
                result: Err(BackendError::Platform(22)),
            },
        ),
        (
            stamp,
            TraceEvent::Check {
                output,
                assignments: &ASSIGNMENTS,
                result: Err(BackendError::UnknownBuffer(BufferId(9))),
            },
        ),
        (
            with_dur,
            TraceEvent::Validate {
                output,
                layers: 2,
                result: Ok(&ASSIGNMENTS),
            },
        ),
        (
            stamp,
            TraceEvent::Validate {
                output,
                layers: 2,
                result: Err(Error::StalePlan),
            },
        ),
        (
            with_dur,
            TraceEvent::Commit {
                output,
                result: Ok(sub),
            },
        ),
        (
            stamp,
            TraceEvent::Commit {
                output,
                result: Err(Error::Backend(BackendError::Platform(16))),
            },
        ),
        (with_tev, latched),
        (stamp, latched),
        (
            stamp,
            TraceEvent::Released {
                buffer: BufferId(7),
                submission: Some(sub),
            },
        ),
        (
            stamp,
            TraceEvent::Released {
                buffer: BufferId(7),
                submission: None,
            },
        ),
        (
            stamp,
            TraceEvent::Dropped {
                output,
                submission: sub,
                reason: DropReason::Replaced,
            },
        ),
        (
            stamp,
            TraceEvent::LatchTimeout {
                output,
                submission: sub,
            },
        ),
        (stamp, TraceEvent::DeviceLost),
        (stamp, TraceEvent::CapabilitiesChanged),
    ]
}

fn canonical_lines() -> Vec<String> {
    let mut lines: Vec<String> = canonical_events()
        .iter()
        .map(|(stamp, event)| {
            let mut line = String::new();
            write_event(&mut line, stamp, event).unwrap();
            line
        })
        .collect();
    let mut hdr = String::new();
    write_header(
        &mut hdr,
        0,
        &Header {
            src: Source::Linux,
            clock: Clock::MonotonicNs,
            freq_hz: 1_000_000_000,
            t0: 12345,
            at_unit: "same",
            build: "abc123",
            board: "test-board",
        },
    )
    .unwrap();
    lines.push(hdr);
    lines
}

/// The leading `CETRACE v=1 ev=..` and the remaining fields. No value of the
/// lines above holds a space.
fn split(line: &str) -> (String, Vec<String>) {
    let body = line.trim_end_matches('\n');
    let mut it = body.split(' ');
    let head = [it.next(), it.next(), it.next()].map(Option::unwrap);
    assert!(head[1] == "v=1" && head[2].starts_with("ev="), "{line:?}");
    (head.join(" "), it.map(str::to_owned).collect())
}

fn join(head: &str, fields: &[String]) -> String {
    let mut s = head.to_owned();
    for f in fields {
        s.push(' ');
        s.push_str(f);
    }
    s.push('\n');
    s
}

#[test]
fn permuted_fields_parse_to_the_same_record() {
    for line in canonical_lines() {
        let want = parse_line(&line).unwrap().unwrap();
        let (head, fields) = split(&line);
        let n = fields.len();
        let mut orders: Vec<Vec<String>> = Vec::new();
        let mut reversed = fields.clone();
        reversed.reverse();
        orders.push(reversed);
        for k in 1..n {
            let mut rotated = fields.clone();
            rotated.rotate_left(k);
            orders.push(rotated);
        }
        for i in 0..n.saturating_sub(1) {
            let mut swapped = fields.clone();
            swapped.swap(i, i + 1);
            orders.push(swapped);
        }
        for order in orders {
            let permuted = join(&head, &order);
            let got = parse_line(&permuted)
                .unwrap_or_else(|e| panic!("{permuted:?}: {e}"))
                .unwrap();
            assert_eq!(got, want, "{permuted:?} vs {line:?}");
        }
    }
}

#[test]
fn duplicated_field_is_refused() {
    for line in canonical_lines() {
        let (head, fields) = split(&line);
        for (i, dup) in fields.iter().enumerate() {
            let mut at_end = fields.clone();
            at_end.push(dup.clone());
            let mut adjacent = fields.clone();
            adjacent.insert(i + 1, dup.clone());
            for list in [at_end, adjacent] {
                let bad = join(&head, &list);
                let err = parse_line(&bad).expect_err(&bad);
                assert!(
                    matches!(err.kind, ErrorKind::DuplicateKey(k) if k == key(dup)),
                    "{bad:?}: {err}"
                );
            }
        }
    }
}

#[test]
fn missing_required_field_is_refused() {
    for line in canonical_lines() {
        let (head, fields) = split(&line);
        for (i, gone) in fields.iter().enumerate() {
            let mut rest = fields.clone();
            rest.remove(i);
            let cut = join(&head, &rest);
            if OPTIONAL.contains(&key(gone)) {
                parse_line(&cut)
                    .unwrap_or_else(|e| panic!("{cut:?}: {e}"))
                    .unwrap();
                continue;
            }
            let err = parse_line(&cut).expect_err(&cut);
            assert!(
                matches!(err.kind, ErrorKind::MissingField(k) if k == key(gone)),
                "{cut:?}: {err}"
            );
        }
        let no_v = line.trim_end_matches('\n').replacen(" v=1", "", 1);
        assert!(
            matches!(
                parse_line(&no_v).unwrap_err().kind,
                ErrorKind::MissingField(_)
            ),
            "{no_v:?}"
        );
    }
}
