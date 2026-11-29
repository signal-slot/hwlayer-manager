//! The other scenarios (all but `modeset` and `recovery`, which have their
//! own tests) of the built binary on a host with no DRM device: the device
//! path does not exist, so each run must fail cleanly. No device is opened.

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const SCENARIOS: [&str; 6] = [
    "combos",
    "two-planes",
    "zorder-alpha",
    "move",
    "rotate",
    "revoke",
];

fn missing_device() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("noboard-scenarios-no-such-card")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn help_lists_every_scenario_under_test() {
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("--help")
        .output()
        .expect("run the harness");
    let help = text(&out.stdout);
    for s in SCENARIOS {
        assert!(
            help.lines().any(|l| l.trim_start().starts_with(s)),
            "--help does not list {s}: {help}"
        );
    }
}

#[test]
fn every_other_scenario_without_a_device_fails_cleanly() {
    let device = missing_device();
    assert!(
        !device.exists(),
        "the test needs a path that does not exist"
    );
    let path = device.to_str().unwrap();
    for scenario in SCENARIOS {
        let start = Instant::now();
        let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
            .args(["--device", path, "--seconds", "1", scenario])
            .output()
            .expect("run the harness");
        let took = start.elapsed();
        let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
        assert!(!out.status.success(), "{scenario}: {stdout}{stderr}");
        assert!(!stderr.contains("panicked"), "{scenario}: {stderr}");
        let prefix = format!("VERDICT {scenario} FAIL open {path}: ");
        assert!(
            stdout.lines().any(|l| l.starts_with(&prefix)),
            "{scenario}: no `{prefix}...` line in {stdout}"
        );
        assert!(took < Duration::from_secs(10), "{scenario} took {took:?}");
    }
}
