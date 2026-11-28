//! Trace lines (`CETRACE`, docs/trace-format.md) exist only with `--trace`.
//! No DRM device is opened: the device path does not exist, so the run fails
//! before the engine is built and the trace holds the header line only.

use std::path::PathBuf;
use std::process::{Command, Output};

const PREFIX: &str = "CETRACE";

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(args)
        .output()
        .expect("run the harness")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("drm-harness-trace-flag-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn traced_run(file: &PathBuf) -> Output {
    let _ = std::fs::remove_file(file);
    harness(&[
        "--trace",
        file.to_str().unwrap(),
        "--device",
        "/nonexistent/card",
        "two-planes",
    ])
}

fn has_trace_line(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes)
        .lines()
        .any(|l| l.starts_with(PREFIX))
}

#[test]
fn no_trace_lines_without_the_flag() {
    let out = harness(&["--device", "/nonexistent/card", "two-planes"]);
    assert!(!has_trace_line(&out.stdout));
    assert!(!has_trace_line(&out.stderr));
}

#[test]
fn trace_lines_with_the_flag_parse_strictly() {
    let file = scratch("good.log");
    let out = traced_run(&file);
    assert!(!has_trace_line(&out.stdout) && !has_trace_line(&out.stderr));
    let written = std::fs::read_to_string(&file).unwrap();
    assert!(!written.is_empty());
    assert!(written.lines().all(|l| l.starts_with(PREFIX)), "{written}");
    let check = harness(&["trace-check", file.to_str().unwrap()]);
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn a_corrupted_trace_line_fails_the_check() {
    let file = scratch("bad.log");
    traced_run(&file);
    let written = std::fs::read_to_string(&file).unwrap();
    // `v=1` -> `v=x`: still trace-prefixed, no longer valid.
    let bad = written.replacen("v=1", "v=x", 1);
    assert_ne!(bad, written);
    std::fs::write(&file, bad).unwrap();
    let check = harness(&["trace-check", file.to_str().unwrap()]);
    assert_eq!(check.status.code(), Some(1));
}
