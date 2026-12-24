//! SoW §6 (composition planning and validation): the planning decisions and
//! reject reasons a CETRACE v=1 line carries survive format, then parse.
//!
//! The planning side of the format, as found in `src/format.rs` and
//! `src/parse.rs`:
//!
//! * **plan accepted, layer-to-plane assignment**: `ev=validate` with
//!   `result=ok`, `layers=` and the `n=`/`assign=` list (layer, plane id,
//!   plane index, zpos, source rect, destination rect);
//! * **candidates the planner tried**: `ev=check` with the candidate's
//!   `assign=` list and the backend's answer;
//! * **reject reasons**: `ev=validate` with a `result=plan.*` code, among
//!   them `plan.no_plane layer=<i> reasons=0x<bits>` for the §6.6
//!   unmet-constraint report.
//!
//! **Gap, pinned below and not filled here:** the format has no event for
//! fallback or GPU composition. The core has none to trace either
//! (`crates/composition-core/src/planner.rs`: "There is no fallback
//! composition: a frame either maps completely onto hardware planes or is
//! rejected"). A rejected frame shows up only as a `validate` line with a
//! `plan.*` result; what the caller does next is not in the trace.
//!
//! Also as found: a `plan.no_plane` line names one layer, the one the search
//! stopped on. A frame where several layers fail is therefore a run of
//! lines (one per attempt), not one line with a per-layer list; the tests
//! below round-trip such runs line by line.
//!
//! Only public APIs are used.

#![forbid(unsafe_code)]

use composition_core::limits::MAX_LAYERS;
use composition_core::{
    Assignment, BackendError, BufferId, Error, OutputId, PlanError, PlaneId, Rect, RejectReasons,
    TraceEvent,
};
use composition_trace::{parse_line, write_event, ErrorKind, Record, Stamp};

/// Every reason the core defines, in bit order.
const REASONS: [RejectReasons; 11] = [
    RejectReasons::OUTPUT,
    RejectReasons::FORMAT,
    RejectReasons::SCALING,
    RejectReasons::SOURCE_SIZE,
    RejectReasons::ALPHA,
    RejectReasons::BLEND,
    RejectReasons::TRANSFORM,
    RejectReasons::FULL_OUTPUT,
    RejectReasons::Z_ORDER,
    RejectReasons::RESOURCE,
    RejectReasons::IN_USE,
];

fn all_reasons() -> RejectReasons {
    REASONS.iter().fold(RejectReasons::NONE, |acc, &r| acc | r)
}

fn format(stamp: &Stamp, event: &TraceEvent<'_>) -> String {
    let mut s = String::new();
    write_event(&mut s, stamp, event).unwrap_or_else(|_| panic!("format {event:?}"));
    s
}

/// Formats, parses back, checks equality of stamp and event, and that the
/// parsed entry formats to the same line.
fn round_trip(stamp: Stamp, event: TraceEvent<'_>) -> String {
    let line = format(&stamp, &event);
    let record = parse_line(&line)
        .unwrap_or_else(|e| panic!("{line:?}: {e}"))
        .unwrap_or_else(|| panic!("{line:?} parsed as nothing"));
    let Record::Event {
        stamp: parsed_stamp,
        event: parsed,
    } = record
    else {
        panic!("{line:?} parsed as a header");
    };
    assert_eq!(parsed_stamp, stamp, "{line:?}");
    assert_eq!(parsed.as_trace_event(), event, "{line:?}");
    assert_eq!(format(&parsed_stamp, &parsed.as_trace_event()), line);
    line
}

fn stamp(seq: u64) -> Stamp {
    Stamp {
        seq,
        t: 2_000_000 + seq,
        at: 1_000,
        tev: None,
        dur: None,
    }
}

/// `n` assignments with distinct, edge-heavy values: layer `i` on plane
/// `u32::MAX - i`, zpos alternating between the i32 extremes, and the rect
/// extremes on the last one.
fn assignments(n: usize) -> Vec<Assignment> {
    (0..n)
        .map(|i| {
            let last = i + 1 == n;
            Assignment {
                layer: i,
                plane: PlaneId(u32::MAX - i as u32),
                plane_index: if last { usize::MAX } else { i },
                zpos: match i % 3 {
                    0 => i32::MIN,
                    1 => i32::MAX,
                    _ => -(i as i32),
                },
                source: if last {
                    Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX)
                } else {
                    Rect::new(0, 0, 1920, 1080)
                },
                destination: if last {
                    Rect::new(i32::MAX, i32::MAX, 0, 0)
                } else {
                    Rect::new(i as i32 * 8, -(i as i32), 64, 64)
                },
            }
        })
        .collect()
}

// ------------------------------------------------------- plan accepted

#[test]
fn accepted_plan_every_layer_count_up_to_max() {
    for n in 0..=MAX_LAYERS {
        let a = assignments(n);
        let line = round_trip(
            stamp(n as u64),
            TraceEvent::Validate {
                output: OutputId(n as u32),
                layers: n,
                result: Ok(&a),
            },
        );
        assert!(line.contains(&format!(" n={n} ")), "{line:?}");
        assert!(line.contains(" result=ok"), "{line:?}");
    }
}

#[test]
fn accepted_plan_with_offscreen_layers_and_dur() {
    // A layer entirely off the output gets no plane, so `layers` may exceed
    // `n`; the line keeps both counts apart.
    let a = assignments(3);
    let mut s = stamp(7);
    s.dur = Some(u64::MAX);
    let line = round_trip(
        s,
        TraceEvent::Validate {
            output: OutputId(u32::MAX),
            layers: MAX_LAYERS,
            result: Ok(&a),
        },
    );
    assert!(
        line.contains(&format!(" layers={MAX_LAYERS} n=3 ")),
        "{line:?}"
    );
    assert!(line.ends_with(&format!(" dur={}\n", u64::MAX)), "{line:?}");
}

#[test]
fn accepted_plan_layers_count_is_not_bounded_by_the_format() {
    // `layers=` is a plain usize; a count beyond MAX_LAYERS still round-
    // trips (the core reports such frames as plan.too_many_layers).
    round_trip(
        stamp(1),
        TraceEvent::Validate {
            output: OutputId(0),
            layers: usize::MAX,
            result: Ok(&[]),
        },
    );
}

// ------------------------------------------- candidates (backend check)

#[test]
fn check_candidates_every_size_and_answer() {
    let answers = [
        Ok(()),
        Err(BackendError::Rejected),
        Err(BackendError::Busy),
        Err(BackendError::UnknownBuffer(BufferId(u32::MAX))),
        Err(BackendError::DeviceLost),
        Err(BackendError::Platform(i32::MIN)),
        Err(BackendError::Platform(i32::MAX)),
    ];
    let mut seq = 0;
    for n in 0..=MAX_LAYERS {
        let a = assignments(n);
        for &result in &answers {
            seq += 1;
            round_trip(
                stamp(seq),
                TraceEvent::Check {
                    output: OutputId(3),
                    assignments: &a,
                    result,
                },
            );
        }
    }
}

#[test]
fn check_refuses_dur_and_tev() {
    // Only validate and commit carry `dur`, only latched carries `tev`.
    let a = assignments(1);
    let event = TraceEvent::Check {
        output: OutputId(0),
        assignments: &a,
        result: Ok(()),
    };
    let mut s = stamp(0);
    s.dur = Some(1);
    assert!(write_event(&mut String::new(), &s, &event).is_err());
    let mut s = stamp(0);
    s.tev = Some(1);
    assert!(write_event(&mut String::new(), &s, &event).is_err());
}

// ------------------------------------------------------ reject reasons

fn no_plane(seq: u64, layer: usize, reasons: RejectReasons) -> String {
    round_trip(
        stamp(seq),
        TraceEvent::Validate {
            output: OutputId(0),
            layers: MAX_LAYERS,
            result: Err(Error::Plan(PlanError::NoPlane { layer, reasons })),
        },
    )
}

#[test]
fn no_plane_each_single_reason() {
    for (i, &r) in REASONS.iter().enumerate() {
        let line = no_plane(i as u64, i, r);
        assert!(
            line.contains(&format!(" reasons={:#x}", 1u32 << i)),
            "{line:?}"
        );
    }
}

#[test]
fn no_plane_every_reason_bit_set_and_none() {
    let all = all_reasons();
    assert_eq!(all.bits(), 0x7ff);
    let line = no_plane(1, MAX_LAYERS - 1, all);
    assert!(line.contains(" reasons=0x7ff"), "{line:?}");
    // The empty set is written 0x0 and parses back as NONE.
    let line = no_plane(2, 0, RejectReasons::NONE);
    assert!(line.contains(" reasons=0x0"), "{line:?}");
    // Layer index edge values.
    no_plane(3, usize::MAX, all);
}

#[test]
fn no_plane_every_subset_of_reasons() {
    // 2^11 subsets: small and bounded.
    for bits in 0u32..(1 << REASONS.len()) {
        let reasons = REASONS
            .iter()
            .enumerate()
            .filter(|(i, _)| bits & (1 << i) != 0)
            .fold(RejectReasons::NONE, |acc, (_, &r)| acc | r);
        assert_eq!(reasons.bits(), bits);
        no_plane(u64::from(bits), (bits as usize) % MAX_LAYERS, reasons);
    }
}

#[test]
fn reasons_bit_outside_the_core_set_is_refused() {
    let line = no_plane(0, 0, all_reasons());
    let bad = line.replace("reasons=0x7ff", "reasons=0xfff");
    let e = parse_line(&bad).unwrap_err();
    assert_eq!(e.kind, ErrorKind::BadValue("reasons"), "{bad:?}");
}

#[test]
fn multi_layer_reject_run() {
    // A frame of MAX_LAYERS layers: every candidate rejected by the backend,
    // then a no_plane report per layer with a different reason set each,
    // ending in backend_rejected. Every line round-trips in order.
    let a = assignments(MAX_LAYERS);
    let mut lines = Vec::new();
    let mut seq = 0;
    for k in 1..=MAX_LAYERS {
        seq += 1;
        lines.push(round_trip(
            stamp(seq),
            TraceEvent::Check {
                output: OutputId(1),
                assignments: &a[..k],
                result: Err(BackendError::Rejected),
            },
        ));
    }
    for layer in 0..MAX_LAYERS {
        seq += 1;
        let reasons = REASONS
            .iter()
            .enumerate()
            .filter(|(i, _)| (layer + i) % 3 == 0)
            .fold(RejectReasons::NONE, |acc, (_, &r)| acc | r);
        lines.push(no_plane(seq, layer, reasons));
    }
    seq += 1;
    lines.push(round_trip(
        stamp(seq),
        TraceEvent::Validate {
            output: OutputId(1),
            layers: MAX_LAYERS,
            result: Err(Error::Plan(PlanError::BackendRejected {
                candidates: MAX_LAYERS as u32,
            })),
        },
    ));
    // The whole run, joined, parses back line by line with seq intact.
    let joined: String = lines.concat();
    for (i, line) in joined.lines().enumerate() {
        match parse_line(line).unwrap().unwrap() {
            Record::Event { stamp, .. } => assert_eq!(stamp.seq, i as u64 + 1),
            Record::Header { .. } => panic!("header in run"),
        }
    }
}

#[test]
fn every_plan_error_code() {
    let errors = [
        PlanError::UnknownOutput(OutputId(u32::MAX)),
        PlanError::TooManyLayers {
            count: MAX_LAYERS + 1,
        },
        PlanError::TooManyLayers { count: usize::MAX },
        PlanError::UnknownBuffer {
            layer: MAX_LAYERS - 1,
            buffer: BufferId(u32::MAX),
        },
        PlanError::InvalidSource { layer: 0 },
        PlanError::InvalidDestination {
            layer: MAX_LAYERS - 1,
        },
        PlanError::CannotClip { layer: usize::MAX },
        PlanError::NoPlane {
            layer: MAX_LAYERS - 1,
            reasons: all_reasons(),
        },
        PlanError::BackendRejected { candidates: 0 },
        PlanError::BackendRejected {
            candidates: u32::MAX,
        },
        PlanError::LimitExceeded,
        PlanError::Aborted,
    ];
    for (i, &e) in errors.iter().enumerate() {
        let mut s = stamp(i as u64);
        s.dur = Some(i as u64);
        let line = round_trip(
            s,
            TraceEvent::Validate {
                output: OutputId(2),
                layers: MAX_LAYERS,
                result: Err(Error::Plan(e)),
            },
        );
        assert!(line.contains(" result=plan."), "{line:?}");
    }
}

// ----------------------------------------------------------- boundaries

#[test]
fn more_than_max_layers_assignments_format_but_do_not_parse() {
    // As found: the formatter writes any slice, the parser holds at most
    // MAX_LAYERS. The core never produces more, so this is a parser bound.
    let a = assignments(MAX_LAYERS + 1);
    let line = format(
        &stamp(0),
        &TraceEvent::Validate {
            output: OutputId(0),
            layers: MAX_LAYERS + 1,
            result: Ok(&a),
        },
    );
    let e = parse_line(&line).unwrap_err();
    assert_eq!(e.kind, ErrorKind::TooManyAssignments, "{line:?}");
}

#[test]
fn no_fallback_or_composition_event_in_the_format() {
    // Pins the gap stated in the module doc: no event name for fallback or
    // GPU composition is known to the parser. `compose` is the pre-composition
    // event (docs/precomposition-design.md section 7) and is no longer one of
    // them; see `compose_line.rs`.
    for name in [
        "fallback",
        "composition",
        "gpu",
        "plan",
        "assign",
        "reject",
    ] {
        let line = format!("CETRACE v=1 ev={name} seq=1 t=2 at=3");
        let e = parse_line(&line).unwrap_err();
        assert_eq!(e.kind, ErrorKind::UnknownEvent, "{line:?}");
    }
}
