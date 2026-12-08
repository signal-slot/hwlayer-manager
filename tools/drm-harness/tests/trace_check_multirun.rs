//! `drm-harness trace-check` on a log that holds two runs (two `hdr` lines).
//!
//! Pinned behaviour: `trace-check` expects exactly one run, so a second `hdr`
//! is an error (exit 1). It does not split runs.

use std::path::PathBuf;
use std::process::{Command, Output};

const HDR: &str = "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=ms build=\"t\" board=\"t\"";

/// One run: hdr, then commit/latched twice and one release, `seq` from 0.
/// With `first_seq` > 1 the event lines continue a previous run's numbering.
fn run_lines(hdr_seq: u64, first_seq: u64) -> String {
    let hdr = HDR.replace("seq=0", &format!("seq={hdr_seq}"));
    let ev = [
        "commit t=1000300000 at=0 out=0 result=ok sub=1",
        "latched t=1016900000 at=0 out=0 sub=1",
        "commit t=1017100000 at=0 out=0 result=ok sub=2",
        "latched t=1033600000 at=0 out=0 sub=2",
        "released t=1033600000 at=0 buf=1 sub=1",
    ];
    let mut s = format!("{hdr}\n");
    for (i, e) in ev.iter().enumerate() {
        let (name, rest) = e.split_once(' ').unwrap();
        s.push_str(&format!(
            "CETRACE v=1 ev={name} seq={} {rest}\n",
            first_seq + i as u64
        ));
    }
    s
}

fn trace_check(name: &str, log: &str) -> (Output, String) {
    let dir = std::env::temp_dir().join(format!(
        "drm-harness-multirun-{}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file: PathBuf = dir.join(name);
    std::fs::write(&file, log).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["trace-check", file.to_str().unwrap()])
        .output()
        .expect("run the harness");
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    (out, stdout)
}

fn printed(stdout: &str, name: &str) -> u64 {
    stdout
        .lines()
        .find_map(|l| {
            let mut w = l.split_whitespace();
            (w.next() == Some("TRACE") && w.next() == Some(name)).then(|| w.next()?.parse().ok())?
        })
        .unwrap_or_else(|| panic!("no TRACE {name} line in {stdout:?}"))
}

#[test]
fn two_runs_in_one_log_are_rejected_at_the_second_hdr() {
    // A log holds exactly one run: a second hdr fails, whether or not its
    // seq restarts. (Split a multi-run log before checking it.)
    for (name, second) in [
        ("restart.log", run_lines(0, 1)),
        ("continuing.log", run_lines(6, 7)),
    ] {
        let log = format!("{}harness: second run\n{second}", run_lines(0, 1));
        let (out, stdout) = trace_check(name, &log);
        assert_eq!(out.status.code(), Some(1), "{name}");
        assert!(stdout.is_empty(), "no counts: {stdout}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("line 8: second hdr"), "{err}");
    }
}

#[test]
fn one_run_is_counted() {
    let (out, stdout) = trace_check("one.log", &run_lines(0, 1));
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(printed(&stdout, "hdr"), 1);
    assert_eq!(printed(&stdout, "commit"), 2);
    assert_eq!(printed(&stdout, "latched"), 2);
    assert_eq!(printed(&stdout, "released"), 1);
}
