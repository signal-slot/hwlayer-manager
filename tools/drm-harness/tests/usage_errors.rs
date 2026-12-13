//! Malformed command lines of the built binary: each one is refused with a
//! usage error (exit status 2, `drm-harness: <message>` and the usage text on
//! stderr) before any DRM device is opened. The device is a path that does
//! not exist, and standard output stays empty: a run would print its
//! `harness` record first.

#![forbid(unsafe_code)]

use std::process::{Command, Output};

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", "/nonexistent/drm-harness-usage-test"])
        .args(args)
        .output()
        .expect("run the harness")
}

/// The command is refused with a usage error whose first line contains
/// `message`.
fn refused(args: &[&str], message: &str) {
    let out = harness(args);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
    let first = stderr.lines().next().unwrap_or("");
    assert!(
        first.starts_with("drm-harness: ") && first.contains(message),
        "{args:?}: first stderr line {first:?}, wanted {message:?}"
    );
    assert!(
        stderr.contains("Usage") || stderr.contains("usage"),
        "{args:?}: no usage text"
    );
    assert!(stdout.is_empty(), "{args:?}: stdout not empty: {stdout}");
    assert!(!stdout.contains("VERDICT"), "{args:?}: {stdout}");
}

#[test]
fn unknown_scenario() {
    refused(&["nosuchscenario"], "unknown scenario nosuchscenario");
}

// BUG (reported, src not changed): `--seconds 0` is not refused. The parser
// in src/main.rs only checks the upper bound, so the run goes on and opens
// the device. Remove #[ignore] when 0 is refused.
#[test]
#[ignore = "bug: --seconds 0 is accepted by the argument parser"]
fn seconds_zero() {
    refused(&["--seconds", "0", "move"], "--seconds");
}

#[test]
fn seconds_above_the_limit() {
    refused(&["--seconds", "86401", "move"], "--seconds: at most 86400");
}

#[test]
fn seconds_not_a_number() {
    refused(
        &["--seconds", "abc", "move"],
        "--seconds: not a number: abc",
    );
}

#[test]
fn buffers_below_three() {
    refused(
        &["--buffers", "2", "rotate"],
        "--buffers: must be between 3 and 16",
    );
}

#[test]
fn buffers_above_sixteen() {
    refused(
        &["--buffers", "17", "rotate"],
        "--buffers: must be between 3 and 16",
    );
}

#[test]
fn option_value_missing_at_the_end() {
    refused(&["move", "--seconds"], "--seconds needs a value");
}

#[test]
fn option_value_missing_before_another_option() {
    refused(
        &["--buffers", "--seconds", "1", "rotate"],
        "--buffers needs a value",
    );
}

#[test]
fn unknown_option() {
    refused(&["--bogus", "move"], "unknown option --bogus");
}

#[test]
fn unknown_source() {
    refused(
        &["--source", "nosuch", "move"],
        "--source: unknown source nosuch",
    );
}

#[test]
fn early_release_without_external_producers() {
    refused(
        &["--early-release", "rotate"],
        "--early-release is for --producers external only",
    );
    refused(
        &["--producers", "local", "--early-release", "rotate"],
        "--early-release is for --producers external only",
    );
}

#[test]
fn early_release_takes_no_value() {
    refused(
        &["--producers", "external", "--early-release=yes", "rotate"],
        "--early-release takes no value",
    );
}
