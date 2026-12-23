//! The in-fence mode of the built binary, without a DRM device: `--help`
//! lists the five fence scenarios and `fences`, malformed fence options are
//! usage errors, and with `--fence-source none` the scenarios that need a
//! fence are BLOCKED `no fence source` before any device is opened.
//!
//! No test here uses `--fence-source auto` or `sw_sync`: on a machine where
//! the `sw_sync` node exists and the tests run as root, that would create a
//! real timeline. The device is a path that does not exist.

#![forbid(unsafe_code)]

use std::process::{Command, Output};

const DEVICE: &str = "/nonexistent/drm-harness-fence-test";

const FENCE_SCENARIOS: [&str; 5] = [
    "fence-hold",
    "fence-signal",
    "fence-error",
    "fence-badfd",
    "fence-timeout",
];

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", DEVICE])
        .args(args)
        .output()
        .expect("run the harness")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn verdicts(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.starts_with("VERDICT "))
        .map(String::from)
        .collect()
}

/// Refused with a usage error whose first stderr line contains `message`,
/// before anything is printed on stdout.
fn refused(args: &[&str], message: &str) {
    let out = harness(args);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
    let first = stderr.lines().next().unwrap_or("");
    assert!(
        first.starts_with("drm-harness: ") && first.contains(message),
        "{args:?}: first stderr line {first:?}, wanted {message:?}"
    );
    assert!(out.stdout.is_empty(), "{args:?}: {}", stdout(&out));
}

#[test]
fn help_lists_the_fence_scenarios_and_the_group() {
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("--help")
        .output()
        .expect("run drm-harness --help");
    assert!(out.status.success());
    let text = stdout(&out);
    let section = text
        .split("Scenarios:")
        .nth(1)
        .and_then(|rest| rest.split("\nOptions:").next())
        .expect("Scenarios section");
    let starts = |name: &str| {
        section
            .lines()
            .position(|l| l.split_whitespace().next() == Some(name))
    };
    let mut last = starts("all").expect("all listed");
    for name in FENCE_SCENARIOS.iter().chain(["fences"].iter()) {
        let at = starts(name).unwrap_or_else(|| panic!("{name} missing from --help"));
        // Listed after `all` ("all of the above"), in the group's order.
        assert!(at > last, "{name} not after the previous entry");
        last = at;
    }
    for option in [
        "--fence-source",
        "--hold-ms",
        "--repeats",
        "--latch-timeout-ms",
        "not run by all",
    ] {
        assert!(text.contains(option), "{option} missing from --help");
    }
}

#[test]
fn fence_options_are_checked() {
    refused(
        &["--fence-source", "writeback", "fence-hold"],
        "--fence-source: expected auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none",
    );
    refused(
        &["--hold-ms", "0", "fence-hold"],
        "--hold-ms: must be between",
    );
    refused(&["--hold-ms", "x", "fence-hold"], "--hold-ms: not a number");
    refused(
        &["--repeats", "0", "fence-signal"],
        "--repeats: must be between",
    );
    refused(
        &["--repeats", "1001", "fence-signal"],
        "--repeats: must be between",
    );
    refused(
        &[
            "--hold-ms",
            "1000",
            "--latch-timeout-ms",
            "1000",
            "fence-timeout",
        ],
        "--latch-timeout-ms: the first value",
    );
    refused(
        &[
            "--hold-ms",
            "1000",
            "--latch-timeout-ms",
            "500,800",
            "fence-timeout",
        ],
        "--latch-timeout-ms: the second value",
    );
    refused(
        &["--latch-timeout-ms", "1,2,3", "fence-timeout"],
        "--latch-timeout-ms: give BELOW or BELOW,ABOVE",
    );
    refused(&["--fence-source"], "--fence-source needs a value");
}

#[test]
fn fence_options_belong_to_the_fence_scenarios() {
    for (option, value) in [
        ("--fence-source", "none"),
        ("--hold-ms", "100"),
        ("--repeats", "2"),
        ("--latch-timeout-ms", "10"),
    ] {
        for scenario in ["two-planes", "all"] {
            refused(
                &[option, value, scenario],
                &format!("{option} is for the fence scenarios, not {scenario}"),
            );
        }
    }
    refused(
        &["--provoke", "latch-timeout", "fence-timeout"],
        "--provoke is not for the fence scenarios",
    );
    refused(
        &["--producers", "external", "fences"],
        "--producers external is not for the fence scenarios",
    );
}

#[test]
fn without_a_source_a_fenced_scenario_is_blocked_before_the_device() {
    for name in ["fence-hold", "fence-signal", "fence-error", "fence-timeout"] {
        let out = harness(&["--fence-source", "none", name]);
        let text = stdout(&out);
        assert_eq!(out.status.code(), Some(3), "{name}: {text}");
        assert!(
            text.contains("FENCE-SOURCE none reason=not-requested"),
            "{name}: {text}"
        );
        assert_eq!(
            verdicts(&text),
            [format!("VERDICT {name} BLOCKED no fence source")],
            "{name}"
        );
        assert!(!text.contains("FENCE-SIGNAL"), "{name}: {text}");
        assert!(!text.contains("SUMMARY"), "{name}: {text}");
        // The source line comes before the verdict.
        let source = text.find("FENCE-SOURCE").unwrap();
        assert!(source < text.find("VERDICT").unwrap(), "{name}");
    }
}

#[test]
fn the_group_runs_the_five_in_order_and_ends_with_summary() {
    let out = harness(&["--fence-source", "none", "fences"]);
    let text = stdout(&out);
    let v = verdicts(&text);
    assert_eq!(v.len(), 5, "{text}");
    for (line, name) in v.iter().zip(FENCE_SCENARIOS) {
        assert!(line.starts_with(&format!("VERDICT {name} ")), "{line}");
    }
    for i in [0, 1, 2, 4] {
        assert!(v[i].ends_with("BLOCKED no fence source"), "{}", v[i]);
    }
    // fence-badfd needs no source, so it tries the (missing) device.
    assert!(v[3].starts_with("VERDICT fence-badfd FAIL "), "{}", v[3]);
    assert!(
        text.lines()
            .last()
            .is_some_and(|l| l == "SUMMARY passed=0 failed=1 blocked=4"),
        "{text}"
    );
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn frame_layers_is_checked_and_only_for_the_fence_scenarios() {
    refused(
        &["--frame-layers", "3", "fence-hold"],
        "--frame-layers: expected 1 or 2, not 3",
    );
    refused(
        &["fence-hold", "--frame-layers"],
        "--frame-layers needs a value",
    );
    for scenario in ["two-planes", "all", "implicit-hold", "readiness-latch"] {
        refused(
            &["--frame-layers", "1", scenario],
            &format!(
                "--frame-layers is for fence-hold, fence-signal, fence-timeout and fences, \
                 not {scenario}"
            ),
        );
    }
    let out = harness(&["--help"]);
    assert!(stdout(&out).contains("--frame-layers <1|2>"));
}

#[test]
fn one_layer_group_names_the_layers_of_each_scenario_and_keeps_the_verdicts() {
    let out = harness(&["--fence-source", "none", "--frame-layers", "1", "fences"]);
    let text = stdout(&out);
    let layers: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("fence_frame_layers "))
        .collect();
    assert_eq!(
        layers,
        [
            "fence_frame_layers scenario=fence-hold layers=1",
            "fence_frame_layers scenario=fence-signal layers=1",
            "fence_frame_layers scenario=fence-error layers=2",
            "fence_frame_layers scenario=fence-badfd layers=2",
            "fence_frame_layers scenario=fence-timeout layers=1",
        ],
        "{text}"
    );
    // The same verdicts as with two layers: nothing is blocked for the
    // mode before a frame is planned.
    let two = stdout(&harness(&["--fence-source", "none", "fences"]));
    assert_eq!(verdicts(&text), verdicts(&two));
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn the_default_and_frame_layers_2_print_no_layers_line() {
    for args in [
        &["--fence-source", "none", "fences"][..],
        &["--fence-source", "none", "--frame-layers", "2", "fences"][..],
    ] {
        let text = stdout(&harness(args));
        assert!(!text.contains("fence_frame_layers"), "{args:?}: {text}");
        assert_eq!(verdicts(&text).len(), 5, "{args:?}");
    }
}

fn galcore_release(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("galcore-release")
        .args(args)
        .output()
        .expect("run the harness")
}

/// `galcore-release` on a device path that does not exist: one open-failed
/// line, no id line, exit 1; usage errors exit 2; `--help` exits 0. No
/// galcore device is ever opened here.
#[test]
fn galcore_release_exit_codes_without_a_device() {
    let out = galcore_release(&["--device", DEVICE, "--signal-id", "3", "4"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        stdout(&out),
        "galcore_release result=open-failed reason=galcore-not-present step=open errno=2\n"
    );
    for args in [
        &[][..],
        &["--signal-id"][..],
        &["--signal-id", "x"][..],
        &["--signal-id", "3", "--destroy"][..],
    ] {
        let out = galcore_release(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(stdout(&out).is_empty(), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("drm-harness: galcore-release: "), "{err}");
        assert!(err.contains("Usage: drm-harness galcore-release"), "{err}");
    }
    let out = galcore_release(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout(&out).contains("--signal-id <ID>..."));
    // The main help points at it.
    let out = harness(&["--help"]);
    assert!(stdout(&out).contains("drm-harness galcore-release"));
}
