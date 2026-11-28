//! Host test of the recorded BCM2712 (Raspberry Pi 5, HVS6) DRM atomic state
//! dump: planes per CRTC and which planes are bound at idle (HVS Q5).
//!
//! Fixtures, all under `tests/data/bcm2712/`:
//! - `debugfs-2026-11-28-state.txt`: observed 2026-11-28, read-only
//!   `/sys/kernel/debug/dri/1/state`, board idle (fbcon on HDMI-A-1
//!   1920x1080), kernel 6.18.50+rpt-rpi-2712. Read by the test-local parser.
//! - `props-2026-11-27.txt`: observed 2026-11-27 (`props`): plane types and
//!   `possible_crtcs`, used as the cross-check.
//! - `probe-raw-2026-11-27.txt`: observed 2026-11-27 (`probe --raw`): the
//!   planes the backend sees for the connected output.
//!
//! What is observed and what is inferred:
//! - observed (state dump): 56 planes, 4 CRTCs, ids and names, the one bound
//!   plane (plane-2, id 83, on crtc-2), `normalized-zpos` of every plane.
//! - observed (props): the type and `possible_crtcs` of every plane.
//! - inferred: the dump carries neither type nor `possible_crtcs`. That the
//!   four planes sharing `normalized-zpos` 0x11 are the per-CRTC cursor
//!   planes is inferred from the zpos pattern and agrees with the props
//!   fixture; an idle dump alone cannot show it. Likewise the grouping into
//!   16 shared and 32 CRTC-0 overlays is read off the props fixture; the dump
//!   only shows the two zpos runs 1..=0x10 and 1..=0x20.
//!
//! Profile: `DriverProfile::Vc4Hvs6` keys its choices on `PlaneKind`, not on
//! counts. The test checks it treats the kinds recovered here consistently
//! (no scaling claim on a cursor, one on the others). `MAX_PLANES` is 16, so
//! the 56 planes cannot all enter `Capabilities`; that is a composition-core
//! limit and is only recorded here, not changed.

use composition_core::limits::MAX_PLANES;
use composition_core::{Capabilities, OutputCaps, OutputId, PlaneCaps, PlaneId, PlaneKind, Size};
use composition_drm::DriverProfile;

const STATE: &str = include_str!("data/bcm2712/debugfs-2026-11-28-state.txt");
const PROPS: &str = include_str!("data/bcm2712/props-2026-11-27.txt");
const PROBE: &str = include_str!("data/bcm2712/probe-raw-2026-11-27.txt");

#[derive(Debug)]
struct DumpPlane {
    id: u32,
    name: String,
    crtc: Option<String>,
    fb: u32,
    zpos: u32,
}

#[derive(Debug)]
struct DumpCrtc {
    name: String,
    enable: u32,
    plane_mask: u32,
}

fn parse_header(line: &str, kind: &str) -> Option<(u32, String)> {
    let rest = line.strip_prefix(kind)?.strip_prefix('[')?;
    let (id, name) = rest.split_once("]: ")?;
    Some((id.parse().ok()?, name.trim().to_string()))
}

fn parse_state() -> (Vec<DumpPlane>, Vec<(u32, DumpCrtc)>) {
    let mut planes: Vec<DumpPlane> = Vec::new();
    let mut crtcs: Vec<(u32, DumpCrtc)> = Vec::new();
    // 0 = none, 1 = in a plane, 2 = in a crtc, 3 = other block.
    let mut section = 0;
    for line in STATE.lines() {
        if line.starts_with('#') {
            continue;
        }
        if !line.starts_with('\t') {
            if let Some((id, name)) = parse_header(line, "plane") {
                planes.push(DumpPlane {
                    id,
                    name,
                    crtc: None,
                    fb: 0,
                    zpos: 0,
                });
                section = 1;
            } else if let Some((id, name)) = parse_header(line, "crtc") {
                crtcs.push((
                    id,
                    DumpCrtc {
                        name,
                        enable: 0,
                        plane_mask: 0,
                    },
                ));
                section = 2;
            } else {
                section = 3;
            }
            continue;
        }
        // Only one-tab lines are plane/crtc fields; deeper lines belong to
        // the fb dump nested in a plane.
        let field = &line[1..];
        if field.starts_with('\t') {
            continue;
        }
        let Some((key, value)) = field.split_once('=') else {
            continue;
        };
        match section {
            1 => {
                let p = planes.last_mut().unwrap();
                match key {
                    "crtc" => p.crtc = (value != "(null)").then(|| value.to_string()),
                    "fb" => p.fb = value.parse().unwrap(),
                    "normalized-zpos" => p.zpos = u32::from_str_radix(value, 16).unwrap(),
                    _ => {}
                }
            }
            2 => {
                let c = &mut crtcs.last_mut().unwrap().1;
                match key {
                    "enable" => c.enable = value.parse().unwrap(),
                    "plane_mask" => c.plane_mask = u32::from_str_radix(value, 16).unwrap(),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    (planes, crtcs)
}

#[derive(Debug)]
struct PropsPlane {
    id: u32,
    possible: u32,
    kind: &'static str,
}

/// `plane N: possible_crtcs 0bXXXX ...` followed by the `type (id 8)` line.
fn parse_props_planes() -> Vec<PropsPlane> {
    let mut out: Vec<PropsPlane> = Vec::new();
    for line in PROPS.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let (id, rest) = rest.split_once(':').unwrap();
            let bits = rest.trim().strip_prefix("possible_crtcs 0b").unwrap();
            let bits = bits.split_whitespace().next().unwrap();
            out.push(PropsPlane {
                id: id.parse().unwrap(),
                possible: u32::from_str_radix(bits, 2).unwrap(),
                kind: "",
            });
        } else if line.trim_start().starts_with("type (id 8)") {
            let kind = if line.ends_with("(Primary)") {
                "primary"
            } else if line.ends_with("(Cursor)") {
                "cursor"
            } else {
                "overlay"
            };
            out.last_mut().unwrap().kind = kind;
        }
    }
    out
}

#[test]
fn dump_has_56_planes_named_in_id_order_and_four_crtcs() {
    let (planes, crtcs) = parse_state();
    assert_eq!(planes.len(), 56);
    for (i, p) in planes.iter().enumerate() {
        assert_eq!(p.name, format!("plane-{i}"));
    }
    assert!(planes.windows(2).all(|w| w[0].id < w[1].id));
    let first: Vec<u32> = planes[..4].iter().map(|p| p.id).collect();
    assert_eq!(first, [48, 67, 83, 95]);

    assert_eq!(crtcs.len(), 4);
    let crtc: Vec<(u32, &str)> = crtcs.iter().map(|c| (c.0, c.1.name.as_str())).collect();
    assert_eq!(
        crtc,
        [(59, "mop"), (78, "moplet"), (94, "crtc-2"), (106, "crtc-3")]
    );
}

#[test]
fn only_plane_2_is_bound_at_idle() {
    let (planes, crtcs) = parse_state();
    let bound: Vec<&DumpPlane> = planes.iter().filter(|p| p.crtc.is_some()).collect();
    assert_eq!(bound.len(), 1);
    assert_eq!(bound[0].name, "plane-2");
    assert_eq!(bound[0].id, 83);
    assert_eq!(bound[0].crtc.as_deref(), Some("crtc-2"));
    assert_ne!(bound[0].fb, 0);
    assert!(planes
        .iter()
        .filter(|p| p.id != 83)
        .all(|p| p.crtc.is_none() && p.fb == 0));

    // crtc-2 is the only enabled CRTC; its plane_mask is bit 2 = plane-2.
    let enabled: Vec<&DumpCrtc> = crtcs
        .iter()
        .map(|c| &c.1)
        .filter(|c| c.enable == 1)
        .collect();
    assert_eq!(enabled.len(), 1);
    assert_eq!(enabled[0].name, "crtc-2");
    assert_eq!(enabled[0].plane_mask, 1 << 2);
    assert!(crtcs
        .iter()
        .map(|c| &c.1)
        .filter(|c| c.enable == 0)
        .all(|c| c.plane_mask == 0));
}

#[test]
fn zpos_runs_show_four_primaries_two_overlay_banks_and_four_cursor_like_planes() {
    let (planes, _) = parse_state();
    let zpos = |r: std::ops::Range<usize>| planes[r].iter().map(|p| p.zpos).collect::<Vec<_>>();
    assert_eq!(zpos(0..4), [0, 0, 0, 0]);
    assert_eq!(zpos(4..20), (1..=0x10).collect::<Vec<u32>>());
    assert_eq!(zpos(20..52), (1..=0x20).collect::<Vec<u32>>());
    // Inferred (not shown by the dump) to be one cursor per CRTC; see the
    // props cross-check below.
    assert_eq!(zpos(52..56), [0x11; 4]);
}

#[test]
fn per_crtc_arithmetic_from_props_agrees_with_the_dump() {
    let (planes, _) = parse_state();
    let props = parse_props_planes();
    let dump_ids: Vec<u32> = planes.iter().map(|p| p.id).collect();
    let props_ids: Vec<u32> = props.iter().map(|p| p.id).collect();
    assert_eq!(dump_ids, props_ids);

    assert!(props[0..4].iter().all(|p| p.kind == "primary"));
    assert!(props[4..52].iter().all(|p| p.kind == "overlay"));
    assert!(props[52..56].iter().all(|p| p.kind == "cursor"));

    // Primaries and cursors reach exactly one CRTC each, indices 0..=3.
    for i in 0..4 {
        assert_eq!(props[i].possible, 1 << i, "primary {i}");
        assert_eq!(props[52 + i].possible, 1 << i, "cursor {i}");
    }
    // 16 overlays shared by CRTCs 1..=3, 32 on CRTC 0 only.
    assert!(props[4..20].iter().all(|p| p.possible == 0b1110));
    assert!(props[20..52].iter().all(|p| p.possible == 0b0001));

    // Per-CRTC totals (HVS Q5): CRTC 0 = primary + 32 overlays + cursor = 34;
    // CRTCs 1..=3 = primary + 16 shared overlays + cursor = 18 each.
    let reach = |crtc: u32| props.iter().filter(|p| p.possible >> crtc & 1 == 1).count();
    assert_eq!(reach(0), 34);
    for crtc in 1..4 {
        assert_eq!(reach(crtc), 18);
    }
    // The cursor-like planes of the dump are exactly the props cursors.
    let cursor_zpos: Vec<u32> = planes
        .iter()
        .zip(&props)
        .filter(|(_, p)| p.kind == "cursor")
        .map(|(d, _)| d.zpos)
        .collect();
    assert_eq!(cursor_zpos, [0x11; 4]);
}

#[test]
fn probe_lists_only_the_planes_that_reach_crtc_94_and_agrees_on_ids() {
    // `probe --raw` shows the planes of the one connected output (crtc 94,
    // index 2): its primary, the 16 shared overlays and its cursor.
    let mut got: Vec<u32> = PROBE
        .lines()
        .filter_map(|l| l.strip_prefix("plane "))
        .filter(|r| {
            r.split_whitespace()
                .nth(1)
                .is_some_and(|w| w.ends_with(':'))
        })
        .filter_map(|r| r.split_whitespace().next()?.parse().ok())
        .collect();
    // 16 = MAX_PLANES: of the 18 planes that reach crtc 94 the backend keeps
    // the primary, 14 overlays and the cursor.
    assert_eq!(got.len(), MAX_PLANES);

    // The raw section of the same file repeats type and possible_crtcs for
    // all 56 planes; it must equal the props fixture.
    let raw: Vec<(u32, String, u32)> = PROBE
        .lines()
        .filter_map(|l| l.strip_prefix("plane "))
        .filter(|r| r.contains(" type "))
        .map(|r| {
            let w: Vec<&str> = r.split_whitespace().collect();
            let bits = w[5].strip_prefix("0b").unwrap();
            (
                w[0].parse().unwrap(),
                w[2].to_string(),
                u32::from_str_radix(bits, 2).unwrap(),
            )
        })
        .collect();
    let props: Vec<(u32, String, u32)> = parse_props_planes()
        .iter()
        .map(|p| (p.id, p.kind.to_string(), p.possible))
        .collect();
    assert_eq!(raw, props);
    let (planes, _) = parse_state();
    let mut expect: Vec<u32> = parse_props_planes()
        .iter()
        .filter(|p| p.possible >> 2 & 1 == 1)
        .map(|p| p.id)
        .collect();
    got.sort();
    expect.sort();
    assert_eq!(expect.len(), 18);
    let dropped: Vec<u32> = expect
        .iter()
        .copied()
        .filter(|i| !got.contains(i))
        .collect();
    assert_eq!(dropped, [261, 272]);
    assert!(got.iter().all(|id| planes.iter().any(|p| p.id == *id)));
    assert!(got.contains(&83));
    assert!(got.contains(&657));
}

#[test]
fn hvs6_profile_treats_cursor_apart_from_primary_and_overlay() {
    // If MAX_PLANES is raised past 56, extend this test to all planes.
    const { assert!(MAX_PLANES < 56) };
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind) in [
        (83, PlaneKind::Primary),
        (107, PlaneKind::Overlay),
        (657, PlaneKind::Cursor),
    ] {
        caps.planes
            .push(PlaneCaps {
                id: PlaneId(id),
                kind,
                outputs: 1,
                ..PlaneCaps::default()
            })
            .unwrap();
    }
    DriverProfile::Vc4Hvs6.apply(&mut caps);
    let planes = caps.planes.as_slice();
    // The profile claims scaling on primary and overlay, none on the cursor.
    // It does not look at plane counts: the gap between this 3-plane view and
    // the 56 recorded planes is the MAX_PLANES cut, not a profile claim.
    assert!(planes[0].scaling.is_some());
    assert!(planes[1].scaling.is_some());
    assert!(planes[2].scaling.is_none());
}
