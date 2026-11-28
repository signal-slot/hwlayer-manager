//! The A6 `recovery` scenario of the built binary on a host without a DRM
//! device: the device path does not exist, so the run must fail cleanly.

use std::path::PathBuf;
use std::process::{Command, Output};

const DEVICE: &str = "/nonexistent/drm-harness-noboard/card9";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("drm-harness-noboard-rec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn recovery(extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", DEVICE])
        .args(extra)
        .arg("recovery")
        .output()
        .expect("run the harness")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn recovery_without_device_fails_cleanly() {
    let out = recovery(&[]);
    let stderr = text(&out.stderr);
    assert!(!out.status.success(), "exit success\n{stderr}");
    assert!(!stderr.contains("panicked"), "panic:\n{stderr}");
    let all = format!("{}{}", stderr, text(&out.stdout));
    assert!(
        all.contains(DEVICE) || all.contains("card9") || all.to_lowercase().contains("open"),
        "no error naming the device:\n{all}"
    );
}

#[test]
fn recovery_without_device_traces_no_commit_or_latch() {
    let file = scratch("trace.log");
    let _ = std::fs::remove_file(&file);
    let out = recovery(&["--trace", file.to_str().unwrap()]);
    assert!(!out.status.success());
    let stdout = text(&out.stdout);
    let logged = std::fs::read_to_string(&file).unwrap_or_default();
    for line in stdout.lines().chain(logged.lines()) {
        if line.starts_with("CETRACE") {
            for bad in ["ev=commit ", "ev=latched "] {
                assert!(!line.contains(bad), "claims {bad}: {line}");
            }
        }
    }
    let _ = std::fs::remove_file(&file);
}

#[test]
fn recovery_without_device_prints_a_failing_verdict() {
    let out = recovery(&[]);
    let all = format!("{}{}", text(&out.stdout), text(&out.stderr));
    let verdicts: Vec<&str> = all.lines().filter(|l| l.starts_with("VERDICT ")).collect();
    assert_eq!(verdicts.len(), 1, "one VERDICT line expected:\n{all}");
    assert!(
        verdicts[0].starts_with("VERDICT recovery FAIL "),
        "{}",
        verdicts[0]
    );
}
