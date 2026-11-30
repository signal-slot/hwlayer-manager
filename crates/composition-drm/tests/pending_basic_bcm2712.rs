//! The recorded HVS6 `pending_probe` basic run against the `Vc4Hvs6`
//! `replace_pending` claim.
//!
//! Data: `tests/data/bcm2712/pending-basic-2026-11-29.txt`, the logs quoted in
//! `docs/vc4-hvs-session-rpi5-pending-basic-2026-11-29.md` (Raspberry Pi 5,
//! BCM2712 HVS6, kernel 6.18.50+rpt-rpi-2712, observed 2026-11-29 host UTC):
//! `--flips 8`, `--replace`, `--replace-blocking` and `--cursor-move` runs.
//!
//! Cases: A is the first nonblocking commit (accepted), B the second commit
//! before A's flip event, C an atomic cursor-only commit (not the legacy
//! cursor ioctl).
//!
//! Rule: a refused replace (EBUSY) means `replace_pending == false`.

mod common;

use common::recorded;
use composition_drm::DriverProfile;

const RUN: &str = include_str!("data/bcm2712/pending-basic-2026-11-29.txt");
const RPI5_PROBE: &str = include_str!("data/bcm2712/probe-raw-2026-11-27.txt");

fn section(name: &str) -> Vec<&'static str> {
    let mut on = false;
    let mut out = Vec::new();
    for l in RUN.lines() {
        if let Some(r) = l.strip_prefix("# RUN ") {
            on = r == name;
        } else if on {
            out.push(l);
        }
    }
    out
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

fn find<'a>(lines: &[&'a str], p: &str) -> &'a str {
    lines.iter().find(|l| l.starts_with(p)).copied().expect(p)
}

#[test]
fn flips_run_has_one_event_per_accepted_commit() {
    let lines = section("flips");
    let flips: Vec<_> = lines.iter().filter(|l| l.starts_with("FLIP ")).collect();
    assert_eq!(flips.len(), 8);
    assert!(flips.iter().all(|l| field(l, "commit") == Some("ok")));
    let summary = find(&lines, "SUMMARY flips:");
    assert_eq!(field(summary, "submitted"), Some("8"));
    assert_eq!(field(summary, "events"), Some("8"));
    assert_eq!(field(summary, "missed"), Some("0"));
    assert_eq!(field(summary, "seq_gaps"), Some("0"));
    for l in &flips {
        let seq: u64 = field(l, "seq").unwrap().parse().unwrap();
        let before: u64 = field(l, "vblank_before").unwrap().parse().unwrap();
        assert_eq!(seq, before + 1, "{l}");
    }
    assert!(lines.contains(&"VERDICT pending_probe: DONE"));
}

#[test]
fn replace_run_refuses_b_with_ebusy_and_one_event() {
    let lines = section("replace");
    assert!(find(&lines, "A ").starts_with("A commit=ok fb=684 errno=0"));
    assert!(find(&lines, "B_TEST_ONLY ").starts_with("B_TEST_ONLY commit=ok fb=685 errno=0"));
    let b = find(&lines, "B ");
    assert!(b.starts_with("B commit=EBUSY fb=685 errno=16"), "{b}");
    let ev = find(&lines, "EVENTS ");
    assert_eq!(field(ev, "arrived"), Some("1"));
    assert_eq!(field(ev, "expected"), Some("1"));
    assert_eq!(field(ev, "a_event"), Some("yes"));
    assert_eq!(field(ev, "b_event"), Some("n/a"));
    let counts = find(&lines, "COUNTS ");
    assert_eq!(field(counts, "a_events"), Some("1"));
    assert_eq!(field(counts, "extra_events"), Some("0"));
    assert_eq!(
        lines.iter().filter(|l| l.starts_with("EVENT n=")).count(),
        1
    );
    assert!(find(&lines, "PLANE_FB ").ends_with("shows=A"));
    assert_eq!(
        find(&lines, "VERDICT replace_pending"),
        "VERDICT replace_pending: refused errno=EBUSY"
    );
}

#[test]
fn blocking_b_waits_and_both_commits_latch() {
    let lines = section("replace-blocking");
    let b = find(&lines, "B ");
    assert_eq!(field(b, "commit"), Some("ok"));
    // The blocking ioctl waited for A to latch (about two vblank periods).
    let ret: u64 = field(b, "return_us").unwrap().parse().unwrap();
    assert!(ret > 16_000, "{b}");
    let ev = find(&lines, "EVENTS ");
    assert_eq!(field(ev, "arrived"), Some("2"));
    assert_eq!(field(ev, "b_event"), Some("yes"));
    assert!(find(&lines, "PLANE_FB ").ends_with("shows=B"));
    assert_eq!(
        find(&lines, "VERDICT replace_pending"),
        "VERDICT replace_pending_blocking: accepted"
    );
}

#[test]
fn cursor_move_is_refused_while_pending() {
    let lines = section("cursor-move");
    assert!(find(&lines, "C ").starts_with("C commit=EBUSY plane=657 errno=16"));
    assert_eq!(
        find(&lines, "VERDICT cursor_move_pending"),
        "VERDICT cursor_move_pending: refused errno=EBUSY"
    );
    assert_eq!(field(find(&lines, "EVENTS "), "arrived"), Some("1"));
}

#[test]
fn vc4_hvs6_replace_pending_claim_agrees_with_the_recording() {
    let refused = section("replace")
        .iter()
        .any(|l| l.starts_with("B commit=EBUSY"));
    assert!(refused);
    let mut caps = recorded::load(RPI5_PROBE).expect("fixture loads").caps;
    DriverProfile::Vc4Hvs6.apply(&mut caps);
    assert_eq!(caps.replace_pending, !refused);
    assert!(!caps.replace_pending);
}
