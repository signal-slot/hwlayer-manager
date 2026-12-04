// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `fence-caps` on recorded topologies. Host tests only: no DRM device is
//! opened, and nothing here is a hardware result.
//!
//! The `props` dumps are the recorded ones of composition-drm
//! (`crates/composition-drm/tests/data`). The expected counts and ids are
//! those of `docs/fences/property-presence.md`.

#[path = "../src/fence_caps.rs"]
#[allow(dead_code)]
mod fence_caps;

use fence_caps::{caps, lines, Object, Topology};

/// Reads `plane N: ...` and `crtc N (index I): ...` blocks and their
/// `    NAME (id P): ...` lines; other blocks are skipped.
fn parse_props(text: &str) -> Topology {
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let mut topology = Topology::default();
    let mut block = Block::Other;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let id = rest.split(':').next().unwrap().parse().unwrap();
            topology.planes.push(Object {
                id,
                properties: Vec::new(),
            });
            block = Block::Plane;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            let id = rest.split(' ').next().unwrap().parse().unwrap();
            topology.crtcs.push(Object {
                id,
                properties: Vec::new(),
            });
            block = Block::Crtc;
        } else if !line.starts_with(' ') {
            block = Block::Other;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match block {
                Block::Plane => topology.planes.last_mut().unwrap().properties.push(entry),
                Block::Crtc => topology.crtcs.last_mut().unwrap().properties.push(entry),
                Block::Other => {}
            }
        }
    }
    topology
}

const BCM2711: &str =
    include_str!("../../../crates/composition-drm/tests/data/bcm2711/props-2026-11-27.txt");
const BCM2712: &str =
    include_str!("../../../crates/composition-drm/tests/data/bcm2712/props-2026-11-27.txt");
const RK3588: &str =
    include_str!("../../../crates/composition-drm/tests/data/rk3588/props-2026-11-27.txt");

/// (name, dump, planes, CRTC ids): every plane and CRTC lists the
/// property in all three, as the presence document says.
fn cases() -> [(&'static str, &'static str, usize, &'static [u32]); 3] {
    [
        ("BCM2711", BCM2711, 60, &[59, 78, 90, 102, 114, 126]),
        ("BCM2712", BCM2712, 56, &[59, 78, 94, 106]),
        ("RK3588", RK3588, 8, &[81, 82]),
    ]
}

#[test]
fn recorded_topologies_list_both_properties_everywhere() {
    for (name, dump, planes, crtcs) in cases() {
        let found = caps(&parse_props(dump));
        assert_eq!(found.planes.len(), planes, "{name} planes");
        assert!(found.planes.iter().all(|c| c.present), "{name} planes");
        let ids: Vec<u32> = found.crtcs.iter().map(|c| c.id).collect();
        assert_eq!(ids, crtcs, "{name} crtc ids");
        assert!(found.crtcs.iter().all(|c| c.present), "{name} crtcs");
    }
}

#[test]
fn rk3588_plane_ids_match_the_presence_document() {
    let found = caps(&parse_props(RK3588));
    let ids: Vec<u32> = found.planes.iter().map(|c| c.id).collect();
    assert_eq!(ids, [33, 39, 45, 51, 57, 63, 69, 75]);
}

#[test]
fn lines_use_the_documented_form() {
    let text = lines(&caps(&parse_props(RK3588)));
    assert_eq!(text.len(), 10);
    assert_eq!(text[0], "plane 33: IN_FENCE_FD yes");
    assert_eq!(text[7], "plane 75: IN_FENCE_FD yes");
    assert_eq!(text[8], "crtc 81: OUT_FENCE_PTR yes");
    assert_eq!(text[9], "crtc 82: OUT_FENCE_PTR yes");
}

#[test]
fn a_missing_or_renamed_property_reads_as_no() {
    let mut topology = parse_props(RK3588);
    topology.planes[1]
        .properties
        .retain(|(name, _)| name != "IN_FENCE_FD");
    topology.crtcs[0].properties[0].0 = "OUT_FENCE_PTR_X".to_string();
    topology.crtcs[0]
        .properties
        .retain(|(n, _)| n != "OUT_FENCE_PTR");
    let text = lines(&caps(&topology));
    assert_eq!(text[0], "plane 33: IN_FENCE_FD yes");
    assert_eq!(text[1], "plane 39: IN_FENCE_FD no");
    assert_eq!(text[8], "crtc 81: OUT_FENCE_PTR no");
    assert_eq!(text[9], "crtc 82: OUT_FENCE_PTR yes");
}

#[test]
fn an_empty_topology_prints_nothing() {
    assert!(lines(&caps(&Topology::default())).is_empty());
}
