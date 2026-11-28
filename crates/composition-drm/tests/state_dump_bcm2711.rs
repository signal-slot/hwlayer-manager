//! Host test of the recorded BCM2711 (HVS5, vc4) DRM atomic state dump.
//!
//! Fixtures, all read-only recordings on the reTerminal (Raspberry Pi CM4,
//! kernel 6.12.47+rpt-rpi-v8); nothing here is a new hardware result:
//!
//! * `tests/data/bcm2711/debugfs-2026-11-28-state.txt`, observed 2026-11-28:
//!   `/sys/kernel/debug/dri/<card>/state` on the idle board (fbcon on DSI-1).
//! * `tests/data/bcm2711/props-2026-11-27.txt`, observed 2026-11-27: the
//!   `props` example, per plane the `type` and the possible-CRTC mask.
//! * `tests/data/bcm2711/probe-raw-2026-11-27.txt`, observed 2026-11-27: the
//!   `probe --raw` example, the planes the backend keeps (16 of 60).
//!
//! The dump is parsed with a test-local parser (`plane[id]: name`, `crtc=`,
//! `fb=`, `normalized-zpos=` which the kernel prints in hex, and the
//! `crtc[id]: name` blocks with `enable=` and `plane_mask=`). It pins the
//! plane count, the planes per CRTC (from the props fixture's possible-CRTC
//! masks; the dump has no such field), the planes bound at idle and the zpos
//! values, then checks that `DriverProfile::Vc4Hvs5` agrees with the
//! recorded topology.
//!
//! Profile difference, recorded: the profile (`src/profile/vc4.rs`) sets
//! scaling, `max_source` and one LBM resource group over the planes the
//! backend kept; it holds no plane or CRTC counts. The dump shows 60 planes
//! and 6 CRTCs, of which only 16 planes of pixelvalve-1 are kept by the
//! probe (`MAX_PLANES`), so the other 44 are never seen by the profile.

mod common;

use common::recorded;
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const STATE: &str = include_str!("data/bcm2711/debugfs-2026-11-28-state.txt");
const PROPS: &str = include_str!("data/bcm2711/props-2026-11-27.txt");
const PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");

#[derive(Debug)]
struct Plane {
    id: u32,
    name: String,
    crtc: Option<String>,
    fb: u32,
    zpos: u32,
}

#[derive(Debug)]
struct Crtc {
    id: u32,
    name: String,
    enable: bool,
    plane_mask: u32,
}

fn header(line: &str, kind: &str) -> Option<(u32, String)> {
    let rest = line.strip_prefix(kind)?.strip_prefix('[')?;
    let (id, name) = rest.split_once("]: ")?;
    Some((id.parse().ok()?, name.to_string()))
}

fn parse_state(text: &str) -> (Vec<Plane>, Vec<Crtc>) {
    enum Cur {
        None,
        Plane,
        Crtc,
    }
    let mut planes = Vec::new();
    let mut crtcs = Vec::new();
    let mut cur = Cur::None;
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        if let Some((id, name)) = header(line, "plane") {
            planes.push(Plane {
                id,
                name,
                crtc: None,
                fb: 0,
                zpos: u32::MAX,
            });
            cur = Cur::Plane;
        } else if let Some((id, name)) = header(line, "crtc") {
            crtcs.push(Crtc {
                id,
                name,
                enable: false,
                plane_mask: 0,
            });
            cur = Cur::Crtc;
        } else if !line.starts_with('\t') {
            cur = Cur::None;
        } else if line.starts_with("\t\t") {
            // Nested framebuffer details.
        } else if let Some((key, value)) = line.trim().split_once('=') {
            match (&cur, key) {
                (Cur::Plane, "crtc") => {
                    let p = planes.last_mut().unwrap();
                    p.crtc = (value != "(null)").then(|| value.to_string());
                }
                (Cur::Plane, "fb") => planes.last_mut().unwrap().fb = value.parse().unwrap(),
                (Cur::Plane, "normalized-zpos") => {
                    planes.last_mut().unwrap().zpos = u32::from_str_radix(value, 16).unwrap()
                }
                (Cur::Crtc, "enable") => crtcs.last_mut().unwrap().enable = value == "1",
                (Cur::Crtc, "plane_mask") => {
                    crtcs.last_mut().unwrap().plane_mask = value.parse().unwrap()
                }
                _ => {}
            }
        }
    }
    (planes, crtcs)
}

/// The props fixture: `plane <id>: possible_crtcs 0b<mask> ...` followed by
/// the `type (id N): enum {...} [immutable] = V (Name)` line. Plane id to
/// (lower-case kind, mask).
fn possible_masks(text: &str) -> BTreeMap<u32, (String, u32)> {
    let mut map = BTreeMap::new();
    let mut cur: Option<(u32, u32)> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let (id, rest) = rest.split_once(": possible_crtcs 0b").unwrap();
            let mask = rest.split_whitespace().next().unwrap();
            cur = Some((id.parse().unwrap(), u32::from_str_radix(mask, 2).unwrap()));
        } else if let (Some((id, mask)), true) = (cur, line.trim().starts_with("type (id")) {
            let name = line.rsplit_once('(').unwrap().1.trim_end_matches(')');
            map.insert(id, (name.to_lowercase(), mask));
            cur = None;
        }
    }
    map
}

/// The probe fixture: `plane <id> type <kind> possible crtcs 0b<mask> (..)`
/// lines of the raw section. Plane id to (kind, mask).
fn probe_masks(text: &str) -> BTreeMap<u32, (String, u32)> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() > 6 && w[0] == "plane" && w[2] == "type" && w[4] == "possible" {
            let mask = u32::from_str_radix(w[6].trim_start_matches("0b"), 2).unwrap();
            map.insert(w[1].parse().unwrap(), (w[3].to_string(), mask));
        }
    }
    map
}

#[test]
fn state_dump_pins_planes_crtcs_and_idle_binding() {
    let (planes, crtcs) = parse_state(STATE);

    assert_eq!(planes.len(), 60);
    assert_eq!(planes[0].name, "plane-0");
    assert_eq!(planes[59].name, "plane-59");
    let crtc_names: Vec<&str> = crtcs.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        crtc_names,
        [
            "txp",
            "pixelvalve-0",
            "pixelvalve-1",
            "pixelvalve-2",
            "pixelvalve-4",
            "pixelvalve-3"
        ]
    );
    let crtc_ids: Vec<u32> = crtcs.iter().map(|c| c.id).collect();
    assert_eq!(crtc_ids, [59, 78, 90, 102, 114, 126]);

    // Idle: only plane 79 (plane-2) is bound, to pixelvalve-1 with
    // framebuffer 722 (fbcon); every other plane has crtc=(null), fb=0.
    let bound: Vec<&Plane> = planes.iter().filter(|p| p.crtc.is_some()).collect();
    assert_eq!(bound.len(), 1);
    assert_eq!((bound[0].id, bound[0].name.as_str()), (79, "plane-2"));
    assert_eq!(bound[0].crtc.as_deref(), Some("pixelvalve-1"));
    assert_eq!(bound[0].fb, 722);
    assert!(planes
        .iter()
        .filter(|p| p.crtc.is_none())
        .all(|p| p.fb == 0));

    // Only pixelvalve-1 is enabled; plane_mask 4 is bit 2, plane index 2.
    let enabled: Vec<&Crtc> = crtcs.iter().filter(|c| c.enable).collect();
    assert_eq!(enabled.len(), 1);
    assert_eq!(enabled[0].name, "pixelvalve-1");
    assert_eq!(enabled[0].plane_mask, 1 << 2);
    assert!(crtcs
        .iter()
        .filter(|c| !c.enable)
        .all(|c| c.plane_mask == 0));
}

#[test]
fn state_dump_zpos_values() {
    let (planes, _) = parse_state(STATE);
    assert!(planes.iter().all(|p| p.zpos != u32::MAX));
    // Primaries: zpos 0.
    assert!(planes[..6].iter().all(|p| p.zpos == 0));
    // 16 shared overlays: 1..=0x10.
    let shared: Vec<u32> = planes[6..22].iter().map(|p| p.zpos).collect();
    assert_eq!(shared, (1..=0x10).collect::<Vec<u32>>());
    // 32 CRTC-0-only overlays: 1..=0x20.
    let own: Vec<u32> = planes[22..54].iter().map(|p| p.zpos).collect();
    assert_eq!(own, (1..=0x20).collect::<Vec<u32>>());
    // Six cursors, all at 0x11 (17), above the 16 shared overlays.
    assert!(planes[54..].iter().all(|p| p.zpos == 0x11));
}

#[test]
fn planes_per_crtc_from_props_fixture_agree_with_the_dump() {
    let (planes, crtcs) = parse_state(STATE);
    let masks = possible_masks(PROPS);
    let dump_ids: Vec<u32> = planes.iter().map(|p| p.id).collect();
    let props_ids: Vec<u32> = masks.keys().copied().collect();
    assert_eq!(dump_ids, props_ids);
    // The two recordings (a day apart) agree on kind and mask per plane.
    assert_eq!(masks, probe_masks(PROBE));

    // Mask bit i is the i-th CRTC of the dump (txp, pv0, pv1, pv2, pv4, pv3).
    let count = |crtc: usize, kind: &str| {
        masks
            .values()
            .filter(|(k, m)| k == kind && m & (1 << crtc) != 0)
            .count()
    };
    // (primary, overlay, cursor) reachable per CRTC. txp reaches 32 overlays
    // of its own; each pixelvalve reaches its primary, the 16
    // shared overlays; each CRTC, txp included, has one cursor.
    for (i, crtc) in crtcs.iter().enumerate() {
        let want = if i == 0 { (1, 32, 1) } else { (1, 16, 1) };
        let got = (count(i, "primary"), count(i, "overlay"), count(i, "cursor"));
        assert_eq!(got, want, "crtc {} ({})", crtc.id, crtc.name);
    }

    // The enabled CRTC's plane_mask names a plane the props fixture says
    // that CRTC can reach.
    let idx = crtcs.iter().position(|c| c.enable).unwrap();
    let bit = crtcs[idx].plane_mask.trailing_zeros() as usize;
    let (kind, mask) = &masks[&planes[bit].id];
    assert_eq!(kind, "primary");
    assert_ne!(mask & (1 << idx), 0);
}

#[test]
fn profile_hvs5_agrees_with_the_recorded_topology() {
    let (planes, _) = parse_state(STATE);
    let masks = possible_masks(PROPS);

    let mut caps = recorded::load(PROBE).expect("probe fixture").caps;
    // The probe's 16 planes are those the backend keeps for pixelvalve-1
    // (mask bit 2): each exists in the dump, and at idle only the primary
    // is bound.
    assert_eq!(caps.planes.len(), 16);
    let bound_id = planes.iter().find(|p| p.crtc.is_some()).unwrap().id;
    for plane in caps.planes.as_slice() {
        let id = plane.id.0;
        let (_, mask) = &masks[&id];
        assert_ne!(mask & (1 << 2), 0, "plane {id} reaches pixelvalve-1");
        let dump = planes.iter().find(|p| p.id == id).unwrap();
        assert_eq!(dump.crtc.is_some(), id == bound_id, "plane {id}");
    }
    assert!(caps.planes.as_slice().iter().any(|p| p.id.0 == bound_id));

    DriverProfile::Vc4Hvs5.apply(&mut caps);
    // HVS5 claim: one LBM group of capacity 8, scaling on every non-cursor
    // plane (15 of the 16 kept). The dump holds no scaler state to check
    // this against.
    assert_eq!(caps.resource_groups.len(), 1);
    assert_eq!(caps.resource_groups.as_slice()[0].capacity, 8);
    let scaled = caps
        .planes
        .as_slice()
        .iter()
        .filter(|p| p.scaling.is_some());
    assert_eq!(scaled.count(), 15);
}
