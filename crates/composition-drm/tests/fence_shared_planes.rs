// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `IN_FENCE_FD` and `OUT_FENCE_PTR` on planes that can attach to several
//! CRTCs, on the recorded BCM2711, BCM2712 and RK3588 topologies
//! (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: nothing here reaches a kernel, and none of it is a
//! hardware or vkms result. The shared planes come from the `plane N type
//! T possible crtcs 0bM (...)` lines of the recorded `probe --raw` dumps;
//! the fence table is built from the recorded `props` dumps, and again with
//! a distinct property id per object so that a lookup of the wrong plane or
//! CRTC shows up (the real dumps use id 18 and 19 everywhere).
//!
//! `OUT_FENCE_PTR` is requested by `composition_drm::outfence::OutFences`
//! for the CRTC of the commit's frame, where that CRTC lists it. These tests
//! drive `OutFences::request` with the table, since a `DrmBackend` needs a
//! device: the request names the commit's CRTC only, however many CRTCs the
//! shared planes could attach to.

mod common;

use std::fs::File;
use std::os::fd::OwnedFd;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId,
    PixelFormat, Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};
use composition_drm::outfence::OutFences;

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

/// `(plane, possible CRTC ids)` from the raw dump's plane lines.
fn possible_crtcs(probe: &str) -> Vec<(u32, Vec<u32>)> {
    let mut out = Vec::new();
    for line in probe.lines() {
        let Some(rest) = line.strip_prefix("plane ") else {
            continue;
        };
        let Some((id, rest)) = rest.split_once(' ') else {
            continue;
        };
        let Some((_, rest)) = rest.split_once(" possible crtcs ") else {
            continue;
        };
        let (Ok(id), Some((_, list))) = (id.parse(), rest.split_once('(')) else {
            continue;
        };
        let crtcs = list
            .trim_end_matches(')')
            .split(' ')
            .map(|c| c.parse().unwrap())
            .collect();
        out.push((id, crtcs));
    }
    out
}

/// Ids of the `crtc N` blocks of a `props` dump.
fn crtc_ids(props: &str) -> Vec<u32> {
    props
        .lines()
        .filter_map(|l| l.strip_prefix("crtc "))
        .map(|r| r.split(' ').next().unwrap().parse().unwrap())
        .collect()
}

/// The `(name, id)` properties listed in the block starting with `header`.
fn block(props: &str, header: &str) -> Vec<(String, u32)> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in props.lines() {
        if !line.starts_with(' ') {
            inside = line.starts_with(header);
        } else if inside {
            if let Some((name, rest)) = line.trim().split_once(" (id ") {
                if let Some((id, _)) = rest.split_once("):") {
                    out.push((name.to_string(), id.parse().unwrap()));
                }
            }
        }
    }
    out
}

fn lookup(list: &[(String, u32)], name: &str) -> Option<u32> {
    property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
}

/// The table the backend would build from the recorded `props` dump.
fn recorded_table(soc: &Soc) -> FenceTable {
    let mut table = FenceTable::new();
    for (plane, _) in possible_crtcs(soc.probe) {
        let list = block(soc.props, &format!("plane {plane}:"));
        table.set_plane(PlaneId(plane), lookup(&list, IN_FENCE_FD));
    }
    for crtc in crtc_ids(soc.props) {
        let list = block(soc.props, &format!("crtc {crtc} "));
        table.set_output(OutputId(crtc), lookup(&list, OUT_FENCE_PTR));
    }
    table
}

/// A table with a distinct id for every plane and CRTC.
fn distinct_table(soc: &Soc) -> FenceTable {
    let mut table = FenceTable::new();
    for (plane, _) in possible_crtcs(soc.probe) {
        table.set_plane(PlaneId(plane), Some(1000 + plane));
    }
    for crtc in crtc_ids(soc.props) {
        table.set_output(OutputId(crtc), Some(2000 + crtc));
    }
    table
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

fn layers(size: Size) -> [Layer; 2] {
    [
        Layer::new(
            BACKGROUND,
            Rect::new(0, 0, size.width, size.height),
            Rect::new(0, 0, size.width, size.height),
            0,
        ),
        Layer::new(
            OVERLAY,
            Rect::new(0, 0, 128, 128),
            Rect::new(64, 64, 128, 128),
            1,
        ),
    ]
}

fn caps(soc: &Soc) -> Capabilities {
    recorded::load(soc.probe).expect(soc.name).caps
}

fn planned(caps: &Capabilities, layers: &[Layer]) -> Plan {
    let frame = Frame {
        output: caps.outputs[0].id,
        layers,
    };
    plan(&frame, caps, &Buffers(caps.outputs[0].size)).expect("two layers plan")
}

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

#[test]
fn the_dumps_have_planes_that_attach_to_several_crtcs() {
    for soc in &SOCS {
        let planes = possible_crtcs(soc.probe);
        assert!(!planes.is_empty(), "{}", soc.name);
        assert!(
            planes.iter().any(|(_, crtcs)| crtcs.len() > 1),
            "{} has no shared plane",
            soc.name
        );
        // Every possible CRTC is a CRTC of the props dump.
        let known = crtc_ids(soc.props);
        for (plane, crtcs) in &planes {
            for crtc in crtcs {
                assert!(known.contains(crtc), "{} plane {plane}", soc.name);
            }
        }
    }
}

#[test]
fn a_shared_plane_has_one_in_fence_property_whichever_crtc_it_serves() {
    for soc in &SOCS {
        let table = recorded_table(soc);
        for (plane, crtcs) in possible_crtcs(soc.probe)
            .iter()
            .filter(|(_, c)| c.len() > 1)
        {
            // IN_FENCE_FD is a property of the plane, not of a CRTC.
            assert_eq!(
                table.plane_in_fence(PlaneId(*plane)),
                Some(18),
                "{} plane {plane} shared by {crtcs:?}",
                soc.name
            );
        }
    }
}

#[test]
fn in_fence_fd_resolves_to_the_plane_actually_used() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = distinct_table(soc);
        table.set_acquire_fence(OVERLAY, stand_in());
        table.set_acquire_fence(BACKGROUND, stand_in());
        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(fences.properties().len(), 2, "{}", soc.name);
        for assignment in plan.assignments() {
            let property = fences
                .properties()
                .iter()
                .find(|p| p.object == assignment.plane.0)
                .unwrap_or_else(|| panic!("{} plane {:?}", soc.name, assignment.plane));
            assert_eq!(property.property, 1000 + assignment.plane.0, "{}", soc.name);
        }
        // No property names a plane the plan does not use.
        for property in fences.properties() {
            assert!(plan
                .assignments()
                .iter()
                .any(|a| a.plane.0 == property.object));
        }
    }
}

#[test]
fn a_plane_shared_with_another_crtc_is_fenced_by_its_own_property() {
    for soc in &SOCS {
        let shared: Vec<u32> = possible_crtcs(soc.probe)
            .into_iter()
            .filter(|(_, c)| c.len() > 1)
            .map(|(p, _)| p)
            .collect();
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = distinct_table(soc);
        table.set_acquire_fence(OVERLAY, stand_in());
        let fences = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        let overlay_plane = plan
            .assignments()
            .iter()
            .find(|a| a.layer == 1)
            .unwrap()
            .plane;
        assert_eq!(fences.properties().len(), 1, "{}", soc.name);
        assert_eq!(fences.properties()[0].object, overlay_plane.0);
        assert_eq!(fences.properties()[0].property, 1000 + overlay_plane.0);
        // Where the plane is shared, no other plane's id leaks in.
        if shared.contains(&overlay_plane.0) {
            for other in shared.iter().filter(|p| **p != overlay_plane.0) {
                assert_ne!(fences.properties()[0].property, 1000 + other);
            }
        }
    }
}

/// The CRTC property ids a commit over `crtcs` would request.
fn out_fence_requests(table: &FenceTable, crtcs: &[u32]) -> Vec<(u32, u32)> {
    crtcs
        .iter()
        .filter_map(|c| table.output_out_fence(OutputId(*c)).map(|p| (*c, p)))
        .collect()
}

#[test]
fn out_fence_ptr_is_requested_only_on_the_crtcs_of_the_commit() {
    for soc in &SOCS {
        let all = crtc_ids(soc.props);
        assert!(all.len() >= 2, "{}", soc.name);
        let table = distinct_table(soc);
        // A commit on the first CRTC alone, then on the last alone, then
        // on both: each requests exactly its own CRTCs.
        let first = all[0];
        let last = *all.last().unwrap();
        assert_eq!(
            out_fence_requests(&table, &[first]),
            [(first, 2000 + first)],
            "{}",
            soc.name
        );
        assert_eq!(
            out_fence_requests(&table, &[last]),
            [(last, 2000 + last)],
            "{}",
            soc.name
        );
        assert_eq!(
            out_fence_requests(&table, &[first, last]),
            [(first, 2000 + first), (last, 2000 + last)],
            "{}",
            soc.name
        );
        assert!(out_fence_requests(&table, &[]).is_empty());
        // The recorded dumps list OUT_FENCE_PTR on every CRTC; an unknown
        // CRTC is not requested at all.
        let recorded = recorded_table(soc);
        assert_eq!(recorded.output_out_fence(OutputId(first)), Some(19));
        assert_eq!(recorded.output_out_fence(OutputId(1)), None);
    }
}

#[test]
fn a_crtc_without_out_fence_ptr_is_not_requested_beside_one_that_has_it() {
    for soc in &SOCS {
        let all = crtc_ids(soc.props);
        let mut table = distinct_table(soc);
        table.set_output(OutputId(all[1]), None);
        assert_eq!(
            out_fence_requests(&table, &[all[0], all[1]]),
            [(all[0], 2000 + all[0])],
            "{}",
            soc.name
        );
    }
}

#[test]
fn a_commit_on_one_crtc_requests_out_fence_ptr_on_that_crtc_with_shared_planes() {
    for soc in &SOCS {
        let all = crtc_ids(soc.props);
        let table = distinct_table(soc);
        let mut out = OutFences::new();
        for c in &all {
            out.set_required(OutputId(*c), true);
        }
        for c in &all {
            let request = out
                .request(&table, OutputId(*c), Purpose::Commit)
                .unwrap()
                .expect(soc.name);
            let p = request.property();
            assert_eq!((p.object, p.property), (*c, 2000 + c), "{}", soc.name);
            assert!(out
                .request(&table, OutputId(*c), Purpose::Check)
                .unwrap()
                .is_none());
        }
        // The in-fence entries of the same commit stay on planes, never CRTCs.
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table;
        table.set_acquire_fence(OVERLAY, stand_in());
        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert!(fences.properties().iter().all(|p| !all.contains(&p.object)));
    }
}

#[test]
fn a_crtc_without_the_property_beside_one_with_it_is_refused_only_if_opted_in() {
    for soc in &SOCS {
        let all = crtc_ids(soc.props);
        let mut table = distinct_table(soc);
        table.set_output(OutputId(all[1]), None);
        let mut out = OutFences::new();
        assert!(out
            .request(&table, OutputId(all[1]), Purpose::Commit)
            .unwrap()
            .is_none());
        assert!(out
            .request(&table, OutputId(all[0]), Purpose::Commit)
            .unwrap()
            .is_some());
        out.set_required(OutputId(all[1]), true);
        assert_eq!(
            out.request(&table, OutputId(all[1]), Purpose::Commit).err(),
            Some(BackendError::Rejected),
            "{}",
            soc.name
        );
        assert!(out
            .request(&table, OutputId(all[0]), Purpose::Commit)
            .unwrap()
            .is_some());
    }
}
