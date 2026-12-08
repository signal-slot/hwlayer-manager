// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Error paths of the acquire-fence request building on the recorded
//! BCM2711, BCM2712 and RK3588 topologies (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: nothing here reaches a kernel, and none of it is a
//! hardware or vkms result. Property ids come from the recorded `props`
//! dumps (properties hidden in memory), planes and outputs from the
//! recorded `probe --raw` dumps. `tests/fence_recorded.rs` covers the main
//! cases; this file covers refusals, state left unchanged, bad assignments
//! and mixed fenced/unfenced frames.

mod common;

use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId,
    PixelFormat, Plan, PlaneId, Rect, Size,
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

#[test]
fn no_in_fence_fd_anywhere_refuses_every_fenced_buffer_and_changes_nothing() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(soc, |_| true, false);
        for a in plan.assignments() {
            assert_eq!(table.plane_in_fence(a.plane), None, "{}", soc.name);
        }
        for buffer in [BACKGROUND, OVERLAY] {
            let fd = stand_in();
            let raw = fd.as_raw_fd();
            table.set_acquire_fence(buffer, fd);
            for purpose in [Purpose::Check, Purpose::Commit] {
                assert_eq!(
                    table.in_fences(&frame, &plan, purpose).unwrap_err(),
                    BackendError::Rejected,
                    "{} {buffer:?} {purpose:?}",
                    soc.name
                );
            }
            // Nothing changed: the same descriptor is still attached.
            assert_eq!(table.acquire_fence(buffer).unwrap().as_raw_fd(), raw);
            drop(table.clear_acquire_fence(buffer));
        }
        // Unfenced, the same topology still builds an empty request.
        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert!(fences.is_empty(), "{}", soc.name);
        assert!(fences.buffers().is_empty());
    }
}

#[test]
fn a_refused_check_leaves_the_table_usable_for_the_next_frame() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let overlay_plane = plane_of(&plan, 1).0;
        let mut table = table(soc, |id| id == overlay_plane, false);
        table.set_acquire_fence(OVERLAY, stand_in());
        assert!(table.in_fences(&frame, &plan, Purpose::Check).is_err());
        // Move the fence to the buffer on a plane that has the property.
        drop(table.clear_acquire_fence(OVERLAY));
        table.set_acquire_fence(BACKGROUND, stand_in());
        let fences = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        assert_eq!(fences.properties().len(), 1, "{}", soc.name);
        assert_eq!(fences.duplicates().len(), 1);
        assert_eq!(fences.properties()[0].object, plane_of(&plan, 0).0);
    }
}

#[test]
fn out_fence_ptr_missing_everywhere_changes_nothing_in_the_request() {
    for soc in &SOCS {
        let caps = caps(soc);
        let output = caps.outputs[0].id;
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output,
            layers: &layers,
        };
        let (_, crtcs) = parse_props(soc.props);
        let mut with = table(soc, |_| false, false);
        let mut without = table(soc, |_| false, true);
        for (id, _) in &crtcs {
            assert_eq!(with.output_out_fence(OutputId(*id)), Some(19));
            assert_eq!(without.output_out_fence(OutputId(*id)), None);
        }
        // Unknown outputs are reported as unsupported, not as an error.
        assert_eq!(without.output_out_fence(OutputId(u32::MAX)), None);
        let mut requests = Vec::new();
        for table in [&mut with, &mut without] {
            table.set_acquire_fence(BACKGROUND, stand_in());
            let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
            requests.push(
                fences
                    .properties()
                    .iter()
                    .map(|p| (p.object, p.property))
                    .collect::<Vec<_>>(),
            );
        }
        // OUT_FENCE_PTR is not part of the plane fence properties. It is requested
        // on every Purpose::Commit where the CRTC lists it; require_out_fence only
        // makes a missing property a refusal. Its absence changes nothing here.
        assert_eq!(requests[0], requests[1], "{}", soc.name);
        assert_eq!(requests[0].len(), 1);
    }
}

#[test]
fn an_assignment_naming_a_missing_layer_is_rejected_not_a_panic() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let mut table = table(soc, |_| false, false);
        table.set_acquire_fence(BACKGROUND, stand_in());
        // The plan has layer 1; this frame has only layer 0.
        let short = Frame {
            output: caps.outputs[0].id,
            layers: &layers[..1],
        };
        assert_eq!(plan.assignments().len(), 2);
        for purpose in [Purpose::Check, Purpose::Commit] {
            assert_eq!(
                table.in_fences(&short, &plan, purpose).unwrap_err(),
                BackendError::Rejected,
                "{} {purpose:?}",
                soc.name
            );
        }
        let empty = Frame {
            output: caps.outputs[0].id,
            layers: &[],
        };
        assert_eq!(
            table.in_fences(&empty, &plan, Purpose::Check).unwrap_err(),
            BackendError::Rejected
        );
        assert!(table.acquire_fence(BACKGROUND).is_some());
    }
}

#[test]
fn a_plane_the_topology_does_not_know_is_rejected_for_a_fenced_buffer() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        // A table whose topology was cleared (as before a re-probe).
        let mut table = table(soc, |_| false, false);
        table.clear_topology();
        assert_eq!(table.plane_in_fence(plane_of(&plan, 0)), None);
        assert!(table
            .in_fences(&frame, &plan, Purpose::Commit)
            .unwrap()
            .is_empty());
        table.set_acquire_fence(OVERLAY, stand_in());
        assert_eq!(
            table.in_fences(&frame, &plan, Purpose::Commit).unwrap_err(),
            BackendError::Rejected,
            "{}",
            soc.name
        );
    }
}

#[test]
fn the_descriptor_value_is_passed_through_even_if_it_is_not_a_sync_file() {
    // The table does not check that a descriptor is a sync_file: the kernel
    // does (reported as `Platform(errno)`). It must not panic or alter the
    // value; a check passes a duplicate.
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(soc, |_| false, false);
        let not_a_sync_file = stand_in();
        let raw = not_a_sync_file.as_raw_fd();
        assert!(raw >= 0);
        table.set_acquire_fence(OVERLAY, not_a_sync_file);
        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(fences.properties().len(), 1);
        assert_eq!(fences.properties()[0].value, raw as u64, "{}", soc.name);
        assert_eq!(fences.properties()[0].property, 18);
        let check = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        assert_eq!(check.duplicates().len(), 1);
        assert_ne!(check.properties()[0].value, raw as u64);
        assert_eq!(
            check.properties()[0].value,
            check.duplicates()[0].as_raw_fd() as u64
        );
    }
}

#[test]
fn a_fence_on_a_buffer_the_frame_does_not_show_is_ignored() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(soc, |_| true, false);
        table.set_acquire_fence(BufferId(99), stand_in());
        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert!(fences.is_empty(), "{}", soc.name);
        assert!(table.acquire_fence(BufferId(99)).is_some());
    }
}

#[test]
fn mixed_fenced_and_unfenced_planes_add_only_the_fenced_ones() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let (bg, ov) = (plane_of(&plan, 0), plane_of(&plan, 1));
        assert_ne!(bg, ov);

        // Only the overlay is fenced; the background plane has no property.
        let mut t = table(soc, |id| id == bg.0, false);
        t.set_acquire_fence(OVERLAY, stand_in());
        let fences = t.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(fences.properties().len(), 1, "{}", soc.name);
        assert_eq!(fences.properties()[0].object, ov.0);
        assert_eq!(fences.buffers(), &[OVERLAY]);

        // Committed closes only that fence; an unrelated one stays.
        t.set_acquire_fence(BufferId(99), stand_in());
        t.committed(&fences);
        assert!(t.acquire_fence(OVERLAY).is_none());
        assert!(t.acquire_fence(BufferId(99)).is_some());
        assert!(t.acquire_fence(BACKGROUND).is_none());

        // Both fenced: one property per plane, in assignment order.
        let mut t = table(soc, |_| false, false);
        t.set_acquire_fence(BACKGROUND, stand_in());
        t.set_acquire_fence(OVERLAY, stand_in());
        let fences = t.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        let objects: Vec<u32> = fences.properties().iter().map(|p| p.object).collect();
        let expected: Vec<u32> = plan.assignments().iter().map(|a| a.plane.0).collect();
        assert_eq!(objects, expected, "{}", soc.name);
        assert_eq!(fences.buffers().len(), 2);

        // Fenced background on a plane without the property while the
        // overlay is fine: the whole frame is refused, nothing partial.
        let mut t = table(soc, |id| id == bg.0, false);
        t.set_acquire_fence(BACKGROUND, stand_in());
        t.set_acquire_fence(OVERLAY, stand_in());
        assert_eq!(
            t.in_fences(&frame, &plan, Purpose::Commit).unwrap_err(),
            BackendError::Rejected
        );
        assert!(t.acquire_fence(BACKGROUND).is_some());
        assert!(t.acquire_fence(OVERLAY).is_some());
    }
}
