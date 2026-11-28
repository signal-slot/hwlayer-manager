//! Seeded random round trip: thousands of random `TraceEvent` values over
//! every variant and every `DropReason` are formatted, parsed back with the
//! strict parser and compared. A failure prints the seed and the iteration.
//!
//! The PRNG is a hand-written splitmix64, so the run is the same everywhere
//! and the test needs no dependency. `structure_reject.rs` and
//! `edge_values.rs` cover the malformed lines; here every formatted line
//! gets two documented mutations (two spaces in a row, a trailing space) and
//! an unknown upper-case event name, all of which must be refused.

use composition_core::{
    limits::MAX_LAYERS, Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlanError,
    PlaneId, PresentError, Rect, RejectReasons, SubmissionId, TraceEvent,
};
use composition_trace::{parse_line, write_event, ErrorKind, Record, Stamp};

const SEED: u64 = 0x5EED_CE7A_ACE0_0001;
const ITERATIONS: u64 = 6000;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn flag(&mut self) -> bool {
        self.next() & 1 == 1
    }
    /// A number that is often small and sometimes the full range.
    fn wide(&mut self) -> u64 {
        match self.below(3) {
            0 => self.below(16),
            1 => self.below(1 << 20),
            _ => self.next(),
        }
    }
    fn wide32(&mut self) -> u32 {
        self.wide() as u32
    }
    fn wide_i32(&mut self) -> i32 {
        self.wide() as u32 as i32
    }
}

const REASON_BITS: [RejectReasons; 11] = [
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

fn rect(r: &mut Rng) -> Rect {
    Rect::new(r.wide_i32(), r.wide_i32(), r.wide32(), r.wide32())
}

fn assignments(r: &mut Rng) -> Vec<Assignment> {
    let n = r.below(MAX_LAYERS as u64 + 1) as usize;
    (0..n)
        .map(|layer| Assignment {
            layer,
            plane: PlaneId(r.wide32()),
            plane_index: r.below(64) as usize,
            zpos: r.wide_i32(),
            source: rect(r),
            destination: rect(r),
        })
        .collect()
}

fn backend_error(r: &mut Rng) -> BackendError {
    match r.below(5) {
        0 => BackendError::Rejected,
        1 => BackendError::Busy,
        2 => BackendError::UnknownBuffer(BufferId(r.wide32())),
        3 => BackendError::DeviceLost,
        _ => BackendError::Platform(r.wide_i32()),
    }
}

fn engine_error(r: &mut Rng) -> Error {
    match r.below(5) {
        0 => Error::StalePlan,
        1 => Error::PlanMismatch,
        2 => Error::Backend(backend_error(r)),
        3 => Error::Plan(match r.below(10) {
            0 => PlanError::UnknownOutput(OutputId(r.wide32())),
            1 => PlanError::TooManyLayers {
                count: r.wide() as usize,
            },
            2 => PlanError::UnknownBuffer {
                layer: r.below(MAX_LAYERS as u64) as usize,
                buffer: BufferId(r.wide32()),
            },
            3 => PlanError::InvalidSource {
                layer: r.below(MAX_LAYERS as u64) as usize,
            },
            4 => PlanError::InvalidDestination {
                layer: r.below(MAX_LAYERS as u64) as usize,
            },
            5 => PlanError::CannotClip {
                layer: r.below(MAX_LAYERS as u64) as usize,
            },
            6 => {
                let mut reasons = RejectReasons::NONE;
                for bit in REASON_BITS {
                    if r.flag() {
                        reasons |= bit;
                    }
                }
                PlanError::NoPlane {
                    layer: r.below(MAX_LAYERS as u64) as usize,
                    reasons,
                }
            }
            7 => PlanError::BackendRejected {
                candidates: r.wide32(),
            },
            8 => PlanError::LimitExceeded,
            _ => PlanError::Aborted,
        }),
        _ => Error::Present(match r.below(11) {
            0 => PresentError::UnknownBuffer(BufferId(r.wide32())),
            1 => PresentError::DuplicateBuffer(BufferId(r.wide32())),
            2 => PresentError::BufferTableFull,
            3 => PresentError::BufferInUse(BufferId(r.wide32())),
            4 => PresentError::BufferNotReady(BufferId(r.wide32())),
            5 => PresentError::BufferNotWritable(BufferId(r.wide32())),
            6 => PresentError::Busy(OutputId(r.wide32())),
            7 => PresentError::TooManyOutputs,
            8 => PresentError::TooManyBuffers,
            9 => PresentError::EventQueueFull,
            _ => PresentError::UnexpectedLatch {
                output: OutputId(r.wide32()),
                submission: SubmissionId(r.wide()),
            },
        }),
    }
}

/// A random event; `assigns` is the storage its slices borrow from.
fn event<'a>(r: &mut Rng, kind: u64, assigns: &'a [Assignment]) -> TraceEvent<'a> {
    let output = OutputId(r.wide32());
    let submission = SubmissionId(r.wide());
    match kind {
        0 => TraceEvent::Check {
            output,
            assignments: assigns,
            result: if r.flag() {
                Ok(())
            } else {
                Err(backend_error(r))
            },
        },
        1 => TraceEvent::Validate {
            output,
            layers: r.below(MAX_LAYERS as u64 + 1) as usize,
            result: if r.flag() {
                Ok(assigns)
            } else {
                Err(engine_error(r))
            },
        },
        2 => TraceEvent::Commit {
            output,
            result: if r.flag() {
                Ok(submission)
            } else {
                Err(engine_error(r))
            },
        },
        3 => TraceEvent::Latched { output, submission },
        4 => TraceEvent::Released {
            buffer: BufferId(r.wide32()),
            submission: if r.flag() { Some(submission) } else { None },
        },
        5 => TraceEvent::Dropped {
            output,
            submission,
            reason: if r.flag() {
                DropReason::Replaced
            } else {
                DropReason::DeviceLost
            },
        },
        6 => TraceEvent::LatchTimeout { output, submission },
        7 => TraceEvent::DeviceLost,
        _ => TraceEvent::CapabilitiesChanged,
    }
}

fn stamp(r: &mut Rng, kind: u64) -> Stamp {
    Stamp {
        seq: r.wide(),
        t: r.wide(),
        at: r.wide(),
        tev: if kind == 3 && r.flag() {
            Some(r.wide())
        } else {
            None
        },
        dur: if (kind == 1 || kind == 2) && r.flag() {
            Some(r.wide())
        } else {
            None
        },
    }
}

#[test]
fn random_events_round_trip_and_mutations_are_rejected() {
    let mut rng = Rng(SEED);
    let mut per_kind = [0u32; 9];
    let mut drop_reasons = [0u32; 2];
    for iteration in 0..ITERATIONS {
        let ctx = format!("seed={SEED:#x} iteration={iteration}");
        // Every variant comes up in turn, so none is missed by bad luck.
        let kind = iteration % 9;
        per_kind[kind as usize] += 1;
        let assigns = assignments(&mut rng);
        let ev = event(&mut rng, kind, &assigns);
        if let TraceEvent::Dropped { reason, .. } = ev {
            drop_reasons[(reason == DropReason::DeviceLost) as usize] += 1;
        }
        let st = stamp(&mut rng, kind);

        let mut line = String::new();
        write_event(&mut line, &st, &ev).unwrap_or_else(|e| panic!("{ctx}: format: {e}"));
        assert!(line.ends_with('\n'), "{ctx}: {line:?}");

        let record = parse_line(&line)
            .unwrap_or_else(|e| panic!("{ctx}: {line:?}: {e}"))
            .unwrap_or_else(|| panic!("{ctx}: {line:?}: not a trace line"));
        let Record::Event {
            stamp: parsed_stamp,
            event: parsed,
        } = record
        else {
            panic!("{ctx}: {line:?} parsed as a header");
        };
        assert_eq!(parsed_stamp, st, "{ctx}: {line:?}");
        assert_eq!(parsed.as_trace_event(), ev, "{ctx}: {line:?}");

        // Documented mutations: refused with the documented kind.
        let body = line.strip_suffix('\n').unwrap();
        let double_space = body.replacen(' ', "  ", 1);
        let e = parse_line(&double_space)
            .expect_err(&format!("{ctx}: double space accepted: {double_space:?}"));
        assert_eq!(e.kind, ErrorKind::Syntax, "{ctx}: {double_space:?}");

        let trailing = format!("{body} \n");
        let e = parse_line(&trailing)
            .expect_err(&format!("{ctx}: trailing space accepted: {trailing:?}"));
        assert_eq!(e.kind, ErrorKind::TrailingGarbage, "{ctx}: {trailing:?}");

        let shouted = line.replacen("ev=", "ev=X", 1);
        let e = parse_line(&shouted)
            .expect_err(&format!("{ctx}: bad event name accepted: {shouted:?}"));
        assert_eq!(e.kind, ErrorKind::UnknownEvent, "{ctx}: {shouted:?}");
    }
    // The run covered everything it claims to.
    assert!(per_kind.iter().all(|&n| n > 0), "{per_kind:?}");
    assert!(drop_reasons.iter().all(|&n| n > 0), "{drop_reasons:?}");
}
