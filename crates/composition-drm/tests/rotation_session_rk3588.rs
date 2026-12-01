#![forbid(unsafe_code)]
//! The RK3588 (NanoPC-T6, VOP2) `rotation_probe` session of 2026-11-28 against
//! the `Rk3588Vop2` profile's transform claims.
//!
//! Data file `tests/data/rk3588/rotation-session-2026-11-28.txt`: the `PLANE`,
//! `ROT`, `SUMMARY` and `VERDICT` lines of the example's output, copied from
//! the session record (observed 2026-11-28 22:14Z, kernel
//! 6.18.55-current-rockchip64), every request `TEST_ONLY`, nothing committed.
//! Planes 33, 45 and 51 accepted rotate-90/270, reflect-x and reflect-y (and
//! refused rotate-180); planes 57, 63, 69 and 75 accepted only rotate-0 and
//! reflect-y; plane 39 was skipped (no active CRTC reachable).
//!
//! The window class is taken from the measured set itself: a plane that
//! accepted rotate-90 is Cluster, the others Esmart (inferred, as in the
//! session record).
//!
//! The profile claims exactly the measured set per class (Cluster
//! rotate-0/90/270 and reflect-x/y, Esmart rotate-0 and reflect-y). One test
//! pins those masks, another asserts that every transform the profile claims
//! for a class was accepted on the board.

use composition_core::{
    BlendMode, Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, Size, Transform, Zpos,
};
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const LOG: &str = include_str!("data/rk3588/rotation-session-2026-11-28.txt");

const AFBC: Modifier = Modifier(0x0800_0000_0000_0001);

const ALL: [Transform; 6] = [
    Transform::Normal,
    Transform::Rotate90,
    Transform::Rotate180,
    Transform::Rotate270,
    Transform::FlipH,
    Transform::FlipV,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    Cluster,
    Esmart,
}

type Measured = BTreeMap<String, bool>;

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

/// Per plane: probe value name to accepted. Combined values are skipped.
fn measured() -> BTreeMap<u32, Measured> {
    let mut m: BTreeMap<u32, Measured> = BTreeMap::new();
    for l in LOG.lines().filter(|l| l.starts_with("ROT ")) {
        let id: u32 = field(l, "plane").unwrap().parse().unwrap();
        let Some(value) = field(l, "value") else {
            continue; // skipped plane
        };
        if value.contains('+') {
            continue;
        }
        let ok = match field(l, "result").unwrap() {
            "ok" => true,
            r if r.starts_with("errno=22") => false,
            r => panic!("unexpected result {r}"),
        };
        m.entry(id).or_default().insert(value.to_string(), ok);
    }
    m
}

fn probe_name(t: Transform) -> &'static str {
    match t {
        Transform::Normal => "rotate-0",
        Transform::Rotate90 => "rotate-90",
        Transform::Rotate180 => "rotate-180",
        Transform::Rotate270 => "rotate-270",
        Transform::FlipH => "reflect-x",
        Transform::FlipV => "reflect-y",
    }
}

fn class_of(vals: &Measured) -> Class {
    if vals["rotate-90"] {
        Class::Cluster
    } else {
        Class::Esmart
    }
}

/// Mask of the transforms whose single value the board accepted.
fn accepted(vals: &Measured) -> u8 {
    ALL.iter()
        .filter(|t| vals[probe_name(**t)])
        .fold(0, |m, t| m | t.mask())
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, vals) in measured() {
        let mut pc = PlaneCaps {
            id: PlaneId(id),
            kind: if id == 33 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask(),
            zpos: Zpos::Range { min: 0, max: 7 },
            // The probe does not read the property's bitmask.
            transforms: 0,
            ..PlaneCaps::default()
        };
        let modifier = if class_of(&vals) == Class::Cluster {
            AFBC
        } else {
            Modifier::LINEAR
        };
        pc.formats
            .push(FormatModifier {
                format: PixelFormat::XRGB8888,
                modifier,
            })
            .unwrap();
        caps.planes.push(pc).unwrap();
    }
    caps
}

#[test]
fn fixture_matches_the_session_summary() {
    let m = measured();
    // Plane 39 was skipped, so seven planes carry values, six singles each.
    assert_eq!(
        m.keys().copied().collect::<Vec<_>>(),
        [33, 45, 51, 57, 63, 69, 75]
    );
    assert!(m.values().all(|v| v.len() == 6));
    assert!(LOG.contains("SUMMARY rotation_probe: planes=8 tried=56 ok=29 refused=27 skipped=1"));
}

#[test]
fn cluster_refuses_rotate_180_and_accepts_the_reflects() {
    let mut n = 0;
    for (id, vals) in measured() {
        if class_of(&vals) != Class::Cluster {
            continue;
        }
        n += 1;
        assert!(!vals["rotate-180"], "plane {id}");
        for v in [
            "rotate-0",
            "rotate-90",
            "rotate-270",
            "reflect-x",
            "reflect-y",
        ] {
            assert!(vals[v], "plane {id} {v}");
        }
    }
    assert_eq!(n, 3, "planes 33, 45, 51");
}

#[test]
fn esmart_accepts_only_rotate_0_and_reflect_y() {
    let mut n = 0;
    for (id, vals) in measured() {
        if class_of(&vals) != Class::Esmart {
            continue;
        }
        n += 1;
        for (v, ok) in &vals {
            assert_eq!(*ok, v == "rotate-0" || v == "reflect-y", "plane {id} {v}");
        }
    }
    assert_eq!(n, 4, "planes 57, 63, 69, 75");
}

#[test]
fn every_transform_the_profile_claims_was_accepted_on_the_board() {
    let mut c = caps();
    DriverProfile::Rk3588Vop2.apply(&mut c);
    let m = measured();
    for plane in c.planes.as_slice() {
        let ok = accepted(&m[&plane.id.0]);
        assert_eq!(
            plane.transforms & !ok,
            0,
            "plane {:?} claims a transform the board refused",
            plane.id
        );
    }
}

#[test]
fn profile_claims_the_measured_masks() {
    // Cluster never claims rotate-180 (refused with EINVAL on the board);
    // Esmart claims exactly rotate-0 and reflect-y.
    let mut c = caps();
    DriverProfile::Rk3588Vop2.apply(&mut c);
    let m = measured();
    let cluster = Transform::Normal.mask()
        | Transform::Rotate90.mask()
        | Transform::Rotate270.mask()
        | Transform::FlipH.mask()
        | Transform::FlipV.mask();
    let esmart = Transform::Normal.mask() | Transform::FlipV.mask();
    for p in c.planes.as_slice() {
        let vals = &m[&p.id.0];
        match class_of(vals) {
            Class::Cluster => {
                assert_eq!(p.transforms, cluster, "plane {:?}", p.id);
                assert_eq!(p.transforms & Transform::Rotate180.mask(), 0);
            }
            Class::Esmart => assert_eq!(p.transforms, esmart, "plane {:?}", p.id),
        }
        // The claim is the measured set, not only a subset of it.
        assert_eq!(p.transforms, accepted(vals), "plane {:?}", p.id);
    }
}
