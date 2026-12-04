// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Fenced atomic requests are well formed on the recorded BCM2711, BCM2712
//! and RK3588 topologies (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: nothing here reaches a kernel, and nothing is a
//! hardware or vkms result. Property ids come from the recorded `props`
//! dumps, planes and outputs from the recorded `probe --raw` dumps, plans
//! from the core planner. For frames with acquire fences on several planes
//! (buffers distinct or shared), every request the table builds is checked:
//!
//! - `IN_FENCE_FD` is set at most once per plane object;
//! - the property id belongs to that plane's discovered property set and
//!   is named `IN_FENCE_FD` there; it is never another plane's id (checked
//!   again with synthetic ids that differ per plane) or a CRTC's id;
//! - no object of a request is a CRTC, so CRTCs never carry `IN_FENCE_FD`.
//!
//! Only the public API of `composition-drm` and `composition-core` is used.

mod common;

use std::collections::HashSet;
use std::fs::File;
use std::os::fd::OwnedFd;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId, PixelFormat,
    PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};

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

type Props = Vec<(u32, Vec<(String, u32)>)>;

/// Plane and CRTC blocks of a `props` dump with `(name, id)` properties.
fn parse_props(text: &str) -> (Props, Props) {
    let (mut planes, mut crtcs): (Props, Props) = (Vec::new(), Vec::new());
    // 0 = other, 1 = plane, 2 = crtc
    let mut block = 0;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), Vec::new()));
            block = 1;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), Vec::new()));
            block = 2;
        } else if !line.starts_with(' ') {
            block = 0;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match block {
                1 => planes.last_mut().unwrap().1.push(entry),
                2 => crtcs.last_mut().unwrap().1.push(entry),
                _ => {}
            }
        }
    }
    (planes, crtcs)
}

fn lookup(list: &[(String, u32)], name: &str) -> Option<u32> {
    property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
}

const BUFFERS: u32 = 6;

struct Buffers(Size);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        if !(1..=BUFFERS).contains(&buffer.0) {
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

/// A background plus `count - 1` overlays. Overlay `z` uses buffer
/// `1 + z` when `distinct`, else always buffer 2 (shared).
fn make_layers(size: Size, count: usize, distinct: bool) -> Vec<Layer> {
    let mut layers = vec![Layer::new(
        BufferId(1),
        Rect::new(0, 0, size.width, size.height),
        Rect::new(0, 0, size.width, size.height),
        0,
    )];
    for z in 1..count {
        let buffer = if distinct { 1 + z as u32 } else { 2 };
        let mut layer = Layer::new(
            BufferId(buffer),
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

fn caps(soc: &Soc) -> Capabilities {
    recorded::load(soc.probe).expect(soc.name).caps
}

/// How plane `IN_FENCE_FD` ids are given to the table.
#[derive(Clone, Copy, Debug)]
enum Ids {
    /// As recorded.
    Recorded,
    /// Synthetic and unique per plane, so a mix-up cannot hide behind
    /// equal ids.
    PerPlane,
}

/// Builds fenced requests for several frames of `soc` and checks each one.
/// Returns how many requests carried two or more fence properties.
fn check_soc(soc: &Soc, ids: Ids) -> usize {
    let caps = caps(soc);
    let output = caps.outputs[0];
    let (planes, crtcs) = parse_props(soc.props);
    assert!(!planes.is_empty() && !crtcs.is_empty(), "{}", soc.name);

    // Discovered IN_FENCE_FD id per plane object, as handed to the table.
    let mut plane_ids: Vec<(u32, Option<u32>)> = Vec::new();
    for (n, (id, list)) in planes.iter().enumerate() {
        let recorded = lookup(list, IN_FENCE_FD);
        let given = match ids {
            Ids::Recorded => recorded,
            Ids::PerPlane => recorded.map(|_| 50_000 + n as u32),
        };
        plane_ids.push((*id, given));
    }
    let crtc_ids: HashSet<u32> = crtcs.iter().map(|(id, _)| *id).collect();
    let crtc_prop_ids: HashSet<u32> = crtcs
        .iter()
        .flat_map(|(_, list)| list.iter().map(|(_, id)| *id))
        .collect();

    let mut multi = 0;
    for count in 1..=5usize {
        for distinct in [true, false] {
            let layers = make_layers(output.size, count, distinct);
            let frame = Frame {
                output: output.id,
                layers: &layers,
            };
            let Ok(plan) = plan(&frame, &caps, &Buffers(output.size)) else {
                continue;
            };
            let ctx = format!("{} {ids:?} layers {count} distinct {distinct}", soc.name);

            let mut table = FenceTable::new();
            for (id, given) in &plane_ids {
                table.set_plane(PlaneId(*id), *given);
            }
            for (id, list) in &crtcs {
                table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
            }
            for b in 1..=BUFFERS {
                assert!(table.set_acquire_fence(BufferId(b), stand_in()).is_none());
            }
            // Planes the plan uses, for the model.
            let used: Vec<PlaneId> = plan.assignments().iter().map(|a| a.plane).collect();

            for purpose in [Purpose::Check, Purpose::Commit] {
                let result = table.in_fences(&frame, &plan, purpose);
                // A plane without the property is refused as a whole, so
                // no partial request escapes.
                let lacks = used
                    .iter()
                    .any(|p| plane_ids.iter().any(|(id, g)| *id == p.0 && g.is_none()));
                if lacks {
                    assert!(result.is_err(), "{ctx}");
                    continue;
                }
                let fences = result.unwrap_or_else(|e| panic!("{ctx}: {e:?}"));
                let props = fences.properties();
                if props.len() >= 2 {
                    multi += 1;
                }

                let mut seen = HashSet::new();
                for p in props {
                    // At most once per plane object.
                    assert!(
                        seen.insert(p.object),
                        "{ctx}: object {} set twice",
                        p.object
                    );
                    // Only on a plane the plan uses; never on a CRTC.
                    assert!(used.contains(&PlaneId(p.object)), "{ctx}");
                    assert!(!crtc_ids.contains(&p.object), "{ctx}: CRTC carries it");
                    // The id is that plane's own IN_FENCE_FD.
                    let (_, list) = planes.iter().find(|(id, _)| *id == p.object).unwrap();
                    let own = plane_ids.iter().find(|(id, _)| *id == p.object).unwrap().1;
                    assert_eq!(Some(p.property), own, "{ctx}: plane {}", p.object);
                    match ids {
                        Ids::Recorded => {
                            let named = list
                                .iter()
                                .find(|(_, id)| *id == p.property)
                                .map(|(n, _)| n.as_str());
                            assert_eq!(named, Some(IN_FENCE_FD), "{ctx}: plane {}", p.object);
                        }
                        Ids::PerPlane => {
                            // Unique to this plane: no other plane has it.
                            let owners = plane_ids
                                .iter()
                                .filter(|(_, g)| *g == Some(p.property))
                                .count();
                            assert_eq!(owners, 1, "{ctx}");
                        }
                    }
                    // Never a CRTC property id (OUT_FENCE_PTR or other).
                    assert!(!crtc_prop_ids.contains(&p.property), "{ctx}: CRTC id used");
                }
            }
        }
    }
    multi
}

#[test]
fn fenced_requests_are_wellformed_on_every_recorded_topology() {
    for soc in &SOCS {
        check_soc(soc, Ids::Recorded);
    }
}

#[test]
fn fenced_requests_keep_plane_ids_apart_with_unique_ids_per_plane() {
    for soc in &SOCS {
        check_soc(soc, Ids::PerPlane);
    }
}

#[test]
fn some_topology_puts_fences_on_several_planes_at_once() {
    let multi: usize = SOCS
        .iter()
        .flat_map(|s| [check_soc(s, Ids::Recorded), check_soc(s, Ids::PerPlane)])
        .sum();
    assert!(multi > 0, "no request carried fences on two planes");
}
