//! A long mixed run: 10 000 events from a fixed-seed LCG, covering every
//! event type and both drop reasons, are written as one log (a `hdr` line,
//! then one line per event), parsed back with the strict parser and checked
//! three ways: each parsed event equals the original, `seq` is contiguous
//! and increasing, and the per-type counts after parsing equal the counts
//! generated.
//!
//! The LCG is written here, so the test has no dependency. It uses only the
//! public API.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlaneId, Rect, SubmissionId,
    TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, Header, Record, Source, Stamp,
};

const EVENTS: u64 = 10_000;
const SEED: u64 = 0x1234_5678_9ABC_DEF0;

struct Lcg(u64);

impl Lcg {
    /// Knuth's MMIX constants; the high bits are used, the low ones are weak.
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 16
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn flag(&mut self) -> bool {
        self.below(2) == 0
    }
}

/// Counts per event type; `dropped` by reason.
#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    check: u64,
    validate: u64,
    commit: u64,
    latched: u64,
    released: u64,
    dropped_replaced: u64,
    dropped_device_lost: u64,
    latch_timeout: u64,
    compose: u64,
    fill: u64,
    device_lost: u64,
    caps_changed: u64,
}

impl Counts {
    fn add(&mut self, ev: &TraceEvent<'_>) {
        match ev {
            TraceEvent::Check { .. } => self.check += 1,
            TraceEvent::Validate { .. } => self.validate += 1,
            TraceEvent::Commit { .. } => self.commit += 1,
            TraceEvent::Latched { .. } => self.latched += 1,
            TraceEvent::Released { .. } => self.released += 1,
            TraceEvent::Dropped {
                reason: DropReason::Replaced,
                ..
            } => self.dropped_replaced += 1,
            TraceEvent::Dropped {
                reason: DropReason::DeviceLost,
                ..
            } => self.dropped_device_lost += 1,
            TraceEvent::LatchTimeout { .. } => self.latch_timeout += 1,
            TraceEvent::Compose { .. } => self.compose += 1,
            TraceEvent::Fill { .. } => self.fill += 1,
            TraceEvent::DeviceLost => self.device_lost += 1,
            TraceEvent::CapabilitiesChanged => self.caps_changed += 1,
        }
    }
}

/// One generated event, owning what `TraceEvent` borrows.
struct Item {
    stamp: Stamp,
    kind: u64,
    ok: bool,
    output: OutputId,
    submission: SubmissionId,
    buffer: BufferId,
    assigns: Vec<Assignment>,
}

impl Item {
    fn event(&self) -> TraceEvent<'_> {
        let (output, submission) = (self.output, self.submission);
        match self.kind {
            0 => TraceEvent::Check {
                output,
                assignments: &self.assigns,
                result: if self.ok {
                    Ok(())
                } else {
                    Err(BackendError::Rejected)
                },
            },
            1 => TraceEvent::Validate {
                output,
                layers: self.assigns.len(),
                result: if self.ok {
                    Ok(&self.assigns)
                } else {
                    Err(Error::StalePlan)
                },
            },
            2 => TraceEvent::Commit {
                output,
                result: if self.ok {
                    Ok(submission)
                } else {
                    Err(Error::PlanMismatch)
                },
            },
            3 => TraceEvent::Latched { output, submission },
            4 => TraceEvent::Released {
                buffer: self.buffer,
                submission: self.ok.then_some(submission),
            },
            5 => TraceEvent::Dropped {
                output,
                submission,
                reason: DropReason::Replaced,
            },
            6 => TraceEvent::Dropped {
                output,
                submission,
                reason: DropReason::DeviceLost,
            },
            7 => TraceEvent::LatchTimeout { output, submission },
            8 => TraceEvent::DeviceLost,
            9 => TraceEvent::CapabilitiesChanged,
            _ => TraceEvent::Compose {
                output,
                submission,
                destination: self.buffer.0 as usize % 16,
                blended: (submission.0 & 0xffff) as u32,
                pixels: submission.0,
                blend_time: self.ok.then_some(submission.0 >> 3),
            },
        }
    }
}

fn rect(r: &mut Lcg) -> Rect {
    Rect::new(
        r.below(4000) as i32,
        r.below(4000) as i32,
        1 + r.below(4000) as u32,
        1 + r.below(4000) as u32,
    )
}

fn item(r: &mut Lcg, i: u64, at: &mut u64) -> Item {
    // The first eleven events cover every kind whatever the seed; the rest are
    // drawn.
    let kind = if i < 11 { i } else { r.below(11) };
    let assigns: Vec<Assignment> = (0..r.below(5) as usize)
        .map(|layer| Assignment {
            layer,
            plane: PlaneId(r.below(8) as u32),
            plane_index: r.below(8) as usize,
            zpos: r.below(8) as i32,
            source: rect(r),
            destination: rect(r),
        })
        .collect();
    *at += r.below(1000);
    let stamp = Stamp {
        seq: i + 1,
        t: r.below(1 << 20),
        at: *at,
        tev: (kind == 3 && r.flag()).then_some(*at),
        dur: ((kind == 1 || kind == 2) && r.flag()).then(|| r.below(5000)),
    };
    Item {
        stamp,
        kind,
        ok: r.flag(),
        output: OutputId(r.below(3) as u32),
        submission: SubmissionId(r.below(1 << 40)),
        buffer: BufferId(r.below(32) as u32),
        assigns,
    }
}

#[test]
fn long_mixed_run_round_trips_with_consistent_seq_and_counts() {
    let header = Header {
        src: Source::Linux,
        clock: Clock::MonotonicNs,
        freq_hz: 1_000_000_000,
        t0: 0,
        at_unit: "same",
        build: "test",
        board: "fake",
    };
    let mut rng = Lcg(SEED);
    let mut at = 0;
    let mut generated = Counts::default();
    let mut items = Vec::new();
    let mut log = String::new();
    write_header(&mut log, 0, &header).unwrap();
    for i in 0..EVENTS {
        let it = item(&mut rng, i, &mut at);
        generated.add(&it.event());
        write_event(&mut log, &it.stamp, &it.event()).unwrap();
        items.push(it);
    }

    let mut lines = log.lines();
    match parse_line(lines.next().unwrap()).unwrap().unwrap() {
        Record::Header { seq, header: h } => {
            assert_eq!(seq, 0);
            assert_eq!(h, header);
        }
        other => panic!("first line is not the header: {other:?}"),
    }

    let mut parsed = Counts::default();
    let mut prev_seq = 0;
    let mut n = 0;
    for (line, it) in lines.zip(&items) {
        let Some(Record::Event { stamp, event }) =
            parse_line(line).unwrap_or_else(|e| panic!("{line:?}: {e}"))
        else {
            panic!("not an event: {line:?}");
        };
        assert_eq!(stamp, it.stamp, "{line:?}");
        assert_eq!(event.as_trace_event(), it.event(), "{line:?}");
        assert_eq!(stamp.seq, prev_seq + 1, "seq not contiguous at {line:?}");
        prev_seq = stamp.seq;
        parsed.add(&event.as_trace_event());
        n += 1;
    }

    assert_eq!(n, EVENTS, "one line per event");
    assert_eq!(prev_seq, EVENTS);
    assert_eq!(parsed, generated);
    // Every type and both reasons occur, so the comparison is not vacuous.
    for (name, count) in [
        ("check", generated.check),
        ("validate", generated.validate),
        ("commit", generated.commit),
        ("latched", generated.latched),
        ("released", generated.released),
        ("dropped replaced", generated.dropped_replaced),
        ("dropped device_lost", generated.dropped_device_lost),
        ("latch_timeout", generated.latch_timeout),
        ("compose", generated.compose),
        ("device_lost", generated.device_lost),
        ("caps_changed", generated.caps_changed),
    ] {
        assert!(count > 0, "{name} never generated");
    }
}
