//! `--hold-after-signal-ms` of `fence-hold`, without a DRM device: the
//! argument parses, the usage text names the two step labels, bad values and
//! non-fence scenarios are usage errors, and with `--fence-source none` the
//! BLOCKED output is the same with and without the option (the default
//! output is unchanged). The step lines' order is a unit test in
//! `src/fences.rs`; no test here uses `sw_sync` or opens a real device.

#![forbid(unsafe_code)]

use std::process::{Command, Output};

const DEVICE: &str = "/nonexistent/drm-harness-fence-test";

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", DEVICE])
        .args(args)
        .output()
        .expect("run the harness")
}

#[test]
fn usage_text_names_the_option_and_both_step_labels() {
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("--help")
        .output()
        .expect("run --help");
    let text = String::from_utf8_lossy(&out.stdout);
    for needle in [
        "--hold-after-signal-ms <N>",
        "fence-hold-frame-b-shown",
        "fence-hold-frame-b-hold-end",
    ] {
        assert!(text.contains(needle), "help lacks {needle}");
    }
}

#[test]
fn option_is_accepted_and_default_output_is_unchanged() {
    let base = harness(&["--fence-source", "none", "fence-hold"]);
    let with = harness(&[
        "--fence-source",
        "none",
        "--hold-after-signal-ms",
        "10",
        "fence-hold",
    ]);
    assert_eq!(base.status.code(), with.status.code());
    assert_ne!(base.status.code(), Some(2), "usage error");
    // The first line echoes the arguments; the rest must be identical.
    let rest = |o: &Output| {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .skip(1)
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(rest(&base), rest(&with));
    assert_eq!(
        rest(&base),
        "FENCE-SOURCE none reason=not-requested\n\
         fence_probe device=/nonexistent/drm-harness-fence-test \
         error=\"No such file or directory (os error 2)\"\n\
         VERDICT fence-hold BLOCKED no fence source"
    );
    let text = String::from_utf8_lossy(&base.stdout);
    assert!(!text.contains("frame-b-shown") && !text.contains("hold-end"));
}

#[test]
fn bad_values_and_non_fence_scenarios_are_refused() {
    for args in [
        &["--hold-after-signal-ms", "x", "fence-hold"][..],
        &["--hold-after-signal-ms", "99999999999", "fence-hold"][..],
        &["--hold-after-signal-ms", "5", "all"][..],
    ] {
        let out = harness(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
    }
}
