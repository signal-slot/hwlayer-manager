//! `LineTrace` over writers that fail partway: a writer that takes part of
//! a line and then errors, and a writer that fails exactly once on a
//! mid-stream event line and then works again.
//!
//! Only the public API is used. `seq` convention (from the `LineTrace`
//! docs): every line handed to the writer takes a `seq`, so a failed line
//! leaves one gap.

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

/// On its `fail_call`-th `write_str` call (1-based) it keeps the first
/// half of the text and returns an error; every other call succeeds in
/// full. With `keep_half == false` the failing call keeps nothing.
struct FailOnCall {
    calls: u32,
    fail_call: u32,
    keep_half: bool,
    text: String,
}

impl FailOnCall {
    fn new(fail_call: u32, keep_half: bool) -> Self {
        Self {
            calls: 0,
            fail_call,
            keep_half,
            text: String::new(),
        }
    }
}

impl Write for FailOnCall {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.calls += 1;
        if self.calls == self.fail_call {
            if self.keep_half {
                self.text.push_str(&s[..s.len() / 2]);
            }
            return Err(fmt::Error);
        }
        self.text.push_str(s);
        Ok(())
    }
}

/// `write_str` calls a header and `n` event lines take on a clean writer.
fn calls_for(n: u64) -> u32 {
    let mut sink = LineTrace::new(FailOnCall::new(0, false), || 5);
    sink.header(&HEADER).expect("header");
    for i in 0..n {
        latched(&mut sink, i);
    }
    sink.writer().calls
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

fn seq_of(line: &str) -> u64 {
    match parse_line(line).expect("strict parse").expect("a record") {
        Record::Event { stamp, .. } => stamp.seq,
        Record::Header { seq, .. } => seq,
    }
}

/// Runs header + `events` latched lines over a writer that fails on call
/// `fail_call` (keeping half of that call's text); returns the sink.
fn run(fail_call: u32, keep_half: bool, events: u64) -> LineTrace<FailOnCall, impl FnMut() -> u64> {
    let mut sink = LineTrace::new(FailOnCall::new(fail_call, keep_half), || 1);
    // The header may be the failing line for small `fail_call`.
    let _ = sink.header(&HEADER);
    for i in 0..events {
        latched(&mut sink, i);
    }
    sink
}

#[test]
fn partial_line_at_the_end_is_rejected_and_counted() {
    // The failing call is the second write_str of the first event line, so
    // the line is cut after "CETRACE v=1 ..." text well past the prefix.
    let fail_call = calls_for(0) + 2;
    let sink = run(fail_call, true, 1);
    assert_eq!(sink.failed(), 1, "the partial write is counted");
    assert_eq!(sink.seq(), 2, "the failed line still took its seq");

    let text = sink.into_inner().text;
    assert!(!text.ends_with('\n'), "the partial line has no line end");
    let mut lines = text.lines();
    assert_eq!(seq_of(lines.next().expect("header line")), 0);
    let partial = lines.next().expect("the partial line is in the output");
    assert!(lines.next().is_none());
    assert!(partial.starts_with("CETRACE"), "{partial:?}");
    assert!(
        parse_line(partial).is_err(),
        "partial line must not parse: {partial:?}"
    );
}

#[test]
fn partial_line_cut_inside_the_prefix_is_skipped_not_rejected() {
    // DIFFERS FROM THE DOCS: the LineTrace docs say the parser refuses a
    // partial line. A line cut before the full `CETRACE` prefix ("CET")
    // is not recognised as a trace line, so parse_line gives Ok(None)
    // (silently skipped) instead of an error.
    let sink = run(calls_for(0) + 1, true, 1);
    assert_eq!(sink.failed(), 1);
    let text = sink.into_inner().text;
    let partial = text.lines().nth(1).expect("partial line");
    assert!(!partial.starts_with("CETRACE"), "{partial:?}");
    assert_eq!(parse_line(partial).expect("not an error"), None);
}

#[test]
fn partial_line_swallows_the_next_good_line() {
    // OBSERVED, not in the docs: the partial line has no `\n`, so the next
    // good line is appended to it on the same text line. The merged line
    // never parses as a record, so a reader loses the good line too.
    let sink = run(calls_for(0) + 2, true, 3);
    assert_eq!(sink.failed(), 1);
    let text = sink.into_inner().text;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "header, partial+next glued, last");
    assert_eq!(seq_of(lines[0]), 0);
    assert!(lines[1].matches("CETRACE").count() == 2, "{:?}", lines[1]);
    assert!(
        !matches!(parse_line(lines[1]), Ok(Some(_))),
        "glued line must not parse: {:?}",
        lines[1]
    );
    assert_eq!(seq_of(lines[2]), 3);
}

#[test]
fn single_mid_stream_event_failure_leaves_one_gap_and_later_lines_parse() {
    // Fail the first write_str of the third event line, keeping nothing:
    // the whole line is absent and the writer works again afterwards.
    let fail_call = calls_for(2) + 1;
    let sink = run(fail_call, false, 6);
    assert_eq!(sink.failed(), 1);
    assert_eq!(sink.seq(), 7);

    let text = sink.into_inner().text;
    let seqs: Vec<u64> = text.lines().map(seq_of).collect();
    // Header 0, events 1 and 2, event 3 failed, events 4, 5, 6 follow.
    assert_eq!(seqs, [0, 1, 2, 4, 5, 6]);
    let gaps = seqs.windows(2).filter(|w| w[1] != w[0] + 1).count();
    assert_eq!(gaps, 1, "exactly one gap");
}
