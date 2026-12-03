#![forbid(unsafe_code)]
//! The `Rk3588Vop2` transform claim against the NanoPC-T6 `rotation_probe`
//! session of 2026-11-28 (observed 2026-11-28 22:14Z, kernel
//! 6.18.55-current-rockchip64, `TEST_ONLY`; see
//! `docs/rk3588-vop2-session-rotation-2026-11-28.md`). The recorded fixture is
//! `tests/data/rk3588/rotation-session-2026-11-28.txt`.
//!
//! Cluster planes (33, 45, 51): rotate-0, rotate-90, rotate-270, reflect-x and
//! reflect-y accepted, rotate-180 refused. Esmart planes (57, 63, 69, 75):
//! rotate-0 and reflect-y accepted, everything else refused. The profile sets
//! each plane's mask to exactly that set, rotate-0 (`Normal`) included, and
//! clears any bit KMS reported outside it.

use composition_core::{
    Capabilities, FormatModifier, Modifier, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Transform,
};
use composition_drm::DriverProfile;

const LOG: &str = include_str!("data/rk3588/rotation-session-2026-11-28.txt");
const AFBC: Modifier = Modifier(0x0800_0000_0000_0001);

const CLUSTER: [u32; 3] = [33, 45, 51];
const ESMART: [u32; 4] = [57, 63, 69, 75];

fn accepted_values(id: u32) -> Vec<&'static str> {
    let key = format!("plane={id} ");
    let mut v: Vec<&'static str> = Vec::new();
    for l in LOG
        .lines()
        .filter(|l| l.starts_with("ROT ") && l.contains(&key))
    {
        let value = l
            .split_whitespace()
            .find_map(|w| w.strip_prefix("value="))
            .unwrap();
        if value.contains('+') || !l.contains("result=ok") {
            continue;
        }
        v.push(
            [
                "rotate-0",
                "rotate-90",
                "rotate-180",
                "rotate-270",
                "reflect-x",
                "reflect-y",
            ]
            .into_iter()
            .find(|n| *n == value)
            .unwrap(),
        );
    }
    v
}

fn mask_of(values: &[&str]) -> u8 {
    values.iter().fold(0, |m, v| {
        m | match *v {
            "rotate-90" => Transform::Rotate90.mask(),
            "rotate-180" => Transform::Rotate180.mask(),
            "rotate-270" => Transform::Rotate270.mask(),
            "reflect-x" => Transform::FlipH.mask(),
            "reflect-y" => Transform::FlipV.mask(),
            _ => Transform::Normal.mask(), // rotate-0
        }
    })
}

fn claimed(id: u32, afbc: bool) -> u8 {
    claimed_from(id, afbc, 0)
}

fn claimed_from(id: u32, afbc: bool, reported: u8) -> u8 {
    let mut caps = Capabilities::default();
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        transforms: reported,
        ..PlaneCaps::default()
    };
    p.formats
        .push(FormatModifier {
            format: PixelFormat::XRGB8888,
            modifier: if afbc { AFBC } else { Modifier::LINEAR },
        })
        .unwrap();
    caps.planes.push(p).unwrap();
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    caps.planes.as_slice()[0].transforms
}

#[test]
fn cluster_claim_equals_the_accepted_set() {
    for id in CLUSTER {
        assert_eq!(
            claimed(id, true),
            mask_of(&accepted_values(id)),
            "plane {id}"
        );
    }
    assert_eq!(
        claimed(33, true),
        Transform::Normal.mask()
            | Transform::Rotate90.mask()
            | Transform::Rotate270.mask()
            | Transform::FlipH.mask()
            | Transform::FlipV.mask()
    );
    assert_eq!(claimed(33, true) & Transform::Rotate180.mask(), 0);
}

#[test]
fn esmart_claim_equals_the_accepted_set() {
    for id in ESMART {
        assert_eq!(
            claimed(id, false),
            mask_of(&accepted_values(id)),
            "plane {id}"
        );
    }
    assert_eq!(
        claimed(57, false),
        Transform::Normal.mask() | Transform::FlipV.mask()
    );
}

#[test]
fn a_reported_bit_outside_the_measured_set_is_cleared() {
    let all = Transform::Normal.mask()
        | Transform::Rotate90.mask()
        | Transform::Rotate180.mask()
        | Transform::Rotate270.mask()
        | Transform::FlipH.mask()
        | Transform::FlipV.mask();
    assert_eq!(claimed_from(33, true, all), claimed(33, true));
    assert_eq!(claimed_from(57, false, all), claimed(57, false));
    assert_eq!(claimed_from(33, true, all) & Transform::Rotate180.mask(), 0);
}
