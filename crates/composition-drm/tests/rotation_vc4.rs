// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! HVS5 and HVS6 transform claims against the recorded `rotation` property.
//!
//! Fixture data, included from `tests/data` (nothing reads `docs/`):
//! - `bcm2712/props-2026-11-27.txt`, observed 2026-11-27 (Raspberry Pi 5, kernel
//!   6.18.50+rpt-rpi-2712) and `bcm2711/props-2026-11-27.txt`, observed
//!   2026-11-27 (reTerminal CM4, kernel 6.12.47+rpt-rpi-v8): the `props`
//!   example's dump of every plane's properties.
//! - `*/probe-raw-2026-11-27.txt` of the same boards: the planes as the probe
//!   reports them, loaded through `tests/common` with the `MAX_PLANES` cut.
//!
//! What the dump records: the `props` example prints a bitmask property as the
//! names of its current value only, so every plane reads `rotation = 1
//! (rotate-0)` and the offered bits are not in the file. The offered set used
//! below, `offered()`, comes from `docs/rk-hvs-profile-deltas.md` H6-6 (BCM2712:
//! rotate-0, rotate-180, reflect-x, reflect-y, no 90/270, observed 2026-11-28
//! and read from source). For BCM2711 the bits were not read (H5-7); the same
//! set is the source's reading, so it is the upper bound for HVS5 as well.
//!
//! The reader gap: composition-drm does not read `rotation`, so recorded
//! `PlaneCaps` carry `transforms == 0` and the profiles add nothing. The claim
//! "no more than the property offers" holds today; the claim "the offered set"
//! does for `Vc4Hvs6` non-cursor planes since profile-tighten (H6-7); HVS5 adds none.

mod common;

use common::recorded::{load_with, Overflow};
use composition_core::{Capabilities, PlaneKind, Transform};
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const BCM2712_PROPS: &str = include_str!("data/bcm2712/props-2026-11-27.txt");
const BCM2711_PROPS: &str = include_str!("data/bcm2711/props-2026-11-27.txt");
const BCM2712_PROBE: &str = include_str!("data/bcm2712/probe-raw-2026-11-27.txt");
const BCM2711_PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");

/// rotate-0, rotate-180, reflect-x, reflect-y (H6-6).
fn offered() -> u8 {
    [
        Transform::Normal,
        Transform::Rotate180,
        Transform::FlipH,
        Transform::FlipV,
    ]
    .iter()
    .fold(0, |m, t| m | t.mask())
}

struct PlaneProps {
    kind: String,
    rotation: u64,
    rotation_line: String,
}

type Partial = (u32, Option<String>, Option<(u64, String)>);

fn finish(planes: &mut BTreeMap<u32, PlaneProps>, cur: &mut Option<Partial>) {
    if let Some((id, kind, rot)) = cur.take() {
        let (rotation, rotation_line) = rot.expect("plane without rotation");
        planes.insert(
            id,
            PlaneProps {
                kind: kind.expect("plane without type"),
                rotation,
                rotation_line,
            },
        );
    }
}

/// plane id -> recorded type and `rotation` value.
fn parse_props(text: &str) -> BTreeMap<u32, PlaneProps> {
    let mut planes = BTreeMap::new();
    let mut cur: Option<Partial> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            finish(&mut planes, &mut cur);
            let id = rest.split(':').next().unwrap().trim().parse().unwrap();
            cur = Some((id, None, None));
        } else if line.starts_with("crtc ") || line.starts_with("connector ") {
            finish(&mut planes, &mut cur);
        } else if let Some((_, kind, rot)) = cur.as_mut() {
            let t = line.trim();
            if t.starts_with("rotation (id") {
                let v = t.split(" = ").nth(1).unwrap();
                *rot = Some((v.split(' ').next().unwrap().parse().unwrap(), t.into()));
            } else if t.starts_with("type (id") {
                let v = t.rsplit('(').next().unwrap().trim_end_matches(')');
                *kind = Some(v.to_string());
            }
        }
    }
    finish(&mut planes, &mut cur);
    planes
}

fn caps(probe: &str) -> Capabilities {
    load_with(probe, Overflow::Truncate).unwrap().caps
}

fn with_profile(probe: &str, profile: DriverProfile) -> Capabilities {
    let mut c = caps(probe);
    profile.apply(&mut c);
    c
}

const BOARDS: [(&str, &str, &str, DriverProfile); 2] = [
    (
        "BCM2712",
        BCM2712_PROPS,
        BCM2712_PROBE,
        DriverProfile::Vc4Hvs6,
    ),
    (
        "BCM2711",
        BCM2711_PROPS,
        BCM2711_PROBE,
        DriverProfile::Vc4Hvs5,
    ),
];

#[test]
fn recorded_rotation_is_rotate_0_on_every_plane_by_type() {
    for (name, props, _, _) in BOARDS {
        let planes = parse_props(props);
        assert!(planes.len() >= 50, "{name}: {} planes", planes.len());
        let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
        for (id, p) in &planes {
            assert_eq!(p.rotation, 1, "{name} plane {id}: {}", p.rotation_line);
            assert!(
                p.rotation_line.contains("bitmask = 1 (rotate-0)"),
                "{name} plane {id}: {}",
                p.rotation_line
            );
            *by_kind.entry(p.kind.as_str()).or_default() += 1;
        }
        for kind in ["Primary", "Overlay", "Cursor"] {
            assert!(by_kind.get(kind).copied().unwrap_or(0) > 0, "{name} {kind}");
        }
    }
}

#[test]
fn recorded_dump_does_not_list_the_offered_bits() {
    // The dump prints the current value only: no other rotate/reflect name
    // appears, so the offered set cannot be derived from the file.
    for (name, props, _, _) in BOARDS {
        for word in ["rotate-90", "rotate-180", "rotate-270", "reflect"] {
            assert!(!props.contains(word), "{name}: {word}");
        }
    }
}

#[test]
fn recorded_probe_planes_carry_no_transform_mask() {
    // The reader gap: the probe does not read `rotation`.
    for (name, _, probe, _) in BOARDS {
        let c = caps(probe);
        assert!(!c.planes.is_empty(), "{name}");
        assert!(c.planes.iter().all(|p| p.transforms == 0), "{name}");
    }
}

#[test]
fn profile_masks_claim_nothing_the_property_does_not_offer() {
    for (name, _, probe, profile) in BOARDS {
        let c = with_profile(probe, profile);
        for p in c.planes.iter() {
            assert_eq!(p.transforms & !offered(), 0, "{name} plane {}", p.id.0);
            for t in [Transform::Rotate90, Transform::Rotate270] {
                assert_eq!(p.transforms & t.mask(), 0, "{name} plane {} {t:?}", p.id.0);
            }
        }
    }
}

#[test]
fn probe_planes_are_in_the_recorded_props() {
    for (name, props, probe, _) in BOARDS {
        let recorded = parse_props(props);
        for p in caps(probe).planes.iter() {
            assert!(recorded.contains_key(&p.id.0), "{name} plane {}", p.id.0);
        }
    }
}

#[test]
fn hvs6_non_cursor_planes_claim_the_offered_set() {
    let c = with_profile(BCM2712_PROBE, DriverProfile::Vc4Hvs6);
    let mut seen = 0;
    for p in c.planes.iter().filter(|p| p.kind != PlaneKind::Cursor) {
        seen += 1;
        assert_eq!(p.transforms, offered(), "plane {}", p.id.0);
    }
    assert!(seen > 0);
}
