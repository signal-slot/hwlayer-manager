//! The recorded RK3588 `kms_sweep combos` TEST_ONLY runs (NanoPC-T6,
//! 2026-11-27, observed) against `DriverProfile::Rk3588Vop2` (RK Q4).
//!
//! Fixtures: `sweep-combos-2026-11-27.txt` (unscaled) and
//! `sweep-combos-scaled-2026-11-27.txt` (three runs, v 2x, h 2x, h 0.5).
//! Both were run with `--max 8` on a CRTC with 7 usable planes, so the
//! sweep stopped at k = 7: **eight windows were not tried in this
//! recording**. RK Q4 (are eight simultaneous windows possible) stays open
//! for the t6-sweep-session-b session; what is asserted here is only what
//! the recording shows: at most four windows accepted, k >= 5 refused with
//! EINVAL on every set tried.
//!
//! Profile side: `Rk3588Vop2` adds one resource group over every plane with
//! capacity 4, which equals the recorded maximum, so it claims no more
//! simultaneous planes than were accepted. `profile_socs.rs` tests the
//! planner on that group; this file pins the equality with the recording.
//!
//! Host test of recorded data only; not hardware evidence for M1, M2 or M3.

mod common;

use common::recorded;
use composition_drm::DriverProfile;

const UNSCALED: &str = include_str!("data/rk3588/sweep-combos-2026-11-27.txt");
const SCALED: &str = include_str!("data/rk3588/sweep-combos-scaled-2026-11-27.txt");
const PROBE: &str = include_str!("data/rk3588/probe-raw-2026-11-27.txt");

#[derive(Debug)]
struct Combo {
    run: usize,
    k: usize,
    planes: Vec<u32>,
    scale: String,
    result: String,
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

/// Parses COMBO lines; the run number counts `## run` separators.
fn parse(text: &str) -> (Vec<Combo>, Vec<usize>) {
    let mut run = 0;
    let mut combos = Vec::new();
    let mut maxes = Vec::new();
    for line in text.lines() {
        if line.starts_with("## run") {
            run += 1;
        } else if line.starts_with("COMBO_MAX") {
            maxes.push(field(line, "accepted_k=").parse().unwrap());
        } else if line.starts_with("COMBO ") {
            combos.push(Combo {
                run,
                k: field(line, "k=").parse().unwrap(),
                planes: field(line, "planes=")
                    .split(',')
                    .map(|p| p.parse().unwrap())
                    .collect(),
                scale: field(line, "scale=").to_string(),
                result: field(line, "result=").to_string(),
            });
        }
    }
    (combos, maxes)
}

fn all() -> Vec<Combo> {
    let mut v = parse(UNSCALED).0;
    v.extend(parse(SCALED).0);
    v
}

fn largest_accepted<'a>(combos: impl IntoIterator<Item = &'a Combo>) -> usize {
    combos
        .into_iter()
        .filter(|c| c.result == "ok")
        .map(|c| c.k)
        .max()
        .unwrap_or(0)
}

#[test]
fn recording_accepts_at_most_four_windows() {
    let (u, u_max) = parse(UNSCALED);
    let (s, s_max) = parse(SCALED);
    assert_eq!(u_max, [4]);
    assert_eq!(s_max, [4, 4, 4]);
    assert_eq!(largest_accepted(&u), 4);
    for run in 1..=3 {
        assert_eq!(
            largest_accepted(s.iter().filter(|c| c.run == run)),
            4,
            "run {run}"
        );
    }
    // Every set of k = 1..=4 was accepted, not only one.
    for c in all() {
        if c.k <= 4 {
            assert_eq!(c.result, "ok", "{c:?}");
        }
    }
}

#[test]
fn refusals_are_einval_from_five_windows_up() {
    let mut refused = 0;
    for c in all() {
        assert_eq!(c.planes.len(), c.k, "{c:?}");
        if c.k >= 5 {
            assert_eq!(c.result, "EINVAL", "{c:?}");
            refused += 1;
        }
    }
    // 15 + 6 + 1 sets for k = 5, 6, 7 in the unscaled run and in each of
    // the three scaled runs.
    assert_eq!(refused, 22 * 4);
    let (s, _) = parse(SCALED);
    let mut scales: Vec<&str> = s.iter().map(|c| c.scale.as_str()).collect();
    scales.sort();
    scales.dedup();
    assert_eq!(scales, ["0.5000x1.0000", "1.0000x2.0000", "2.0000x1.0000"]);
}

#[test]
fn eight_windows_were_not_tried() {
    // Seven usable planes, so k = 8 cannot be formed; the sweep ended at 7.
    // Q4 stays open for t6-sweep-session-b.
    assert_eq!(all().iter().map(|c| c.k).max(), Some(7));
    for text in [UNSCALED, SCALED] {
        assert!(text.contains("NOTE --max 8 is more than the 7 usable planes"));
        assert!(text.contains("CANDIDATES 33,45,51,57,63,69,75 primary 33"));
    }
}

#[test]
fn profile_claims_no_more_than_the_recording_accepted() {
    let recorded_max = largest_accepted(&all());
    let mut caps = recorded::load(PROBE).expect("probe dump loads").caps;
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    let groups = caps.resource_groups.as_slice();
    assert_eq!(groups.len(), 1);
    let claimed = groups[0].capacity as usize;
    // No gap today: the claim equals the recorded maximum. If a later change
    // raises it (for instance after the eight-window session), this must be
    // edited together with the evidence.
    assert!(
        claimed <= recorded_max,
        "claims {claimed}, recorded {recorded_max}"
    );
    assert_eq!(claimed, 4);
}
