//! The `modeset` scenario of the built binary on a host with no DRM device:
//! the device path does not exist, so the run must fail cleanly. No device
//! is opened.

use std::path::PathBuf;
use std::process::{Command, Output};

fn missing_device() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("noboard-modeset-no-such-card")
}

fn run_modeset(extra: &[&str]) -> Output {
    let device = missing_device();
    assert!(
        !device.exists(),
        "the test needs a path that does not exist"
    );
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", device.to_str().unwrap(), "--seconds", "1"])
        .args(extra)
        .arg("modeset")
        .output()
        .expect("run the harness")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn modeset_without_a_device_fails_and_names_it() {
    let out = run_modeset(&[]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{stdout}{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(!stdout.contains("panicked"), "{stdout}");
    let name = missing_device();
    assert!(stdout.contains(name.to_str().unwrap()), "{stdout}");
    assert!(stdout.contains("No such file or directory"), "{stdout}");
}

#[test]
fn modeset_trace_without_a_device_has_no_commit_or_latch() {
    let trace = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("noboard-modeset-trace.log");
    let _ = std::fs::remove_file(&trace);
    let out = run_modeset(&["--trace", trace.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stdout));
    let file = std::fs::read_to_string(&trace).expect("the trace file is written");
    let all = format!("{file}{}{}", text(&out.stdout), text(&out.stderr));
    for line in all.lines().filter(|l| l.starts_with("CETRACE ")) {
        for ev in ["ev=commit", "ev=latched"] {
            assert!(
                !line.split_whitespace().any(|f| f == ev),
                "unexpected {ev} line: {line}"
            );
        }
    }
    assert!(file.lines().any(|l| l.contains("ev=hdr")), "{file}");
}

#[test]
fn modeset_without_a_device_prints_a_well_formed_verdict() {
    let out = run_modeset(&[]);
    let stdout = text(&out.stdout);
    let verdicts: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("VERDICT "))
        .collect();
    assert_eq!(verdicts.len(), 1, "{stdout}");
    let mut words = verdicts[0].splitn(4, ' ');
    assert_eq!(words.next(), Some("VERDICT"));
    assert_eq!(words.next(), Some("modeset"));
    assert_eq!(words.next(), Some("FAIL"));
    assert!(!words.next().unwrap_or("").is_empty(), "{}", verdicts[0]);
}
