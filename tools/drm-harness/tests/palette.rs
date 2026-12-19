//! `--palette` on the built binary: an unknown name is a usage error that
//! lists the valid ones, and the known names get past the option parsing
//! (the run then fails on the device that does not exist, no DRM device is
//! opened). The colours themselves are tested in `draw.rs` and
//! `scenarios.rs` (`palette_*`).

#![forbid(unsafe_code)]

use std::process::{Command, Output};

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", "/nonexistent/drm-harness-palette-test"])
        .args(args)
        .output()
        .expect("run the harness")
}

#[test]
fn palette_unknown_name_is_a_usage_error_listing_the_valid_names() {
    for args in [
        ["--palette", "nope", "two-planes"],
        ["--palette=nope", "two-planes", "--seconds=1"],
    ] {
        let out = harness(&args);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        let first = stderr.lines().next().unwrap_or("");
        assert!(
            first.starts_with("drm-harness: --palette: unknown palette nope")
                && first.contains("harness")
                && first.contains("camera"),
            "{args:?}: {first}"
        );
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn palette_known_names_are_accepted_by_the_parser() {
    for form in [
        vec!["--palette", "camera"],
        vec!["--palette=camera"],
        vec!["--palette", "harness"],
        vec!["--palette=harness"],
    ] {
        let mut args = form.clone();
        args.extend(["--seconds", "1", "two-planes"]);
        let out = harness(&args);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_ne!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(!stderr.contains("unknown palette"), "{args:?}: {stderr}");
    }
}

#[test]
fn palette_is_in_the_help() {
    let out = harness(&["--help"]);
    let help = String::from_utf8_lossy(&out.stdout);
    assert!(help.contains("--palette <NAME>"), "{help}");
}
