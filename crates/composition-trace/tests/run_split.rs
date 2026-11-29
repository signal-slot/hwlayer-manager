//! `runs` splits a board log into runs at each `hdr` record.

use composition_core::{OutputId, SubmissionId, TraceEvent};
use composition_trace::{
    runs, write_event, write_header, Clock, ErrorKind, Event, Header, Record, Run, RunError,
    Source, Stamp,
};

const HEADER: Header<'static> = Header {
    src: Source::Linux,
    clock: Clock::MonotonicNs,
    freq_hz: 1_000_000_000,
    t0: 0,
    at_unit: "same",
    build: "test",
    board: "fake",
};

/// A run of a header (if asked) and `n` commit lines, each followed by a
/// noise line.
fn run_text(n: u64, header: bool) -> String {
    let mut s = String::new();
    let mut seq = 0;
    if header {
        write_header(&mut s, seq, &HEADER).unwrap();
        seq += 1;
    }
    for i in 0..n {
        let stamp = Stamp {
            seq,
            ..Stamp::default()
        };
        let ev = TraceEvent::Commit {
            output: OutputId(0),
            result: Ok(SubmissionId(i)),
        };
        write_event(&mut s, &stamp, &ev).unwrap();
        s.push_str("[   1.0] noise\n");
        seq += 1;
    }
    s
}

fn collect(log: &str) -> Vec<Run<'_>> {
    runs(log).collect::<Result<_, _>>().unwrap()
}

fn is_commit(rec: &Record<'_>) -> bool {
    matches!(
        rec,
        Record::Event {
            event: Event::Commit { .. },
            ..
        }
    )
}

#[test]
fn several_runs_with_noise() {
    let log = format!(
        "boot noise\n{}between\n{}{}",
        run_text(2, true),
        run_text(0, true),
        run_text(1, true)
    );
    let got = collect(&log);
    assert_eq!(
        got.iter().map(|r| r.records.len()).collect::<Vec<_>>(),
        [3, 1, 2]
    );
    // Line numbers are 1-based log lines; the header is the first record.
    assert_eq!(got[0].first_line, 2);
    assert_eq!(got[0].records[1].0, 3);
    assert_eq!(got[0].records[2].0, 5);
    assert_eq!(got[1].first_line, 8);
    assert_eq!(got[2].first_line, 9);
    for r in &got {
        assert!(matches!(r.records[0].1, Record::Header { .. }));
        assert_eq!(r.first_line, r.records[0].0);
        assert!(r.records[1..].iter().all(|(_, rec)| is_commit(rec)));
    }
}

#[test]
fn no_trace_lines_no_runs() {
    assert_eq!(runs("").count(), 0);
    assert_eq!(runs("\n\nonly noise\n").count(), 0);
    // A time stamp in front makes it a foreign line (format doc, D1).
    assert_eq!(runs("  CETRACE v=1 ev=nope\n").count(), 0);
}

#[test]
fn log_without_header_is_one_run() {
    let log = format!("noise\n{}", run_text(2, false));
    let got = collect(&log);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].first_line, 2);
    assert_eq!(got[0].records.len(), 2);
}

#[test]
fn events_before_first_header_form_their_own_run() {
    let log = format!("{}{}", run_text(1, false), run_text(1, true));
    let got = collect(&log);
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].records.len(), 1);
    assert!(matches!(got[1].records[0].1, Record::Header { .. }));
    assert_eq!(got[1].first_line, 3);
}

#[test]
fn malformed_line_reports_its_line_number() {
    // Line 1 noise, 2 header, 3 commit, 4 noise, 5 commit (seq=2).
    let log = run_text(2, true).replace("seq=2", "seq=2 bogus_key=1");
    let log = format!("x\n{log}");
    let mut it = runs(&log);
    let err = it.next().unwrap().unwrap_err();
    assert_eq!(err.line, 5);
    assert_eq!(err.error.kind, ErrorKind::UnknownKey);
    assert!(err.to_string().starts_with("line 5: "));
    // The iteration ends after the error.
    assert!(it.next().is_none());
}

#[test]
fn error_in_a_later_run_still_yields_earlier_runs() {
    // Lines 1-6 are two runs of a header, a commit and a noise line each;
    // line 7 is a third header, 8 a bad line. The third run is dropped.
    let log = format!(
        "{}{}{}CETRACE v=1 ev=nope\n",
        run_text(1, true),
        run_text(1, true),
        run_text(0, true)
    );
    let items: Vec<Result<Run<'_>, RunError>> = runs(&log).collect();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0].as_ref().unwrap().records.len(), 2);
    assert_eq!(items[1].as_ref().unwrap().first_line, 4);
    assert_eq!(items[2].as_ref().unwrap_err().line, 8);
}

#[test]
fn crlf_line_endings() {
    let lf = format!("{}{}", run_text(2, true), run_text(1, true));
    let crlf = lf.replace('\n', "\r\n");
    let a = collect(&lf);
    let b = collect(&crlf);
    assert_eq!(a, b);
    assert_eq!(b.len(), 2);
}

#[test]
fn lone_cr_line_end_is_an_error() {
    let log = run_text(1, true).replace('\n', "\r");
    // No `\n` at all: one line, refused as a whole.
    let err = runs(&log).next().unwrap().unwrap_err();
    assert_eq!(err.line, 1);
}
