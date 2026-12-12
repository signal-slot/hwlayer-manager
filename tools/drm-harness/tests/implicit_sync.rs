//! The implicit-sync scenarios without a DRM device or a fence source:
//! `--help` lists `implicit-hold`, `implicit-override` and the group
//! `implicit`; their selection and group order; BLOCKED `no fence source`
//! before any device is opened; and the verdict logic on synthetic
//! observations. Nothing here is a hardware result.
//!
//! No test uses `--fence-source auto` or `sw_sync`: on a machine where the
//! `sw_sync` node exists and the tests run as root, that would create a real
//! timeline. The device is a path that does not exist.

#![forbid(unsafe_code)]

#[path = "../src/fence_judge.rs"]
#[allow(dead_code)]
mod fence_judge;
#[path = "../src/record.rs"]
#[allow(dead_code)]
mod record;
#[path = "../src/stats.rs"]
#[allow(dead_code)]
mod stats;

use std::process::{Command, Output};

use fence_judge::*;

const DEVICE: &str = "/nonexistent/drm-harness-implicit-test";
const IMPLICIT: [&str; 2] = ["implicit-hold", "implicit-override"];
const FENCES: [&str; 5] = [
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

#[test]
fn help_lists_the_implicit_scenarios_and_the_group_after_fences() {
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
    // The fence entries keep their order; the implicit ones follow them.
    let mut last = starts("all").expect("all listed");
    for name in FENCES
        .iter()
        .chain(["fences"].iter())
        .chain(IMPLICIT.iter())
        .chain(["implicit"].iter())
    {
        let at = starts(name).unwrap_or_else(|| panic!("{name} missing from --help"));
        assert!(at > last, "{name} not after the previous entry");
        last = at;
    }
    assert!(text.contains("implicit-hold and implicit-override"));
}

#[test]
fn without_a_source_each_is_blocked_before_the_device() {
    for name in IMPLICIT {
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
        let source = text.find("FENCE-SOURCE").unwrap();
        assert!(source < text.find("VERDICT").unwrap(), "{name}");
    }
}

#[test]
fn the_group_runs_both_in_order_and_ends_with_summary() {
    let out = harness(&["--fence-source", "none", "implicit"]);
    let text = stdout(&out);
    assert_eq!(
        verdicts(&text),
        [
            "VERDICT implicit-hold BLOCKED no fence source",
            "VERDICT implicit-override BLOCKED no fence source",
        ],
        "{text}"
    );
    assert!(
        text.lines()
            .last()
            .is_some_and(|l| l == "SUMMARY passed=0 failed=0 blocked=2"),
        "{text}"
    );
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn the_fences_group_is_unchanged() {
    let out = harness(&["--fence-source", "none", "fences"]);
    let v = verdicts(&stdout(&out));
    assert_eq!(v.len(), 5);
    for (line, name) in v.iter().zip(FENCES) {
        assert!(line.starts_with(&format!("VERDICT {name} ")), "{line}");
    }
    assert!(!v.iter().any(|l| l.starts_with("VERDICT implicit")));
}

#[test]
fn fence_options_are_accepted_and_others_refused() {
    let out = harness(&[
        "--fence-source",
        "none",
        "--hold-ms",
        "300",
        "implicit-hold",
    ]);
    assert_eq!(out.status.code(), Some(3), "{}", stdout(&out));
    let out = harness(&["--hold-ms", "0", "implicit-hold"]);
    assert_eq!(out.status.code(), Some(2));
    let out = harness(&["--provoke", "latch-timeout", "implicit"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--provoke is not for the fence"));
}

// Verdict logic on synthetic observations.

const HOLD: u64 = 5000;
const LATCH: u64 = 1000;

fn held() -> HoldObservation {
    HoldObservation::default()
}

#[test]
fn blocked_lines() {
    assert_eq!(
        verdict_line("implicit-hold", &blocked_no_import_sync_file()),
        "VERDICT implicit-hold BLOCKED no DMA_BUF_IOCTL_IMPORT_SYNC_FILE"
    );
    assert_eq!(
        verdict_line("implicit-override", &blocked_export("unsupported")),
        "VERDICT implicit-override BLOCKED dma-buf export failed: unsupported"
    );
    assert_eq!(
        verdict_line("implicit-hold", &blocked_no_source()),
        "VERDICT implicit-hold BLOCKED no fence source"
    );
}

#[test]
fn hold_passes_when_held_then_latched() {
    let v = judge_implicit_hold(
        HOLD,
        LATCH,
        ImplicitHoldObservation {
            hold: held(),
            b_dropped: false,
            signal_to_latch_ms: Some(16.5),
        },
    );
    let line = verdict_line("implicit-hold", &v);
    assert!(line.starts_with("VERDICT implicit-hold PASS "), "{line}");
    assert!(
        line.contains("5000 ms") && line.contains("16.500 ms"),
        "{line}"
    );
}

#[test]
fn hold_fails_on_early_latch_release_drop_or_no_latch() {
    let early = HoldObservation {
        b_latched: true,
        b_presented: true,
        a_released: true,
    };
    let released = HoldObservation {
        a_released: true,
        ..held()
    };
    for (obs, expect) in [
        (
            ImplicitHoldObservation {
                hold: early,
                b_dropped: false,
                signal_to_latch_ms: Some(1.0),
            },
            "latched while the implicit write fence was unsignalled",
        ),
        (
            ImplicitHoldObservation {
                hold: released,
                b_dropped: false,
                signal_to_latch_ms: Some(1.0),
            },
            "frame A's buffers released",
        ),
        (
            ImplicitHoldObservation {
                hold: held(),
                b_dropped: true,
                signal_to_latch_ms: None,
            },
            "frame B dropped",
        ),
        (
            ImplicitHoldObservation {
                hold: held(),
                b_dropped: false,
                signal_to_latch_ms: None,
            },
            "not latched within 1000 ms of the signal",
        ),
    ] {
        match judge_implicit_hold(HOLD, LATCH, obs) {
            Verdict::Fail(reason) => assert!(reason.contains(expect), "{reason}"),
            other => panic!("{obs:?}: {other:?}"),
        }
    }
}

#[test]
fn override_passes_only_without_the_wait() {
    let pass = judge_implicit_override(
        HOLD,
        LATCH,
        OverrideObservation {
            commit_to_latch_ms: Some(12.0),
            b_dropped: false,
            signal_to_latch_ms: None,
        },
    );
    let line = verdict_line("implicit-override", &pass);
    assert!(
        line.starts_with("VERDICT implicit-override PASS "),
        "{line}"
    );
    assert!(line.contains("overrides"), "{line}");

    // The kernel waited for the implicit fence: FAIL, and the line says so.
    let waited = judge_implicit_override(
        HOLD,
        LATCH,
        OverrideObservation {
            commit_to_latch_ms: None,
            b_dropped: false,
            signal_to_latch_ms: Some(17.25),
        },
    );
    let line = verdict_line("implicit-override", &waited);
    assert!(
        line.starts_with("VERDICT implicit-override FAIL "),
        "{line}"
    );
    assert!(
        line.contains("waited for the implicit fence") && line.contains("17.250 ms"),
        "{line}"
    );

    for obs in [
        OverrideObservation {
            commit_to_latch_ms: None,
            b_dropped: false,
            signal_to_latch_ms: None,
        },
        OverrideObservation {
            commit_to_latch_ms: Some(3.0),
            b_dropped: true,
            signal_to_latch_ms: None,
        },
    ] {
        assert!(
            matches!(judge_implicit_override(HOLD, LATCH, obs), Verdict::Fail(_)),
            "{obs:?}"
        );
    }
}
