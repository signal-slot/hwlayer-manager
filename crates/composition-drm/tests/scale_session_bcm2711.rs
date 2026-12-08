//! The `Vc4Hvs5` `ScaleLimits` against the recorded reTerminal scale session.
//!
//! Data file: `tests/data/bcm2711/scale-session-2026-11-28.txt`. It holds the
//! `scale_probe` lines quoted in `docs/vc4-hvs-session-cm4-scale-2026-11-28.md`
//! (reTerminal, CM4, BCM2711 HVS5, kernel 6.12.47+rpt-rpi-v8, observed
//! 2026-11-28 host UTC): XR24 linear, destination 960x540, atomic `TEST_ONLY`.
//! Lines are `RESULT plane=.. kind=.. max_upscale_{h,v,both}=F[+]
//! min_downscale=F` and `SCALE plane=.. factor=F test_only=accepted|refused`.
//! A trailing `+` on an upscale means no rejection up to that factor. The
//! quoted block elides 15 overlay lines ("..."), so only planes 91 (primary)
//! and 127 (overlay) are present; the parser skips `#` and other lines.
//!
//! "Accepted" is what the board accepted. The largest accepted upscale and
//! the largest accepted downscale (1 / smallest accepted factor) are taken
//! per plane, and the profile must never claim more. Downscale below 0.5 was
//! not tried, so 2x is the largest *measured*, not a found limit.
//!
//! Follows `scaling_vc4.rs`; no dependency added.

mod common;

use common::recorded;
use composition_core::{PlaneKind, ScaleLimits};
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const SESSION: &str = include_str!("data/bcm2711/scale-session-2026-11-28.txt");
const CM4_PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");

/// Largest accepted factors of one plane, 16.16 fixed point.
#[derive(Default, Debug)]
struct Accepted {
    up: u64,
    down: u64,
}

fn fixed(text: &str) -> u64 {
    let v: f64 = text.trim_end_matches('+').parse().expect(text);
    (v * 65536.0).round() as u64
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

fn parse(text: &str) -> BTreeMap<u32, Accepted> {
    let mut planes: BTreeMap<u32, Accepted> = BTreeMap::new();
    for line in text.lines() {
        let Some(plane) = field(line, "plane").and_then(|p| p.parse::<u32>().ok()) else {
            continue;
        };
        let entry = planes.entry(plane).or_default();
        if line.starts_with("RESULT ") {
            for key in ["max_upscale_h", "max_upscale_v", "max_upscale_both"] {
                entry.up = entry.up.max(fixed(field(line, key).expect(key)));
            }
            if field(line, "downscale") == Some("accepted") {
                let min = fixed(field(line, "min_downscale").expect("min_downscale"));
                entry.down = entry.down.max((1u64 << 32) / min);
            }
        } else if line.starts_with("SCALE ") && field(line, "test_only") == Some("accepted") {
            let f = fixed(field(line, "factor").expect("factor"));
            if f >= 1 << 16 {
                entry.up = entry.up.max(f);
            } else {
                entry.down = entry.down.max((1u64 << 32) / f);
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
        assert!(
            found.is_none() || found == Some(s),
            "limits differ per plane"
        );
        found = Some(s);
    }
    found.expect("a non-cursor plane")
}

#[test]
fn session_parses_to_the_recorded_factors() {
    let planes = parse(SESSION);
    assert_eq!(planes.keys().copied().collect::<Vec<_>>(), [91, 127]);
    // Primary 91 and overlay 127: 960x upscale, 0.5 (2x) downscale.
    for acc in planes.values() {
        assert_eq!(acc.up, 960 << 16);
        assert_eq!(acc.down, 2 << 16);
    }
}

#[test]
fn profile_upscale_claim_is_within_what_was_accepted() {
    let limits = profile_limits();
    for (plane, acc) in parse(SESSION) {
        assert!(
            u64::from(limits.max_upscale) <= acc.up,
            "plane {plane}: claims {} > accepted {}",
            limits.max_upscale,
            acc.up
        );
    }
}

#[test]
fn profile_downscale_claim_is_within_what_was_accepted() {
    let limits = profile_limits();
    for (plane, acc) in parse(SESSION) {
        assert!(
            u64::from(limits.max_downscale) <= acc.down,
            "plane {plane}: claims {} > accepted {}",
            limits.max_downscale,
            acc.down
        );
    }
}

/// The profile claims 64x up (the 2026-11-27 `--max-factor 64` ladder end,
/// `scale_ladder_bcm2711.rs`) and 2x down; this session accepted more
/// upscale (960x) and tried no downscale beyond 2x. Pinned so a change shows
/// up here.
#[test]
fn profile_claims_the_measured_ladder_ends() {
    assert_eq!(
        profile_limits(),
        ScaleLimits {
            max_upscale: 64 << 16,
            max_downscale: 2 << 16,
        }
    );
}

/// Disagreement: the session found no upscale rejection up to 960x, so a
/// profile claiming only 32x is conservative, not wrong. Ignored until
/// profile-tighten decides whether to raise the claim.
#[test]
#[ignore = "HVS5 upscale claim 64x (ladder end) is below the 960x accepted; raise only with a decision"]
fn profile_upscale_claim_equals_the_session_maximum() {
    let max = parse(SESSION).values().map(|a| a.up).max().unwrap();
    assert_eq!(u64::from(profile_limits().max_upscale), max);
}
