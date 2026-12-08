//! The recorded NanoPC-T6 `pending_probe` overlay run (RK Q9) against the
//! `Rk3588Vop2` `replace_pending` claim.
//!
//! Data: `tests/data/rk3588/pending-commit-2026-11-30.txt`, the logs quoted in
//! `docs/rk3588-vop2-session-commit-2026-11-30.md` (NanoPC-T6, RK3588 VOP2,
//! kernel 6.18.55-current-rockchip64, observed 2026-11-30 host UTC): `--flips 60`
//! (the doc shortens FLIP lines 5 to 59 to the six slow ones), `--replace` and
//! `--replace-blocking`.
//!
//! Claim: the profile does not set `replace_pending`; it stays as the reader
//! reports it (`false`). A refused replace (EBUSY) means `false`.

mod common;

use common::recorded;
use composition_drm::DriverProfile;

const RUN: &str = include_str!("data/rk3588/pending-commit-2026-11-30.txt");
const PROBE: &str = include_str!("data/rk3588/probe-raw-2026-11-27.txt");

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
fn flips_run_one_event_per_commit_with_six_slow_flips() {
    let lines = section("flips");
    let s = find(&lines, "SUMMARY flips:");
    assert_eq!(field(s, "submitted"), Some("60"));
    assert_eq!(field(s, "events"), Some("60"));
    assert_eq!(field(s, "missed"), Some("0"));
    assert_eq!(field(s, "seq_gaps"), Some("6"));
    let flips: Vec<_> = lines.iter().filter(|l| l.starts_with("FLIP ")).collect();
    assert!(!flips.is_empty());
    for l in &flips {
        assert_eq!(field(l, "commit"), Some("ok"), "{l}");
        assert_eq!(field(l, "errno"), Some("0"), "{l}");
        let seq: u64 = field(l, "seq").unwrap().parse().unwrap();
        let after: u64 = field(l, "vblank_after").unwrap().parse().unwrap();
        assert_eq!(seq, after, "{l}");
    }
    // The six slow flips (n = 3, 15, 26, 37, 48, 60) block the ioctl a frame
    // and take two frames to the event; the quoted ones are all of that kind
    // except n = 1, 2, 4.
    for n in ["3", "15", "26", "37", "48", "60"] {
        let l = flips.iter().find(|l| field(l, "n") == Some(n)).expect(n);
        let ret: u64 = field(l, "return_us").unwrap().parse().unwrap();
        let ev: u64 = field(l, "submit_to_event_us").unwrap().parse().unwrap();
        assert!(ret > 16_000 && ev > 33_000, "{l}");
    }
    assert!(lines.contains(&"VERDICT pending_probe: DONE"));
}

#[test]
fn replace_run_refuses_b_with_ebusy_and_a_keeps_its_event() {
    let lines = section("replace");
    assert!(find(&lines, "A ").starts_with("A commit=ok"));
    // TEST_ONLY of B is accepted while A is pending; the real B is not.
    assert!(find(&lines, "B_TEST_ONLY ").starts_with("B_TEST_ONLY commit=ok"));
    assert!(find(&lines, "B ").starts_with("B commit=EBUSY fb=96 errno=16"));
    let ev = find(&lines, "EVENTS ");
    assert_eq!(field(ev, "arrived"), Some("1"));
    assert_eq!(field(ev, "a_event"), Some("yes"));
    assert_eq!(field(ev, "b_event"), Some("n/a"));
    assert_eq!(field(find(&lines, "COUNTS "), "extra_events"), Some("0"));
    assert!(find(&lines, "PLANE_FB ").ends_with("shows=A"));
    assert_eq!(
        find(&lines, "VERDICT replace_pending"),
        "VERDICT replace_pending: refused errno=EBUSY"
    );
}

#[test]
fn blocking_b_waits_two_frames_and_both_commits_latch() {
    let lines = section("replace-blocking");
    let b = find(&lines, "B ");
    assert_eq!(field(b, "commit"), Some("ok"));
    let ret: u64 = field(b, "return_us").unwrap().parse().unwrap();
    assert!(ret > 33_000, "{b}");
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
fn rk3588_replace_pending_claim_agrees_with_the_recording() {
    let refused = section("replace")
        .iter()
        .any(|l| l.starts_with("B commit=EBUSY"));
    assert!(refused);
    let mut caps = recorded::load(PROBE).expect("fixture loads").caps;
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    assert_eq!(caps.replace_pending, !refused);
    assert!(!caps.replace_pending);
}
