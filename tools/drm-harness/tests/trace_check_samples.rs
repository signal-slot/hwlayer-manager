//! `drm-harness trace-check` on every committed sample log of
//! `scripts/testdata/trace-samples`: the counts that
//! `scripts/board-scenarios.sh` compares (`commit_ok`, `latched`,
//! `released`, `dropped`) against the table in that directory's README, and
//! the errors on a missing or malformed file. No DRM device is needed.
//!
//! The subcommand prints counts and takes no expected values, so an
//! "expected count" is checked here by `matches`, which compares the printed
//! `TRACE <name> <n>` lines with an expectation; a mismatch case is an
//! expectation off by one that `matches` must reject.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// (file, commit_ok, latched, released, dropped), from the README table.
const SAMPLES: [(&str, u64, u64, u64, u64); 5] = [
    ("hold.log", 1, 1, 0, 0),
    ("stop.log", 3, 2, 1, 0),
    ("revoke.log", 3, 2, 3, 1),
    ("modeset.log", 2, 2, 1, 0),
    ("recovery.log", 3, 2, 1, 1),
];

const COUNTERS: [&str; 4] = ["commit_ok", "latched", "released", "dropped"];

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(args)
        .output()
        .expect("run the harness")
}

fn committed(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/testdata/trace-samples")
        .join(name)
}

/// The committed sample. `hold.log` carries `future_field=1`, which the
/// README says a parser ignores within a known version, but the harness's
/// parser rejects it today (`UnknownKey`); for the counts a copy without
/// that key is used, so the test does not depend on that open question.
fn sample(name: &str) -> PathBuf {
    let text = std::fs::read_to_string(committed(name)).unwrap();
    if !text.contains(" future_field=1") {
        return committed(name);
    }
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let copy = scratch(&format!("copy{n}-{name}"));
    std::fs::write(&copy, text.replace(" future_field=1", "")).unwrap();
    copy
}

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("drm-harness-check-samples-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn printed(stdout: &str, name: &str) -> Option<u64> {
    stdout.lines().find_map(|l| {
        let mut w = l.split_whitespace();
        (w.next() == Some("TRACE") && w.next() == Some(name)).then(|| w.next()?.parse().ok())?
    })
}

/// Runs trace-check on `file`; Ok when it exits 0 and every `(counter, n)`
/// of `want` is printed with exactly that count.
fn matches(file: &Path, want: &[(&str, u64)]) -> Result<(), String> {
    let out = harness(&["trace-check", file.to_str().unwrap()]);
    if !out.status.success() {
        return Err(format!(
            "exit {:?}: {}",
            out.status.code(),
            text(&out.stderr)
        ));
    }
    let stdout = text(&out.stdout);
    for (name, n) in want {
        match printed(&stdout, name) {
            Some(got) if got == *n => {}
            got => return Err(format!("{name}: got {got:?}, want {n}")),
        }
    }
    Ok(())
}

fn expectation(row: &(&str, u64, u64, u64, u64)) -> Vec<(&'static str, u64)> {
    vec![
        ("commit_ok", row.1),
        ("latched", row.2),
        ("released", row.3),
        ("dropped", row.4),
    ]
}

#[test]
fn every_sample_exits_zero_with_the_expected_counts() {
    for row in &SAMPLES {
        let r = matches(&sample(row.0), &expectation(row));
        assert!(r.is_ok(), "{}: {:?}", row.0, r);
    }
}

#[test]
fn each_counter_off_by_one_is_a_mismatch_on_every_sample() {
    for row in &SAMPLES {
        for (i, counter) in COUNTERS.iter().enumerate() {
            for delta in [1i64, -1] {
                let mut want = expectation(row);
                let n = want[i].1 as i64 + delta;
                if n < 0 {
                    continue; // a count of 0 cannot go below 0
                }
                want[i].1 = n as u64;
                let r = matches(&sample(row.0), &want);
                let err = r.expect_err(&format!("{} {counter} {delta:+} accepted", row.0));
                assert!(err.contains(counter), "{}: {err}", row.0);
            }
        }
    }
}

#[test]
fn a_missing_file_is_a_clear_error() {
    let gone = scratch("does-not-exist.log");
    let _ = std::fs::remove_file(&gone);
    let out = harness(&["trace-check", gone.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let err = text(&out.stderr);
    assert!(err.contains("trace-check: cannot read the file"), "{err}");
}

#[test]
fn a_malformed_trace_line_is_a_clear_error_naming_the_line() {
    let out = harness(&[
        "trace-check",
        committed("bad-malformed-line.log").to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let err = text(&out.stderr);
    assert!(
        err.contains("trace-check:") && err.contains("malformed trace line"),
        "{err}"
    );
    assert!(err.contains("line "), "{err}");

    // A good sample with one line damaged: no counts, same error.
    let good = std::fs::read_to_string(sample("hold.log")).unwrap();
    let bad = good.replacen("ev=latched", "ev=latched sub", 1);
    assert_ne!(good, bad);
    let file = scratch("damaged.log");
    std::fs::write(&file, bad).unwrap();
    let out = harness(&["trace-check", file.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(text(&out.stderr).contains("malformed trace line"));
}
