// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `IN_FENCE_FD` next to `zpos`, `alpha`, `pixel blend mode` and `rotation`
//! on the recorded BCM2711, BCM2712 and RK3588 topologies (`docs/sync-fences.md`
//! §3.2).
//!
//! Host tests only: nothing here opens a DRM device. The property ids come
//! from the recorded `props` dumps (`tests/data/*/props-2026-11-27.txt`),
//! the planes from the recorded `probe --raw` dumps, and the plans from the
//! core planner. A frame's request is modelled as the list of
//! `(object, property, value)` triples the backend would add: the plane
//! properties first, then the fence properties the public `FenceTable`
//! returns. Any open file stands in for a `sync_file`. None of this is a
//! hardware or vkms result.

mod common;

use std::collections::BTreeMap;
use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, PixelFormat, Plan,
    PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD};

struct Soc {
    name: &'static str,
    props: &'static str,
    probe: &'static str,
}

const SOCS: [Soc; 3] = [
    Soc {
        name: "BCM2711",
        props: include_str!("data/bcm2711/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "BCM2712",
        props: include_str!("data/bcm2712/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "RK3588",
        props: include_str!("data/rk3588/props-2026-11-27.txt"),
        probe: include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    },
];

/// The other plane properties a frame writes, by name as the dump prints it.
const OTHERS: [&str; 4] = ["zpos", "alpha", "pixel blend mode", "rotation"];

type Triple = (u32, u32, u64);
type PlaneProps = BTreeMap<u32, Vec<(String, u32)>>;

/// `plane N:` blocks of a `props` dump: plane id to `(name, id)` list.
fn plane_props(text: &str) -> PlaneProps {
    let mut planes = PlaneProps::new();
    let mut current = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let id: u32 = rest.split(':').next().unwrap().parse().unwrap();
            planes.insert(id, Vec::new());
            current = Some(id);
        } else if !line.starts_with(' ') {
            current = None;
        } else if let (Some(id), Some((name, rest))) = (current, line.trim().split_once(" (id ")) {
            if let Some((prop, _)) = rest.split_once("):") {
                planes
                    .get_mut(&id)
                    .unwrap()
                    .push((name.to_string(), prop.parse().unwrap()));
            }
        }
    }
    planes
}

fn fence_table(planes: &PlaneProps) -> FenceTable {
    let mut table = FenceTable::new();
    for (id, list) in planes {
        let found = property_id(list.iter().map(|(n, p)| (n.as_str(), *p)), IN_FENCE_FD);
        table.set_plane(PlaneId(*id), found);
    }
    table
}

fn own_in_fence(planes: &PlaneProps, plane: u32) -> u32 {
    planes[&plane]
        .iter()
        .find(|(n, _)| n == IN_FENCE_FD)
        .unwrap()
        .1
}

const BACKGROUND: BufferId = BufferId(1);
const OVERLAY: BufferId = BufferId(2);

struct Buffers(Size);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (size, format) = match buffer {
            BACKGROUND => (self.0, PixelFormat::XRGB8888),
            OVERLAY => (Size::new(128, 128), PixelFormat::ARGB8888),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

/// A full-output background and a translucent premultiplied overlay above it.
fn layers(size: Size) -> [Layer; 2] {
    let background = Layer::new(
        BACKGROUND,
        Rect::new(0, 0, size.width, size.height),
        Rect::new(0, 0, size.width, size.height),
        0,
    );
    let mut overlay = Layer::new(
        OVERLAY,
        Rect::new(0, 0, 128, 128),
        Rect::new(64, 64, 128, 128),
        1,
    );
    overlay.blend = BlendMode::Premultiplied;
    overlay.alpha = 0x8000;
    [background, overlay]
}

fn caps(soc: &Soc) -> Capabilities {
    recorded::load(soc.probe).expect(soc.name).caps
}

fn planned(caps: &Capabilities, layers: &[Layer]) -> Plan {
    let output = caps.outputs[0];
    let frame = Frame {
        output: output.id,
        layers,
    };
    plan(&frame, caps, &Buffers(output.size)).expect("two layers plan")
}

fn plane_of(plan: &Plan, layer: usize) -> u32 {
    plan.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .plane
        .0
}

/// The zpos, alpha, blend and rotation triples of the planned planes, using
/// each plane's own property ids from the dump (only those it lists).
fn plane_request(planes: &PlaneProps, plan: &Plan, layers: &[Layer]) -> Vec<Triple> {
    let mut request = Vec::new();
    for a in plan.assignments() {
        let layer = &layers[a.layer];
        for name in OTHERS {
            let value = match name {
                "zpos" => layer.z_order as u64,
                "alpha" => u64::from(layer.alpha),
                // Dump enum: None=2, Pre-multiplied=0, Coverage=1.
                "pixel blend mode" => match layer.blend {
                    BlendMode::Opaque => 2,
                    BlendMode::Premultiplied => 0,
                    _ => 1,
                },
                // The rotate-0 bit.
                _ => 1,
            };
            if let Some((_, id)) = planes[&a.plane.0].iter().find(|(n, _)| n == name) {
                request.push((a.plane.0, *id, value));
            }
        }
    }
    request
}

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

/// One frame's request: the plane properties, then the fence properties.
struct Request {
    base: Vec<Triple>,
    full: Vec<Triple>,
    plan: Plan,
    planes: PlaneProps,
    /// The backend's own descriptor of each fenced layer.
    raws: BTreeMap<usize, i32>,
}

/// Fences the buffers of the `fenced` layers and builds the request.
fn request(soc: &Soc, fenced: &[usize], purpose: Purpose) -> Request {
    let caps = caps(soc);
    let layers = layers(caps.outputs[0].size);
    let plan = planned(&caps, &layers);
    let frame = Frame {
        output: caps.outputs[0].id,
        layers: &layers,
    };
    let planes = plane_props(soc.props);
    let base = plane_request(&planes, &plan, &layers);
    assert!(!base.is_empty(), "{}", soc.name);

    let mut table = fence_table(&planes);
    let mut raws = BTreeMap::new();
    for &index in fenced {
        let fd = stand_in();
        raws.insert(index, fd.as_raw_fd());
        table.set_acquire_fence(layers[index].buffer, fd);
    }
    let fences = table.in_fences(&frame, &plan, purpose).unwrap();
    let mut full = base.clone();
    full.extend(
        fences
            .properties()
            .iter()
            .map(|p| (p.object, p.property, p.value)),
    );
    Request {
        base,
        full,
        plan,
        planes,
        raws,
    }
}

const SELECTIONS: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

#[test]
fn the_planned_planes_list_zpos_alpha_blend_rotation_and_in_fence_fd() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let planes = plane_props(soc.props);
        for layer in 0..2 {
            let plane = plane_of(&plan, layer);
            for name in OTHERS.iter().copied().chain([IN_FENCE_FD]) {
                assert!(
                    planes[&plane].iter().any(|(n, _)| n == name),
                    "{} plane {plane} lists {name}",
                    soc.name
                );
            }
        }
    }
}

#[test]
fn in_fence_fd_appears_once_per_fenced_plane_with_its_own_property_id() {
    for soc in &SOCS {
        for fenced in SELECTIONS {
            // Commit requests carry the backend's own descriptors.
            let r = request(soc, fenced, Purpose::Commit);
            let fence_part = &r.full[r.base.len()..];
            assert_eq!(fence_part.len(), fenced.len(), "{}", soc.name);
            for &layer in fenced {
                let plane = plane_of(&r.plan, layer);
                let own = own_in_fence(&r.planes, plane);
                let hits: Vec<_> = fence_part.iter().filter(|t| t.0 == plane).collect();
                assert_eq!(hits.len(), 1, "{} plane {plane}", soc.name);
                assert_eq!(hits[0].1, own, "{} plane {plane}", soc.name);
                assert_eq!(
                    hits[0].2, r.raws[&layer] as u64,
                    "{} plane {plane}",
                    soc.name
                );
                // The id is none of the other properties' ids.
                assert!(r.base.iter().all(|t| !(t.0 == plane && t.1 == own)));
            }
            // Check requests carry the same ids and the same plane count.
            let c = request(soc, fenced, Purpose::Check);
            let ids = |r: &Request| -> Vec<(u32, u32)> {
                r.full[r.base.len()..].iter().map(|t| (t.0, t.1)).collect()
            };
            assert_eq!(ids(&c), ids(&r), "{}", soc.name);
        }
    }
}

#[test]
fn unfenced_planes_get_no_in_fence_fd() {
    for soc in &SOCS {
        let r = request(soc, &[1], Purpose::Commit);
        let unfenced = plane_of(&r.plan, 0);
        let in_fence = own_in_fence(&r.planes, unfenced);
        assert!(
            r.full.iter().all(|t| !(t.0 == unfenced && t.1 == in_fence)),
            "{}",
            soc.name
        );
        // No plane outside the plan appears at all.
        let used = [plane_of(&r.plan, 0), plane_of(&r.plan, 1)];
        assert!(r.full.iter().all(|t| used.contains(&t.0)), "{}", soc.name);
        // With no fence, the request has no fence property.
        let none = request(soc, &[], Purpose::Commit);
        assert_eq!(none.base, none.full, "{}", soc.name);
    }
}

#[test]
fn adding_fences_leaves_zpos_alpha_blend_and_rotation_unchanged() {
    for soc in &SOCS {
        let none = request(soc, &[], Purpose::Commit);
        for fenced in SELECTIONS {
            for purpose in [Purpose::Check, Purpose::Commit] {
                let r = request(soc, fenced, purpose);
                assert_eq!(r.base, none.base, "{}", soc.name);
                // The plane properties stay a prefix, in the same order.
                assert_eq!(&r.full[..none.base.len()], &none.base[..], "{}", soc.name);
            }
        }
    }
}
