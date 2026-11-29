//! The recorded HVS5 `pending_probe` basic run against the `Vc4Hvs5`
//! `replace_pending` claim.
//!
//! Data: `tests/data/bcm2711/pending-basic-2026-11-28.txt`, the lines quoted in
//! `docs/vc4-hvs-session-cm4-pending-basic-2026-11-28.md` (reTerminal CM4,
//! BCM2711 HVS5, kernel 6.12.47+rpt-rpi-v8, observed 2026-11-28 host UTC):
//! a `--flips 30` run and a `--replace` run.
//!
//! Cases of the replace run: A is the first nonblocking commit (accepted),
//! B is the second commit before A's flip event. Case C of `pending_probe`
//! (cursor move) is an atomic `NONBLOCK | PAGE_FLIP_EVENT` commit, not a
//! legacy cursor ioctl; it was not part of this recording, so no C line is
//! asserted here.
//!
//! Rule: a refused replace (EBUSY) means `replace_pending == false`.

mod common;

use common::recorded;
use composition_drm::DriverProfile;

const RUN: &str = include_str!("data/bcm2711/pending-basic-2026-11-28.txt");
const CM4_PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");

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

#[test]
fn flips_run_has_one_event_per_accepted_commit() {
    let lines = section("flips");
    let flips: Vec<_> = lines.iter().filter(|l| l.starts_with("FLIP ")).collect();
    assert_eq!(flips.len(), 30);
    assert!(flips.iter().all(|l| field(l, "commit") == Some("ok")));
    let summary = lines
        .iter()
        .find(|l| l.starts_with("SUMMARY flips:"))
        .expect("summary");
    assert_eq!(field(summary, "submitted"), Some("30"));
    assert_eq!(field(summary, "events"), Some("30"));
    assert_eq!(field(summary, "missed"), Some("0"));
    assert_eq!(field(summary, "seq_gaps"), Some("0"));
    // One event per accepted commit, each one vblank after the counter read.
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
    let find = |p: &str| lines.iter().find(|l| l.starts_with(p)).copied().expect(p);
    // A accepted; B passes TEST_ONLY but the real nonblocking commit is EBUSY.
    assert_eq!(find("A "), "A commit=ok fb=728");
    assert_eq!(find("B_TEST_ONLY "), "B_TEST_ONLY commit=ok fb=729");
    assert_eq!(find("B "), "B commit=EBUSY fb=729");
    // One accepted commit (A) gives one event; B queued nothing.
    let ev = find("EVENTS ");
    assert_eq!(field(ev, "arrived"), Some("1"));
    assert_eq!(field(ev, "expected"), Some("1"));
    assert_eq!(field(ev, "a_event"), Some("yes"));
    assert_eq!(field(ev, "b_event"), Some("n/a"));
    assert_eq!(
        lines.iter().filter(|l| l.starts_with("EVENT n=")).count(),
        1
    );
    assert!(find("PLANE_FB ").ends_with("shows=A"));
    assert_eq!(
        find("VERDICT replace_pending"),
        "VERDICT replace_pending: refused errno=EBUSY"
    );
}

#[test]
fn vc4_hvs5_replace_pending_claim_agrees_with_the_recording() {
    let refused = section("replace")
        .iter()
        .any(|l| l.starts_with("B commit=EBUSY"));
    assert!(refused);
    let mut caps = recorded::load(CM4_PROBE).expect("fixture loads").caps;
    DriverProfile::Vc4Hvs5.apply(&mut caps);
    // A refused replace (EBUSY) means replace_pending is false.
    assert_eq!(caps.replace_pending, !refused);
    assert!(!caps.replace_pending);
}
