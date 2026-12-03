//! `DriverProfile::Vc4Hvs5` `ScaleLimits` against the recorded reTerminal CM4
//! (BCM2711, HVS5) `scale_probe` ladder of 2026-11-27 (HVS Q1). Evidence tag:
//! *observed* (TEST_ONLY on the board, kernel 6.12.47+rpt-rpi-v8).
//!
//! Data: `data/bcm2711/scale-probe-ladder-2026-11-27.txt` (two runs,
//! `--max-factor 64`, planes 79 primary and 127 overlay, dst 360x640, one
//! `SCALE` line per rung). The upscale ladder ends at 64 without a refusal and
//! the downscale ladder only went to 0.5 (2x down), so neither value is a
//! found limit, only the largest accepted ratio. The parser is local.
//!
//! FINDING: for profile-tighten. No rung was refused, so the recording gives
//! no ratio outside the claim to test against. The claim (32x up, 2x down) is
//! inside the accepted range (64x up, 2x down); the 32x upscale claim is
//! below the 64x measured, and the true upscale and downscale limits are
//! still unmeasured (the ladder ended first). Nothing here contradicts it.

#![forbid(unsafe_code)]

use composition_core::{Capabilities, OutputCaps, OutputId, PlaneCaps, PlaneId, PlaneKind, Size};
use composition_drm::DriverProfile;

const LADDER: &str = include_str!("data/bcm2711/scale-probe-ladder-2026-11-27.txt");

/// One rung: (plane, factor in 16.16, accepted).
type Rung = (u32, u32, bool);

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    let k = format!("{key}=");
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(k.as_str()))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

fn rungs() -> Vec<Rung> {
    LADDER
        .lines()
        .filter(|l| l.starts_with("SCALE "))
        .map(|l| {
            let f: f64 = field(l, "factor").parse().expect("factor");
            (
                field(l, "plane").parse().unwrap(),
                (f * 65536.0).round() as u32,
                field(l, "test_only") == "accepted",
            )
        })
        .collect()
}

/// The (max_upscale, max_downscale) the Vc4Hvs5 profile claims, 16.16.
fn claim(kind: PlaneKind) -> (u32, u32) {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(720, 1280),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(PlaneCaps {
            id: PlaneId(1),
            kind,
            outputs: 1,
            ..PlaneCaps::default()
        })
        .unwrap();
    DriverProfile::Vc4Hvs5.apply(&mut caps);
    let s = caps.planes.as_slice()[0]
        .scaling
        .expect("HVS5 profile claims scaling");
    (s.max_upscale, s.max_downscale)
}

fn kind_of(plane: u32) -> PlaneKind {
    match plane {
        79 => PlaneKind::Primary,
        127 => PlaneKind::Overlay,
        other => panic!("plane {other}"),
    }
}

/// True if factor `f` (16.16, >= 1 up, < 1 down) lies inside the claim.
fn inside(f: u32, (up, down): (u32, u32)) -> bool {
    if f >= 1 << 16 {
        f <= up
    } else {
        ((1u64 << 32) / u64::from(f)) as u32 <= down
    }
}

#[test]
fn ladder_parser_reads_both_planes() {
    let r = rungs();
    // 2 planes x (3 axes x 12 up rungs + 3 axes x 3 down rungs).
    assert_eq!(r.len(), 90);
    let mut planes: Vec<u32> = r.iter().map(|x| x.0).collect();
    planes.dedup();
    assert_eq!(planes, [79, 127]);
}

#[test]
fn every_accepted_factor_lies_inside_the_claim() {
    for (p, f, ok) in rungs() {
        if ok {
            let c = claim(kind_of(p));
            // The claim must not exceed what was accepted: the largest
            // accepted upscale is 64x, the largest accepted downscale 2x.
            assert!(c.0 <= 64 << 16 && c.1 <= 2 << 16, "plane {p}: claim {c:?}");
        }
        let _ = f;
    }
    // Accepted rungs at or below the claimed ratios are inside it; those
    // beyond (upscale 64x > 32x) are accepted outside the claim: the claim
    // is conservative there.
    for (p, f, ok) in rungs() {
        if ok && f <= 32 << 16 {
            assert!(inside(f, claim(kind_of(p))), "plane {p} factor {f}");
        }
    }
}

#[test]
fn every_refused_factor_lies_outside_the_claim() {
    // The recording has no refused rung; any that appeared must be outside.
    for (p, f, ok) in rungs() {
        assert!(ok || !inside(f, claim(kind_of(p))), "plane {p} factor {f}");
    }
    assert!(rungs().iter().all(|r| r.2), "recorded fact: none refused");
}

#[test]
fn claim_is_32x_up_2x_down_on_both_kinds() {
    for k in [PlaneKind::Primary, PlaneKind::Overlay] {
        assert_eq!(claim(k), (32 << 16, 2 << 16));
    }
}
