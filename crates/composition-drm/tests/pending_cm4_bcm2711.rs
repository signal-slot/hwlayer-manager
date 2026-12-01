//! The recorded HVS5 `pending_probe` run of 2026-11-29 (replace, flips,
//! blocking, cursor-move) against the `Vc4Hvs5` `replace_pending` claim.
//!
//! Data: `tests/data/bcm2711/pending-2026-11-29.txt`, the lines quoted in
//! `docs/vc4-hvs-session-cm4-pending-2026-11-29.md` (reTerminal CM4, BCM2711
//! HVS5, kernel 6.12.47+rpt-rpi-v8, observed 2026-11-29 host UTC). The
//! `replace` section holds three runs, each started by a `# run N` line.
//!
//! The 2026-11-28 basic run is pinned by `pending_basic_bcm2711.rs`.
//!
//! Rule: a refused replace (EBUSY) means `replace_pending == false`. The
//! cursor case C is an atomic nonblocking commit on the cursor plane, also
//! refused with EBUSY, so a cursor move does not bypass a pending commit.

mod common;

use common::recorded;
use composition_drm::DriverProfile;

const RUN: &str = include_str!("data/bcm2711/pending-2026-11-29.txt");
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

/// The runs of a section, split at `# run N` lines (one run if none).
fn runs(name: &str) -> Vec<Vec<&'static str>> {
    let mut out: Vec<Vec<&'static str>> = vec![Vec::new()];
    for l in section(name) {
        if l.starts_with("# run ") {
            out.push(Vec::new());
        } else {
            out.last_mut().unwrap().push(l);
        }
    }
    out.retain(|r| !r.is_empty());
    out
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

fn find(lines: &[&'static str], p: &str) -> &'static str {
    lines.iter().find(|l| l.starts_with(p)).copied().expect(p)
}

fn count(lines: &[&str], p: &str) -> usize {
    lines.iter().filter(|l| l.starts_with(p)).count()
}

#[test]
fn flips_run_has_one_event_per_accepted_commit() {
    let lines = section("flips");
    assert_eq!(count(&lines, "FLIP "), 10);
    assert!(lines
        .iter()
        .filter(|l| l.starts_with("FLIP "))
        .all(|l| field(l, "commit") == Some("ok")));
    let s = find(&lines, "SUMMARY flips:");
    assert_eq!(field(s, "submitted"), Some("10"));
    assert_eq!(field(s, "events"), Some("10"));
    assert_eq!(field(s, "missed"), Some("0"));
    assert_eq!(field(s, "seq_gaps"), Some("0"));
}

#[test]
fn three_replace_runs_refuse_b_with_ebusy_and_one_event() {
    let all = runs("replace");
    assert_eq!(all.len(), 3);
    for lines in &all {
        assert_eq!(field(find(lines, "A "), "errno"), Some("0"));
        // TEST_ONLY passes, the real nonblocking B is EBUSY (errno 16).
        assert_eq!(field(find(lines, "B_TEST_ONLY "), "errno"), Some("0"));
        let b = find(lines, "B ");
        assert_eq!(field(b, "commit"), Some("EBUSY"));
        assert_eq!(field(b, "errno"), Some("16"));
        let ev = find(lines, "EVENTS ");
        assert_eq!(field(ev, "arrived"), Some("1"));
        assert_eq!(field(ev, "expected"), Some("1"));
        assert_eq!(field(ev, "b_event"), Some("n/a"));
        assert_eq!(count(lines, "EVENT n="), 1);
        let c = find(lines, "COUNTS ");
        assert_eq!(field(c, "a_events"), Some("1"));
        assert_eq!(field(c, "extra_events"), Some("0"));
        assert!(find(lines, "PLANE_FB ").ends_with("shows=A"));
        assert_eq!(
            find(lines, "VERDICT replace_pending"),
            "VERDICT replace_pending: refused errno=EBUSY"
        );
    }
}

#[test]
fn blocking_b_waits_for_a_and_gives_two_events() {
    let lines = section("blocking");
    assert_eq!(field(find(&lines, "B "), "commit"), Some("ok"));
    assert_eq!(field(find(&lines, "B "), "errno"), Some("0"));
    // B waited for A: about two 60 Hz frames, far above the 20-30 us refusals.
    let us: u64 = field(find(&lines, "B "), "return_us")
        .unwrap()
        .parse()
        .unwrap();
    assert!((16_000..100_000).contains(&us), "{us}");
    let ev = find(&lines, "EVENTS ");
    assert_eq!(field(ev, "arrived"), Some("2"));
    assert_eq!(field(ev, "expected"), Some("2"));
    assert_eq!(count(&lines, "EVENT n="), 2);
    let c = find(&lines, "COUNTS ");
    assert_eq!(field(c, "a_events"), Some("1"));
    assert_eq!(field(c, "b_events"), Some("1"));
    assert_eq!(field(c, "extra_events"), Some("0"));
    assert!(find(&lines, "PLANE_FB ").ends_with("shows=B"));
    assert_eq!(
        find(&lines, "VERDICT replace_pending_blocking"),
        "VERDICT replace_pending_blocking: accepted"
    );
}

#[test]
fn cursor_move_while_a_is_pending_is_refused_with_ebusy() {
    let lines = section("cursor");
    assert_eq!(field(find(&lines, "CURSOR "), "plane"), Some("677"));
    let c = find(&lines, "C commit=");
    assert_eq!(field(c, "commit"), Some("EBUSY"));
    assert_eq!(field(c, "errno"), Some("16"));
    assert_eq!(field(c, "plane"), Some("677"));
    let ev = find(&lines, "EVENTS ");
    assert_eq!(field(ev, "arrived"), Some("1"));
    assert_eq!(field(ev, "expected"), Some("1"));
    assert_eq!(count(&lines, "EVENT n="), 1);
    assert_eq!(field(find(&lines, "COUNTS "), "extra_events"), Some("0"));
    assert!(find(&lines, "PLANE_FB ").ends_with("shows=A"));
    assert_eq!(
        find(&lines, "VERDICT cursor_move_pending"),
        "VERDICT cursor_move_pending: refused errno=EBUSY"
    );
}

#[test]
fn every_nonblocking_case_refuses_with_ebusy() {
    let refused: Vec<bool> = runs("replace")
        .iter()
        .map(|r| find(r, "B ").contains("errno=16"))
        .chain(std::iter::once(
            find(&section("cursor"), "C commit=").contains("errno=16"),
        ))
        .collect();
    assert_eq!(refused, vec![true; 4]);
}

#[test]
fn vc4_hvs5_replace_pending_claim_agrees_with_the_recording() {
    let refused = runs("replace")
        .iter()
        .all(|r| find(r, "B ").starts_with("B commit=EBUSY"));
    assert!(refused);
    let mut caps = recorded::load(CM4_PROBE).expect("fixture loads").caps;
    DriverProfile::Vc4Hvs5.apply(&mut caps);
    assert_eq!(caps.replace_pending, !refused);
    assert!(!caps.replace_pending);
}
