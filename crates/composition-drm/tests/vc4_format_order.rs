//! Pins, per recorded plane type on HVS5 (BCM2711) and HVS6 (BCM2712): the raw
//! `IN_FORMATS` count against `MAX_FORMATS`, where the linear modifier sits in
//! the raw blob, and which pairs `DriverProfile::Vc4Hvs5` / `Vc4Hvs6` keep.
//!
//! Data (observed 2026-11-27, host UTC; embedded below, no data file added):
//! - `crates/composition-drm/tests/data/bcm2711/props-2026-11-27.txt` (reTerminal
//!   CM4, 6.12.47+rpt-rpi-v8): "IN_FORMATS: 35 formats, 5 modifiers".
//! - `crates/composition-drm/tests/data/bcm2712/props-2026-11-27.txt` (Pi 5,
//!   6.18.50+rpt-rpi-2712): "IN_FORMATS: 45 formats, 5 modifiers".
//! - In both files every plane of every type (Primary, Overlay, Cursor) prints
//!   the identical modifier rows in the same order, so one list per SoC stands
//!   for all three plane types; the test runs it once per type.
//! - `probe-raw-2026-11-27.txt` of the BCM2711 directory lists "formats (32)"
//!   per plane, the first 32 linear formats. The BCM2712 probe-raw was not
//!   compared here, so the HVS6 kept list is derived from the cut, not matched
//!   to a recording.
//!
//! Capping: `DriverProfile::apply` only sees `PlaneCaps`, whose format list
//! holds at most `MAX_FORMATS`. The cut is done earlier in the private
//! `DrmBackend::from_fd` (stable sort linear first, `take(MAX_FORMATS)`), so
//! `cap` restates it as `vc4_format_cap.rs` does. The profile is then applied
//! through its public API. Today's behaviour only; nothing here changes
//! `MAX_FORMATS`. Not in the recording and so not asserted: any per-plane
//! difference in the lists.

use composition_core::limits::MAX_FORMATS;
use composition_core::{
    Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Size,
};
use composition_drm::DriverProfile;

const T_TILED: Modifier = Modifier(0x0700_0000_0000_0001);
const SAND64: Modifier = Modifier(0x0700_0000_0000_0003);
const SAND128: Modifier = Modifier(0x0700_0000_0000_0004);
const SAND256: Modifier = Modifier(0x0700_0000_0000_0005);

const TILED_RGB: &str = "XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15";
const NV: &str = "NV12 NV21";
const SAND128_ROW: &str = "NV12 NV21 P030";

const BCM2711_LINEAR: &str = "XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15 RG24 BG24 YU16 YV16 YU24 \
YV24 YU12 YV12 NV12 NV21 NV16 NV61 XR30 AR30 AB30 XB30 RGB8 BGR8 XR12 AR12 XB12 AB12 BX12 BA12 \
RX12 RA12";
const BCM2712_LINEAR: &str = "XR24 AR24 AB24 XB24 RX24 RA24 BX24 BA24 RG16 BG16 AR15 XR15 RG24 \
BG24 YU16 YV16 YU24 YV24 YU12 YV12 NV12 NV21 NV16 NV61 XR30 AR30 AB30 XB30 RGB8 BGR8 XR12 AR12 \
XB12 AB12 BX12 BA12 RX12 RA12 P010 P012 P016 S010 S012 S016";

const PLANE_TYPES: [PlaneKind; 3] = [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Cursor];

fn fourcc(name: &str) -> PixelFormat {
    let b: [u8; 4] = name.as_bytes().try_into().expect("four characters");
    PixelFormat::fourcc(&b)
}

/// Raw blob in the recorded row order: T_TILED, SAND128, SAND64, SAND256, linear.
fn raw(linear: &str) -> Vec<FormatModifier> {
    let rows = [
        (T_TILED, TILED_RGB),
        (SAND128, SAND128_ROW),
        (SAND64, NV),
        (SAND256, NV),
        (Modifier::LINEAR, linear),
    ];
    rows.iter()
        .flat_map(|(modifier, names)| {
            names.split_whitespace().map(|n| FormatModifier {
                format: fourcc(n),
                modifier: *modifier,
            })
        })
        .collect()
}

/// `DrmBackend::from_fd`'s cut: stable sort linear first, keep `MAX_FORMATS`.
fn cap(mut pairs: Vec<FormatModifier>) -> Vec<FormatModifier> {
    pairs.sort_by_key(|p| p.modifier != Modifier::LINEAR);
    pairs.truncate(MAX_FORMATS);
    pairs
}

fn through_profile(profile: DriverProfile, kind: PlaneKind, kept: &[FormatModifier]) -> PlaneCaps {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind,
        outputs: 1,
        ..PlaneCaps::default()
    };
    for p in kept {
        plane.formats.push(*p).unwrap();
    }
    caps.planes.push(plane).unwrap();
    profile.apply(&mut caps);
    caps.planes[0]
}

fn first_linear(list: &[FormatModifier]) -> usize {
    list.iter()
        .position(|p| p.modifier == Modifier::LINEAR)
        .unwrap()
}

fn check(profile: DriverProfile, linear: &str, raw_total: usize, linear_total: usize) {
    let full = raw(linear);
    for kind in PLANE_TYPES {
        // (a) raw count, and that it exceeds the cap.
        assert_eq!(full.len(), raw_total);
        assert!(full.len() > MAX_FORMATS);
        // (b) in the raw blob the vendor rows come first, linear is last.
        assert_eq!(first_linear(&full), full.len() - linear_total);
        // (c) the cut puts linear first and drops every vendor pair.
        let kept = cap(full.clone());
        assert_eq!(kept.len(), MAX_FORMATS);
        assert!(kept.iter().all(|p| p.modifier == Modifier::LINEAR));
        assert_eq!(kept[..], full[full.len() - linear_total..][..MAX_FORMATS]);
        // The profile keeps all of them (nothing left for its filter to drop).
        let out = through_profile(profile, kind, &kept);
        assert_eq!(out.formats.as_slice(), kept.as_slice());
        for m in [T_TILED, SAND64, SAND128, SAND256] {
            assert!(out.formats.as_slice().iter().all(|p| p.modifier != m));
        }
    }
}

#[test]
fn cap_is_32() {
    assert_eq!(MAX_FORMATS, 32);
}

#[test]
fn hvs5_bcm2711_all_plane_types() {
    // 35 formats; 49 pairs: 15 vendor + 34 linear.
    check(DriverProfile::Vc4Hvs5, BCM2711_LINEAR, 49, 34);
    let kept = cap(raw(BCM2711_LINEAR));
    let want: Vec<_> = BCM2711_LINEAR
        .split_whitespace()
        .take(MAX_FORMATS)
        .map(fourcc)
        .collect();
    let got: Vec<_> = kept.iter().map(|p| p.format).collect();
    assert_eq!(got, want);
    // The last two linear pairs (RX12 RA12) are cut as well.
    assert!(!kept.iter().any(|p| p.format == fourcc("RX12")));
}

#[test]
fn hvs6_bcm2712_all_plane_types() {
    // 45 formats; 59 pairs: 15 vendor + 44 linear.
    check(DriverProfile::Vc4Hvs6, BCM2712_LINEAR, 59, 44);
    let kept = cap(raw(BCM2712_LINEAR));
    // RX24 sits in slot 4 and survives; P010..S016 are cut.
    assert_eq!(kept[4].format, fourcc("RX24"));
    for gone in ["P010", "P012", "P016", "S010", "S012", "S016"] {
        assert!(!kept.iter().any(|p| p.format == fourcc(gone)));
    }
}

#[test]
fn hvs6_filter_acts_only_on_what_the_cap_would_have_hidden() {
    // Control: with vendor pairs placed in the slots by hand (unreachable from
    // the live backend) Hvs6 removes T_TILED and SAND64 pairs; Hvs5 does not.
    let vendor: Vec<_> = raw(BCM2712_LINEAR)
        .into_iter()
        .filter(|p| p.modifier == T_TILED || p.modifier == SAND64)
        .collect();
    assert_eq!(vendor.len(), 10);
    let hvs6 = through_profile(DriverProfile::Vc4Hvs6, PlaneKind::Overlay, &vendor);
    assert!(hvs6.formats.as_slice().is_empty());
    let hvs5 = through_profile(DriverProfile::Vc4Hvs5, PlaneKind::Overlay, &vendor);
    assert_eq!(hvs5.formats.as_slice(), vendor.as_slice());
}
