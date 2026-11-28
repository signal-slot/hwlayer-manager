//! Plane types and per-CRTC plane arithmetic on the recorded NanoPC-T6
//! (RK3588, VOP2) topology (RK Q3, Q8).
//!
//! Every fact below was observed on the 2026-11-27 recording (kernel
//! 6.18.55-current-rockchip64, DRM master, no display manager):
//! - `tests/data/rk3588/props-2026-11-27.txt`: per plane `possible_crtcs`, the
//!   `type` property and the full property list, for both CRTCs.
//! - `tests/data/rk3588/probe-raw-2026-11-27.txt`: the probe summary, which
//!   only knows the one active output, loaded through `common::recorded`.
//!
//! `profile_rk3588.rs` and `generic_rk3588.rs` already pin the class counts,
//! the seven planes that reach CRTC 81, formats and scaling. This file adds
//! what they do not state: the type of each plane, `possible_crtcs` per plane
//! and the plane count per CRTC, that the recording has no Cursor plane and no
//! property or entry that would name a Cluster `win1` or an Esmart multi-area
//! plane, and that the profile leaves kind, outputs and zpos as KMS reported.
//!
//! The recording carries no plane names: KMS does not name VOP2 windows, so
//! no name is asserted. It carries the current rotation value only, not the
//! supported bits.

mod common;

use common::recorded;
use composition_core::{Capabilities, PlaneId, PlaneKind, Zpos};
use composition_drm::DriverProfile;

const PROBE: &str = include_str!("data/rk3588/probe-raw-2026-11-27.txt");
const PROPS: &str = include_str!("data/rk3588/props-2026-11-27.txt");

/// One plane block of the `props` dump.
struct PropsPlane {
    id: u32,
    possible_crtcs: u32,
    kind: PlaneKind,
    properties: Vec<String>,
}

fn props_planes() -> Vec<PropsPlane> {
    let mut planes: Vec<PropsPlane> = Vec::new();
    for line in PROPS.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let (id, rest) = rest
                .split_once(": possible_crtcs 0b")
                .expect("plane header");
            let mask = rest.split_whitespace().next().expect("mask");
            planes.push(PropsPlane {
                id: id.parse().expect("plane id"),
                possible_crtcs: u32::from_str_radix(mask, 2).expect("binary mask"),
                kind: PlaneKind::Overlay,
                properties: Vec::new(),
            });
        } else if let Some(plane) = planes.last_mut() {
            let Some(prop) = line.strip_prefix("    ") else {
                continue;
            };
            if prop.starts_with(' ') {
                continue; // IN_FORMATS sub-lines
            }
            let name = prop.split(" (id ").next().expect("name").to_string();
            if name == "type" {
                plane.kind = if prop.ends_with("= 1 (Primary)") {
                    PlaneKind::Primary
                } else if prop.ends_with("= 0 (Overlay)") {
                    PlaneKind::Overlay
                } else if prop.ends_with("= 2 (Cursor)") {
                    PlaneKind::Cursor
                } else {
                    panic!("unknown type line: {prop}")
                };
            }
            plane.properties.push(name);
        }
    }
    planes
}

fn recorded_caps() -> Capabilities {
    recorded::load(PROBE).expect("probe dump loads").caps
}

fn rk3588() -> Capabilities {
    let mut caps = recorded_caps();
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    caps
}

/// (plane id, type, possible_crtcs bit mask over the two CRTC indices).
const RECORDED: [(u32, PlaneKind, u32); 8] = [
    (33, PlaneKind::Primary, 0b01),
    (39, PlaneKind::Primary, 0b10),
    (45, PlaneKind::Overlay, 0b11),
    (51, PlaneKind::Overlay, 0b11),
    (57, PlaneKind::Overlay, 0b11),
    (63, PlaneKind::Overlay, 0b11),
    (69, PlaneKind::Overlay, 0b11),
    (75, PlaneKind::Overlay, 0b11),
];

#[test]
fn props_dump_has_the_recorded_types_and_masks() {
    let planes = props_planes();
    let got: Vec<(u32, PlaneKind, u32)> = planes
        .iter()
        .map(|p| (p.id, p.kind, p.possible_crtcs))
        .collect();
    assert_eq!(got, RECORDED);
}

#[test]
fn per_crtc_plane_counts() {
    let planes = props_planes();
    let on = |crtc: u32, kind: PlaneKind| {
        planes
            .iter()
            .filter(|p| p.possible_crtcs & (1 << crtc) != 0 && p.kind == kind)
            .count()
    };
    // CRTC index 0 is video_port0 (CRTC 81), index 1 is video_port1 (82).
    assert_eq!(
        (on(0, PlaneKind::Primary), on(0, PlaneKind::Overlay)),
        (1, 6)
    );
    assert_eq!(
        (on(1, PlaneKind::Primary), on(1, PlaneKind::Overlay)),
        (1, 6)
    );
    // Seven candidates per CRTC, six of them shared with the other CRTC.
    let shared = planes.iter().filter(|p| p.possible_crtcs == 0b11).count();
    assert_eq!(shared, 6);
    // Each CRTC has exactly one primary of its own.
    assert_eq!(
        planes
            .iter()
            .filter(|p| p.kind == PlaneKind::Primary && p.possible_crtcs.count_ones() == 1)
            .count(),
        2
    );
}

#[test]
fn no_cursor_no_win1_no_multi_area_plane() {
    let planes = props_planes();
    assert_eq!(planes.len(), 8);
    assert!(planes.iter().all(|p| p.kind != PlaneKind::Cursor));
    // Four Cluster and four Esmart windows account for all eight planes (the
    // class counts are pinned in profile_rk3588.rs), so no Cluster win1 and no
    // Esmart multi-area region is listed as a further plane. The property set
    // is identical on all planes: nothing names a second area, a window or a
    // class.
    let expected = [
        "CRTC_H",
        "CRTC_ID",
        "CRTC_W",
        "CRTC_X",
        "CRTC_Y",
        "FB_ID",
        "IN_FENCE_FD",
        "IN_FORMATS",
        "SRC_H",
        "SRC_W",
        "SRC_X",
        "SRC_Y",
        "alpha",
        "pixel blend mode",
        "rotation",
        "type",
        "zpos",
    ];
    for p in &planes {
        assert_eq!(
            p.properties.as_slice(),
            expected.as_slice(),
            "plane {}",
            p.id
        );
    }
    // The driver reports a 64x64 cursor size, yet no plane is of type Cursor.
    assert!(PROBE.contains("driver cap cursor width: 64"));
}

#[test]
fn probe_summary_agrees_with_the_props_dump() {
    let caps = recorded_caps();
    assert_eq!(caps.planes.len(), 8);
    let props = props_planes();
    for plane in caps.planes.as_slice() {
        let rec = props
            .iter()
            .find(|p| PlaneId(p.id) == plane.id)
            .unwrap_or_else(|| panic!("plane {:?} missing from props", plane.id));
        assert_eq!(plane.kind, rec.kind, "plane {:?}", plane.id);
        // The probe summary has one output (CRTC index 0): bit 0 only.
        assert_eq!(
            plane.outputs,
            rec.possible_crtcs & 1,
            "plane {:?} outputs",
            plane.id
        );
    }
}

#[test]
fn profile_keeps_kind_outputs_zpos_and_ids() {
    let before = recorded_caps();
    let after = rk3588();
    assert_eq!(after.planes.len(), 8);
    for (old, new) in before.planes.iter().zip(after.planes.iter()) {
        assert_eq!(new.id, old.id);
        assert_eq!(new.kind, old.kind);
        assert_eq!(new.outputs, old.outputs);
        assert_eq!(new.zpos, Zpos::Range { min: 0, max: 7 });
        assert_eq!(new.zpos, old.zpos);
    }
    // Reachable planes of the one recorded output: seven, one Primary.
    let reach: Vec<_> = after.planes.iter().filter(|p| p.outputs & 1 != 0).collect();
    assert_eq!(reach.len(), 7);
    let count = |kind| reach.iter().filter(|p| p.kind == kind).count();
    assert_eq!(count(PlaneKind::Primary), 1);
    assert_eq!(count(PlaneKind::Overlay), 6);
}
