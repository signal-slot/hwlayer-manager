//! `runs` on the committed sample logs in `scripts/testdata/trace-samples/`.
//!
//! The expected numbers are counted by hand from the files. A sample file
//! without an entry in `EXPECTED` fails the test.

use composition_trace::{runs, Record};
use std::path::PathBuf;

/// (file, runs, CETRACE lines, line of the first refused line).
///
/// A refused line ends the iteration and drops the run being built, so a log
/// with one has no complete run before it here and its line counts are not
/// compared against the records.
const EXPECTED: &[(&str, usize, usize, Option<usize>)] = &[
    ("bad-malformed-line.log", 0, 3, Some(6)),
    ("bad-missing-latch.log", 1, 5, None),
    ("bad-released-exceeds-commits.log", 1, 10, None),
    ("bad-unknown-event.log", 0, 4, Some(7)),
    ("bad-unknown-version.log", 0, 3, Some(6)),
    ("hold.log", 1, 5, None),
    ("latch-timeout.log", 1, 7, None),
    ("modeset.log", 1, 9, None),
    ("recovery.log", 1, 28, None),
    ("replaced.log", 1, 6, None),
    ("revoke.log", 1, 12, None),
    ("stop.log", 1, 9, None),
];

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/testdata/trace-samples")
}

#[test]
fn every_sample_file_has_an_expected_entry() {
    let mut found: Vec<String> = std::fs::read_dir(dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".log"))
        .collect();
    found.sort();
    let mut known: Vec<String> = EXPECTED.iter().map(|e| e.0.to_string()).collect();
    known.sort();
    assert_eq!(found, known, "sample logs and EXPECTED differ");
}

#[test]
fn runs_split_the_samples() {
    for &(name, n_runs, n_lines, err_line) in EXPECTED {
        let text = std::fs::read_to_string(dir().join(name)).unwrap();
        let plain = text.lines().filter(|l| l.starts_with("CETRACE")).count();
        assert_eq!(plain, n_lines, "{name}: CETRACE line count");

        let mut ok = Vec::new();
        let mut errs = Vec::new();
        for r in runs(&text) {
            match r {
                Ok(run) => ok.push(run),
                Err(e) => errs.push(e.line),
            }
        }
        assert_eq!(ok.len(), n_runs, "{name}: run count");
        assert_eq!(errs.first().copied(), err_line, "{name}: refused line");
        assert!(
            errs.len() <= 1,
            "{name}: iteration continued after an error"
        );
        if err_line.is_some() {
            continue;
        }

        // Every record is in exactly one run: line numbers strictly increase
        // across the whole log, each is a CETRACE line, and none repeats.
        let lines: Vec<&str> = text.lines().collect();
        let mut seen: Vec<usize> = Vec::new();
        for run in &ok {
            assert!(
                matches!(run.records[0].1, Record::Header { .. }),
                "{name}: run does not start with hdr"
            );
            assert_eq!(run.first_line, run.records[0].0, "{name}: first_line");
            seen.extend(run.records.iter().map(|(l, _)| *l));
        }
        assert_eq!(seen.len(), n_lines, "{name}: records vs CETRACE lines");
        assert!(
            seen.windows(2).all(|w| w[0] < w[1]),
            "{name}: line lost order or duplicated"
        );
        for l in &seen {
            assert!(lines[l - 1].starts_with("CETRACE"), "{name}: line {l}");
        }
    }
}
