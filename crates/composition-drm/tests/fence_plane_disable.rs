// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Disabled planes never carry `IN_FENCE_FD` (`docs/sync-fences.md` §3.2)
//! on the recorded BCM2711, BCM2712 and RK3588 topologies.
//!
//! Host tests only: nothing here reaches a kernel, and none of it is a
//! hardware or vkms result. The public API has no "disable plane" call: a
//! plane is disabled in a frame when the plan has no assignment for it
//! (the backend then sets FB_ID and CRTC_ID to 0). `FenceTable::in_fences`
//! walks the plan's assignments only, so these tests plan a frame with
//! fewer layers and look at which properties come out. The property ids
//! come from the recorded `props` dumps, planes and outputs from the
//! recorded `probe --raw` dumps. Gap: the zeroing of FB_ID/CRTC_ID itself
//! is in the private request builder and is not tested here.

mod common;

use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId, PixelFormat,
    Plan, PlaneId, Rect, Size,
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

type Objects = Vec<(u32, Vec<(String, u32)>)>;

/// `(planes, crtcs)` of a `props` dump with their `(name, id)` properties.
fn parse_props(text: &str) -> (Objects, Objects) {
    #[derive(Clone, Copy)]
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let (mut planes, mut crtcs): (Objects, Objects) = (Vec::new(), Vec::new());
    let mut block = Block::Other;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), Vec::new()));
            block = Block::Plane;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), Vec::new()));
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

/// The fence table the backend would build, with `IN_FENCE_FD` hidden on
/// the planes for which `hide_plane` is true and `OUT_FENCE_PTR` hidden on
/// every CRTC if `hide_out`.
fn table(soc: &Soc, hide_plane: impl Fn(u32) -> bool, hide_out: bool) -> FenceTable {
    let (planes, crtcs) = parse_props(soc.props);
    let lookup = |list: &[(String, u32)], name| {
        property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
    };
    let mut table = FenceTable::new();
    for (id, list) in &planes {
        let found = lookup(list, IN_FENCE_FD).filter(|_| !hide_plane(*id));
        table.set_plane(PlaneId(*id), found);
    }
    for (id, list) in &crtcs {
        let found = lookup(list, OUT_FENCE_PTR).filter(|_| !hide_out);
        table.set_output(OutputId(*id), found);
    }
    table
}

fn caps(soc: &Soc) -> Capabilities {
    recorded::load(soc.probe).expect(soc.name).caps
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

fn planned(caps: &Capabilities, layers: &[Layer]) -> Plan {
    let output = caps.outputs[0];
    let frame = Frame {
        output: output.id,
        layers,
    };
    plan(&frame, caps, &Buffers(output.size)).expect("two layers plan")
}

fn plane_of(plan: &Plan, layer: usize) -> PlaneId {
    plan.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .plane
}

/// Any open descriptor; nothing here reaches a kernel.
fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

fn frame_of<'a>(caps: &Capabilities, layers: &'a [Layer]) -> Frame<'a> {
    Frame {
        output: caps.outputs[0].id,
        layers,
    }
}

/// A plan for the first `n` layers of the two-layer frame.
fn plan_first(caps: &Capabilities, layers: &[Layer], n: usize) -> Plan {
    let output = caps.outputs[0];
    plan(&frame_of(caps, &layers[..n]), caps, &Buffers(output.size)).expect("plan")
}

fn objects(fences: &composition_drm::fence::InFences) -> Vec<u32> {
    fences.properties().iter().map(|p| p.object).collect()
}

#[test]
fn a_plane_fenced_in_frame_n_and_disabled_in_frame_n_plus_1_carries_nothing() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan_n = planned(&caps, &layers);
        let overlay_plane = plane_of(&plan_n, 1);
        let mut table = table(soc, |_| false, false);
        table.set_acquire_fence(BACKGROUND, stand_in());
        table.set_acquire_fence(OVERLAY, stand_in());

        // Frame N: both planes fenced.
        let n = table
            .in_fences(&frame_of(&caps, &layers), &plan_n, Purpose::Commit)
            .unwrap();
        assert_eq!(n.properties().len(), 2, "{}", soc.name);
        assert!(objects(&n).contains(&overlay_plane.0));
        table.committed(&n);

        // Frame N+1: overlay disabled, background fenced again.
        table.set_acquire_fence(BACKGROUND, stand_in());
        let plan_n1 = plan_first(&caps, &layers, 1);
        assert!(plan_n1
            .assignments()
            .iter()
            .all(|a| a.plane != overlay_plane));
        let n1 = table
            .in_fences(&frame_of(&caps, &layers[..1]), &plan_n1, Purpose::Commit)
            .unwrap();
        assert_eq!(objects(&n1), vec![plane_of(&plan_n1, 0).0], "{}", soc.name);
        assert!(!objects(&n1).contains(&overlay_plane.0), "{}", soc.name);
    }
}

#[test]
fn a_fence_for_a_buffer_not_in_the_frame_is_dropped_from_the_request() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan_n1 = plan_first(&caps, &layers, 1);
        let mut table = table(soc, |_| false, false);
        // The API accepts a fence for any buffer id, even one that is not in
        // the frame (the backend checks "imported", the table does not), and
        // does not refuse it at request time: it is not part of the request.
        // The table keeps it attached, so a later frame that shows the
        // buffer would use it (see the handoff).
        let raw = {
            let fd = stand_in();
            let raw = fd.as_raw_fd();
            assert!(table.set_acquire_fence(OVERLAY, fd).is_none());
            raw
        };
        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table
                .in_fences(&frame_of(&caps, &layers[..1]), &plan_n1, purpose)
                .unwrap();
            assert!(fences.is_empty(), "{} {purpose:?}", soc.name);
            assert!(fences.buffers().is_empty());
        }
        assert_eq!(table.acquire_fence(OVERLAY).unwrap().as_raw_fd(), raw);
        // A fence for a buffer that never existed behaves the same.
        table.set_acquire_fence(BufferId(99), stand_in());
        let fences = table
            .in_fences(&frame_of(&caps, &layers[..1]), &plan_n1, Purpose::Commit)
            .unwrap();
        assert!(fences.is_empty());
    }
}

#[test]
fn disabling_every_plane_yields_no_fence_properties() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let mut table = table(soc, |_| false, false);
        table.set_acquire_fence(BACKGROUND, stand_in());
        table.set_acquire_fence(OVERLAY, stand_in());
        let plan_none = plan_first(&caps, &layers, 0);
        assert!(plan_none.assignments().is_empty(), "{}", soc.name);
        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table
                .in_fences(&frame_of(&caps, &layers[..0]), &plan_none, purpose)
                .unwrap();
            assert!(fences.is_empty(), "{} {purpose:?}", soc.name);
            assert!(fences.duplicates().is_empty());
            assert!(fences.buffers().is_empty());
        }
        // OUT_FENCE_PTR is not part of the plane fence properties either (it is
        // requested only for outputs that opted in).
        assert!(table.output_out_fence(caps.outputs[0].id).is_some());
    }
}

#[test]
fn enabling_the_plane_again_uses_only_the_new_fence() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan_n = planned(&caps, &layers);
        let overlay_plane = plane_of(&plan_n, 1);
        let mut table = table(soc, |_| false, false);

        // Frame N: overlay fenced with the old fence, then disabled in N+1
        // (the old fence stays attached because nothing consumed it).
        let old = stand_in();
        let old_raw = old.as_raw_fd();
        table.set_acquire_fence(OVERLAY, old);
        let plan_n1 = plan_first(&caps, &layers, 1);
        let n1 = table
            .in_fences(&frame_of(&caps, &layers[..1]), &plan_n1, Purpose::Commit)
            .unwrap();
        assert!(n1.is_empty());
        table.committed(&n1);

        // Frame N+2: enabled again with a new fence that replaces the old.
        let new = stand_in();
        let new_raw = new.as_raw_fd();
        let replaced = table.set_acquire_fence(OVERLAY, new).expect("old fence");
        assert_eq!(replaced.as_raw_fd(), old_raw);
        drop(replaced);
        let n2 = table
            .in_fences(&frame_of(&caps, &layers), &plan_n, Purpose::Commit)
            .unwrap();
        assert_eq!(n2.properties().len(), 1, "{}", soc.name);
        let p = n2.properties()[0];
        assert_eq!(p.object, overlay_plane.0);
        assert_eq!(p.value, new_raw as u64);
        assert_eq!(n2.buffers(), &[OVERLAY]);
        table.committed(&n2);
        assert!(table.acquire_fence(OVERLAY).is_none());
    }
}
