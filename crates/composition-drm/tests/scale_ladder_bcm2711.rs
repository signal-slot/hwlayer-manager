//! The `Vc4Hvs5` `ScaleLimits` against the recorded reTerminal scale ladder.
//!
//! Data: `tests/data/bcm2711/scale-probe-ladder-2026-11-27.txt` (reTerminal
//! CM4, BCM2711 HVS5, kernel 6.12.47+rpt-rpi-v8, observed 2026-11-27 board
//! clock UTC): `scale_probe --max-factor 64` on planes 79 (primary) and 127
//! (overlay), atomic `TEST_ONLY`. Lines are
//! `SCALE plane=.. axis=.. factor=F test_only=accepted|refused ..`.
//! A factor >= 1 is an upscale, a factor < 1 a downscale (1 / F times).
//! Downscale below 0.5 was not tried, so 2x is the largest measured.
//!
//! Rule: the profile claims must lie within the largest accepted ratios, and
//! no ratio at or below the claim may have been refused.

mod common;

use common::recorded;
use composition_core::{PlaneKind, ScaleLimits};
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const LADDER: &str = include_str!("data/bcm2711/scale-probe-ladder-2026-11-27.txt");
const CM4_PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");

#[derive(Default, Debug)]
struct Seen {
    /// Largest accepted upscale, 16.16.
    up: u64,
    /// Largest accepted downscale (1 / smallest accepted factor), 16.16.
    down: u64,
    /// Refused factors in 16.16 (upscale) and as 1/F 16.16 (downscale).
    refused_up: Vec<u64>,
    refused_down: Vec<u64>,
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

fn parse(text: &str) -> BTreeMap<u32, Seen> {
    let mut planes: BTreeMap<u32, Seen> = BTreeMap::new();
    for line in text.lines().filter(|l| l.starts_with("SCALE ")) {
        let plane: u32 = field(line, "plane").expect("plane").parse().expect("id");
        let f: f64 = field(line, "factor").expect("factor").parse().expect("f");
        let ok = match field(line, "test_only").expect("test_only") {
            "accepted" => true,
            "refused" => false,
            other => panic!("unknown verdict {other}"),
        };
        let e = planes.entry(plane).or_default();
        if f >= 1.0 {
            let v = (f * 65536.0).round() as u64;
            if ok {
                e.up = e.up.max(v);
            } else {
                e.refused_up.push(v);
            }
        } else {
            let v = (65536.0 / f).round() as u64;
            if ok {
                e.down = e.down.max(v);
            } else {
                e.refused_down.push(v);
            }
        }
    }
    planes
}

fn profile_limits() -> ScaleLimits {
    let mut caps = recorded::load(CM4_PROBE).expect("probe").caps;
    DriverProfile::Vc4Hvs5.apply(&mut caps);
    let mut found = None;
    for plane in caps.planes.iter().filter(|p| p.kind != PlaneKind::Cursor) {
        let s = plane.scaling.expect("non-cursor plane has scaling");
        assert!(found.is_none() || found == Some(s), "limits differ");
        found = Some(s);
    }
    found.expect("a non-cursor plane")
}

#[test]
fn ladder_parses_both_planes() {
    let planes = parse(LADDER);
    assert_eq!(planes.keys().copied().collect::<Vec<_>>(), [79, 127]);
    for s in planes.values() {
        assert_eq!(s.up, 64 << 16);
        assert_eq!(s.down, 2 << 16);
    }
}

#[test]
fn profile_claims_lie_within_the_accepted_ratios() {
    let l = profile_limits();
    for (plane, s) in parse(LADDER) {
        assert!(u64::from(l.max_upscale) <= s.up, "plane {plane} upscale");
        assert!(u64::from(l.max_downscale) <= s.down, "plane {plane} down");
    }
}

/// Every ladder line classified against the claim: inside means the ratio
/// (upscale F, or downscale 1/F) is at or below the claimed maximum.
///
/// FINDING (for profile-tighten): the recording and the claim disagree at
/// the upscale end. The claim is 32x up / 2x down, but the 2026-11-27 ladder
/// accepted 64x up on both planes (79 and 127, h, v and both), so the 64x
/// rungs lie outside the claim although the kernel accepted them. No factor
/// was refused, and downscale stops at 0.5 (2x), exactly the claim. This test
/// pins the recorded fact; the claim in `src/profile/vc4.rs` is unchanged.
#[test]
fn ladder_factors_against_the_claim() {
    let l = profile_limits();
    let mut accepted_outside = Vec::new();
    let mut refused = 0;
    for line in LADDER.lines().filter(|l| l.starts_with("SCALE ")) {
        let plane: u32 = field(line, "plane").expect("plane").parse().expect("id");
        let f: f64 = field(line, "factor").expect("factor").parse().expect("f");
        let ok = field(line, "test_only") == Some("accepted");
        let (ratio, max) = if f >= 1.0 {
            ((f * 65536.0).round() as u64, u64::from(l.max_upscale))
        } else {
            ((65536.0 / f).round() as u64, u64::from(l.max_downscale))
        };
        let inside = ratio <= max;
        if ok && !inside {
            accepted_outside.push((plane, f));
        }
        if !ok {
            refused += 1;
            assert!(
                !inside,
                "plane {plane}: factor {f} refused inside the claim"
            );
        }
    }
    // Recorded fact: nothing refused, and only the 64x upscale rungs
    // (h, v, both on each plane) were accepted outside the 32x claim.
    assert_eq!(refused, 0);
    assert_eq!(
        accepted_outside,
        [
            (79, 64.0),
            (79, 64.0),
            (79, 64.0),
            (127, 64.0),
            (127, 64.0),
            (127, 64.0)
        ]
    );
}

#[test]
fn no_claimed_ratio_was_refused() {
    let l = profile_limits();
    for (plane, s) in parse(LADDER) {
        assert!(
            s.refused_up.iter().all(|&r| r > u64::from(l.max_upscale)),
            "plane {plane}: a claimed upscale was refused"
        );
        assert!(
            s.refused_down
                .iter()
                .all(|&r| r > u64::from(l.max_downscale)),
            "plane {plane}: a claimed downscale was refused"
        );
    }
}
