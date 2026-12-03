//! The recorded RK3588 (VOP2) debugfs state and VOP2 summary, parsed and
//! pinned against the other NanoPC-T6 fixtures and the `Rk3588Vop2` profile.
//!
//! Fixtures (all under `tests/data/rk3588/`):
//! - `debugfs-2026-11-28-state.txt`, observed 2026-11-28 (kernel
//!   6.18.55-current-rockchip64): `dri/display-subsystem/state`, read-only,
//!   fbcon the only DRM client, one 1920x1080 mode on video_port0.
//! - `debugfs-2026-11-28-vop2-summary.txt`, observed 2026-11-28 (same
//!   kernel and state): `dri/display-subsystem/vop2/summary`.
//! - `props-2026-11-27.txt` and `probe-raw-2026-11-27.txt`, observed
//!   2026-11-27 (same kernel): plane ids, types and possible CRTCs.
//!
//! What this shows about `normalized-zpos` (RK Q6) is an inference from one
//! idle state. It is not a measurement of equal-zpos behaviour: nothing was
//! committed while it was recorded, and no equal-zpos commit is read here.
//!
//! Finding recorded by these tests: the planes' `normalized-zpos` values are
//! NOT distinct across all eight planes (Cluster0 and Esmart0 are both 0,
//! Cluster1 and Esmart1 both 1). They are distinct within each window class,
//! and Cluster0, the only plane bound to a CRTC, has 0.

use composition_core::{Capabilities, PlaneCaps, PlaneId, Transform};
use composition_drm::DriverProfile;

mod common;
use common::recorded::{self, VENDOR_ARM};

const STATE: &str = include_str!("data/rk3588/debugfs-2026-11-28-state.txt");
const SUMMARY: &str = include_str!("data/rk3588/debugfs-2026-11-28-vop2-summary.txt");
const PROBE: &str = include_str!("data/rk3588/probe-raw-2026-11-27.txt");
const PROPS: &str = include_str!("data/rk3588/props-2026-11-27.txt");

#[derive(Debug)]
struct StatePlane {
    id: u32,
    name: String,
    crtc: Option<String>,
    rotation: u32,
    zpos: u32,
}

/// The `plane[id]: name` blocks of the state dump (tab-indented keys).
fn parse_state(text: &str) -> Vec<StatePlane> {
    let mut planes: Vec<StatePlane> = Vec::new();
    let mut in_plane = false;
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("plane[") {
            let (id, name) = rest.split_once("]: ").expect("plane header");
            planes.push(StatePlane {
                id: id.parse().unwrap(),
                name: name.trim().to_string(),
                crtc: None,
                rotation: 0,
                zpos: u32::MAX,
            });
            in_plane = true;
        } else if !line.starts_with('\t') {
            in_plane = false; // crtc[..], connector[..]
        } else if in_plane && !line.starts_with("\t\t") {
            let p = planes.last_mut().unwrap();
            let key = line.trim();
            if let Some(v) = key.strip_prefix("crtc=") {
                p.crtc = (v != "(null)").then(|| v.to_string());
            } else if let Some(v) = key.strip_prefix("rotation=") {
                p.rotation = v.parse().unwrap();
            } else if let Some(v) = key.strip_prefix("normalized-zpos=") {
                p.zpos = v.parse().unwrap();
            }
        }
    }
    planes
}

fn planes() -> Vec<StatePlane> {
    parse_state(STATE)
}

fn by_name<'a>(planes: &'a [StatePlane], name: &str) -> &'a StatePlane {
    planes.iter().find(|p| p.name == name).expect(name)
}

#[test]
fn plane_ids_and_names() {
    let got: Vec<(u32, String)> = planes().into_iter().map(|p| (p.id, p.name)).collect();
    let want: Vec<(u32, String)> = [
        (33, "Cluster0-win0"),
        (39, "Cluster1-win0"),
        (45, "Cluster2-win0"),
        (51, "Cluster3-win0"),
        (57, "Esmart0-win0"),
        (63, "Esmart1-win0"),
        (69, "Esmart2-win0"),
        (75, "Esmart3-win0"),
    ]
    .iter()
    .map(|(i, n)| (*i, n.to_string()))
    .collect();
    assert_eq!(got, want);
    // Only win0 of each window is a KMS plane here (RK Q8, inferred).
    assert!(planes().iter().all(|p| p.name.ends_with("-win0")));
}

#[test]
fn only_cluster0_is_bound_and_it_is_on_video_port0() {
    for p in &planes() {
        let want = (p.name == "Cluster0-win0").then_some("video_port0");
        assert_eq!(p.crtc.as_deref(), want, "{}", p.name);
        assert_eq!(p.rotation, 1, "{}: rotation=1 is rotate-0 only", p.name);
    }
    // The CRTC section agrees: video_port0 holds one plane, video_port1 none.
    assert!(STATE.contains("crtc[81]: video_port0"));
    assert!(STATE.contains("\tplane_mask=1\n"));
    assert!(STATE.contains("\tplane_mask=0\n"));
}

#[test]
fn normalized_zpos_values() {
    let planes = planes();
    let z = |n: &str| by_name(&planes, n).zpos;
    let cluster: Vec<u32> = (0..4).map(|i| z(&format!("Cluster{i}-win0"))).collect();
    let esmart: Vec<u32> = (0..4).map(|i| z(&format!("Esmart{i}-win0"))).collect();
    assert_eq!(cluster, [0, 1, 2, 3]);
    assert_eq!(esmart, [0, 1, 6, 7]);

    // Distinct within each class, but not across all eight planes.
    let mut all: Vec<u32> = planes.iter().map(|p| p.zpos).collect();
    all.sort_unstable();
    assert_eq!(all.len(), 8);
    all.dedup();
    assert_eq!(all, [0, 1, 2, 3, 6, 7], "values 0 and 1 occur twice");

    // Inference only (one idle state, not a measurement of equal zpos): the
    // values are neither one global 0..=7 sequence over all planes nor a
    // per-CRTC renumbering; the unbound planes' values look like defaults.
    // So the dump cannot say whether zpos is global or per CRTC once planes
    // are bound to both video ports.
    assert_eq!(z("Cluster0-win0"), 0);
}

#[test]
fn summary_window_to_port_mapping() {
    let mut port = None;
    let mut windows: Vec<(String, String, String)> = Vec::new();
    let mut ports: Vec<(String, String)> = Vec::new();
    for line in SUMMARY.lines().filter(|l| !l.starts_with('#')) {
        if let Some(rest) = line.strip_prefix("Video Port") {
            let (n, state) = rest.split_once(": ").unwrap();
            port = Some(n.to_string());
            ports.push((n.to_string(), state.trim().to_string()));
        } else if let Some(rest) = line.strip_prefix("    ") {
            if let Some((name, state)) = rest.split_once(": ") {
                if name.contains("-win") {
                    windows.push((port.clone().unwrap(), name.into(), state.trim().into()));
                }
            }
        }
    }
    assert_eq!(
        ports,
        [
            ("0".to_string(), "ACTIVE".to_string()),
            ("1".to_string(), "DISABLED".to_string())
        ]
    );
    // One active window only; the summary lists no unbound windows.
    assert_eq!(
        windows,
        [(
            "0".to_string(),
            "Cluster0-win0".to_string(),
            "ACTIVE".to_string()
        )]
    );
    assert!(SUMMARY.contains("Connector: HDMI-A-1"));
    assert!(SUMMARY.contains("zpos: 0\n"));
    assert!(SUMMARY.contains("win_id: 0\n"));
    assert!(SUMMARY.contains("rotate: xmirror: 0 ymirror: 0 rotate_90: 0 rotate_270: 0"));
}

/// `plane N type T possible crtcs 0bM` lines of a raw dump.
fn possible(text: &str) -> Vec<(u32, String, u32)> {
    text.lines()
        .filter_map(|l| {
            let r = l.strip_prefix("plane ")?;
            let (id, rest) = r.split_once(" type ")?;
            let (kind, rest) = rest.split_once(" possible crtcs 0b")?;
            let mask = rest.split_whitespace().next()?;
            Some((
                id.parse().ok()?,
                kind.into(),
                u32::from_str_radix(mask, 2).ok()?,
            ))
        })
        .collect()
}

#[test]
fn cross_check_against_props_and_probe() {
    let state = planes();
    let probe = possible(PROBE);
    // props: `plane N: possible_crtcs 0bM (...), current crtc Some(81)|None`.
    let props: Vec<(u32, u32, bool)> = PROPS
        .lines()
        .filter_map(|l| {
            let (id, rest) = l
                .strip_prefix("plane ")?
                .split_once(": possible_crtcs 0b")?;
            let mask = rest.split_whitespace().next()?;
            Some((
                id.parse().ok()?,
                u32::from_str_radix(mask, 2).ok()?,
                rest.contains("current crtc Some(81)"),
            ))
        })
        .collect();
    let mut want: Vec<u32> = state.iter().map(|p| p.id).collect();
    want.sort_unstable();
    let mut probe_ids: Vec<u32> = probe.iter().map(|p| p.0).collect();
    probe_ids.sort_unstable();
    assert_eq!(probe_ids, want, "probe: same plane ids as the state dump");
    let mut props_ids: Vec<u32> = props.iter().map(|p| p.0).collect();
    props_ids.sort_unstable();
    assert_eq!(props_ids, want, "props: same plane ids as the state dump");
    for sp in &state {
        let (_, mask, on_vp0) = props.iter().find(|p| p.0 == sp.id).unwrap();
        let (_, _, pmask) = probe.iter().find(|p| p.0 == sp.id).unwrap();
        assert_eq!(mask, pmask, "{}: props and probe agree on CRTCs", sp.name);
        // props (2026-11-27) and the state dump (2026-11-28) agree on binding.
        assert_eq!(*on_vp0, sp.crtc.is_some(), "{}", sp.name);
    }
    // Cluster0 reaches only video_port0 (crtc 81), Cluster1 only video_port1.
    let mask = |id: u32| probe.iter().find(|p| p.0 == id).unwrap().2;
    assert_eq!(mask(33), 0b01);
    assert_eq!(mask(39), 0b10);
    let bound = state.iter().find(|p| p.crtc.is_some()).unwrap();
    assert_ne!(mask(bound.id) & 1, 0);
    // The two primaries are Cluster0/Cluster1, the rest overlays.
    for p in &state {
        let kind = &probe.iter().find(|q| q.0 == p.id).unwrap().1;
        let primary = p.name == "Cluster0-win0" || p.name == "Cluster1-win0";
        assert_eq!(kind == "primary", primary, "{}", p.name);
    }
}

fn is_cluster(p: &PlaneCaps) -> bool {
    p.formats
        .iter()
        .any(|f| (f.modifier.0 >> 56) as u8 == VENDOR_ARM)
}

fn profiled() -> Capabilities {
    let mut caps = recorded::load(PROBE).expect("probe loads").caps;
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    caps
}

#[test]
fn profile_agrees_with_the_recorded_plane_count_and_classes() {
    let caps = profiled();
    let state = planes();
    assert_eq!(caps.planes.len(), state.len(), "eight planes recorded");
    for sp in &state {
        let pc = caps
            .planes
            .iter()
            .find(|p| p.id == PlaneId(sp.id))
            .unwrap_or_else(|| panic!("plane {} in caps", sp.id));
        // The profile tells the class by AFBC modifiers; the dump's name
        // gives the same answer on every plane.
        assert_eq!(
            is_cluster(pc),
            sp.name.starts_with("Cluster"),
            "{}",
            sp.name
        );
        // rotation=1 (rotate-0 only) is the dump's current value; the
        // profile offers the measured set per class (rotation session,
        // observed 2026-11-28): never rotate-180, rotate-90 on Cluster only.
        assert_eq!(
            pc.transforms & Transform::Rotate180.mask(),
            0,
            "{}",
            sp.name
        );
        assert_eq!(
            pc.transforms & Transform::Rotate90.mask() != 0,
            is_cluster(pc),
            "{}",
            sp.name
        );
    }
    let clusters = caps.planes.iter().filter(|p| is_cluster(p)).count();
    assert_eq!(clusters, 4);
    assert_eq!(caps.planes.len() - clusters, 4);
}
