//! Host tests of `profile imx8mp` (`DriverProfile::Imx8mpLcdifv3`,
//! crates/composition-drm/src/profile/imx8mp.rs): the xcheck reader takes
//! the word, the core side applies the profile to the capabilities, and
//! `real` carries it through `drm_options` (the way `composition-drm`
//! applies a profile at its `capabilities()`), with `PerPlane` leaving the
//! planes as the device reports them. The semantics must match what
//! `trial_advise` (crates/composition-fake/examples/trial_advise.rs) does
//! with the same word: scaling none and full-output-only on every
//! non-cursor plane, no resource group added.
//!
//! No test opens a DRM device.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayBackend, PlaneId, PlaneKind, Rect, RejectReasons,
    Size,
};
use composition_drm::DriverProfile;
use composition_fake::FakeBackend;
use liftoff_crosscheck::core_side::CoreSide;
use liftoff_crosscheck::real::{drm_options, options_word, PerPlane};
use liftoff_crosscheck::xcheck::{self, Profile};

/// The i.MX8M Plus (Armadillo-X2) capability file of the WP5 trial, as the
/// trial reads it: `profile imx8mp` and plane lines that carry neither
/// `scaling` nor `full_output` (the profile sets both).
const X2: &str =
    include_str!("../../../crates/composition-fake/tests/data/trial-scenes/imx8mp-x2.xcheck");

/// A primary and a cursor plane under `profile imx8mp`, stating neither
/// `scaling` nor `full_output` on either.
const INLINE: &str = "\
xcheck 1
origin synthetic 2026-12-20 imx8mp profile host test, imitates no device
profile imx8mp
output 40 1920 1080 60000
plane 35 kind=primary outputs=0x1 zpos=fixed:0 alpha=0 blend=premul transforms=-
  format XR24 0x0
plane 50 kind=cursor outputs=0x1 zpos=fixed:1 alpha=0 blend=- transforms=-
  format XR24 0x0
";

#[test]
fn the_x2_trial_file_parses_with_the_imx8mp_profile() {
    let x = xcheck::read(X2).expect("the Armadillo-X2 xcheck must parse");
    assert_eq!(x.profile, Profile::Imx8mp);
    // Two primary planes, no overlay and no cursor (observed 2026-11-28),
    // and no group line: the profile adds none.
    assert_eq!(x.planes.len(), 2);
    assert!(x
        .planes
        .iter()
        .all(|p| p.kind == xcheck::PlaneKind::Primary));
    assert!(x.groups.is_empty());
    // The plane lines state neither field; the profile carries them.
    assert!(x
        .planes
        .iter()
        .all(|p| p.scaling.is_none() && !p.full_output));
    // And the file survives a write/read round trip with the profile word.
    let text = xcheck::write(&x).unwrap();
    assert!(text.contains("\nprofile imx8mp\n"), "{text}");
    assert_eq!(xcheck::read(&text).unwrap(), x);
}

#[test]
fn the_profile_sets_scaling_none_and_full_output_on_the_planes() {
    let x = xcheck::read(X2).unwrap();
    let s = CoreSide::new(&x).unwrap();
    assert!(
        s.caps.resource_groups.is_empty(),
        "the profile adds no group"
    );
    for plane in s.caps.planes.iter() {
        assert_eq!(plane.scaling, None, "plane {}", plane.id.0);
        assert!(
            plane.full_output_only,
            "plane {} must be full-output-only",
            plane.id.0
        );
    }
    // Same words through the generic reader apply nothing, so the contrast
    // is the profile alone.
    let mut g = x.clone();
    g.profile = Profile::Generic;
    let gs = CoreSide::new(&g).unwrap();
    assert!(gs.caps.planes.iter().all(|p| !p.full_output_only));
}

#[test]
fn cursor_planes_are_left_alone() {
    let x = xcheck::read(INLINE).unwrap();
    assert_eq!(x.profile, Profile::Imx8mp);
    let s = CoreSide::new(&x).unwrap();
    let flags = |id: u32| {
        s.caps
            .planes
            .iter()
            .find(|p| p.id == PlaneId(id))
            .unwrap_or_else(|| panic!("plane {id}"))
    };
    let primary = flags(35);
    assert_eq!(primary.kind, PlaneKind::Primary);
    assert_eq!(primary.scaling, None);
    assert!(primary.full_output_only);
    // The profile leaves cursor planes untouched: no full-output rule, no
    // scaling (the file states neither, and explicit lines are refused).
    let cursor = flags(50);
    assert_eq!(cursor.kind, PlaneKind::Cursor);
    assert!(!cursor.full_output_only);
    assert_eq!(cursor.scaling, None);
}

#[test]
fn real_carries_the_profile_and_keeps_the_devices_planes() {
    let x = xcheck::read(X2).unwrap();
    // The profile reaches the DRM backend through its options, and the
    // backend applies it where it reports its capabilities (the same place
    // `CoreSide` applies it here); `PerPlane` then changes nothing.
    assert_eq!(drm_options(&x).profile, DriverProfile::Imx8mpLcdifv3);
    assert_eq!(
        options_word(&drm_options(&x), &x),
        "profile=Imx8mpLcdifv3 scaling=profile"
    );

    // The device's capabilities, profile applied as `composition-drm` does.
    let device = CoreSide::new(&x).unwrap().caps;
    let mut wrapped = PerPlane::new(FakeBackend::new(device), &x);
    let mut got = Capabilities::default();
    wrapped.capabilities(&mut got);
    let plane = |id: u32| {
        got.planes
            .iter()
            .find(|p| p.id.0 == id)
            .unwrap_or_else(|| panic!("plane {id}"))
    };
    for id in [35, 32] {
        assert_eq!(plane(id).scaling, None, "plane {id}");
        assert!(plane(id).full_output_only, "plane {id}");
    }

    // A window on the full-output plane is blocked for that reason, as in
    // the `full_output_is_carried_from_the_plane_lines` test of the generic
    // profile.
    let info = BufferInfo {
        size: Size {
            width: 200,
            height: 100,
        },
        format: composition_core::PixelFormat::fourcc(b"XR24"),
        modifier: composition_core::Modifier::LINEAR,
    };
    let reasons = |src: Rect, dst: Rect| {
        let layer = composition_core::Layer::new(BufferId(100), src, dst, 0);
        let output = got.outputs[0].id;
        let mut out = [RejectReasons::NONE; 16];
        composition_core::explain_layer(&layer, &info, &got, output, &mut out).unwrap();
        out[got.planes.iter().position(|p| p.id.0 == 35).unwrap()]
    };
    let window = reasons(
        Rect {
            x: 0,
            y: 0,
            width: 50,
            height: 50,
        },
        Rect {
            x: 10,
            y: 10,
            width: 50,
            height: 50,
        },
    );
    assert!(window.contains(RejectReasons::FULL_OUTPUT), "{window:?}");
    // With no scaling limits the plane also takes no scaled layer: a
    // 200x100 buffer doubled on screen is not 1:1 (and does cover the
    // origin, so only the scaling rule refuses it).
    let scaled = reasons(
        Rect {
            x: 0,
            y: 0,
            width: 200,
            height: 100,
        },
        Rect {
            x: 0,
            y: 0,
            width: 400,
            height: 200,
        },
    );
    assert!(scaled.contains(RejectReasons::SCALING), "{scaled:?}");
}
