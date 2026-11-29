//! `--provoke pending-loss` with the `revoke` scenario, on a host with no
//! DRM device: argument validation only.

use std::path::PathBuf;
use std::process::{Command, Output};

fn missing_device() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("provoke-revoke-no-such-card")
}

fn run(scenario: &str) -> Output {
    let device = missing_device();
    assert!(!device.exists());
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", device.to_str().unwrap(), "--seconds", "1"])
        .args(["--provoke", "pending-loss", scenario])
        .output()
        .expect("run the harness")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn revoke_is_accepted_and_fails_only_on_the_missing_device() {
    let out = run("revoke");
    let all = format!("{}{}", text(&out.stdout), text(&out.stderr));
    assert_ne!(out.status.code(), Some(0), "{all}");
    assert!(!all.contains("is for the recovery"), "{all}");
    assert!(all.contains("VERDICT revoke FAIL"), "{all}");
    assert!(all.contains("No such file or directory"), "{all}");
    assert!(!all.contains("panicked"), "{all}");
}

#[test]
fn unsupported_scenarios_are_rejected_with_a_clear_message() {
    for scenario in ["two-planes", "modeset"] {
        let out = run(scenario);
        let err = text(&out.stderr);
        assert_ne!(out.status.code(), Some(0), "{scenario}");
        assert!(
            err.contains("--provoke pending-loss is for the recovery and revoke scenarios")
                && err.contains(scenario),
            "{scenario}: {err}"
        );
        assert!(!err.contains("panicked"), "{err}");
    }
}

#[test]
fn help_documents_pending_loss_for_revoke() {
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("--help")
        .output()
        .expect("run the harness");
    let help = text(&out.stdout) + &text(&out.stderr);
    assert!(
        help.contains("pending-loss   recovery and revoke only"),
        "{help}"
    );
}
