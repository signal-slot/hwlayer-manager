//! `Rk3588Vop2` `ScaleLimits` against the recorded NanoPC-T6 `scale_probe`
//! runs (observed 2026-11-27, kernel 6.18.55-current-rockchip64).
//!
//! Plane 33 is the Cluster class and plane 57 the Esmart class (named in
//! `scale-probe-classes-2026-11-27.txt`; the other two recordings probe the
//! same planes among others). A `SCALE` row has `factor` > 1 for an upscale
//! (source smaller than destination) and < 1 for a downscale.
//!
//! Asserted per class and per recording: the claimed upscale was accepted at
//! its own ratio, and no row at a ratio inside the claim (up or down) was
//! refused. The recordings only probe downscale down to 0.5, so the claimed
//! 8x downscale is *not refused* there, not shown accepted.

use composition_core::{
    Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Size, Zpos,
};
use composition_drm::DriverProfile;

const CLASSES: &str = include_str!("data/rk3588/scale-probe-classes-2026-11-27.txt");
const ALL: &str = include_str!("data/rk3588/scale-probe-2026-11-27.txt");
const MODESIZE: &str = include_str!("data/rk3588/scale-probe-modesize-2026-11-27.txt");

const AFBC: Modifier = Modifier(0x0800_0000_0000_0001);
const CLUSTER_PLANE: u32 = 33;
const ESMART_PLANE: u32 = 57;

struct Row {
    plane: u32,
    factor: f64,
    accepted: bool,
}

fn rows(text: &str) -> Vec<Row> {
    let field = |l: &str, k: &str| {
        l.split_whitespace()
            .find_map(|w| w.strip_prefix(k))
            .map(str::to_owned)
    };
    text.lines()
        .filter(|l| l.starts_with("SCALE "))
        .map(|l| Row {
            plane: field(l, "plane=").unwrap().parse().unwrap(),
            factor: field(l, "factor=").unwrap().parse().unwrap(),
            accepted: field(l, "test_only=").unwrap() == "accepted",
        })
        .collect()
}

/// (max_upscale, max_downscale) as plain ratios, for `plane`'s class.
fn claim(plane_id: u32, modifier: Modifier) -> (f64, f64) {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(plane_id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 7 },
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier {
            format: PixelFormat::XRGB8888,
            modifier,
        })
        .unwrap();
    caps.planes.push(plane).unwrap();
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    let s = caps.planes.as_slice()[0].scaling.expect("scaling set");
    (
        f64::from(s.max_upscale) / 65536.0,
        f64::from(s.max_downscale) / 65536.0,
    )
}

fn check(text: &str, plane: u32, modifier: Modifier) {
    let (up, down) = claim(plane, modifier);
    let rows: Vec<Row> = rows(text)
        .into_iter()
        .filter(|r| r.plane == plane)
        .collect();
    assert!(!rows.is_empty(), "no rows for plane {plane}");
    let eps = 1e-9;
    // Largest upscale the class accepted covers the claim.
    let best_up = rows
        .iter()
        .filter(|r| r.accepted && r.factor >= 1.0)
        .fold(1.0_f64, |m, r| m.max(r.factor));
    assert!(
        best_up + eps >= up,
        "plane {plane}: claims {up}x up, recording accepted only {best_up}x"
    );
    // No refused row inside the claimed range.
    for r in rows.iter().filter(|r| !r.accepted) {
        assert!(
            r.factor > up + eps || (r.factor < 1.0 && r.factor + eps < 1.0 / down),
            "plane {plane}: claimed ratio {} refused (claim {up}x up, {down}x down)",
            r.factor
        );
    }
    // Downscale probing reached 0.5 and was accepted throughout.
    assert!(rows.iter().any(|r| r.factor <= 0.5 + eps && r.accepted));
}

#[test]
fn cluster_claims_hold_in_class_run() {
    check(CLASSES, CLUSTER_PLANE, AFBC);
}

#[test]
fn esmart_claims_hold_in_class_run() {
    check(CLASSES, ESMART_PLANE, Modifier::LINEAR);
}

#[test]
fn cluster_claims_hold_in_all_planes_run() {
    check(ALL, CLUSTER_PLANE, AFBC);
}

#[test]
fn esmart_claims_hold_in_all_planes_run() {
    check(ALL, ESMART_PLANE, Modifier::LINEAR);
}

#[test]
fn claims_hold_in_mode_size_run() {
    check(MODESIZE, CLUSTER_PLANE, AFBC);
    check(MODESIZE, ESMART_PLANE, Modifier::LINEAR);
}
