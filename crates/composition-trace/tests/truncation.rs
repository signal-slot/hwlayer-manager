//! A line cut short (a board log whose writer was killed) is never parsed as
//! the original line with a field silently dropped.
//!
//! For one valid line of every `TraceEvent` variant, every strict prefix is
//! parsed. A prefix must be one of:
//!
//! * an error;
//! * `Ok(None)` while it is too short to be a trace line at all (it does not
//!   start with `CETRACE `), as for any foreign line of a console log;
//! * `Ok(Some(_))` equal to *neither* the original, where the grammar of
//!   `docs/trace-format.md` allows it and the test names the case:
//!   - `OptionalFieldDropped`: the cut is at a field boundary and removes only
//!     the optional trailing `tev=` or `dur=` field (the parsed stamp then
//!     differs from the original: `None` instead of `Some`);
//!   - `LastNumberShortened`: the cut is inside the digits of the last field's
//!     value, which stays a valid, different number.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlanError, PlaneId,
    PresentError, Rect, RejectReasons, SubmissionId, TraceEvent,
};
use composition_trace::{parse_line, write_event, Record, Stamp};

fn stamp(seq: u64) -> Stamp {
    Stamp {
        seq,
        t: 1_000_000_000 + seq,
        at: 1_000,
        tev: None,
        dur: None,
    }
}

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

/// One valid line (without its newline) per case, named.
fn lines() -> Vec<(&'static str, String)> {
    let out = OutputId(1);
    let sub = SubmissionId(42);
    let cases: Vec<(&'static str, Stamp, TraceEvent<'_>)> = vec![
        (
            "check ok",
            stamp(1),
            TraceEvent::Check {
                output: out,
                assignments: &ASSIGNMENTS,
                result: Ok(()),
            },
        ),
        (
            "check empty",
            stamp(1),
            TraceEvent::Check {
                output: out,
                assignments: &[],
                result: Ok(()),
            },
        ),
        (
            "check platform",
            stamp(1),
            TraceEvent::Check {
                output: out,
                assignments: &ASSIGNMENTS[..1],
                result: Err(BackendError::Platform(-22)),
            },
        ),
        (
            "check unknown_buffer",
            stamp(1),
            TraceEvent::Check {
                output: out,
                assignments: &ASSIGNMENTS[..1],
                result: Err(BackendError::UnknownBuffer(BufferId(77))),
            },
        ),
        (
            "validate ok",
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
            "validate no_plane",
            Stamp {
                dur: Some(5),
                ..stamp(2)
            },
            TraceEvent::Validate {
                output: out,
                layers: 3,
                result: Err(Error::Plan(PlanError::NoPlane {
                    layer: 1,
                    reasons: RejectReasons::OUTPUT | RejectReasons::FORMAT | RejectReasons::IN_USE,
                })),
            },
        ),
        (
            "validate stale_plan no dur",
            stamp(2),
            TraceEvent::Validate {
                output: out,
                layers: 3,
                result: Err(Error::StalePlan),
            },
        ),
        (
            "commit ok",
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
            "commit unexpected_latch",
            Stamp {
                dur: Some(9),
                ..stamp(3)
            },
            TraceEvent::Commit {
                output: out,
                result: Err(Error::Present(PresentError::UnexpectedLatch {
                    output: out,
                    submission: sub,
                })),
            },
        ),
        (
            "commit backend.platform",
            stamp(3),
            TraceEvent::Commit {
                output: out,
                result: Err(Error::Backend(BackendError::Platform(-16))),
            },
        ),
        (
            "compose blend_dur",
            stamp(3),
            TraceEvent::Compose {
                output: out,
                submission: sub,
                destination: 2,
                blended: 0b1011,
                pixels: 123_456,
                blend_time: Some(789),
            },
        ),
        (
            "compose no blend_dur",
            stamp(3),
            TraceEvent::Compose {
                output: out,
                submission: sub,
                destination: 0,
                blended: 0,
                pixels: 0,
                blend_time: None,
            },
        ),
        (
            "fill ok blend_dur",
            stamp(3),
            TraceEvent::Fill {
                spare: BufferId(21),
                background: BufferId(20),
                result: Ok(2_304_000),
                blend_time: Some(41_000),
            },
        ),
        (
            "fill ok no blend_dur",
            stamp(3),
            TraceEvent::Fill {
                spare: BufferId(21),
                background: BufferId(20),
                result: Ok(2_304_000),
                blend_time: None,
            },
        ),
        (
            "fill refused",
            stamp(3),
            TraceEvent::Fill {
                spare: BufferId(21),
                background: BufferId(20),
                result: Err(Error::Present(PresentError::BufferInUse(BufferId(21)))),
                blend_time: None,
            },
        ),
        (
            "latched tev",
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
            "latched no tev",
            stamp(4),
            TraceEvent::Latched {
                output: out,
                submission: sub,
            },
        ),
        (
            "released some",
            stamp(5),
            TraceEvent::Released {
                buffer: BufferId(7),
                submission: Some(sub),
            },
        ),
        (
            "released none",
            stamp(5),
            TraceEvent::Released {
                buffer: BufferId(7),
                submission: None,
            },
        ),
        (
            "dropped replaced",
            stamp(6),
            TraceEvent::Dropped {
                output: out,
                submission: sub,
                reason: DropReason::Replaced,
            },
        ),
        (
            "dropped device_lost",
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
    cases
        .into_iter()
        .map(|(name, stamp, event)| {
            let mut s = String::new();
            write_event(&mut s, &stamp, &event).unwrap();
            assert_eq!(s.pop(), Some('\n'));
            (name, s)
        })
        .collect()
}

/// Every variant of `TraceEvent` has at least one line, so a new variant
/// fails to compile here until it is added to the list above.
#[test]
fn every_variant_is_in_the_sweep() {
    let mut seen = std::collections::BTreeSet::new();
    for (name, line) in lines() {
        let ev = line.split(' ').nth(2).unwrap().to_string();
        let _ = name;
        seen.insert(ev);
    }
    // A match without a wildcard: adding a TraceEvent variant breaks this.
    let all = |e: &TraceEvent<'_>| match e {
        TraceEvent::Check { .. } => "ev=check",
        TraceEvent::Validate { .. } => "ev=validate",
        TraceEvent::Commit { .. } => "ev=commit",
        TraceEvent::Compose { .. } => "ev=compose",
        TraceEvent::Fill { .. } => "ev=fill",
        TraceEvent::Latched { .. } => "ev=latched",
        TraceEvent::Released { .. } => "ev=released",
        TraceEvent::Dropped { .. } => "ev=dropped",
        TraceEvent::LatchTimeout { .. } => "ev=latch_timeout",
        TraceEvent::DeviceLost => "ev=device_lost",
        TraceEvent::CapabilitiesChanged => "ev=caps_changed",
    };
    let _ = all;
    let expected: std::collections::BTreeSet<String> = [
        "check",
        "validate",
        "commit",
        "compose",
        "fill",
        "latched",
        "released",
        "dropped",
        "latch_timeout",
        "device_lost",
        "caps_changed",
    ]
    .iter()
    .map(|n| format!("ev={n}"))
    .collect();
    assert_eq!(seen, expected);
}

#[derive(Debug)]
enum Allowed {
    /// Too short to be a trace line: `Ok(None)`.
    NotATraceLine,
    OptionalFieldDropped,
    LastNumberShortened,
}

fn classify(line: &str, cut: usize) -> Option<Allowed> {
    let prefix = &line[..cut];
    let rest = &line[cut..];
    if !prefix.starts_with("CETRACE ") && cut < "CETRACE ".len() {
        return Some(Allowed::NotATraceLine);
    }
    if rest.starts_with(" tev=") || rest.starts_with(" dur=") || rest.starts_with(" blend_dur=") {
        // Only the optional trailing field may go, nothing after it.
        let tail = &rest[1..];
        if !tail.contains(' ') {
            return Some(Allowed::OptionalFieldDropped);
        }
    }
    // The last field of the line, or of the line without its optional
    // trailing `tev=`/`dur=` (which a cut inside an earlier field also drops).
    let core = match line
        .rfind(" blend_dur=")
        .or_else(|| line.rfind(" dur="))
        .or_else(|| line.rfind(" tev="))
    {
        Some(at) => &line[..at],
        None => line,
    };
    for base in [line, core] {
        if cut > base.len() {
            continue;
        }
        if shortened_last_number(base, prefix) {
            return Some(Allowed::LastNumberShortened);
        }
    }
    None
}

/// `prefix` is `base` with only the end of its last value cut off.
fn shortened_last_number(base: &str, prefix: &str) -> bool {
    let (head, last) = base.rsplit_once(' ').unwrap();
    let Some((p_head, p_last)) = prefix.rsplit_once(' ') else {
        return false;
    };
    let (key, value) = last.split_once('=').unwrap();
    let Some((pkey, pvalue)) = p_last.split_once('=') else {
        return false;
    };
    let numeric = value.bytes().all(|b| b.is_ascii_digit() || b == b'-');
    let hex = key == "reasons" && pvalue.len() > 2;
    p_head == head
        && pkey == key
        && !pvalue.is_empty()
        && value.starts_with(pvalue)
        && value != pvalue
        && (numeric || hex)
}

#[test]
fn every_strict_prefix_is_rejected_or_named() {
    let mut named = 0;
    for (name, line) in lines() {
        let original = parse_line(&line)
            .unwrap_or_else(|e| panic!("{name}: {line:?}: {e}"))
            .unwrap();
        for cut in 0..line.len() {
            let prefix = &line[..cut];
            let allowed = classify(&line, cut);
            match parse_line(prefix) {
                Err(_) => {}
                Ok(None) => assert!(
                    matches!(allowed, Some(Allowed::NotATraceLine)),
                    "{name}: {prefix:?} is silently not a trace line"
                ),
                Ok(Some(rec)) => {
                    assert_ne!(
                        rec, original,
                        "{name}: {prefix:?} parsed to the original value"
                    );
                    assert!(
                        matches!(
                            allowed,
                            Some(Allowed::OptionalFieldDropped | Allowed::LastNumberShortened)
                        ),
                        "{name}: {prefix:?} parsed to an unexplained value {rec:?} ({allowed:?})"
                    );
                    named += 1;
                    // The different value really is a trace entry of the
                    // same kind, not a header.
                    assert!(matches!(rec, Record::Event { .. }), "{name}: {prefix:?}");
                }
            }
        }
    }
    // The sweep does reach the named cases (a vacuous pass is a failure).
    assert!(named > 0);
}

#[test]
fn dropping_dur_or_tev_changes_the_stamp() {
    for (name, line) in lines() {
        for key in [" dur=", " tev="] {
            let Some(at) = line.find(key) else { continue };
            let Record::Event { stamp: full, .. } = parse_line(&line).unwrap().unwrap() else {
                panic!("{name}");
            };
            let Record::Event { stamp: cut, .. } = parse_line(&line[..at]).unwrap().unwrap() else {
                panic!("{name}");
            };
            assert_ne!(full, cut, "{name}");
            assert!(cut.dur.is_none() && cut.tev.is_none(), "{name}");
        }
    }
}

#[test]
fn trailing_garbage_is_rejected() {
    for (name, line) in lines() {
        for tail in [" ", " junk", " x=", " dur=1x", "\u{0}", " \t"] {
            let bad = format!("{line}{tail}");
            assert!(parse_line(&bad).is_err(), "{name}: {bad:?}");
        }
        // Glued to the last value: it must not parse as the original.
        let glued = format!("{line}x");
        match parse_line(&glued) {
            Err(_) => {}
            Ok(rec) => assert_ne!(rec, parse_line(&line).unwrap(), "{name}: {glued:?}"),
        }
    }
}

#[test]
fn a_doubled_separator_is_rejected() {
    for (name, line) in lines() {
        let spaces: Vec<usize> = line.match_indices(' ').map(|(i, _)| i).collect();
        for at in spaces {
            let mut bad = line.clone();
            bad.insert(at, ' ');
            assert!(parse_line(&bad).is_err(), "{name}: {bad:?}");
        }
    }
}
