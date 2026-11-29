//! `DriverProfile::Imx8mpLcdifv3` on the recorded Armadillo-X2 topology.
//!
//! These tests prove the profile against a recorded description, not
//! hardware behaviour. Expected values follow `src/profile/imx8mp.rs`.
//!
//! Fixture: `tests/data/imx8mp-x2/probe-raw-2026-11-28.txt`, observed
//! 2026-11-28 (kernel 6.12.105-0-at, driver `imx-drm`), loaded through
//! `common::recorded`. One active output (CRTC 37, 1920x1080), two primary
//! planes (35 reaches it, 32 belongs to the inactive CRTC). The text does not
//! carry `full_output_only`, so it loads as the default and the profile has
//! to apply it.

mod common;

use common::recorded;
use composition_core::{Capabilities, Modifier, PixelFormat, PlaneKind, Zpos};
use composition_drm::DriverProfile;

const PROBE: &str = include_str!("data/imx8mp-x2/probe-raw-2026-11-28.txt");

/// Formats listed on both planes (observed 2026-11-28), in order.
const FORMATS: [&[u8; 4]; 7] = [
    b"XR24", b"AR24", b"RG16", b"XB24", b"AB24", b"AR15", b"XR15",
];

fn profiled() -> Capabilities {
    let mut caps = recorded::load(PROBE).expect("fits the core limits").caps;
    DriverProfile::Imx8mpLcdifv3.apply(&mut caps);
    caps
}

#[test]
fn recording_has_no_full_output_flag_before_the_profile() {
    let caps = recorded::load(PROBE).unwrap().caps;
    assert!(caps.planes.iter().all(|p| !p.full_output_only));
}

#[test]
fn one_primary_per_crtc_and_no_overlay() {
    let caps = profiled();
    assert_eq!(caps.planes.len(), 2);
    assert!(caps.planes.iter().all(|p| p.kind == PlaneKind::Primary));
    let ids: Vec<u32> = caps.planes.iter().map(|p| p.id.0).collect();
    assert_eq!(ids, [35, 32]);
    assert_eq!(caps.planes[0].outputs, 0b1);
    assert_eq!(caps.planes[1].outputs, 0b0);
}

#[test]
fn scaling_none_and_full_output_only_on_every_non_cursor_plane() {
    let caps = profiled();
    for plane in caps.planes.iter().filter(|p| p.kind != PlaneKind::Cursor) {
        assert!(plane.scaling.is_none());
        assert!(plane.full_output_only);
    }
}

#[test]
fn formats_stay_the_seven_linear_ones() {
    let caps = profiled();
    for plane in caps.planes.iter() {
        assert_eq!(plane.formats.len(), FORMATS.len());
        for (pair, code) in plane.formats.iter().zip(FORMATS) {
            assert_eq!(pair.format, PixelFormat::fourcc(code));
            assert_eq!(pair.modifier, Modifier::LINEAR);
        }
    }
}

#[test]
fn zpos_stays_immutable() {
    let caps = profiled();
    for plane in caps.planes.iter() {
        assert_eq!(plane.zpos, Zpos::Fixed(0));
    }
}

#[test]
fn applying_twice_changes_nothing_more() {
    let once = profiled();
    let mut twice = profiled();
    DriverProfile::Imx8mpLcdifv3.apply(&mut twice);
    assert_eq!(once.planes.as_slice(), twice.planes.as_slice());
}
