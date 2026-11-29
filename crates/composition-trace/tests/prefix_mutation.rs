//! Deterministic mutation sweep over one valid line per event type.
//!
//! * every byte prefix: the parser returns `Ok` or `Err` and never panics,
//!   and an `Ok(Some(_))` result formats back to exactly that prefix;
//! * every single-byte replacement from a small fixed set: the parser
//!   returns `Ok` or `Err` and never panics.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlaneId, Rect, SubmissionId,
    TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, Header, Record, Source, Stamp,
};

const ASSIGNMENTS: [Assignment; 2] = [
    Assignment {
        layer: 0,
        plane: PlaneId(31),
        plane_index: 0,
        zpos: 0,
        source: Rect::new(0, 0, 1920, 1200),
        destination: Rect::new(0, 0, 1920, 1200),
    },
    Assignment {
        layer: 1,
        plane: PlaneId(35),
        plane_index: 2,
        zpos: -3,
        source: Rect::new(-4, 7, 256, 256),
        destination: Rect::new(10, 20, 256, 256),
    },
];

fn stamp(seq: u64) -> Stamp {
    Stamp {
        seq,
        t: 1_000_000_000 + seq,
        at: 1_000,
        tev: None,
        dur: None,
    }
}

/// One valid line (without its newline) per event type, plus the header.
fn lines() -> Vec<(&'static str, String)> {
    let out = OutputId(1);
    let sub = SubmissionId(42);
    let cases: Vec<(&'static str, Stamp, TraceEvent<'_>)> = vec![
        (
            "check",
            stamp(1),
            TraceEvent::Check {
                output: out,
                assignments: &ASSIGNMENTS,
                result: Err(BackendError::UnknownBuffer(BufferId(77))),
            },
        ),
        (
            "validate",
            Stamp {
                dur: Some(80_000),
                ..stamp(2)
            },
            TraceEvent::Validate {
                output: out,
                layers: 2,
                result: Ok(&ASSIGNMENTS),
            },
        ),
        (
            "validate stale_plan",
            stamp(2),
            TraceEvent::Validate {
                output: out,
                layers: 3,
                result: Err(Error::StalePlan),
            },
        ),
        (
            "commit",
            Stamp {
                dur: Some(1234),
                ..stamp(3)
            },
            TraceEvent::Commit {
                output: out,
                result: Ok(sub),
            },
        ),
        (
            "latched",
            Stamp {
                tev: Some(1_016_667_000),
                ..stamp(4)
            },
            TraceEvent::Latched {
                output: out,
                submission: sub,
            },
        ),
        (
            "released",
            stamp(5),
            TraceEvent::Released {
                buffer: BufferId(7),
                submission: Some(sub),
            },
        ),
        (
            "dropped",
            stamp(6),
            TraceEvent::Dropped {
                output: out,
                submission: sub,
                reason: DropReason::DeviceLost,
            },
        ),
        (
            "latch_timeout",
            stamp(7),
            TraceEvent::LatchTimeout {
                output: out,
                submission: sub,
            },
        ),
        ("device_lost", stamp(8), TraceEvent::DeviceLost),
        ("caps_changed", stamp(9), TraceEvent::CapabilitiesChanged),
    ];
    let mut lines: Vec<(&'static str, String)> = cases
        .into_iter()
        .map(|(name, stamp, event)| {
            let mut s = String::new();
            write_event(&mut s, &stamp, &event).unwrap();
            assert_eq!(s.pop(), Some('\n'));
            (name, s)
        })
        .collect();
    let header = Header {
        src: Source::Linux,
        clock: Clock::MonotonicNs,
        freq_hz: 1_000_000_000,
        t0: 5,
        at_unit: "ns",
        build: "b1",
        board: "board x",
    };
    let mut h = String::new();
    write_header(&mut h, 0, &header).unwrap();
    assert_eq!(h.pop(), Some('\n'));
    lines.push(("hdr", h));
    lines
}

fn format_back(rec: &Record<'_>) -> String {
    let mut s = String::new();
    match rec {
        Record::Header { seq, header } => write_header(&mut s, *seq, header).unwrap(),
        Record::Event { stamp, event } => {
            write_event(&mut s, stamp, &event.as_trace_event()).unwrap();
        }
    }
    assert_eq!(s.pop(), Some('\n'));
    s
}

#[test]
fn every_prefix_never_panics_and_ok_formats_back() {
    for (name, line) in lines() {
        assert!(parse_line(&line).unwrap().is_some(), "{name}");
        for cut in 0..=line.len() {
            let prefix = &line[..cut];
            if let Ok(Some(rec)) = parse_line(prefix) {
                assert_eq!(format_back(&rec), prefix, "{name}: cut {cut}");
            }
        }
    }
}

#[test]
fn every_single_byte_replacement_never_panics() {
    let mut replacements: Vec<String> = [" ", "=", "\0", "7", "z"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    replacements.push(String::from_utf8_lossy(&[0xFF]).into_owned());
    for (_name, line) in lines() {
        for (at, ch) in line.char_indices() {
            for rep in &replacements {
                let mut bad = String::with_capacity(line.len() + 3);
                bad.push_str(&line[..at]);
                bad.push_str(rep);
                bad.push_str(&line[at + ch.len_utf8()..]);
                // Ok or Err, never a panic.
                let _ = parse_line(&bad);
            }
        }
    }
}
