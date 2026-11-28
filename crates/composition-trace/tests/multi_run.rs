//! A board log holds several runs back to back (rows A1-A6 of
//! `scripts/board-scenarios.sh`), mixed with other output. This test builds
//! such a log with the formatter and splits it with the strict parser.
//!
//! Run boundary: `docs/trace-format.md` says the `hdr` line is written once
//! per run, before the first event, and `seq` restarts at 0 with it. So a
//! `hdr` record starts a run. The format defines no row marker, so the log
//! also carries non-trace marker lines (`=== row Ax ===`, like the row
//! headers of `board-scenarios.sh`); a marker ends the current run too,
//! which lets a row without a `hdr` (a BLOCKED row) count as an empty run.
//! This test splits on the markers and counts the `hdr` records per run.
//!
//! The splitter below is test code: the crate has no multi-run API. Only
//! the public API is used.

use composition_core::{BufferId, DropReason, OutputId, SubmissionId, TraceEvent};
use composition_trace::{
    parse_line, write_event, write_header, Clock, ErrorKind, Event, Header, Record, Source, Stamp,
};

const OUT: OutputId = OutputId(0);

const HEADER: Header<'static> = Header {
    src: Source::Linux,
    clock: Clock::MonotonicNs,
    freq_hz: 1_000_000_000,
    t0: 0,
    at_unit: "same",
    build: "test",
    board: "fake",
};

/// Counts of one run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counts {
    hdr: usize,
    commit: usize,
    latched: usize,
    released: usize,
    dropped: usize,
}

/// One row of the log: its marker, and the counts the parser found.
#[derive(Debug, PartialEq, Eq)]
struct Run {
    name: String,
    counts: Counts,
    /// (1-based log line number, error kind) of each refused line.
    errors: Vec<(usize, ErrorKind)>,
}

/// Builds one run: marker, optional header, events, with noise between.
/// `n` commits, each latched; `rel` releases; `drop` drops.
fn run_text(name: &str, header: bool, n: u64, rel: u64, drop: u64) -> String {
    let mut s = format!("=== row {name} ===\nsome board output for {name}\n");
    let mut seq = 0;
    if header {
        write_header(&mut s, seq, &HEADER).unwrap();
        seq += 1;
    }
    let mut ev = |s: &mut String, e: TraceEvent<'_>| {
        let stamp = Stamp {
            seq,
            t: seq,
            at: seq,
            ..Stamp::default()
        };
        write_event(s, &stamp, &e).unwrap();
        s.push_str("[   12.345] kernel noise\n");
        seq += 1;
    };
    for i in 0..n {
        let sub = SubmissionId(i);
        ev(
            &mut s,
            TraceEvent::Commit {
                output: OUT,
                result: Ok(sub),
            },
        );
        ev(
            &mut s,
            TraceEvent::Latched {
                output: OUT,
                submission: sub,
            },
        );
    }
    for i in 0..rel {
        ev(
            &mut s,
            TraceEvent::Released {
                buffer: BufferId(i as u32),
                submission: Some(SubmissionId(i)),
            },
        );
    }
    for i in 0..drop {
        ev(
            &mut s,
            TraceEvent::Dropped {
                output: OUT,
                submission: SubmissionId(100 + i),
                reason: DropReason::Replaced,
            },
        );
    }
    s
}

/// Splits a log into runs and counts events per run. A refused line is
/// recorded with its 1-based line number and does not count.
fn split(log: &str) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (i, line) in log.lines().enumerate() {
        let no = i + 1;
        if let Some(name) = line
            .strip_prefix("=== row ")
            .and_then(|r| r.strip_suffix(" ==="))
        {
            runs.push(Run {
                name: name.to_string(),
                counts: Counts::default(),
                errors: Vec::new(),
            });
            continue;
        }
        let Some(run) = runs.last_mut() else { continue };
        match parse_line(line) {
            Ok(None) => {}
            Ok(Some(Record::Header { .. })) => run.counts.hdr += 1,
            Ok(Some(Record::Event { event, .. })) => match event {
                Event::Commit { .. } => run.counts.commit += 1,
                Event::Latched { .. } => run.counts.latched += 1,
                Event::Released { .. } => run.counts.released += 1,
                Event::Dropped { .. } => run.counts.dropped += 1,
                _ => {}
            },
            Err(e) => run.errors.push((no, e.kind)),
        }
    }
    runs
}

fn counts(hdr: usize, commit: usize, latched: usize, released: usize, dropped: usize) -> Counts {
    Counts {
        hdr,
        commit,
        latched,
        released,
        dropped,
    }
}

fn sample_log() -> String {
    [
        run_text("A1", true, 3, 2, 0),
        run_text("A2", true, 5, 4, 1),
        run_text("A3", true, 0, 0, 0), // header only: empty run
        run_text("A4", true, 2, 1, 3),
        run_text("A5", false, 0, 0, 0), // BLOCKED: no header at all
        run_text("A6", true, 4, 3, 2),
    ]
    .concat()
}

#[test]
fn runs_parse_one_by_one() {
    let runs = split(&sample_log());
    let names: Vec<_> = runs.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["A1", "A2", "A3", "A4", "A5", "A6"]);
    let got: Vec<_> = runs.iter().map(|r| r.counts).collect();
    assert_eq!(
        got,
        [
            counts(1, 3, 3, 2, 0),
            counts(1, 5, 5, 4, 1),
            counts(1, 0, 0, 0, 0),
            counts(1, 2, 2, 1, 3),
            counts(0, 0, 0, 0, 0),
            counts(1, 4, 4, 3, 2),
        ]
    );
    assert!(runs.iter().all(|r| r.errors.is_empty()));
}

#[test]
fn empty_runs_give_zero_counts() {
    let runs = split(&sample_log());
    assert_eq!(runs[2].counts, counts(1, 0, 0, 0, 0));
    assert_eq!(runs[4].counts, Counts::default());
    // A log of markers only.
    let runs = split("=== row A1 ===\n=== row A2 ===\n");
    assert_eq!(runs.len(), 2);
    assert!(runs.iter().all(|r| r.counts == Counts::default()));
    // No run at all.
    assert!(split("").is_empty());
    assert!(split("just noise\n").is_empty());
}

#[test]
fn malformed_line_is_local_to_its_run() {
    let clean = sample_log();
    let clean_runs = split(&clean);

    // Damage the second commit line of A2 (a key the format does not define).
    let mut lines: Vec<String> = clean.lines().map(str::to_string).collect();
    let a2 = lines.iter().position(|l| l == "=== row A2 ===").unwrap();
    let target = (a2..lines.len())
        .filter(|&i| lines[i].starts_with("CETRACE") && lines[i].contains("ev=commit"))
        .nth(1)
        .unwrap();
    lines[target].push_str(" bogus_key=1");
    let damaged = lines.join("\n") + "\n";

    let runs = split(&damaged);
    assert_eq!(runs.len(), clean_runs.len());
    for (i, (d, c)) in runs.iter().zip(&clean_runs).enumerate() {
        if d.name == "A2" {
            assert_eq!(d.errors, [(target + 1, ErrorKind::UnknownKey)]);
            let mut want = c.counts;
            want.commit -= 1;
            assert_eq!(d.counts, want, "run {i}");
        } else {
            assert_eq!(d, c, "run {i} must not change");
        }
    }
}

#[test]
fn truncated_line_is_reported_and_other_runs_keep_counts() {
    let clean_runs = split(&sample_log());
    // Cut the first latched line of A1 in the middle.
    let log = sample_log();
    let mut lines: Vec<String> = log.lines().map(str::to_string).collect();
    let target = lines.iter().position(|l| l.contains("ev=latched")).unwrap();
    let half = lines[target].len() / 2;
    lines[target].truncate(half);
    let runs = split(&(lines.join("\n") + "\n"));
    assert_eq!(runs[0].errors.len(), 1);
    assert_eq!(runs[0].errors[0].0, target + 1);
    assert_eq!(runs[0].counts.latched, clean_runs[0].counts.latched - 1);
    assert_eq!(&runs[1..], &clean_runs[1..]);
}
