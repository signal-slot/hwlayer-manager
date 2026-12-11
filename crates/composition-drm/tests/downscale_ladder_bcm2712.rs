// Fixture provenance: excerpts quoted verbatim in docs/vc4-hvs-session-rpi5-downscale-2026-11-30.md,
// observed 2026-11-30 (host UTC); see crates/composition-drm/tests/data/bcm2712/downscale-ladder-2026-11-30.txt.
// Host test only: no device is opened and nothing here is a hardware result.
//! `DriverProfile::Vc4Hvs6` downscale claim against the recorded Raspberry Pi 5
//! (BCM2712, HVS6) `downscale_probe` / `downscale_ladder` runs of 2026-11-30
//! (HVS Q1). Evidence tag: *observed* (TEST_ONLY on the board).
//!
//! The recording refused no ratio (no `min_rejected`), so the claim (2x)
//! cannot be contradicted by it: the claim is conservative. Acceptance past
//! 1/31 horizontal came with kernel warnings on the board, so the recording is
//! not a usable range. Only excerpts exist: the data file holds the quoted
//! `RESULT` lines of runs 3 and 4 (planes 83, 107, 272), run 4's steps for
//! plane 107 axis `h`, and runs 5 and 6 for plane 107.

use composition_core::{Capabilities, OutputCaps, OutputId, PlaneCaps, PlaneId, PlaneKind, Size};
use composition_drm::DriverProfile;

const LADDER: &str = include_str!("data/bcm2712/downscale-ladder-2026-11-30.txt");

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    let k = format!("{key}=");
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(k.as_str()))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

/// Downscale ratio of a `SHRINK` (`2.0000`) or `DOWNSCALE` (`1/32`) line, 16.16.
fn ratio(line: &str) -> u32 {
    let r = field(line, "ratio");
    let v: f64 = match r.split_once('/') {
        Some((_, d)) => d.parse().unwrap(),
        None => r.parse().unwrap(),
    };
    (v * 65536.0).round() as u32
}

/// (plane, ratio 16.16, accepted) for every step line.
fn steps() -> Vec<(u32, u32, bool)> {
    LADDER
        .lines()
        .filter(|l| l.starts_with("SHRINK ") || l.starts_with("DOWNSCALE "))
        .map(|l| {
            (
                field(l, "plane").parse().unwrap(),
                ratio(l),
                field(l, "test_only") == "accepted",
            )
        })
        .collect()
}

fn claim(id: u32, kind: PlaneKind) -> u32 {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            ..PlaneCaps::default()
        })
        .unwrap();
    DriverProfile::Vc4Hvs6.apply(&mut caps);
    caps.planes.as_slice()[0]
        .scaling
        .expect("HVS6 profile claims scaling")
        .max_downscale
}

#[test]
fn parser_reads_the_recorded_steps() {
    let s = steps();
    // 14 shrink steps + 18 downscale steps of plane 107.
    assert_eq!(s.len(), 32);
    assert!(s.iter().any(|&(p, r, _)| p == 107 && r == 1920 << 16));
    assert!(s.iter().any(|&(p, r, _)| p == 107 && r == 128 << 16));
}

#[test]
fn recorded_results_have_no_rejection() {
    let results: Vec<_> = LADDER
        .lines()
        .filter(|l| l.starts_with("RESULT "))
        .collect();
    assert_eq!(results.len(), 10);
    for l in results {
        if l.contains("min_rejected=") {
            assert_eq!(field(l, "min_rejected"), "none", "{l}");
        } else {
            assert!(field(l, "max_ratio_both").ends_with('+'), "{l}");
        }
    }
    assert!(steps().iter().all(|s| s.2), "a rung was refused");
}

#[test]
fn hvs6_downscale_claim_lies_within_the_recording() {
    for (id, kind) in [(83, PlaneKind::Primary), (107, PlaneKind::Overlay)] {
        let c = claim(id, kind);
        assert_eq!(c, 2 << 16, "plane {id}: claim is 2x down");
        // The recording accepts well beyond the claim; every rung up to the
        // claim on plane 107 was accepted.
        let max = steps()
            .iter()
            .filter(|s| s.0 == 107 && s.2)
            .map(|s| s.1)
            .max()
            .unwrap();
        assert!(c <= max, "plane {id}: claim {c} past recorded {max}");
    }
}

#[test]
fn no_claimed_ratio_was_refused() {
    let c = claim(107, PlaneKind::Overlay);
    for (p, r, ok) in steps() {
        assert!(r > c || ok, "plane {p} ratio {r} refused");
    }
}
