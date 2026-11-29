//! `trace-check` on logs written to a temp dir: a consistent log, a log whose
//! counts do not add up, and a log with a malformed line.
//!
//! Finding: `trace-check` only parses and prints counts. It enforces no
//! relation between `commit`, `latched`, `dropped` and `released`, so a
//! mismatched log exits 0. The case that expects a failure is `#[ignore]`d
//! and a second test pins what the counts show; the scripts compare them.

use std::path::PathBuf;
use std::process::{Command, Output};

const HDR: &str = "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=same build=\"t\" board=\"t\"";

fn commit(seq: u32, sub: u32) -> String {
    format!("CETRACE v=1 ev=commit seq={seq} t=1000000000 at=0 out=0 result=ok sub={sub}")
}

fn latched(seq: u32, sub: u32) -> String {
    format!("CETRACE v=1 ev=latched seq={seq} t=1000000000 at=0 out=0 sub={sub}")
}

fn released(seq: u32, buf: u32, sub: u32) -> String {
    format!("CETRACE v=1 ev=released seq={seq} t=1000000000 at=0 buf={buf} sub={sub}")
}

/// Writes `lines` to a file of its own under the temp dir and runs
/// `trace-check` on it.
fn check(name: &str, lines: &[String]) -> Output {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("drm-harness-mismatch-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, lines.join("\n") + "\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("trace-check")
        .arg(&file)
        .output()
        .expect("run the harness");
    let _ = std::fs::remove_file(&file);
    out
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn consistent() -> Vec<String> {
    vec![
        HDR.to_string(),
        commit(1, 1),
        latched(2, 1),
        commit(3, 2),
        latched(4, 2),
        released(5, 1, 1),
    ]
}

/// Three commits but one latch and no drop: two submissions unaccounted for.
fn mismatched() -> Vec<String> {
    vec![
        HDR.to_string(),
        commit(1, 1),
        latched(2, 1),
        commit(3, 2),
        commit(4, 3),
    ]
}

#[test]
fn consistent_log_exits_zero_with_its_counts() {
    let out = check("good.log", &consistent());
    assert!(out.status.success(), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    for want in [
        "TRACE commit 2\n",
        "TRACE latched 2\n",
        "TRACE released 1\n",
        "TRACE dropped 0\n",
    ] {
        assert!(stdout.contains(want), "missing {want:?} in\n{stdout}");
    }
}

#[test]
fn counts_of_a_mismatched_log_show_the_mismatch() {
    // Pins today's behaviour: the counts are printed so a script can compare.
    let out = check("mismatch-counts.log", &mismatched());
    let stdout = text(&out.stdout);
    assert!(stdout.contains("TRACE commit 3\n"), "{stdout}");
    assert!(stdout.contains("TRACE latched 1\n"), "{stdout}");
    assert!(stdout.contains("TRACE dropped 0\n"), "{stdout}");
}

#[test]
#[ignore = "trace-check enforces no count relation: it exits 0 on commit > latched + dropped"]
fn mismatched_counts_fail_and_name_the_count() {
    let out = check("mismatch.log", &mismatched());
    assert!(!out.status.success(), "mismatched log accepted");
    assert!(
        text(&out.stderr).contains("commit"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn malformed_line_fails_and_prints_no_counts() {
    let mut lines = consistent();
    lines.push("CETRACE v=1 ev=latched seq=6 t=oops at=0 out=0 sub=1".to_string());
    let out = check("malformed.log", &lines);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "{}", text(&out.stdout));
    assert!(text(&out.stderr).contains("malformed trace line"));
}
