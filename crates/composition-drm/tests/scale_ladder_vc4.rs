// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `Vc4Hvs5` / `Vc4Hvs6` `ScaleLimits` against the recorded 2026-11-27
//! `scale_probe --max-factor` ladder and mode-size runs (HVS Q1).
//!
//! Data (observed 2026-11-27, board clock UTC, atomic `TEST_ONLY`, XR24):
//! `tests/data/{bcm2711,bcm2712}/scale-probe-{ladder,modesize}-2026-11-27.txt`.
//! The ladder runs go to 64x, the mode-size runs to 32x, on the primary and
//! one overlay (ladder) or every overlay (mode size). Line format:
//! `SCALE plane=P axis=h|v|both ... factor=F test_only=accepted|refused`,
//! with F > 1 an upscale and F < 1 a downscale (F = 0.5 is a 2x downscale).
//! Planes that scale_probe excluded print no `SCALE` lines.
//!
//! Per direction the test checks every recorded ratio against the claim:
//! a ratio the profile claims must have been accepted (the profile may not be
//! looser than the board), and the recording must not hold accepted ratios
//! beyond the claim (stricter profile): those assertions are `#[ignore]`d
//! with the reason, as in `scale_rk3588.rs`, for the profile-tighten item.

mod common;

use common::recorded;
use composition_core::{PlaneKind, ScaleLimits};
use composition_drm::DriverProfile;

struct Soc {
    name: &'static str,
    profile: DriverProfile,
    probe: &'static str,
    runs: [(&'static str, &'static str); 2],
}

const BCM2711: Soc = Soc {
    name: "bcm2711",
    profile: DriverProfile::Vc4Hvs5,
    probe: include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    runs: [
        (
            "ladder",
            include_str!("data/bcm2711/scale-probe-ladder-2026-11-27.txt"),
        ),
        (
            "modesize",
            include_str!("data/bcm2711/scale-probe-modesize-2026-11-27.txt"),
        ),
    ],
};

const BCM2712: Soc = Soc {
    name: "bcm2712",
    profile: DriverProfile::Vc4Hvs6,
    probe: include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    runs: [
        (
            "ladder",
            include_str!("data/bcm2712/scale-probe-ladder-2026-11-27.txt"),
        ),
        (
            "modesize",
            include_str!("data/bcm2712/scale-probe-modesize-2026-11-27.txt"),
        ),
    ],
};

/// One recorded `SCALE` line.
#[derive(Debug, Clone, Copy)]
struct Step {
    plane: u32,
    /// 16.16 fixed point of the printed factor (>= 1 up, < 1 down).
    factor: u64,
    accepted: bool,
}

impl Step {
    fn is_up(&self) -> bool {
        self.factor >= 1 << 16
    }
    /// The ratio in its own direction, 16.16: factor up, 1/factor down.
    fn ratio(&self) -> u64 {
        if self.is_up() {
            self.factor
        } else {
            (1u64 << 32) / self.factor
        }
    }
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

fn parse(text: &str) -> Vec<Step> {
    let mut out = Vec::new();
    for line in text.lines().filter(|l| l.starts_with("SCALE ")) {
        let factor: f64 = field(line, "factor").expect("factor").parse().unwrap();
        let verdict = field(line, "test_only").expect("test_only");
        assert!(matches!(verdict, "accepted" | "refused"), "{line}");
        out.push(Step {
            plane: field(line, "plane").expect("plane").parse().unwrap(),
            factor: (factor * 65536.0).round() as u64,
            accepted: verdict == "accepted",
        });
    }
    out
}

fn limits(soc: &Soc) -> ScaleLimits {
    let mut caps = recorded::load(soc.probe).expect("probe").caps;
    soc.profile.apply(&mut caps);
    let mut found = None;
    for plane in caps.planes.iter().filter(|p| p.kind != PlaneKind::Cursor) {
        let s = plane.scaling.expect("non-cursor plane has scaling");
        assert!(found.is_none() || found == Some(s), "limits differ");
        found = Some(s);
    }
    found.expect("a non-cursor plane")
}

fn steps(soc: &Soc) -> Vec<(&'static str, Step)> {
    soc.runs
        .iter()
        .flat_map(|(run, text)| parse(text).into_iter().map(move |s| (*run, s)))
        .collect()
}

fn claim(l: ScaleLimits, up: bool) -> u64 {
    u64::from(if up { l.max_upscale } else { l.max_downscale })
}

/// Every recorded ratio at or below the claim was accepted.
fn claimed_ratios_were_accepted(soc: &Soc, up: bool) {
    let c = claim(limits(soc), up);
    let all = steps(soc);
    let in_dir: Vec<_> = all.iter().filter(|(_, s)| s.is_up() == up).collect();
    assert!(!in_dir.is_empty(), "{}: no recorded steps", soc.name);
    for (run, s) in in_dir {
        if s.ratio() <= c {
            assert!(
                s.accepted,
                "{} {run} plane {}: claims {} but ratio {} was refused",
                soc.name,
                s.plane,
                c,
                s.ratio()
            );
        }
    }
}

/// The recording holds no accepted ratio beyond the claim.
fn claim_reaches_largest_accepted(soc: &Soc, up: bool) {
    let c = claim(limits(soc), up);
    let max = steps(soc)
        .iter()
        .filter(|(_, s)| s.is_up() == up && s.accepted)
        .map(|(_, s)| s.ratio())
        .max()
        .expect("accepted step");
    assert!(c >= max, "{}: claim {c} < accepted {max}", soc.name);
}

#[test]
fn recordings_parse() {
    for soc in [&BCM2711, &BCM2712] {
        let ladder = parse(soc.runs[0].1);
        // 2 planes x 3 axes x (12 up + 3 down) = 90 lines.
        assert_eq!(ladder.len(), 90, "{}", soc.name);
        assert!(ladder.iter().all(|s| s.accepted), "{}", soc.name);
        assert_eq!(ladder.iter().map(Step::ratio).max(), Some(64 << 16));
        let mode = parse(soc.runs[1].1);
        assert!(mode.iter().all(|s| s.accepted), "{}", soc.name);
        assert_eq!(mode.iter().map(Step::ratio).max(), Some(32 << 16));
        // Largest recorded downscale is 2x.
        let down = mode.iter().chain(&ladder).filter(|s| !s.is_up());
        assert_eq!(down.map(Step::ratio).max(), Some(2 << 16));
    }
}

#[test]
fn hvs5_upscale_claim_was_accepted() {
    claimed_ratios_were_accepted(&BCM2711, true);
}

#[test]
fn hvs5_downscale_claim_was_accepted() {
    claimed_ratios_were_accepted(&BCM2711, false);
}

#[test]
fn hvs6_upscale_claim_was_accepted() {
    claimed_ratios_were_accepted(&BCM2712, true);
}

#[test]
fn hvs6_downscale_claim_was_accepted() {
    claimed_ratios_were_accepted(&BCM2712, false);
}

#[test]
fn hvs5_downscale_claim_reaches_largest_accepted() {
    claim_reaches_largest_accepted(&BCM2711, false);
}

#[test]
fn hvs6_downscale_claim_reaches_largest_accepted() {
    claim_reaches_largest_accepted(&BCM2712, false);
}

#[test]
fn claims_today() {
    for soc in [&BCM2711, &BCM2712] {
        assert_eq!(
            limits(soc),
            ScaleLimits {
                max_upscale: 32 << 16,
                max_downscale: 2 << 16
            },
            "{}",
            soc.name
        );
    }
}

#[test]
#[ignore = "profile-tighten: HVS5 upscale claim 32x is below the 64x the ladder accepted (no refusal seen)"]
fn hvs5_upscale_claim_reaches_largest_accepted() {
    claim_reaches_largest_accepted(&BCM2711, true);
}

#[test]
#[ignore = "profile-tighten: HVS6 upscale claim 32x is below the 64x the ladder accepted (no refusal seen)"]
fn hvs6_upscale_claim_reaches_largest_accepted() {
    claim_reaches_largest_accepted(&BCM2712, true);
}
