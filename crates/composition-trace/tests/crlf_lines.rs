//! Lines captured over a serial console often end in `\r\n`.
//!
//! The contract pinned here, which is also in the rustdoc of
//! [`composition_trace::parse_line`]:
//!
//! - a line ending in `\r\n` parses to the same record as the line ending in
//!   `\n`;
//! - a line ending in a lone `\r` (no `\n`) is rejected with
//!   [`ErrorKind::Syntax`] at the offset of the `\r`; callers that split on
//!   `\n` alone get `\r\n` handled, callers that split otherwise strip the `\r`
//!   first;
//! - a `\r` anywhere else in a trace line is always rejected, never skipped.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlaneId, Rect, SubmissionId,
    TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, ErrorKind, Header, Source, Stamp,
};

const ASSIGNMENT: [Assignment; 1] = [Assignment {
    layer: 0,
    plane: PlaneId(31),
    plane_index: 0,
    zpos: 0,
    source: Rect::new(0, 0, 64, 64),
    destination: Rect::new(0, 0, 64, 64),
}];

fn stamp() -> Stamp {
    Stamp {
        seq: 3,
        t: 1_000_000_003,
        at: 1_000,
        tev: None,
        dur: None,
    }
}

/// One formatted line (with its `\n`) for every event type, header included.
fn every_type() -> Vec<(&'static str, String)> {
    let out = OutputId(0);
    let sub = SubmissionId(42);
    let mut lines = Vec::new();
    let mut ev = |name: &'static str, stamp: Stamp, event: TraceEvent<'_>| {
        let mut s = String::new();
        write_event(&mut s, &stamp, &event).unwrap();
        lines.push((name, s));
    };
    ev(
        "check",
        stamp(),
        TraceEvent::Check {
            output: out,
            assignments: &ASSIGNMENT,
            result: Ok(()),
        },
    );
    ev(
        "validate",
        stamp(),
        TraceEvent::Validate {
            output: out,
            layers: 1,
            result: Ok(&ASSIGNMENT),
        },
    );
    ev(
        "commit",
        Stamp {
            dur: Some(80),
            ..stamp()
        },
        TraceEvent::Commit {
            output: out,
            result: Err(Error::Backend(BackendError::DeviceLost)),
        },
    );
    ev(
        "latched",
        Stamp {
            tev: Some(1_016),
            ..stamp()
        },
        TraceEvent::Latched {
            output: out,
            submission: sub,
        },
    );
    ev(
        "released",
        stamp(),
        TraceEvent::Released {
            buffer: BufferId(7),
            submission: None,
        },
    );
    ev(
        "dropped",
        stamp(),
        TraceEvent::Dropped {
            output: out,
            submission: sub,
            reason: DropReason::Replaced,
        },
    );
    ev(
        "latch_timeout",
        stamp(),
        TraceEvent::LatchTimeout {
            output: out,
            submission: sub,
        },
    );
    ev("device_lost", stamp(), TraceEvent::DeviceLost);
    ev("caps_changed", stamp(), TraceEvent::CapabilitiesChanged);

    let header = Header {
        src: Source::Linux,
        clock: Clock::MonotonicNs,
        freq_hz: 1_000_000_000,
        t0: 0,
        at_unit: "same",
        build: "abc (x=1)",
        board: "b",
    };
    let mut s = String::new();
    write_header(&mut s, 0, &header).unwrap();
    lines.push(("hdr", s));
    lines
}

#[test]
fn trailing_crlf_parses_to_the_same_record() {
    for (name, line) in every_type() {
        let lf = parse_line(&line).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(lf.is_some(), "{name}");
        let body = line.strip_suffix('\n').unwrap();
        let crlf = format!("{body}\r\n");
        assert_eq!(parse_line(&crlf).unwrap(), lf, "{name}: {crlf:?}");
    }
}

#[test]
fn trailing_lone_cr_is_a_syntax_error_at_the_cr() {
    for (name, line) in every_type() {
        let body = line.strip_suffix('\n').unwrap();
        for text in [format!("{body}\r"), format!("{body}\r\r\n")] {
            let e = parse_line(&text).expect_err(name);
            assert_eq!(e.kind, ErrorKind::Syntax, "{name}: {text:?}");
            assert_eq!(e.offset, body.len(), "{name}: {text:?}");
        }
        // A caller that strips the `\r` first gets the record back.
        let stripped = format!("{body}\r");
        let stripped = stripped.strip_suffix('\r').unwrap();
        assert_eq!(
            parse_line(stripped).unwrap(),
            parse_line(&line).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn cr_inside_a_line_is_always_rejected() {
    for (name, line) in every_type() {
        let body = line.strip_suffix('\n').unwrap();
        for i in 0..=body.len() {
            if !body.is_char_boundary(i) {
                continue;
            }
            let (a, b) = body.split_at(i);
            // At the very end, `\r` + `\n` is the CRLF case tested above.
            let at_end = b.is_empty();
            let mut texts = vec![format!("{a}\r{b}\r\n"), format!("{a}\r\n{b}x")];
            if !at_end {
                texts.push(format!("{a}\r{b}"));
                texts.push(format!("{a}\r{b}\n"));
            }
            for text in texts {
                // A `\r` in the first seven bytes breaks the prefix, so the
                // line is not a trace line at all (`Ok(None)`); everywhere
                // else it is an error. Either way it never parses to a record.
                match parse_line(&text) {
                    Err(_) => {}
                    Ok(None) => assert!(i < "CETRACE".len(), "{name}: {text:?}"),
                    Ok(Some(r)) => panic!("{name}: {text:?} parsed as {r:?}"),
                }
            }
        }
    }
}
