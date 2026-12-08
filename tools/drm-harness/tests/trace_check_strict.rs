//! `drm-harness trace-check`: `seq` continuity, one leading `hdr`, and byte
//! tolerant reading (docs/trace-format.md 3.2, 3.3, 8).

use std::process::{Command, Output};

const HDR: &str = "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=ms build=\"t\" board=\"t\"";
const C1: &str = "CETRACE v=1 ev=commit seq=1 t=1000300000 at=0 out=0 result=ok sub=1";
const L1: &str = "CETRACE v=1 ev=latched seq=2 t=1016900000 at=0 out=0 sub=1";
const C2: &str = "CETRACE v=1 ev=commit seq=3 t=1017100000 at=0 out=0 result=ok sub=2";

fn check(name: &str, log: &[u8]) -> Output {
    let dir =
        std::env::temp_dir().join(format!("drm-harness-strict-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("log");
    std::fs::write(&file, log).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["trace-check", file.to_str().unwrap()])
        .output()
        .expect("run the harness");
    let _ = std::fs::remove_dir_all(&dir);
    out
}

fn err(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn fails(name: &str, lines: &[&str], want: &str) {
    let out = check(name, (lines.join("\n") + "\n").as_bytes());
    assert_eq!(out.status.code(), Some(1), "{name}: {}", err(&out));
    assert!(out.stdout.is_empty(), "no counts on failure");
    assert!(err(&out).contains(want), "{name}: {}", err(&out));
}

#[test]
fn a_seq_gap_fails() {
    let c2 = C2.replace("seq=3", "seq=4");
    fails(
        "gap",
        &[HDR, C1, L1, &c2],
        "line 4: seq gap: expected seq=3, found seq=4",
    );
}

#[test]
fn a_repeated_seq_fails() {
    fails("dup", &[HDR, C1, C1], "seq gap");
}

#[test]
fn a_missing_hdr_fails() {
    fails("nohdr", &[C1, L1], "before the hdr");
}

#[test]
fn two_hdrs_fail() {
    let hdr2 = HDR.replace("seq=0", "seq=3");
    fails("two", &[HDR, C1, L1, &hdr2], "line 4: second hdr");
}

#[test]
fn a_trace_line_before_the_hdr_fails() {
    fails(
        "before",
        &[C1, HDR, L1],
        "line 1: trace line before the hdr",
    );
}

#[test]
fn a_hdr_that_does_not_start_at_zero_fails() {
    let hdr = HDR.replace("seq=0", "seq=5");
    fails("hdr5", &[&hdr, C1], "expected seq=0, found seq=5");
}

#[test]
fn a_truncated_but_consecutive_trace_passes() {
    // The sink was cut off (A3 KILL): fewer lines, no gap.
    let out = check("trunc", format!("{HDR}\n{C1}\n{L1}\n").as_bytes());
    assert_eq!(out.status.code(), Some(0), "{}", err(&out));
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains("TRACE lines 3\n") && s.contains("TRACE commit 1\n"),
        "{s}"
    );
    // Only the hdr is also a consecutive trace.
    assert_eq!(
        check("hdr-only", format!("{HDR}\n").as_bytes())
            .status
            .code(),
        Some(0)
    );
}

#[test]
fn non_utf8_bytes_on_a_non_trace_line_pass() {
    let mut log = b"boot \xff\xfe\xc3\x28 noise\n".to_vec();
    log.extend_from_slice(format!("{HDR}\n").as_bytes());
    log.extend_from_slice(b"\x80\x81 serial garbage\n");
    log.extend_from_slice(format!("{C1}\n{L1}\n").as_bytes());
    let out = check("noise", &log);
    assert_eq!(out.status.code(), Some(0), "{}", err(&out));
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("TRACE lines 3\n"), "{s}");
}

#[test]
fn non_utf8_bytes_inside_a_trace_line_fail_as_malformed() {
    let mut log = format!("{HDR}\n").into_bytes();
    log.extend_from_slice(b"CETRACE v=1 ev=commit seq=1 \xff\n");
    let out = check("badbyte", &log);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        err(&out).contains("line 2: malformed trace line"),
        "{}",
        err(&out)
    );
}
