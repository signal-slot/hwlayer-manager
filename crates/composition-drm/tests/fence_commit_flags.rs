// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Fences change plane properties only, never how a commit is submitted,
//! on the recorded BCM2711, BCM2712 and RK3588 topologies (all list
//! `IN_FENCE_FD`; `docs/sync-fences.md` §3.2). Host tests only: no kernel,
//! no vkms, nothing about hardware.
//!
//! **Limit of this file.** The commit flags (`TEST_ONLY`, `NONBLOCK`,
//! `PAGE_FLIP_EVENT`, `ALLOW_MODESET`) are chosen inside
//! `DrmBackend::check` and `DrmBackend::commit` in `src/lib.rs` and are not
//! exposed by any helper, and `src/` is not to change for this test. So the
//! flags themselves are not asserted. What is asserted is the property-list
//! half: the only fence-related input to a request is `FenceTable::in_fences`,
//! and for each request purpose (`Check` is the TEST_ONLY request; `Commit`
//! is what a page flip, a nonblocking commit and a modeset commit all use)
//! the fenced request differs from the unfenced one by `IN_FENCE_FD`
//! entries on planes and by nothing else. `OUT_FENCE_PTR` is not part of
//! `FenceTable::in_fences`; the backend requests it separately
//! (`OutFences::request`, `src/outfence.rs`) on real commits where the CRTC
//! lists it, so it must not appear in these plane lists.

mod common;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId, PixelFormat,
    Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{
    property_id, FenceProperty, FenceTable, InFences, Purpose, IN_FENCE_FD, OUT_FENCE_PTR,
};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;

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

type Named = Vec<(String, u32)>;
type Objects = Vec<(u32, Named)>;

/// `(planes, crtcs)` of a `props` dump with their `(name, id)` properties.
fn parse_props(text: &str) -> (Objects, Objects) {
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let (mut planes, mut crtcs): (Objects, Objects) = (vec![], vec![]);
    let mut block = Block::Other;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), vec![]));
            block = Block::Plane;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), vec![]));
            block = Block::Crtc;
        } else if !line.starts_with(' ') {
            block = Block::Other;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match block {
                Block::Plane => planes.last_mut().unwrap().1.push(entry),
                Block::Crtc => crtcs.last_mut().unwrap().1.push(entry),
                Block::Other => {}
            }
        }
    }
    (planes, crtcs)
}

/// `(plane, IN_FENCE_FD property id)` for every plane that lists it.
fn in_fence_planes(soc: &Soc) -> Vec<(u32, u32)> {
    parse_props(soc.props)
        .0
        .iter()
        .filter_map(|(id, list)| {
            property_id(list.iter().map(|(n, p)| (n.as_str(), *p)), IN_FENCE_FD)
                .map(|prop| (*id, prop))
        })
        .collect()
}

fn out_fence_id(soc: &Soc) -> u32 {
    let (_, crtcs) = parse_props(soc.props);
    crtcs
        .iter()
        .find_map(|(_, list)| {
            property_id(list.iter().map(|(n, p)| (n.as_str(), *p)), OUT_FENCE_PTR)
        })
        .expect("recorded CRTC lists OUT_FENCE_PTR")
}

fn table(soc: &Soc) -> FenceTable {
    let (planes, crtcs) = parse_props(soc.props);
    let lookup =
        |list: &Named, name| property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name);
    let mut table = FenceTable::new();
    for (id, list) in &planes {
        table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
    }
    for (id, list) in &crtcs {
        table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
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
    [background, overlay]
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

fn fence() -> (OwnedFd, UnixStream) {
    let (ours, peer) = UnixStream::pair().unwrap();
    (ours.into(), peer)
}

/// The same frame, built without and with an acquire fence on each plane
/// of the plan, for one request purpose: `(unfenced, fenced, planes)`.
fn both(soc: &Soc, purpose: Purpose) -> (Vec<FenceProperty>, Vec<FenceProperty>, Vec<u32>) {
    let caps = caps(soc);
    let layers = layers(caps.outputs[0].size);
    let plan = planned(&caps, &layers);
    let frame = Frame {
        output: caps.outputs[0].id,
        layers: &layers,
    };
    let mut table = table(soc);
    let plain: InFences = table.in_fences(&frame, &plan, purpose).unwrap();
    let before = plain.properties().to_vec();

    let (a, _pa) = fence();
    let (b, _pb) = fence();
    table.set_acquire_fence(BACKGROUND, a);
    table.set_acquire_fence(OVERLAY, b);
    let fenced = table.in_fences(&frame, &plan, purpose).unwrap();
    let after = fenced.properties().to_vec();
    let planes = plan.assignments().iter().map(|a| a.plane.0).collect();
    (before, after, planes)
}

const PURPOSES: [Purpose; 2] = [Purpose::Check, Purpose::Commit];

fn assert_only_in_fence_fd_added(
    soc: &Soc,
    before: &[FenceProperty],
    after: &[FenceProperty],
    planes: &[u32],
) {
    let in_fence = in_fence_planes(soc);
    assert!(before.is_empty(), "{}: unfenced adds nothing", soc.name);
    assert_eq!(after.len(), 2, "{}: one per fenced plane", soc.name);
    for p in after {
        assert!(planes.contains(&p.object), "{}: assigned plane", soc.name);
        assert!(
            in_fence.contains(&(p.object, p.property)),
            "{}: only IN_FENCE_FD on a plane that lists it",
            soc.name
        );
    }
    assert_ne!(after[0].object, after[1].object, "{}", soc.name);
}

#[test]
fn recorded_topologies_all_list_in_fence_fd() {
    for soc in &SOCS {
        assert!(!in_fence_planes(soc).is_empty(), "{}", soc.name);
    }
}

#[test]
fn test_only_in_fence_fd_is_the_only_property_a_fence_adds() {
    for soc in &SOCS {
        let (before, after, planes) = both(soc, Purpose::Check);
        assert_only_in_fence_fd_added(soc, &before, &after, &planes);
    }
}

#[test]
fn commit_in_fence_fd_is_the_only_property_a_fence_adds_for_flip_nonblock_and_modeset() {
    // Page flip with event, nonblocking and modeset commits all build their
    // request with `Purpose::Commit`; they differ only in flags, which the
    // fence table never sees.
    for soc in &SOCS {
        let (before, after, planes) = both(soc, Purpose::Commit);
        assert_only_in_fence_fd_added(soc, &before, &after, &planes);
    }
}

#[test]
fn in_fences_never_contain_out_fence_ptr_at_any_commit_kind() {
    for soc in &SOCS {
        let out = out_fence_id(soc);
        for purpose in PURPOSES {
            let (before, after, _) = both(soc, purpose);
            for p in before.iter().chain(&after) {
                assert_ne!(p.property, out, "{} {:?}", soc.name, purpose);
            }
        }
    }
}

#[test]
fn the_unfenced_property_list_is_identical_for_every_commit_kind() {
    for soc in &SOCS {
        let (check, _, _) = both(soc, Purpose::Check);
        let (commit, _, _) = both(soc, Purpose::Commit);
        assert_eq!(check, commit, "{}", soc.name);
    }
}

#[test]
fn fenced_requests_name_the_same_planes_and_properties_for_check_and_commit() {
    // Only the descriptor value differs (a duplicate for the check).
    for soc in &SOCS {
        let (_, check, _) = both(soc, Purpose::Check);
        let (_, commit, _) = both(soc, Purpose::Commit);
        let key = |l: &[FenceProperty]| -> Vec<(u32, u32)> {
            l.iter().map(|p| (p.object, p.property)).collect()
        };
        assert_eq!(key(&check), key(&commit), "{}", soc.name);
    }
}
