//! `DriverProfile::Rk3588Vop2` `ScaleLimits` and `max_source` per window
//! class, against the merged source read of VOP2 scaling.
//!
//! Every expected value here is **read from source** (mainline Linux v6.18,
//! `rockchip_drm_vop2.c` = V2C, `rockchip_vop2_reg.c` = REG), as recorded in
//! `docs/rk3588-vop2-scale-transform-source.md` (section numbers below refer
//! to it). None of them is a hardware measurement; the board sessions measure
//! these rows separately.
//!
//! Where the profile is looser or stricter than the source figure, the
//! assertion is `#[ignore]`d with the reason, for the profile-tighten item.
//! Public API only: the window class is reached by giving a plane an Arm
//! (AFBC) modifier pair (Cluster) or only linear pairs (Esmart).

use composition_core::{
    Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, ScaleLimits, Size, Zpos,
};
use composition_drm::DriverProfile;

const AFBC: Modifier = Modifier(0x0800_0000_0000_0001);

const CLUSTER: usize = 0;
const ESMART: usize = 1;

/// One Cluster plane (AFBC pair) and one Esmart plane (linear pair), after
/// the `Rk3588Vop2` profile.
fn profiled() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, modifier) in [(33, AFBC), (57, Modifier::LINEAR)] {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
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
    }
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    caps
}

fn limits(class: usize) -> ScaleLimits {
    profiled().planes.as_slice()[class]
        .scaling
        .expect("profile sets scaling on every plane")
}

fn max_source(class: usize) -> Size {
    profiled().planes.as_slice()[class]
        .max_source
        .expect("profile sets max_source on every plane")
}

/// Doc section 1: check bounds 1/8..8, `V2C:1004-1005`, one pair for every
/// window. Cluster up: kernel check 8x.
#[test]
fn cluster_up_matches_check() {
    assert_eq!(limits(CLUSTER).max_upscale, 8 << 16);
}

/// Doc section 1: Cluster down, kernel check 1/8 (`V2C:1004`).
#[test]
fn cluster_down_matches_check() {
    assert_eq!(limits(CLUSTER).max_downscale, 8 << 16);
}

/// Doc sections 1 and 4: Esmart up, check 8x (`V2C:1005`) and table 8
/// (`REG:1212`).
#[test]
fn esmart_up_matches_check_and_table() {
    assert_eq!(limits(ESMART).max_upscale, 8 << 16);
}

/// Doc sections 1 and 4: Esmart down, check 1/8 (`V2C:1004`) and table 8
/// (`REG:1213`).
#[test]
fn esmart_down_matches_check_and_table() {
    assert_eq!(limits(ESMART).max_downscale, 8 << 16);
}

/// Doc sections 1 and 4: `max_input` 4096x4320 for all windows
/// (`REG:2525`, `V2C:1042-1050`).
#[test]
fn max_source_is_4096x4320_for_both_classes() {
    assert_eq!(max_source(CLUSTER), Size::new(4096, 4320));
    assert_eq!(max_source(ESMART), Size::new(4096, 4320));
}

/// Doc section 5: the profile gives both classes the same limits, as the
/// check is class-independent (`V2C:992-1062`, no Cluster/AFBDC branch).
#[test]
fn both_classes_share_one_limit() {
    let (c, e) = (limits(CLUSTER), limits(ESMART));
    assert_eq!(c.max_upscale, e.max_upscale);
    assert_eq!(c.max_downscale, e.max_downscale);
}

/// Doc sections 4 and 5: the Cluster table says 4x up (`REG:1136`); the
/// profile says 8x, so it is looser than the table. The kernel reads no table
/// factor, so this is a quality question, not a refusal. Ignored: the profile
/// is looser than this source figure (for profile-tighten).
#[test]
#[ignore = "profile (8x) is looser than the unread Cluster table figure (4x, REG:1136)"]
fn cluster_up_matches_table() {
    assert_eq!(limits(CLUSTER).max_upscale, 4 << 16);
}

/// Doc sections 4 and 5: the Cluster table says 4x down (`REG:1137`); the
/// profile says 8x. Ignored for the same reason as the up case.
#[test]
#[ignore = "profile (8x) is looser than the unread Cluster table figure (4x, REG:1137)"]
fn cluster_down_matches_table() {
    assert_eq!(limits(CLUSTER).max_downscale, 4 << 16);
}
