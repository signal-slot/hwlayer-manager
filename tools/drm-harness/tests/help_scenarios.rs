//! `drm-harness --help` names every scenario and the trace options.
//! Needs no DRM device.

use std::process::Command;

const SCENARIOS: &[&str] = &[
    "combos",
    "two-planes",
    "zorder-alpha",
    "move",
    "rotate",
    "revoke",
    "modeset",
    "recovery",
    "all",
];

const OPTIONS: &[&str] = &["--trace", "trace-check"];

fn help() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("--help")
        .output()
        .expect("run drm-harness --help");
    assert!(out.status.success(), "--help exited with {}", out.status);
    String::from_utf8(out.stdout).expect("help is UTF-8")
}

#[test]
fn help_lists_every_scenario() {
    let text = help();
    // A scenario is listed when it starts a line of the Scenarios section.
    let section = text
        .split("Scenarios:")
        .nth(1)
        .expect("Scenarios section")
        .split("\nOptions:")
        .next()
        .expect("Options follows");
    for name in SCENARIOS {
        assert!(
            section
                .lines()
                .any(|l| l.split_whitespace().next() == Some(name)),
            "scenario {name} missing from --help"
        );
    }
}

#[test]
fn help_names_trace_flag_and_subcommand() {
    let text = help();
    for opt in OPTIONS {
        assert!(text.contains(opt), "{opt} missing from --help");
    }
}
