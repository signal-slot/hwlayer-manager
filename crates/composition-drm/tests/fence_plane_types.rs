// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! In-fences by plane type on the recorded BCM2711, BCM2712 and RK3588
//! topologies (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: nothing reaches a kernel and nothing here is a
//! hardware or vkms result. The plane type (primary, overlay, cursor) is
//! read from each plane's `type` property in the recorded `props` dump;
//! planes come from the core planner on the recorded `probe --raw` dump.
//! A plane type that no plan uses on any topology is skipped.

mod common;

use std::fs::File;
use std::os::fd::OwnedFd;

use common::recorded;
use composition_core::planner::{plan, BufferLookup, Plan};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Frame, Layer, Modifier, PixelFormat, PlaneId,
    Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD};

const TOPOLOGIES: [(&str, &str, &str); 3] = [
    (
        "BCM2711",
        include_str!("data/bcm2711/props-2026-11-27.txt"),
        include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    ),
    (
        "BCM2712",
        include_str!("data/bcm2712/props-2026-11-27.txt"),
        include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    ),
    (
        "RK3588",
        include_str!("data/rk3588/props-2026-11-27.txt"),
        include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    ),
];

const TYPES: [&str; 3] = ["Primary", "Overlay", "Cursor"];

struct PlaneProps {
    id: u32,
    kind: String,
    in_fence: Option<u32>,
}

/// Planes of a `props` dump with their `type` and `IN_FENCE_FD` id.
fn parse_planes(text: &str) -> Vec<PlaneProps> {
    let mut planes: Vec<PlaneProps> = Vec::new();
    let mut props: Vec<Vec<(String, u32)>> = Vec::new();
    let mut in_plane = false;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let id = rest.split(':').next().unwrap().parse().unwrap();
            planes.push(PlaneProps {
                id,
                kind: String::new(),
                in_fence: None,
            });
            props.push(Vec::new());
            in_plane = true;
        } else if !line.starts_with(' ') {
            in_plane = false;
        } else if in_plane {
            let line = line.trim();
            if let Some((name, rest)) = line.split_once(" (id ") {
                if let Some((id, tail)) = rest.split_once("):") {
                    props
                        .last_mut()
                        .unwrap()
                        .push((name.to_string(), id.parse().unwrap()));
                    if name == "type" {
                        // "... = 1 (Primary)"
                        let kind = tail.rsplit_once('(').unwrap().1.trim_end_matches(')');
                        planes.last_mut().unwrap().kind = kind.to_string();
                    }
                }
            }
        }
    }
    for (plane, list) in planes.iter_mut().zip(&props) {
        plane.in_fence = property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), IN_FENCE_FD);
    }
    planes
}

struct Buffers(Size);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        if !(1..=3).contains(&buffer.0) {
            return None;
        }
        let (size, format) = if buffer.0 == 1 {
            (self.0, PixelFormat::XRGB8888)
        } else {
            (Size::new(128, 128), PixelFormat::ARGB8888)
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

fn layers(size: Size, count: usize) -> Vec<Layer> {
    let mut layers = vec![Layer::new(
        BufferId(1),
        Rect::new(0, 0, size.width, size.height),
        Rect::new(0, 0, size.width, size.height),
        0,
    )];
    for z in 1..count {
        let mut layer = Layer::new(
            BufferId(1 + z as u32),
            Rect::new(0, 0, 128, 128),
            Rect::new(32 + 140 * z as i32, 64, 128, 128),
            z as i32,
        );
        layer.blend = BlendMode::Premultiplied;
        layers.push(layer);
    }
    layers
}

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

/// Calls `check` for every topology and layer count that plans.
fn for_each_plan(mut check: impl FnMut(&str, &[PlaneProps], &Frame<'_>, &Plan)) {
    for (name, props, probe) in TOPOLOGIES {
        let caps = recorded::load(probe).expect(name).caps;
        let output = caps.outputs[0];
        let planes = parse_planes(props);
        for count in 1..=3 {
            let layers = layers(output.size, count);
            let frame = Frame {
                output: output.id,
                layers: &layers,
            };
            let Ok(plan) = plan(&frame, &caps, &Buffers(output.size)) else {
                continue;
            };
            check(name, &planes, &frame, &plan);
        }
    }
}

/// A table whose plane ids come from `ids`, with every buffer fenced.
fn table(
    planes: &[PlaneProps],
    frame: &Frame<'_>,
    ids: impl Fn(&PlaneProps) -> Option<u32>,
) -> FenceTable {
    let mut table = FenceTable::new();
    for p in planes {
        table.set_plane(PlaneId(p.id), ids(p));
    }
    for layer in frame.layers {
        table.set_acquire_fence(layer.buffer, stand_in());
    }
    table
}

fn kind_of(planes: &[PlaneProps], plane: PlaneId) -> &str {
    &planes.iter().find(|p| p.id == plane.0).unwrap().kind
}

#[test]
fn every_plane_type_listing_in_fence_fd_gets_it() {
    let mut got: Vec<String> = Vec::new();
    for_each_plan(|name, planes, frame, plan| {
        let table = table(planes, frame, |p| p.in_fence);
        for purpose in [Purpose::Check, Purpose::Commit] {
            let listed = plan.assignments().iter().all(|a| {
                planes
                    .iter()
                    .any(|p| p.id == a.plane.0 && p.in_fence.is_some())
            });
            let result = table.in_fences(frame, plan, purpose);
            if !listed {
                assert!(matches!(result, Err(BackendError::Rejected)), "{name}");
                continue;
            }
            let fences = result.unwrap_or_else(|e| panic!("{name}: {e:?}"));
            for a in plan.assignments() {
                let p = planes.iter().find(|p| p.id == a.plane.0).unwrap();
                assert!(
                    fences.properties().iter().any(|f| f.object == p.id),
                    "{name}: {} plane {} got no IN_FENCE_FD",
                    p.kind,
                    p.id
                );
                if !got.contains(&p.kind) {
                    got.push(p.kind.clone());
                }
            }
        }
    });
    assert!(got.iter().any(|k| k == "Primary"), "got {got:?}");
    assert!(got.iter().any(|k| k == "Overlay"), "got {got:?}");
}

#[test]
fn a_plane_type_without_in_fence_fd_is_refused() {
    for kind in TYPES {
        let mut refused = 0;
        for_each_plan(|name, planes, frame, plan| {
            // Only planes of this type lose the property.
            let table = table(planes, frame, |p| p.in_fence.filter(|_| p.kind != kind));
            let on_kind = plan
                .assignments()
                .iter()
                .any(|a| kind_of(planes, a.plane) == kind);
            let others_listed = plan.assignments().iter().all(|a| {
                kind_of(planes, a.plane) == kind
                    || planes
                        .iter()
                        .any(|p| p.id == a.plane.0 && p.in_fence.is_some())
            });
            for purpose in [Purpose::Check, Purpose::Commit] {
                let result = table.in_fences(frame, plan, purpose);
                if on_kind {
                    assert!(
                        matches!(result, Err(BackendError::Rejected)),
                        "{name}: fenced {kind} plane without IN_FENCE_FD must be Rejected"
                    );
                    refused += 1;
                } else if others_listed {
                    assert!(result.is_ok(), "{name}: {kind} not used");
                }
            }
        });
        // A type that no plan uses on any topology is skipped.
        if kind != "Cursor" {
            assert!(refused > 0, "{kind} was never refused");
        }
    }
}

#[test]
fn each_plane_uses_its_own_property_id() {
    for_each_plan(|name, planes, frame, plan| {
        // Distinct synthetic ids per plane, so a mix-up cannot hide behind
        // the recorded ids being equal across planes.
        let table = table(planes, frame, |p| p.in_fence.map(|_| 10_000 + p.id));
        let Ok(fences) = table.in_fences(frame, plan, Purpose::Commit) else {
            return;
        };
        assert!(!fences.is_empty(), "{name}");
        for f in fences.properties() {
            let p = planes.iter().find(|p| p.id == f.object).unwrap();
            assert_eq!(
                f.property,
                10_000 + p.id,
                "{name}: {} plane {}",
                p.kind,
                p.id
            );
            assert_eq!(table.plane_in_fence(PlaneId(p.id)), Some(f.property));
        }
    });
}
