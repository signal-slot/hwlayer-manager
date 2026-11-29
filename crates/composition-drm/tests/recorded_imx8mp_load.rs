//! The recorded Armadillo-X2 (i.MX8M Plus, `imx-lcdifv3`) loads through the
//! existing recorded loader.
//!
//! Fixture: `tests/data/imx8mp-x2/probe-raw-2026-11-28.txt`, observed
//! 2026-11-28 (kernel 6.12.105-0-at, driver `imx-drm`). Two connectors and
//! CRTCs (LVDS disconnected, CRTC 34 inactive; HDMI-A on CRTC 37, 1920x1080
//! at 60 Hz) and two primary planes, one per CRTC. These tests check the
//! loader's reading of the recording, not hardware behaviour.

mod common;

use common::recorded;
use composition_core::{BlendMode, Modifier, PixelFormat, PlaneKind, Zpos};

const PROBE: &str = include_str!("data/imx8mp-x2/probe-raw-2026-11-28.txt");

/// Formats listed on both planes (observed 2026-11-28), in order.
const FORMATS: [&[u8; 4]; 7] = [
    b"XR24", b"AR24", b"RG16", b"XB24", b"AB24", b"AR15", b"XR15",
];

#[test]
fn loads_without_overflow() {
    let loaded = recorded::load(PROBE).expect("fits the core limits");
    // The `device ..., driver imx-drm` header line is the only one skipped.
    assert_eq!(loaded.skipped, 1);
}

#[test]
fn one_active_output() {
    let caps = recorded::load(PROBE).unwrap().caps;
    // Only the connected HDMI output has a mode; CRTC 34 is inactive.
    assert_eq!(caps.outputs.len(), 1);
    let output = &caps.outputs[0];
    assert_eq!(output.id.0, 37);
    assert_eq!((output.size.width, output.size.height), (1920, 1080));
    assert_eq!(output.refresh_mhz, 60_000);
}

#[test]
fn one_primary_per_crtc_and_no_overlay() {
    let caps = recorded::load(PROBE).unwrap().caps;
    assert_eq!(caps.planes.len(), 2);
    assert!(caps.planes.iter().all(|p| p.kind == PlaneKind::Primary));
    let ids: Vec<u32> = caps.planes.iter().map(|p| p.id.0).collect();
    assert_eq!(ids, [35, 32]);
    // Plane 35 reaches the HDMI output; plane 32 belongs to the inactive CRTC.
    assert_eq!(caps.planes[0].outputs, 0b1);
    assert_eq!(caps.planes[1].outputs, 0b0);
}

#[test]
fn planes_are_fixed_zpos_premultiplied_unscaled() {
    let caps = recorded::load(PROBE).unwrap().caps;
    for plane in caps.planes.iter() {
        assert_eq!(plane.zpos, Zpos::Fixed(0));
        assert!(!plane.plane_alpha);
        assert_eq!(plane.blend_modes, BlendMode::Premultiplied.mask());
        assert!(plane.scaling.is_none());
    }
}

#[test]
fn formats_are_the_seven_linear_ones() {
    let caps = recorded::load(PROBE).unwrap().caps;
    for plane in caps.planes.iter() {
        assert_eq!(plane.formats.len(), FORMATS.len());
        for (pair, code) in plane.formats.iter().zip(FORMATS) {
            assert_eq!(pair.format, PixelFormat::fourcc(code));
            assert_eq!(pair.modifier, Modifier(0));
        }
    }
}
