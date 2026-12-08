//! `drm-harness trace-check` on damaged logs and on counts that disagree with
//! what a script expects.
//!
//! Behaviour pinned here, read from `src/trace.rs` (`count`, `check_file`):
//!
//! * (a) a log cut off mid-line: the cut line is malformed, so exit 1, no
//!   counts, and stderr names the line. A cut that happens to leave a valid
//!   line (a whole field dropped from the end is not valid; a cut after a
//!   complete line is just a shorter log) is not detectable, see the last
//!   test of the group.
//! * (b) an unknown `ev=`: exit 1, malformed line named.
//! * (c) events without an `hdr` line: ACCEPTED today (exit 0, `TRACE hdr 0`).
//!   The intended behaviour is `#[ignore]`d.
//! * (d) `trace-check` takes no expected counts; it only prints them, and the
//!   scripts compare. So a count that is off by one cannot make it exit
//!   non-zero. The tests pin that the printed counts differ from an off-by-one
//!   expectation (what a script sees), and the intended exit-non-zero case for
//!   each of commit, latched, released and dropped is `#[ignore]`d.

use std::path::PathBuf;
use std::process::{Command, Output};

const HDR: &str = "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=ms build=\"t\" board=\"t\"";

const COMMIT1: &str = "CETRACE v=1 ev=commit seq=1 t=1000300000 at=0 out=0 result=ok sub=1";
const LATCHED1: &str = "CETRACE v=1 ev=latched seq=2 t=1016900000 at=0 out=0 sub=1";
const COMMIT2: &str = "CETRACE v=1 ev=commit seq=3 t=1017100000 at=0 out=0 result=ok sub=2";
const DROPPED2: &str = "CETRACE v=1 ev=dropped seq=4 t=1017200000 at=0 out=0 sub=2 reason=replaced";
const RELEASED1: &str = "CETRACE v=1 ev=released seq=5 t=1033600000 at=0 buf=1 sub=1";

/// hdr, 2 commits, 1 latched, 1 dropped, 1 released.
fn good() -> String {
    [HDR, COMMIT1, LATCHED1, COMMIT2, DROPPED2, RELEASED1].join("\n") + "\n"
}

fn trace_check(name: &str, log: &str) -> Output {
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "drm-harness-failures-{}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("log");
    std::fs::write(&file, log).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("trace-check")
        .arg(&file)
        .output()
        .expect("run the harness");
    let _ = std::fs::remove_dir_all(&dir);
    out
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn printed(stdout: &str, name: &str) -> u64 {
    stdout
        .lines()
        .find_map(|l| {
            let mut w = l.split_whitespace();
            (w.next() == Some("TRACE") && w.next() == Some(name)).then(|| w.next()?.parse().ok())?
        })
        .unwrap_or_else(|| panic!("no TRACE {name} line in {stdout:?}"))
}

#[test]
fn the_good_log_passes_with_known_counts() {
    let out = trace_check("good", &good());
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let s = text(&out.stdout);
    for (k, v) in [
        ("hdr", 1),
        ("commit", 2),
        ("latched", 1),
        ("released", 1),
        ("dropped", 1),
    ] {
        assert_eq!(printed(&s, k), v, "{k}");
    }
}

// (a) truncated log

#[test]
fn a_last_line_cut_mid_field_fails_and_names_the_line() {
    let mut log = good();
    // Cut the last line inside the `buf=1` field, no newline at the end.
    let cut = log.rfind("buf=1").unwrap() + "buf=".len();
    log.truncate(cut);
    let out = trace_check("cut-field", &log);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "no counts: {}", text(&out.stdout));
    assert!(
        text(&out.stderr).contains("line 6: malformed trace line"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn a_last_line_cut_after_the_event_name_fails() {
    let mut log = good();
    let cut = log.rfind("ev=released").unwrap() + "ev=released".len();
    log.truncate(cut);
    let out = trace_check("cut-name", &log);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("line 6: malformed trace line"));
}

#[test]
fn a_last_line_cut_inside_the_prefix_fails() {
    let mut log = good();
    let cut = log.rfind("CETRACE v=1").unwrap() + "CETRACE v=".len();
    log.truncate(cut);
    let out = trace_check("cut-prefix", &log);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("line 6: malformed trace line"));
}

#[test]
fn a_log_cut_between_lines_is_not_detected() {
    // Current behaviour: nothing says how many lines there should be, so a
    // log that loses whole trailing lines passes with smaller counts.
    let log = [HDR, COMMIT1, LATCHED1].join("\n") + "\n";
    let out = trace_check("short", &log);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(printed(&text(&out.stdout), "released"), 0);
}

// (b) unknown event

#[test]
fn an_unknown_event_type_is_rejected() {
    let log = format!(
        "{HDR}\nCETRACE v=1 ev=frobnicate seq=1 t=1000300000 at=0 out=0 sub=1\n{COMMIT1}\n"
    );
    let out = trace_check("unknown", &log);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "no counts: {}", text(&out.stdout));
    assert!(
        text(&out.stderr).contains("line 2: malformed trace line"),
        "{}",
        text(&out.stderr)
    );
}

// (c) no hdr

#[test]
fn events_without_a_hdr_line_are_accepted_today() {
    // Current behaviour: no hdr is required; the count is just `hdr 0`.
    let log = [COMMIT1, LATCHED1].join("\n") + "\n";
    let out = trace_check("nohdr", &log);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let s = text(&out.stdout);
    assert_eq!(printed(&s, "hdr"), 0);
    assert_eq!(printed(&s, "commit"), 1);
}

#[test]
#[ignore = "trace-check does not require a hdr line: it exits 0 on events without one"]
fn events_without_a_hdr_line_are_reported() {
    let log = [COMMIT1, LATCHED1].join("\n") + "\n";
    let out = trace_check("nohdr-intended", &log);
    assert_ne!(out.status.code(), Some(0), "log without hdr accepted");
    assert!(text(&out.stderr).contains("hdr"), "{}", text(&out.stderr));
}

// (d) counts off by one

/// What a script does: compare the printed count with an expected one.
fn script_sees_mismatch(name: &str, expected: u64) -> bool {
    let out = trace_check(&format!("off-{name}"), &good());
    assert_eq!(out.status.code(), Some(0));
    printed(&text(&out.stdout), name) != expected
}

#[test]
fn off_by_one_expectations_differ_from_the_printed_counts() {
    // Today the comparison is the caller's: exit stays 0, counts are printed.
    for (name, actual) in [
        ("commit", 2),
        ("latched", 1),
        ("released", 1),
        ("dropped", 1),
    ] {
        assert!(!script_sees_mismatch(name, actual), "{name} exact");
        assert!(script_sees_mismatch(name, actual + 1), "{name} +1");
        assert!(script_sees_mismatch(name, actual - 1), "{name} -1");
    }
}

/// The intended check: trace-check given an expected count exits non-zero when
/// it is off by one. There is no such option, so this asserts on the exit code
/// of a plain run, which is 0.
fn intended_exit_for_off_by_one(name: &str) {
    let out = trace_check(&format!("intended-{name}"), &good());
    assert_ne!(
        out.status.code(),
        Some(0),
        "trace-check cannot take an expected {name} count"
    );
}

#[test]
#[ignore = "trace-check takes no expected counts: an off-by-one commit count cannot fail it"]
fn off_by_one_commit_exits_non_zero() {
    intended_exit_for_off_by_one("commit");
}

#[test]
#[ignore = "trace-check takes no expected counts: an off-by-one latched count cannot fail it"]
fn off_by_one_latched_exits_non_zero() {
    intended_exit_for_off_by_one("latched");
}

#[test]
#[ignore = "trace-check takes no expected counts: an off-by-one released count cannot fail it"]
fn off_by_one_released_exits_non_zero() {
    intended_exit_for_off_by_one("released");
}

#[test]
#[ignore = "trace-check takes no expected counts: an off-by-one dropped count cannot fail it"]
fn off_by_one_dropped_exits_non_zero() {
    intended_exit_for_off_by_one("dropped");
}
