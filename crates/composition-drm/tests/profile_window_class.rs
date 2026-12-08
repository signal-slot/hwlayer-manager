// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! How `DriverProfile` treats the RK3588 window classes and the HVS5/HVS6
//! generations, driven only through the public API
//! (`DriverProfile::apply` on recorded `Capabilities`).
//!
//! Host test: planner/profile behaviour on recorded data, not hardware
//! evidence (never counts toward M1, M2 or M3). Fixtures are the committed
//! probe dumps (observed 2026-11-27): NanoPC-T6 (RK3588, kernel
//! 6.18.55-current-rockchip64), reTerminal CM4 (BCM2711, 6.12.47+rpt-rpi-v8)
//! and Raspberry Pi 5 (BCM2712, 6.18.50+rpt-rpi-2712).
//!
//! Findings pinned here (RK Q3):
//! - The profile is never chosen from the data: `DriverProfile` has no
//!   detection API and defaults to `Generic`; the caller names it. Applying
//!   a profile to another SoC's caps is not refused (pinned below).
//! - `Rk3588Vop2` sorts Cluster (AFBC, Arm vendor modifier) from Esmart
//!   internally. Both classes receive the same scaling, source and budget
//!   limits; the transform mask is the one claim that differs by class (the
//!   measured rotation set, observed 2026-11-28: Cluster rotate-0/90/270 and
//!   reflect-x/y, Esmart rotate-0 and reflect-y). Formats are kept as KMS
//!   reported them.
//! - `Vc4Hvs5` and `Vc4Hvs6` differ in `max_source`, resource groups, and
//!   HVS6 removing T-tiled/SAND64 pairs. The recorded planes carry none of
//!   those pairs, so on recorded data the format lists are unchanged.

mod common;

use common::recorded::{self, VENDOR_ARM};
use composition_core::{Capabilities, LayerTraits, PlaneCaps, PlaneKind, ScaleLimits, Size};
use composition_drm::DriverProfile;

const RK_PROBE: &str = include_str!("data/rk3588/probe-raw-2026-11-27.txt");
const CM4_PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");
const PI5_PROBE: &str = include_str!("data/bcm2712/probe-raw-2026-11-27.txt");

fn load(text: &str) -> Capabilities {
    recorded::load(text).expect("probe dump loads").caps
}

fn applied(text: &str, profile: DriverProfile) -> Capabilities {
    let mut caps = load(text);
    profile.apply(&mut caps);
    caps
}

fn is_afbc(plane: &PlaneCaps) -> bool {
    plane
        .formats
        .iter()
        .any(|f| (f.modifier.0 >> 56) as u8 == VENDOR_ARM)
}

#[test]
fn default_profile_is_generic_and_changes_nothing() {
    assert_eq!(DriverProfile::default(), DriverProfile::Generic);
    for text in [RK_PROBE, CM4_PROBE, PI5_PROBE] {
        assert_eq!(applied(text, DriverProfile::Generic), load(text));
    }
}

#[test]
fn rk3588_classes_get_identical_limits_and_class_transforms() {
    let before = load(RK_PROBE);
    let after = applied(RK_PROBE, DriverProfile::Rk3588Vop2);
    let cluster = before.planes.iter().filter(|p| is_afbc(p)).count();
    let esmart = before.planes.len() - cluster;
    assert_eq!((cluster, esmart), (4, 4));

    // The limits the profile sets are the same for every plane, whatever
    // its class; only the transform mask differs.
    let want = Some(ScaleLimits {
        max_upscale: 8 << 16,
        max_downscale: 8 << 16,
    });
    for (old, new) in before.planes.iter().zip(after.planes.iter()) {
        assert_eq!(new.scaling, want, "plane {:?}", new.id);
        assert_eq!(new.max_source, Some(Size::new(4096, 4320)));
        // Formats, kind, zpos and reach are left as KMS reported them.
        assert_eq!(new.formats.as_slice(), old.formats.as_slice());
        assert_eq!(new.kind, old.kind);
        assert_eq!(new.zpos, old.zpos);
        assert_eq!(new.outputs, old.outputs);
        // Transforms are the one claim that differs by class (the measured
        // rotation set, observed 2026-11-28): `profile_rk3588.rs` pins it.
        assert_eq!(old.transforms, 0);
        assert_ne!(new.transforms, 0);
    }
    // One shared budget for all planes, not one per class.
    assert_eq!(after.resource_groups.len(), 1);
    let group = after.resource_groups.as_slice()[0];
    assert_eq!(group.consumers, LayerTraits::ANY);
    assert_eq!(group.capacity, 4);
    assert_eq!(group.planes, (1u32 << before.planes.len()) - 1);
}

#[test]
fn rk3588_claims_do_not_depend_on_the_class_evidence() {
    // Stripping the AFBC pairs from every plane (so every plane looks like
    // Esmart) changes none of the limits the profile sets; only the
    // transform mask follows the class.
    let mut stripped = load(RK_PROBE);
    for plane in stripped.planes.as_mut_slice() {
        let mut kept = composition_core::fixed::FixedVec::new();
        for pair in plane.formats.as_slice() {
            if (pair.modifier.0 >> 56) as u8 != VENDOR_ARM {
                let _ = kept.push(*pair);
            }
        }
        plane.formats = kept;
    }
    assert!(stripped.planes.iter().all(|p| !is_afbc(p)));
    let mut with_afbc = load(RK_PROBE);
    DriverProfile::Rk3588Vop2.apply(&mut with_afbc);
    DriverProfile::Rk3588Vop2.apply(&mut stripped);
    for (a, b) in with_afbc.planes.iter().zip(stripped.planes.iter()) {
        assert_eq!(a.scaling, b.scaling);
        assert_eq!(a.max_source, b.max_source);
        assert_eq!(b.transforms, with_esmart_mask());
    }
    assert_eq!(with_afbc.resource_groups, stripped.resource_groups);
}

#[test]
fn rk3588_applied_twice_does_not_duplicate_the_group() {
    let mut caps = applied(RK_PROBE, DriverProfile::Rk3588Vop2);
    let once = caps;
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    assert_eq!(caps, once);
}

#[test]
fn hvs5_and_hvs6_are_told_apart_by_the_name_not_by_the_data() {
    // The recorded CM4 and Pi 5 plane lists carry no modifier (32 linear
    // pairs, observed 2026-11-27), so nothing in them names the
    // generation; the same caps get different claims per variant.
    for text in [CM4_PROBE, PI5_PROBE] {
        let hvs5 = applied(text, DriverProfile::Vc4Hvs5);
        let hvs6 = applied(text, DriverProfile::Vc4Hvs6);
        assert_ne!(hvs5, hvs6);
        for (a, b) in hvs5.planes.iter().zip(hvs6.planes.iter()) {
            if a.kind == PlaneKind::Cursor {
                assert_eq!(a.scaling, None);
                assert_eq!(a.max_source, None);
                continue;
            }
            assert_eq!(a.max_source, Some(Size::new(8191, 7680)));
            assert_eq!(b.max_source, Some(Size::new(8192, 8192)));
            // Same downscale; HVS5 claims 64x up, HVS6 32x.
            let (sa, sb) = (a.scaling.unwrap(), b.scaling.unwrap());
            assert_eq!(sa.max_downscale, sb.max_downscale);
            assert_eq!((sa.max_upscale, sb.max_upscale), (64 << 16, 32 << 16));
            // No T-tiled or SAND64 pair is listed, so HVS6 drops nothing.
            assert_eq!(a.formats.as_slice(), b.formats.as_slice());
        }
        assert_eq!(hvs5.resource_groups.len(), 1);
        assert_eq!(hvs5.resource_groups.as_slice()[0].capacity, 8);
        assert_eq!(hvs6.resource_groups.len(), 2);
    }
}

#[test]
fn profile_is_not_checked_against_the_soc() {
    // Not told apart through the public API: a Pi 5 recording accepts the
    // RK3588 profile (and the reverse) without complaint. The caller must
    // choose the right variant; `apply` returns nothing to say otherwise.
    let wrong = applied(PI5_PROBE, DriverProfile::Rk3588Vop2);
    assert_eq!(wrong.resource_groups.len(), 1);
    assert!(wrong
        .planes
        .iter()
        .all(|p| p.max_source == Some(Size::new(4096, 4320))));
    let wrong = applied(RK_PROBE, DriverProfile::Vc4Hvs6);
    assert!(wrong
        .planes
        .iter()
        .filter(|p| p.kind != PlaneKind::Cursor)
        .all(|p| p.max_source == Some(Size::new(8192, 8192))));
}

/// Esmart's measured transform set (observed 2026-11-28).
fn with_esmart_mask() -> u8 {
    composition_core::Transform::Normal.mask() | composition_core::Transform::FlipV.mask()
}
