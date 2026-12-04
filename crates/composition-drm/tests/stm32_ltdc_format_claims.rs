#![forbid(unsafe_code)]
//! Pins what `DriverProfile::Stm32Ltdc` does with the pixel formats of the
//! three STM32MP257F-DK planes (34 primary, 42 and 49 overlays).
//!
//! The profile makes no format claim of its own: it leaves every plane's
//! format list as KMS reported it ("profile claim, not measured": that
//! absence of a claim is read from `crates/composition-drm/src/profile.rs`).
//! The fixture lists follow the recorded `IN_FORMATS` (observed 2026-11-27,
//! `docs/platform-capabilities.md` (STM32MP257 section)): plane 34 has RGB and packed YUV, plane 42
//! adds the semi-planar and planar YUV formats (NV12 among them), plane 49 is
//! RGB only. Nothing here is a hardware measurement.
//! `docs/stm32mp257-ltdc-formats-source.md` does not exist on main yet, so no
//! assertion cites it.

use composition_core::{
    Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Size, Transform, Zpos,
};
use composition_drm::DriverProfile;

const RGB: [PixelFormat; 6] = [
    PixelFormat::ARGB8888,
    PixelFormat::XRGB8888,
    PixelFormat::ABGR8888,
    PixelFormat::XBGR8888,
    PixelFormat::RGB565,
    PixelFormat::fourcc(b"RG24"),
];
const PACKED_YUV: [PixelFormat; 3] = [
    PixelFormat::YUYV,
    PixelFormat::UYVY,
    PixelFormat::fourcc(b"YVYU"),
];
const OVERLAY_YUV: [PixelFormat; 3] = [PixelFormat::NV12, PixelFormat::NV21, PixelFormat::YUV420];

/// Format lists per plane as recorded (shortened to the formats the
/// planner knows by name plus a few more; observed 2026-11-27).
fn formats(index: usize) -> Vec<PixelFormat> {
    let mut list: Vec<PixelFormat> = RGB.to_vec();
    if index < 2 {
        list.extend(PACKED_YUV);
    }
    if index == 1 {
        list.extend(OVERLAY_YUV);
    }
    list
}

fn board() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (index, kind) in [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Overlay]
        .into_iter()
        .enumerate()
    {
        let mut plane = PlaneCaps {
            id: PlaneId([34, 42, 49][index]),
            kind,
            outputs: 1,
            plane_alpha: true,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 2 },
            ..PlaneCaps::default()
        };
        for format in formats(index) {
            plane.formats.push(FormatModifier::linear(format)).unwrap();
        }
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn profiled() -> Capabilities {
    let mut caps = board();
    DriverProfile::Stm32Ltdc.apply(&mut caps);
    caps
}

fn has(caps: &Capabilities, plane: usize, format: PixelFormat) -> bool {
    caps.planes.as_slice()[plane]
        .formats
        .as_slice()
        .iter()
        .any(|f| f.format == format)
}

/// Profile claim, not measured: the profile adds, removes and reorders no
/// format on any plane.
#[test]
fn format_lists_pass_through_unchanged() {
    let before = board();
    let after = profiled();
    for (a, b) in before.planes.as_slice().iter().zip(after.planes.as_slice()) {
        assert_eq!(a.formats.as_slice(), b.formats.as_slice(), "{:?}", a.id);
    }
}

/// NV12 only on plane 42: the lists are observed 2026-11-27
/// (`docs/platform-capabilities.md` (STM32MP257 section), "Formats, plane 42": NV12 NV21 YU12
/// YV12); the profile keeps that and claims nothing more. That the driver
/// handles NV12 on layer 1 is read from source
/// (`docs/stm32mp257-ltdc-yuv-source.md`, "Format to mode": NV12 is
/// `YCM_SP`, `CBF`); colours on screen are not observed.
#[test]
fn nv12_stays_on_plane_42_only() {
    let caps = profiled();
    assert!(!has(&caps, 0, PixelFormat::NV12), "plane 34");
    assert!(has(&caps, 1, PixelFormat::NV12), "plane 42");
    assert!(!has(&caps, 2, PixelFormat::NV12), "plane 49");
}

/// Plane 49 has no YUV format at all (observed 2026-11-27,
/// `docs/platform-capabilities.md` (STM32MP257 section), "Formats, plane 49": RGB only), so the
/// profile must not make one appear (profile claim, not measured).
#[test]
fn plane_49_has_no_yuv() {
    let caps = profiled();
    for f in caps.planes.as_slice()[2].formats.as_slice() {
        assert!(!f.format.is_known_yuv(), "{:?}", f.format);
    }
}

/// The RGB and ARGB formats are on all three planes and stay there
/// (observed 2026-11-27, `docs/platform-capabilities.md` (STM32MP257 section): AR24 XR24 AB24 XB24
/// RG16 on every plane; the profile claims nothing about them).
#[test]
fn rgb_and_argb_on_every_plane() {
    let caps = profiled();
    for plane in 0..3 {
        for format in RGB {
            assert!(has(&caps, plane, format), "plane {plane} {format:?}");
        }
    }
}

/// Packed YUV (YUYV, UYVY) is on planes 34 and 42 only (observed
/// 2026-11-27, `docs/platform-capabilities.md` (STM32MP257 section)); the profile keeps it.
#[test]
fn packed_yuv_on_34_and_42_only() {
    let caps = profiled();
    for format in PACKED_YUV {
        assert!(has(&caps, 0, format));
        assert!(has(&caps, 1, format));
        assert!(!has(&caps, 2, format));
    }
}

/// Modifiers: LINEAR only, kept (observed 2026-11-27: `IN_FORMATS` lists
/// LINEAR for every format; the profile does not touch them).
#[test]
fn every_format_stays_linear() {
    let caps = profiled();
    for plane in caps.planes.as_slice() {
        for f in plane.formats.as_slice() {
            assert_eq!(f.modifier, Modifier::LINEAR);
        }
    }
}

/// The profile does not model "YUV cannot scale" (profile claim, not
/// measured; source: `docs/stm32mp257-ltdc-yuv-source.md` and the profile
/// doc). So NV12 on plane 42 stays listed although plane 42 has a scaling
/// claim: the kernel `TEST_ONLY` check is left to refuse it.
#[test]
fn nv12_listed_on_scaling_plane_42() {
    let caps = profiled();
    let plane = caps.planes.as_slice()[1];
    assert!(plane.scaling.is_some());
    assert!(has(&caps, 1, PixelFormat::NV12));
}
