//! Pins the recorded BCM2712 (Raspberry Pi 5, HVS6) plane types and the
//! per-CRTC plane arithmetic (HVS Q5, docs/hvs-backend-design.md §7).
//!
//! Data (observed 2026-11-27, kernel 6.18.50+rpt-rpi-2712), both under
//! `tests/data/bcm2712/`:
//! - `probe-raw-2026-11-27.txt`: the `raw` dump lists every plane as
//!   `plane N type T possible crtcs 0bM (crtc ids)`;
//! - `props-2026-11-27.txt`: `plane N: possible_crtcs 0bM (crtc indices [..])`
//!   with the `type` and `zpos` properties of each plane.
//!
//! The two files are parsed here as plain text and cross-checked against each
//! other. The first part of the probe file (the planes the engine keeps for
//! output 0) goes through the shared loader.
//!
//! Comparison with docs/bcm2712-plane-count-source.md (read from source,
//! rpi-6.18.y 16ae2649; that document is not edited here):
//!
//! - Matches: 56 planes; 4 primaries (one per CRTC); 16 shared overlays on
//!   CRTC indices 1, 2, 3; 34 planes on CRTC index 0 only (primary, 32 TXP
//!   overlays, cursor); one cursor per CRTC reaching only its own CRTC;
//!   4 Primary + 48 Overlay + 4 Cursor; reachable per CRTC 34 / 18 / 18 / 18.
//!   The source doc left the types of 646, 657, 668 and of CRTC 0's cursor
//!   unread (§4 items 1 and 2); the recording types all four as Cursor, and
//!   plane 635 is CRTC 0's cursor.
//! - DISAGREEMENT (zpos): the source says the 32 TXP overlays have zpos range
//!   1..33 (S7) and CRTC 0's cursor sits at 17 inside 1..33 (S8). The
//!   recording shows range `1..=17` on every non-primary plane, TXP overlays
//!   and CRTC 0's cursor included. The TXP overlays' current values run
//!   1..=32 (the source's initial `i + 1`), which is above the reported
//!   maximum of 17 for the last 15 of them. The test pins the recorded values
//!   and does not explain them: neither the source reading of S7 nor the
//!   property range is shown to be the wrong one.
//! - Unresolved in the source doc (§4 item 3): which of CRTC ids 94/106 is
//!   pv0. The recording gives only that HDMI-A-1 uses CRTC 94 (index 2).

mod common;

use common::recorded;
use composition_core::PlaneKind;
use std::collections::BTreeMap;

const PROBE: &str = include_str!("data/bcm2712/probe-raw-2026-11-27.txt");
const PROPS: &str = include_str!("data/bcm2712/props-2026-11-27.txt");

/// CRTC ids by index, as `crtc N (index I)` in the props file gives them.
const CRTC_IDS: [u32; 4] = [59, 78, 94, 106];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Rec {
    id: u32,
    kind: String,
    /// Bit mask over CRTC indices.
    mask: u32,
}

fn bin(s: &str) -> u32 {
    u32::from_str_radix(s.trim_start_matches("0b"), 2).unwrap()
}

/// Plane lines of the probe `raw` dump.
fn from_probe() -> Vec<Rec> {
    let raw = PROBE.split("\nraw\n").nth(1).expect("raw section");
    let mut out = Vec::new();
    for l in raw.lines() {
        let t: Vec<&str> = l.split_whitespace().collect();
        if t.len() > 6 && t[0] == "plane" && t[2] == "type" && t[4] == "possible" {
            out.push(Rec {
                id: t[1].parse().unwrap(),
                kind: t[3].to_string(),
                mask: bin(t[6]),
            });
        }
    }
    out
}

struct Props {
    recs: Vec<Rec>,
    /// Per plane: the range text and the current value of `zpos`.
    zpos: BTreeMap<u32, (String, i64)>,
}

fn from_props() -> Props {
    let mut recs = Vec::new();
    let mut zpos = BTreeMap::new();
    let mut cur: Option<(u32, u32)> = None;
    for l in PROPS.lines() {
        let t = l.trim_start();
        if let Some(rest) = l.strip_prefix("plane ") {
            let (id, rest) = rest.split_once(": possible_crtcs ").unwrap();
            let mask = rest.split_whitespace().next().unwrap();
            cur = Some((id.parse().unwrap(), bin(mask)));
        } else if let (Some((id, mask)), Some(rest)) = (cur, t.strip_prefix("type (id 8): ")) {
            let name = rest.rsplit_once('(').unwrap().1.trim_end_matches(')');
            recs.push(Rec {
                id,
                kind: name.to_lowercase(),
                mask,
            });
        } else if let (Some((id, _)), Some(rest)) = (cur, t.strip_prefix("zpos (id ")) {
            let body = rest.split_once("): ").unwrap().1;
            let (range, val) = body.split_once(" = ").unwrap();
            zpos.insert(id, (range.to_string(), val.parse().unwrap()));
        }
    }
    Props { recs, zpos }
}

fn count(recs: &[Rec], kind: &str) -> usize {
    recs.iter().filter(|r| r.kind == kind).count()
}

/// Planes usable on CRTC index `i`.
fn reach(recs: &[Rec], i: usize) -> Vec<&Rec> {
    recs.iter().filter(|r| r.mask & (1 << i) != 0).collect()
}

#[test]
fn probe_and_props_agree_on_every_plane() {
    let p = from_probe();
    let q = from_props();
    assert_eq!(p.len(), 56);
    assert_eq!(p, q.recs);
}

#[test]
fn plane_types_are_4_primary_48_overlay_4_cursor() {
    let p = from_probe();
    assert_eq!(count(&p, "primary"), 4);
    assert_eq!(count(&p, "overlay"), 16 + 32);
    assert_eq!(count(&p, "cursor"), 4);
    assert_eq!(p.len(), 56);
}

#[test]
fn primaries_and_cursors_each_own_one_crtc() {
    let p = from_probe();
    let pick = |kind: &str| -> Vec<(u32, u32)> {
        p.iter()
            .filter(|r| r.kind == kind)
            .map(|r| (r.id, r.mask))
            .collect()
    };
    assert_eq!(
        pick("primary"),
        [(48, 0b0001), (67, 0b0010), (83, 0b0100), (95, 0b1000)]
    );
    // 635 is CRTC 0's cursor, the fourth cursor the source doc could not find
    // in the observed table (bcm2712-plane-count-source.md §4 item 1).
    assert_eq!(
        pick("cursor"),
        [(635, 0b0001), (646, 0b0010), (657, 0b0100), (668, 0b1000)]
    );
}

#[test]
fn overlays_split_16_shared_and_32_on_crtc0_only() {
    let p = from_probe();
    let ids = |mask: u32| -> Vec<u32> {
        p.iter()
            .filter(|r| r.kind == "overlay" && r.mask == mask)
            .map(|r| r.id)
            .collect()
    };
    let shared = ids(0b1110);
    let txp = ids(0b0001);
    assert_eq!(shared, (0..16).map(|k| 107 + 11 * k).collect::<Vec<_>>());
    assert_eq!(txp, (0..32).map(|k| 283 + 11 * k).collect::<Vec<_>>());
    // No other mask exists among overlays.
    assert_eq!(count(&p, "overlay"), shared.len() + txp.len());
}

#[test]
fn reachable_planes_per_crtc_are_34_18_18_18() {
    let p = from_probe();
    let n: Vec<usize> = (0..4).map(|i| reach(&p, i).len()).collect();
    assert_eq!(n, [34, 18, 18, 18]);
    // The 16 shared overlays are counted on three CRTCs.
    assert_eq!(n.iter().sum::<usize>(), 56 + 2 * 16);
}

#[test]
fn extras_beyond_primary_and_overlays_are_one_cursor_per_crtc() {
    let p = from_probe();
    for i in 0..4 {
        let r = reach(&p, i);
        let primary = r.iter().filter(|x| x.kind == "primary").count();
        let overlays = r.iter().filter(|x| x.kind == "overlay").count();
        let extras: Vec<_> = r
            .iter()
            .filter(|x| x.kind != "primary" && x.kind != "overlay")
            .collect();
        assert_eq!(primary, 1, "crtc index {i}");
        assert_eq!(overlays, if i == 0 { 32 } else { 16 }, "crtc index {i}");
        assert_eq!(extras.len(), 1, "crtc index {i}");
        assert_eq!(extras[0].kind, "cursor");
        assert_eq!(extras[0].mask, 1 << i);
        assert_eq!(primary + overlays + extras.len(), r.len());
    }
}

#[test]
fn crtc_index_matches_the_crtc_ids_in_both_files() {
    for (i, id) in CRTC_IDS.iter().enumerate() {
        assert!(PROPS.contains(&format!("crtc {id} (index {i})")));
    }
    assert!(PROBE.contains("plane 48 type primary possible crtcs 0b1 (59)"));
    assert!(PROBE.contains("plane 107 type overlay possible crtcs 0b1110 (78 94 106)"));
    assert!(PROBE.contains("plane 668 type cursor possible crtcs 0b1000 (106)"));
    // HDMI-A-1 is on CRTC id 94 = index 2, whose primary is plane 83.
    assert!(PROBE.contains("output 0: crtc 94 "));
    assert!(PROBE.contains("plane 83 type primary possible crtcs 0b100 (94)"));
}

#[test]
fn zpos_ranges_as_recorded_differ_from_the_source_reading() {
    let q = from_props();
    let kinds: BTreeMap<u32, String> = q.recs.iter().map(|r| (r.id, r.kind.clone())).collect();
    for (id, (range, val)) in &q.zpos {
        match kinds[id].as_str() {
            "primary" => assert_eq!((range.as_str(), *val), ("range 0..=0 [immutable]", 0)),
            // The source says 1..33 for the TXP overlays and CRTC 0's cursor;
            // the recording says 1..=17 everywhere (see the module comment).
            _ => assert_eq!(range, "range 1..=17", "plane {id}"),
        }
    }
    // Cursors sit at zpos 17, as the source says (S8).
    for id in [635, 646, 657, 668] {
        assert_eq!(q.zpos[&id].1, 17, "cursor {id}");
    }
    // The TXP overlays carry 1..=32, above the reported maximum of 17.
    let txp: Vec<i64> = (0..32).map(|k| q.zpos[&(283 + 11 * k)].1).collect();
    assert_eq!(txp, (1..=32).collect::<Vec<i64>>());
}

#[test]
fn the_shared_loader_sees_the_engine_view_of_output_0() {
    // The probe text before `raw` holds the planes the engine kept for output
    // 0 (CRTC 94): primary 83, 14 overlays, cursor 657 (16 = MAX_PLANES).
    let loaded = recorded::load(PROBE).expect("load");
    let planes = &loaded.caps.planes;
    assert_eq!(planes.len(), 16);
    assert_eq!(planes[0].id.0, 83);
    assert_eq!(planes[0].kind, PlaneKind::Primary);
    assert_eq!(planes[15].id.0, 657);
    assert_eq!(planes[15].kind, PlaneKind::Cursor);
    assert!(planes[1..15].iter().all(|p| p.kind == PlaneKind::Overlay));
    assert!(planes.iter().all(|p| p.outputs == 0b1));
    // 18 planes reach CRTC 94; the engine holds 16, so the shared overlays
    // 261 and 272 are cut.
    let ids: Vec<u32> = planes[1..15].iter().map(|p| p.id.0).collect();
    assert_eq!(ids, (0..14).map(|k| 107 + 11 * k).collect::<Vec<_>>());
}
