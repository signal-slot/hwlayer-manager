//! HVS5 plane types and per-CRTC plane arithmetic against the plane list
//! recorded on the reTerminal (CM4, BCM2711), then through
//! `composition_drm::keep_planes` (the `MAX_PLANES` cut) and
//! `DriverProfile::Vc4Hvs5`.
//!
//! Source of the constants: `docs/platform-capabilities.md` (BCM2711 section) and
//! `docs/platform-capabilities.md` (BCM2711 section) (observed 2026-11-28), and the raw
//! recording `tests/data/bcm2711/probe-raw-2026-11-27.txt` (`probe --raw`,
//! kernel 6.12.47+rpt-rpi-v8, recorded 2026-11-27): 60 planes, ids 48..710
//! with stride 11, in the kernel's order. Types and possible_crtcs are the
//! raw recording's; the six CRTC bits are, from bit 0, txp (59),
//! pixelvalve-0 (78), pixelvalve-1 (90, the DSI-1 CRTC), pixelvalve-2 (102),
//! pixelvalve-4 (114), pixelvalve-3 (126). Nothing here reads `docs/`.
//!
//! Finding (not a change): the kernel exposes 60 planes, the DSI CRTC can use
//! 18 of them (primary, 16 shared overlays, cursor), and `MAX_PLANES` is 16,
//! so the backend keeps 16 and drops two overlays of the DSI CRTC. The cut
//! ranks reachable planes first and keeps primaries, then cursors, then
//! overlays, so the kept set is 1 primary + 1 cursor + 14 overlays
//! (overlays 281 and 292 are dropped).

use composition_core::limits::MAX_PLANES;
use composition_core::{Capabilities, PlaneCaps, PlaneId, PlaneKind};
use composition_drm::{keep_planes, DriverProfile};

use PlaneKind::{Cursor, Overlay, Primary};

/// (id, type, possible_crtcs) as recorded.
type Row = (u32, PlaneKind, u32);

const CRTC_NAMES: [&str; 6] = [
    "txp",
    "pixelvalve-0",
    "pixelvalve-1",
    "pixelvalve-2",
    "pixelvalve-4",
    "pixelvalve-3",
];
/// Bit of the DSI-1 CRTC (90) in possible_crtcs.
const DSI_BIT: u32 = 0b100;

fn recorded() -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    // Primaries 48, 67, 79, 91, 103, 115: one per CRTC.
    for (i, id) in [48, 67, 79, 91, 103, 115].into_iter().enumerate() {
        rows.push((id, Primary, 1 << i));
    }
    // 16 shared overlays 127..=292: every CRTC but txp (0b111110).
    for i in 0..16 {
        rows.push((127 + 11 * i, Overlay, 0b11_1110));
    }
    // 32 TXP-only overlays 303..=644.
    for i in 0..32 {
        rows.push((303 + 11 * i, Overlay, 0b1));
    }
    // Cursors 655, 666, 677, 688, 699, 710: one per CRTC.
    for i in 0..6 {
        rows.push((655 + 11 * i, Cursor, 1 << i));
    }
    rows
}

fn count(rows: &[Row], kind: PlaneKind) -> usize {
    rows.iter().filter(|r| r.1 == kind).count()
}

#[test]
fn recorded_list_has_sixty_planes() {
    let rows = recorded();
    assert_eq!(rows.len(), 60);
    assert_eq!(count(&rows, Primary), 6);
    assert_eq!(count(&rows, Overlay), 48);
    assert_eq!(count(&rows, Cursor), 6);
    assert_eq!(rows.first().unwrap().0, 48);
    assert_eq!(rows.last().unwrap().0, 710);
}

#[test]
fn planes_per_crtc_in_the_kernel() {
    let rows = recorded();
    for (bit, name) in CRTC_NAMES.iter().enumerate() {
        let mine: Vec<Row> = rows
            .iter()
            .copied()
            .filter(|r| r.2 & (1 << bit) != 0)
            .collect();
        let overlays = count(&mine, Overlay);
        // Each CRTC has exactly one primary and one cursor of its own.
        assert_eq!(count(&mine, Primary), 1, "{name}");
        assert_eq!(count(&mine, Cursor), 1, "{name}");
        if bit == 0 {
            // txp: 32 own overlays, no shared ones.
            assert_eq!(overlays, 32, "{name}");
            assert_eq!(mine.len(), 34, "{name}");
        } else {
            // Pixelvalves: the 16 shared overlays.
            assert_eq!(overlays, 16, "{name}");
            assert_eq!(mine.len(), 18, "{name}");
        }
    }
}

#[test]
fn dsi_crtc_reaches_eighteen_planes() {
    let dsi: Vec<Row> = recorded()
        .into_iter()
        .filter(|r| r.2 & DSI_BIT != 0)
        .collect();
    assert_eq!(dsi.len(), 18);
    assert_eq!(count(&dsi, Primary), 1);
    assert_eq!(count(&dsi, Overlay), 16);
    assert_eq!(count(&dsi, Cursor), 1);
    assert!(dsi.contains(&(79, Primary, DSI_BIT)));
    assert!(dsi.contains(&(677, Cursor, DSI_BIT)));
}

fn kept_for_dsi() -> Vec<Row> {
    keep_planes(recorded(), |r| (r.2 & DSI_BIT != 0, r.1))
}

#[test]
fn max_planes_truncates_the_dsi_crtc() {
    assert_eq!(MAX_PLANES, 16);
    let kept = kept_for_dsi();
    assert_eq!(kept.len(), MAX_PLANES);
    // All kept planes reach the DSI CRTC: 18 reachable > 16 slots.
    assert!(kept.iter().all(|r| r.2 & DSI_BIT != 0));
    assert_eq!(count(&kept, Primary), 1);
    assert_eq!(count(&kept, Cursor), 1);
    assert_eq!(count(&kept, Overlay), 14);
    // Order: primary, overlays, cursor.
    assert_eq!(kept[0].0, 79);
    assert_eq!(kept[MAX_PLANES - 1].0, 677);
    let overlays: Vec<u32> = kept[1..MAX_PLANES - 1].iter().map(|r| r.0).collect();
    let expect: Vec<u32> = (0..14).map(|i| 127 + 11 * i).collect();
    assert_eq!(overlays, expect);
    // Dropped finding: overlays 281 and 292 of the DSI CRTC.
    assert!(!kept.iter().any(|r| r.0 == 281 || r.0 == 292));
}

fn caps_from(rows: &[Row]) -> Capabilities {
    let mut caps = Capabilities::default();
    for r in rows {
        let plane = PlaneCaps {
            id: PlaneId(r.0),
            kind: r.1,
            outputs: u32::from(r.2 & DSI_BIT != 0),
            ..PlaneCaps::default()
        };
        caps.planes.push(plane).unwrap();
    }
    caps
}

#[test]
fn profile_keeps_the_kept_planes() {
    let kept = kept_for_dsi();
    let mut caps = caps_from(&kept);
    DriverProfile::Vc4Hvs5.apply(&mut caps);
    assert_eq!(caps.planes.len(), MAX_PLANES);
    let kinds = |k| caps.planes.iter().filter(|p| p.kind == k).count();
    assert_eq!(kinds(Primary), 1);
    assert_eq!(kinds(Overlay), 14);
    assert_eq!(kinds(Cursor), 1);
    // Every plane the planner path sees reaches output 0.
    assert!(caps.planes.iter().all(|p| p.outputs == 1));
}

#[test]
fn unreachable_planes_do_not_displace_reachable_ones() {
    // Without a connected-output mask nothing is reachable and the cut falls
    // back to kind order: 6 primaries, 6 cursors, then 4 overlays.
    let kept = keep_planes(recorded(), |r| (false, r.1));
    assert_eq!(kept.len(), MAX_PLANES);
    assert_eq!(count(&kept, Primary), 6);
    assert_eq!(count(&kept, Cursor), 6);
    assert_eq!(count(&kept, Overlay), 4);
}
