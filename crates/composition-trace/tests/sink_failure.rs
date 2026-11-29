//! `LineTrace` over writers that fail: no panic, the failure shows in
//! `failed()` and in the `Result` of `header()`, and lines written after a
//! failure still parse strictly.
//!
//! `seq` convention (from the `LineTrace` docs): every line handed to the
//! writer takes a `seq`, including a line the writer refused. A failed
//! write therefore leaves a GAP in the `seq` values that reach the output.

use core::fmt::{self, Write};

use composition_core::{OutputId, SubmissionId, Trace, TraceEvent};
use composition_trace::{parse_line, Clock, Header, LineTrace, Record, Source};

const HEADER: Header<'static> = Header {
    src: Source::Linux,
    clock: Clock::MonotonicNs,
    freq_hz: 1_000_000_000,
    t0: 0,
    at_unit: "same",
    build: "test",
    board: "fake",
};

/// Fails every `write_str`.
struct AlwaysFail;

impl Write for AlwaysFail {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

/// Fails the first `write_str` call only, then collects text.
struct FailOnce {
    calls: u32,
    text: String,
}

impl Write for FailOnce {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.calls += 1;
        if self.calls == 1 {
            return Err(fmt::Error);
        }
        self.text.push_str(s);
        Ok(())
    }
}

fn latched(sink: &mut impl Trace, i: u64) {
    sink.record(
        i,
        TraceEvent::Latched {
            output: OutputId(0),
            submission: SubmissionId(i),
        },
    );
}

#[test]
fn always_failing_writer_does_not_panic_and_is_counted() {
    let mut sink = LineTrace::new(AlwaysFail, || 0);
    assert!(sink.header(&HEADER).is_err());
    for i in 0..4 {
        latched(&mut sink, i);
    }
    // One header plus four events, every one counted.
    assert_eq!(sink.failed(), 5);
    assert_eq!(sink.seq(), 5);
}

/// Runs the sink over `FailOnce` (the header write is the one that fails)
/// and returns the failure count and the seq values of the lines that
/// reached the output, parsed strictly.
fn seqs_after_one_failure() -> (u64, Vec<u64>) {
    let mut sink = LineTrace::new(
        FailOnce {
            calls: 0,
            text: String::new(),
        },
        || 7,
    );
    assert!(sink.header(&HEADER).is_err());
    for i in 0..3 {
        latched(&mut sink, i);
    }
    let failed = sink.failed();
    let seqs = sink
        .into_inner()
        .text
        .lines()
        .map(
            |l| match parse_line(l).expect("strict parse").expect("a record") {
                Record::Event { stamp, .. } => stamp.seq,
                Record::Header { seq, .. } => seq,
            },
        )
        .collect();
    (failed, seqs)
}

#[test]
fn lines_after_a_single_failure_still_parse() {
    let (failed, seqs) = seqs_after_one_failure();
    assert_eq!(failed, 1);
    assert_eq!(seqs.len(), 3, "the three events after the failed header");
}

#[test]
fn seq_stays_strictly_increasing_with_a_gap_for_the_failed_line() {
    let (_, seqs) = seqs_after_one_failure();
    assert!(seqs.windows(2).all(|w| w[0] < w[1]));
    // The failed header took seq 0, so the output starts at 1: a gap.
    assert_eq!(seqs, [1, 2, 3]);
}
