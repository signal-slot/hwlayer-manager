//! `--pre-revoke-ms` of the revoke scenario, without a DRM device: the option
//! is listed in `--help`, defaults to 0, takes a number, and a value that is
//! not a number is refused with a usage error before any device is opened.
//! The hold itself (`hold_committing`) is unit-tested in `src/revoke_drain.rs`
//! beside the fake engine, because this crate is a binary.

#![forbid(unsafe_code)]

use std::process::{Command, Output};

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--device", "/nonexistent/drm-harness-pre-hold-test"])
        .args(args)
        .output()
        .expect("run the harness")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn help_lists_the_option() {
    let out = harness(&["--help"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &stderr(&out);
    assert!(text.contains("--pre-revoke-ms <N>"), "{text}");
    assert!(text.contains("[default: 0"), "{text}");
}

#[test]
fn non_numbers_are_refused() {
    for bad in ["abc", "-5", "1.5", ""] {
        let out = harness(&["--pre-revoke-ms", bad, "revoke"]);
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(2), "{bad:?}: {err}");
        assert!(
            err.lines().next().unwrap_or("").contains("--pre-revoke-ms"),
            "{bad:?}: {err}"
        );
        assert!(out.stdout.is_empty(), "{bad:?}");
    }
}

#[test]
fn a_missing_value_is_refused() {
    let out = harness(&["revoke", "--pre-revoke-ms"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("--pre-revoke-ms needs a value"));
}

#[test]
fn an_absurd_value_is_refused() {
    let out = harness(&["--pre-revoke-ms", "18446744073709551615", "revoke"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("--pre-revoke-ms: at most"));
}

#[test]
fn valid_values_pass_parsing() {
    // Parsing accepts them: the run then fails at the missing device (exit
    // status other than the usage error 2 and no "--pre-revoke-ms" complaint).
    for good in ["0", "2500", "--pre-revoke-ms=100"] {
        let args: Vec<&str> = if good.starts_with("--") {
            vec![good, "revoke"]
        } else {
            vec!["--pre-revoke-ms", good, "revoke"]
        };
        let out = harness(&args);
        let err = stderr(&out);
        assert!(!err.contains("--pre-revoke-ms"), "{good}: {err}");
        assert!(!err.contains("unknown option"), "{good}: {err}");
    }
}
