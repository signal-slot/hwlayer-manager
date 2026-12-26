//! Trace lines inside a noisy board log.
//!
//! On a board the `drm-harness --trace` lines share stdout and stderr with
//! kernel messages, `resources` and `VERDICT` lines and shell output.
//! `docs/trace-format.md` section 3 gives consumers one rule: a line that
//! does not start with `CETRACE` followed by a space is ignored (the first
//! byte decides; a time stamp in front makes the line foreign), and a line
//! ending in `\r\n` is accepted. `scripts/trace-events.sh` applies the same
//! rule with `/^CETRACE( |$)/`. The crate has no separate selection
//! function: `parse_line` is the selector, returning `Ok(None)` for a
//! foreign line. This test uses `parse_line` that way and cross-checks it
//! against the prefix rule of the doc, so the two cannot drift apart.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlaneId, Rect, SubmissionId,
    TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, Event, Header, Record, Source, Stamp, PREFIX,
};

const HEADER: Header<'static> = Header {
    src: Source::Linux,
    clock: Clock::MonotonicNs,
    freq_hz: 1_000_000_000,
    t0: 5,
    at_unit: "same",
    build: "noisy",
    board: "test board",
};

const ASSIGN: [Assignment; 1] = [Assignment {
    layer: 0,
    plane: PlaneId(31),
    plane_index: 0,
    zpos: 0,
    source: Rect::new(0, 0, 640, 480),
    destination: Rect::new(0, 0, 640, 480),
}];

const OUT: OutputId = OutputId(0);
const SUB: SubmissionId = SubmissionId(4);

/// One entry per `TraceEvent` variant (`Dropped` with both reasons) and the
/// name `ev=` gives it.
fn events() -> Vec<(&'static str, TraceEvent<'static>)> {
    vec![
        (
            "check",
            TraceEvent::Check {
                output: OUT,
                assignments: &ASSIGN,
                result: Ok(()),
            },
        ),
        (
            "check",
            TraceEvent::Check {
                output: OUT,
                assignments: &ASSIGN,
                result: Err(BackendError::Rejected),
            },
        ),
        (
            "validate",
            TraceEvent::Validate {
                output: OUT,
                layers: 1,
                result: Ok(&ASSIGN),
            },
        ),
        (
            "commit",
            TraceEvent::Commit {
                output: OUT,
                result: Ok(SUB),
            },
        ),
        (
            "commit",
            TraceEvent::Commit {
                output: OUT,
                result: Err(Error::StalePlan),
            },
        ),
        (
            "latched",
            TraceEvent::Latched {
                output: OUT,
                submission: SUB,
            },
        ),
        (
            "released",
            TraceEvent::Released {
                buffer: BufferId(2),
                submission: Some(SUB),
            },
        ),
        (
            "released",
            TraceEvent::Released {
                buffer: BufferId(3),
                submission: None,
            },
        ),
        (
            "dropped",
            TraceEvent::Dropped {
                output: OUT,
                submission: SUB,
                reason: DropReason::Replaced,
            },
        ),
        (
            "dropped",
            TraceEvent::Dropped {
                output: OUT,
                submission: SUB,
                reason: DropReason::DeviceLost,
            },
        ),
        (
            "latch_timeout",
            TraceEvent::LatchTimeout {
                output: OUT,
                submission: SUB,
            },
        ),
        (
            "fill",
            TraceEvent::Fill {
                spare: BufferId(4),
                background: BufferId(5),
                result: Ok(4096),
                blend_time: Some(7),
            },
        ),
        ("device_lost", TraceEvent::DeviceLost),
        ("caps_changed", TraceEvent::CapabilitiesChanged),
    ]
}

/// The rule of `docs/trace-format.md` section 3: the first byte starts
/// `CETRACE`, which is followed by a space (or ends the line).
fn has_prefix(line: &str) -> bool {
    let body = line.trim_end_matches(['\n', '\r']);
    body == PREFIX
        || body
            .strip_prefix(PREFIX)
            .is_some_and(|rest| rest.starts_with(' '))
}

fn event_name(event: &Event) -> &'static str {
    match event {
        Event::Check { .. } => "check",
        Event::Validate { .. } => "validate",
        Event::Commit { .. } => "commit",
        Event::Compose { .. } => "compose",
        Event::Fill { .. } => "fill",
        Event::Latched { .. } => "latched",
        Event::Released { .. } => "released",
        Event::Dropped { .. } => "dropped",
        Event::LatchTimeout { .. } => "latch_timeout",
        Event::DeviceLost => "device_lost",
        Event::CapabilitiesChanged => "caps_changed",
    }
}

/// Lines that are not trace lines, several that look like one.
const NOISE: [&str; 17] = [
    "",
    "   ",
    "\r",
    "[    1.234567] vkms: loading out-of-tree module taints kernel.",
    "[drm] Initialized vc4 0.0.0 for gpu on minor 0",
    "+ ./drm-harness hold --trace",
    "resources: connector=HDMI-A-1 crtc=3 planes=4",
    "VERDICT PASS hold commits=12 latched=12",
    "VERDICT FAIL hold",
    "cetrace v=1 ev=commit seq=1 t=1 at=1 out=0 sub=1 result=ok",
    "CETRACEX v=1 ev=latched seq=1 t=1 at=1 out=0 sub=1",
    "XCETRACE v=1 ev=latched seq=1 t=1 at=1 out=0 sub=1",
    " CETRACE v=1 ev=device_lost seq=1 t=1 at=1",
    "[ 12.5] CETRACE v=1 ev=device_lost seq=1 t=1 at=1",
    "CETRACE: v=1 ev=device_lost seq=1 t=1 at=1",
    "CETRACE_V1 ev=caps_changed seq=1 t=1 at=1",
    "CTRACE v=1 ev=device_lost seq=1 t=1 at=1",
];

struct Log {
    text: String,
    /// Trace lines written: the header plus every event, `seq` in order.
    trace_lines: usize,
    /// How many trace lines carry `\r\n`.
    crlf_lines: usize,
}

/// Interleaves the trace lines with noise. Every third trace line ends in
/// `\r\n`; the log ends without a newline after a `VERDICT` line.
fn build_log() -> Log {
    let mut traces: Vec<String> = Vec::new();
    let mut header = String::new();
    write_header(&mut header, 0, &HEADER).unwrap();
    traces.push(header);
    for (i, (_, event)) in events().iter().enumerate() {
        let stamp = Stamp {
            seq: i as u64 + 1,
            t: 100 + i as u64,
            at: 16 * i as u64,
            tev: None,
            dur: None,
        };
        let mut line = String::new();
        write_event(&mut line, &stamp, event).unwrap();
        traces.push(line);
    }

    let mut text = String::new();
    let mut crlf_lines = 0;
    for (i, line) in traces.iter().enumerate() {
        // A burst of noise before each trace line, drawn round-robin.
        for k in 0..(i % 3 + 1) {
            text.push_str(NOISE[(i * 5 + k) % NOISE.len()]);
            text.push('\n');
        }
        if i % 3 == 2 {
            text.push_str(line.strip_suffix('\n').unwrap());
            text.push_str("\r\n");
            crlf_lines += 1;
        } else {
            text.push_str(line);
        }
    }
    // Every noise line appears at least once, with CRLF endings.
    for line in NOISE {
        text.push_str(line);
        text.push_str("\r\n");
    }
    text.push_str("VERDICT PASS noisy");
    Log {
        text,
        trace_lines: traces.len(),
        crlf_lines,
    }
}

#[test]
fn noisy_log_selects_exactly_the_trace_lines() {
    let log = build_log();
    assert!(log.crlf_lines > 0);
    assert!(log.text.contains("\r\n") && !log.text.ends_with('\n'));

    let mut selected = 0;
    let mut seqs = Vec::new();
    for line in log.text.split_inclusive('\n') {
        let parsed =
            parse_line(line).unwrap_or_else(|e| panic!("{line:?} is a trace line but: {e}"));
        // The selector agrees with the documented prefix rule.
        assert_eq!(parsed.is_some(), has_prefix(line), "{line:?}");
        if let Some(record) = parsed {
            selected += 1;
            seqs.push(match record {
                Record::Header { seq, .. } => seq,
                Record::Event { stamp, .. } => stamp.seq,
            });
        }
    }
    assert_eq!(selected, log.trace_lines);
    // Nothing was lost or reordered by the noise.
    assert_eq!(seqs, (0..log.trace_lines as u64).collect::<Vec<_>>());
}

#[test]
fn noisy_log_per_type_counts_match() {
    let log = build_log();
    let mut headers = 0;
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for line in log.text.split_inclusive('\n') {
        match parse_line(line).unwrap() {
            None => {}
            Some(Record::Header { header, .. }) => {
                assert_eq!(header, HEADER);
                headers += 1;
            }
            Some(Record::Event { event, .. }) => {
                let name = event_name(&event);
                match counts.iter_mut().find(|(n, _)| *n == name) {
                    Some((_, c)) => *c += 1,
                    None => counts.push((name, 1)),
                }
            }
        }
    }
    assert_eq!(headers, 1);

    let mut expected: Vec<(&str, usize)> = Vec::new();
    for (name, _) in events() {
        match expected.iter_mut().find(|(n, _)| *n == name) {
            Some((_, c)) => *c += 1,
            None => expected.push((name, 1)),
        }
    }
    // Every event type of the format is present, with the planted counts.
    assert_eq!(expected.len(), 10);
    counts.sort();
    expected.sort();
    assert_eq!(counts, expected);
    for (name, n) in [("check", 2), ("commit", 2), ("released", 2), ("dropped", 2)] {
        assert_eq!(counts.iter().find(|(k, _)| *k == name).unwrap().1, n);
    }
}

#[test]
fn noisy_log_events_parse_back_to_the_originals() {
    let log = build_log();
    let planted = events();
    let mut parsed = Vec::new();
    for line in log.text.split_inclusive('\n') {
        if let Some(Record::Event { event, .. }) = parse_line(line).unwrap() {
            parsed.push(event);
        }
    }
    assert_eq!(parsed.len(), planted.len());
    for (event, (name, original)) in parsed.iter().zip(&planted) {
        assert_eq!(event_name(event), *name);
        assert_eq!(event.as_trace_event(), *original);
    }
}

#[test]
fn noise_alone_selects_nothing() {
    for line in NOISE {
        for text in [format!("{line}\n"), format!("{line}\r\n"), line.to_string()] {
            assert_eq!(parse_line(&text), Ok(None), "{text:?}");
            assert!(!has_prefix(&text), "{text:?}");
        }
    }
}
