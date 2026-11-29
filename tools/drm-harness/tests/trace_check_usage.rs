//! `trace-check` argument and input errors of the built binary, without a DRM
//! device. `trace_cli.rs` already pins the exit codes of a missing argument,
//! a missing file, a file without trace lines and the three sample
//! malformed files; these cases add the messages, the two-file case, a truly
//! empty file and a malformed line made here. Count mismatches belong to
//! `trace_check_mismatch.rs` and are not repeated.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::{Command, Output};

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(args)
        .output()
        .expect("run the harness")
}

/// A unique temp file, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str, content: &str) -> Scratch {
        let path =
            std::env::temp_dir().join(format!("drm-harness-tcu-{}-{name}", std::process::id()));
        std::fs::write(&path, content).expect("write the temp file");
        Scratch(path)
    }
    fn arg(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn no_file_names_trace_check() {
    let out = harness(&["trace-check"]);
    assert_ne!(out.status.code(), Some(0));
    let err = stderr(&out);
    assert!(err.contains("trace-check"), "{err}");
    assert!(err.contains("give the file to check"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
    assert!(out.stdout.is_empty());
}

#[test]
fn two_files_are_refused() {
    let out = harness(&["trace-check", "a", "b"]);
    assert_ne!(out.status.code(), Some(0));
    let err = stderr(&out);
    assert!(err.contains("trace-check: give one file"), "{err}");
    assert!(out.stdout.is_empty());
}

#[test]
fn missing_file_does_not_panic() {
    let out = harness(&["trace-check", "/nonexistent/drm-harness-tcu/t.log"]);
    assert_ne!(out.status.code(), Some(0));
    let err = stderr(&out);
    assert!(!err.contains("panicked"), "{err}");
    assert!(err.contains("trace-check"), "{err}");
    assert!(out.stdout.is_empty());
}

#[test]
fn empty_file_is_pinned() {
    // Current behaviour, pinned: an empty file holds no trace lines, so the
    // check fails (exit 1) with a message and prints no counts. If the
    // binary starts accepting it with zero counts, change this on purpose.
    let file = Scratch::new("empty.log", "");
    let out = harness(&["trace-check", file.arg()]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    let err = stderr(&out);
    assert!(err.contains("trace-check"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
}

#[test]
fn malformed_line_is_reported() {
    // `t=abc` breaks the grammar: t is an unsigned integer.
    let header = "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 \
                  t0=1 at_unit=same build=\"x\" board=\"x\"\n";
    let bad = "CETRACE v=1 ev=latched seq=1 t=abc at=0 out=0 sub=1\n";
    let file = Scratch::new("bad.log", &format!("{header}{bad}"));
    let out = harness(&["trace-check", file.arg()]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(out.stdout.is_empty(), "counted around the bad line");
    let err = stderr(&out);
    assert!(err.contains("malformed trace line"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
}
