// Fixture provenance: quoted verbatim in docs/vc4-hvs-session-cm4-downscale-2026-11-30.md,
// observed 2026-11-30 (host UTC); see crates/composition-drm/tests/data/bcm2711/downscale-ladder-2026-11-30.txt.
// Host test only: no device is opened and nothing here is a hardware result.
//! `DriverProfile::Vc4Hvs5` downscale claim against the recorded reTerminal
//! (CM4, BCM2711, HVS5, kernel 6.12.47+rpt-rpi-v8) `downscale_probe` and
//! `downscale_ladder` runs of 2026-11-30 (HVS Q1). Evidence tag: *observed*
//! (TEST_ONLY on the board).
//!
//! The recording refused no ratio on planes 91 (Primary) and 127 (Overlay):
//! `downscale_probe` shrank the destination to one pixel (up to 1920:1) and
//! `downscale_ladder` accepted sources up to 128:1. The claim (2x) therefore
//! lies far inside the recording and cannot be contradicted by it: it is
//! conservative. Acceptance past 1/32 is a 6.12 artefact (the doc reads the
//! scaler field as truncated there), so the recording is not a usable range.
//! The data file holds the doc's quoted lines; the doc elides the PLANE lists.

use composition_core::{Capabilities, OutputCaps, OutputId, PlaneCaps, PlaneId, PlaneKind, Size};
use composition_drm::DriverProfile;

const LADDER: &str = include_str!("data/bcm2711/downscale-ladder-2026-11-30.txt");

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
    DriverProfile::Vc4Hvs5.apply(&mut caps);
    caps.planes.as_slice()[0]
        .scaling
        .expect("HVS5 profile claims scaling")
        .max_downscale
}

#[test]
fn parser_reads_the_recorded_steps() {
    let s = steps();
    // 68 shrink steps (planes 91 and 127) + 27 downscale steps (plane 127).
    assert_eq!(s.len(), 95);
    assert!(s.iter().any(|&(p, r, _)| p == 91 && r == 1920 << 16));
    assert!(s.iter().any(|&(p, r, _)| p == 127 && r == 1920 << 16));
    assert!(s.iter().any(|&(p, r, _)| p == 127 && r == 128 << 16));
}

#[test]
fn recorded_results_have_no_rejection() {
    let results: Vec<_> = LADDER
        .lines()
        .filter(|l| l.starts_with("RESULT "))
        .collect();
    // 17 RESULT lines in run 1, 1 each for planes 91 and 127 in run 2, 2 in run 3.
    assert_eq!(results.len(), 21);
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
fn hvs5_downscale_claim_lies_within_the_recording() {
    for (id, kind) in [(91, PlaneKind::Primary), (127, PlaneKind::Overlay)] {
        let c = claim(id, kind);
        assert_eq!(c, 2 << 16, "plane {id}: claim is 2x down");
        let max = steps()
            .iter()
            .filter(|s| s.0 == id && s.2)
            .map(|s| s.1)
            .max()
            .unwrap();
        assert!(c <= max, "plane {id}: claim {c} past recorded {max}");
    }
}

#[test]
fn no_claimed_ratio_was_refused() {
    let c = claim(127, PlaneKind::Overlay);
    for (p, r, ok) in steps() {
        assert!(r > c || ok, "plane {p} ratio {r} refused");
    }
}
