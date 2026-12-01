//! `drm-harness trace-check` on a log that holds two runs (two `hdr` lines).
//!
//! Pinned behaviour, read from `src/trace.rs` `count`: it parses the log line
//! by line with `parse_line` and never looks at `seq`, so a second `hdr`
//! is just one more `hdr` count, `seq` may restart (or not restart) without
//! complaint, and every event count is the SUM across all runs. The
//! subcommand does not split runs (`composition_trace::runs` is not used),
//! so it cannot report per-run counts, and it cannot notice that `seq` of a
//! second run failed to restart. If per-run checking is wanted, that is a
//! change to `src`, which this test deliberately does not make.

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

fn assert_summed(stdout: &str) {
    for (name, want) in [
        ("lines", 12),
        ("hdr", 2),
        ("commit", 4),
        ("commit_ok", 4),
        ("commit_err", 0),
        ("latched", 4),
        ("released", 2),
        ("dropped", 0),
        ("check", 0),
        ("validate", 0),
    ] {
        assert_eq!(printed(stdout, name), want, "{name} in {stdout}");
    }
}

#[test]
fn two_runs_with_seq_restarting_sum_their_counts() {
    let log = format!(
        "{}harness: second run\n{}",
        run_lines(0, 1),
        run_lines(0, 1)
    );
    let (out, stdout) = trace_check("restart.log", &log);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_summed(&stdout);
}

#[test]
fn two_runs_where_seq_does_not_restart_are_accepted_and_summed() {
    // Current behaviour: seq is not checked across or within runs by
    // trace-check, so a second run that continues the first run's numbering
    // (hdr seq=6, events 7..) passes. Arguably wrong: a missing restart
    // would be a sign of two sinks sharing a counter or a damaged log.
    let log = format!("{}{}", run_lines(0, 1), run_lines(6, 7));
    let (out, stdout) = trace_check("continuing.log", &log);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_summed(&stdout);
}

#[test]
fn a_second_run_with_a_malformed_line_fails_the_whole_log() {
    let mut log = run_lines(0, 1);
    log.push_str(&run_lines(0, 1));
    log.push_str("CETRACE v=1 ev=commit seq=99 broken\n");
    let (out, stdout) = trace_check("bad.log", &log);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout.is_empty(), "no counts on a malformed log: {stdout}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("line 13: malformed trace line"), "{err}");
}
