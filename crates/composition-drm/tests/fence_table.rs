// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `FenceTable` bookkeeping of acquire fences (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: no DRM device is opened. Descriptors are one end of a
//! `UnixStream::pair()` converted into an `OwnedFd`, so no `unsafe` is
//! needed; they are never handed to a kernel, only compared by number and
//! inode. The plans come from the core planner on the recorded BCM2711
//! topology; the `IN_FENCE_FD` property id is set by hand. None of this is
//! a hardware or vkms result.

use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId,
    PixelFormat, Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{FenceTable, Purpose};

mod common;

const PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");
const BACKGROUND: BufferId = BufferId(1);
const OVERLAY: BufferId = BufferId(2);
const PROP: u32 = 18;

/// A fresh descriptor with its own inode.
fn socket() -> OwnedFd {
    UnixStream::pair().unwrap().0.into()
}

fn inode(fd: impl AsFd) -> (u64, u64) {
    let file = File::from(fd.as_fd().try_clone_to_owned().unwrap());
    let meta = file.metadata().unwrap();
    (meta.dev(), meta.ino())
}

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

struct Setup {
    caps: Capabilities,
    layers: [Layer; 2],
    plan: Plan,
}

impl Setup {
    fn new() -> Self {
        let caps = recorded::load(PROBE).expect("recorded probe").caps;
        let output = caps.outputs[0];
        let layers = layers(output.size);
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &Buffers(output.size)).expect("two layers plan");
        Setup { caps, layers, plan }
    }

    fn frame(&self) -> Frame<'_> {
        Frame {
            output: self.caps.outputs[0].id,
            layers: &self.layers,
        }
    }

    fn plane_of(&self, layer: usize) -> PlaneId {
        self.plan
            .assignments()
            .iter()
            .find(|a| a.layer == layer)
            .expect("layer assigned")
            .plane
    }

    /// A table in which every assigned plane lists `IN_FENCE_FD`.
    fn table(&self) -> FenceTable {
        let mut table = FenceTable::new();
        for a in self.plan.assignments() {
            table.set_plane(a.plane, Some(PROP));
        }
        table
    }
}

#[test]
fn replacing_an_acquire_fence_returns_the_old_one() {
    let mut table = FenceTable::new();
    let first = socket();
    let second = socket();
    let first_inode = inode(&first);
    let second_inode = inode(&second);
    let second_raw = second.as_raw_fd();
    assert_ne!(first_inode, second_inode);

    assert!(table.set_acquire_fence(OVERLAY, first).is_none());
    let old = table.set_acquire_fence(OVERLAY, second).expect("old fence");
    assert_eq!(inode(&old), first_inode);
    let current = table.acquire_fence(OVERLAY).expect("new fence attached");
    assert_eq!(current.as_raw_fd(), second_raw);
    assert_eq!(inode(current), second_inode);
}

#[test]
fn fences_are_kept_per_buffer() {
    let mut table = FenceTable::new();
    let a = socket();
    let b = socket();
    let (ia, ib) = (inode(&a), inode(&b));
    assert!(table.set_acquire_fence(BACKGROUND, a).is_none());
    assert!(table.set_acquire_fence(OVERLAY, b).is_none());
    assert_eq!(inode(table.acquire_fence(BACKGROUND).unwrap()), ia);
    assert_eq!(inode(table.acquire_fence(OVERLAY).unwrap()), ib);
    assert!(table.acquire_fence(BufferId(99)).is_none());
}

#[test]
fn clearing_returns_the_fence_once() {
    let mut table = FenceTable::new();
    let fence = socket();
    let expected = inode(&fence);
    table.set_acquire_fence(OVERLAY, fence);
    let taken = table.clear_acquire_fence(OVERLAY).expect("fence");
    assert_eq!(inode(&taken), expected);
    assert!(table.clear_acquire_fence(OVERLAY).is_none());
    assert!(table.acquire_fence(OVERLAY).is_none());
    // A buffer that never had one.
    assert!(table.clear_acquire_fence(BufferId(99)).is_none());
}

#[test]
fn clearing_one_buffer_keeps_the_others() {
    let mut table = FenceTable::new();
    let kept = socket();
    let expected = inode(&kept);
    table.set_acquire_fence(BACKGROUND, kept);
    table.set_acquire_fence(OVERLAY, socket());
    assert!(table.clear_acquire_fence(OVERLAY).is_some());
    assert_eq!(inode(table.acquire_fence(BACKGROUND).unwrap()), expected);
}

#[test]
fn a_table_without_fences_adds_nothing() {
    let setup = Setup::new();
    // Not even the plane list is needed.
    let table = FenceTable::new();
    for purpose in [Purpose::Check, Purpose::Commit] {
        let fences = table
            .in_fences(&setup.frame(), &setup.plan, purpose)
            .unwrap();
        assert!(fences.is_empty());
        assert!(fences.properties().is_empty());
        assert!(fences.buffers().is_empty());
        assert!(fences.duplicates().is_empty());
    }
}

#[test]
fn a_fenced_plane_without_in_fence_fd_is_rejected_by_check_and_commit() {
    let setup = Setup::new();
    let mut table = setup.table();
    // The overlay's plane lists no IN_FENCE_FD.
    table.set_plane(setup.plane_of(1), None);
    assert_eq!(table.plane_in_fence(setup.plane_of(1)), None);
    table.set_acquire_fence(OVERLAY, socket());
    for purpose in [Purpose::Check, Purpose::Commit] {
        let result = table.in_fences(&setup.frame(), &setup.plan, purpose);
        assert!(matches!(result, Err(BackendError::Rejected)));
    }
    // The refusal does not consume the fence.
    assert!(table.acquire_fence(OVERLAY).is_some());
}

#[test]
fn a_plane_missing_from_the_table_counts_as_unsupported() {
    let setup = Setup::new();
    let mut table = FenceTable::new();
    table.set_acquire_fence(OVERLAY, socket());
    let result = table.in_fences(&setup.frame(), &setup.plan, Purpose::Commit);
    assert!(matches!(result, Err(BackendError::Rejected)));
}

#[test]
fn an_unsupported_plane_matters_only_for_a_fenced_buffer() {
    let setup = Setup::new();
    let mut table = setup.table();
    // The background's plane lacks the property; only the overlay is fenced.
    table.set_plane(setup.plane_of(0), None);
    table.set_acquire_fence(OVERLAY, socket());
    let fences = table
        .in_fences(&setup.frame(), &setup.plan, Purpose::Commit)
        .unwrap();
    assert_eq!(fences.properties().len(), 1);
    assert_eq!(fences.properties()[0].object, setup.plane_of(1).0);
}

#[test]
fn a_layer_the_frame_does_not_have_is_rejected() {
    let setup = Setup::new();
    let mut table = setup.table();
    table.set_acquire_fence(OVERLAY, socket());
    let short = Frame {
        output: setup.caps.outputs[0].id,
        layers: &setup.layers[..1],
    };
    let result = table.in_fences(&short, &setup.plan, Purpose::Commit);
    assert!(matches!(result, Err(BackendError::Rejected)));
}

#[test]
fn commit_requests_use_the_backends_own_descriptor() {
    let setup = Setup::new();
    let mut table = setup.table();
    let fence = socket();
    let raw = fence.as_raw_fd();
    table.set_acquire_fence(OVERLAY, fence);
    let fences = table
        .in_fences(&setup.frame(), &setup.plan, Purpose::Commit)
        .unwrap();
    assert!(!fences.is_empty());
    assert_eq!(fences.properties().len(), 1);
    let p = fences.properties()[0];
    assert_eq!((p.object, p.property), (setup.plane_of(1).0, PROP));
    assert_eq!(p.value, raw as u64);
    assert!(fences.duplicates().is_empty());
    assert_eq!(fences.buffers(), [OVERLAY]);
}

#[test]
fn check_duplicates_are_distinct_descriptors_of_the_same_fence() {
    let setup = Setup::new();
    let mut table = setup.table();
    // One buffer on two planes: the overlay again, above the first.
    let mut second = setup.layers[1];
    second.destination = Rect::new(300, 64, 128, 128);
    second.z_order = 2;
    let layers = [setup.layers[0], setup.layers[1], second];
    let output = setup.caps.outputs[0];
    let frame = Frame {
        output: output.id,
        layers: &layers,
    };
    let plan = plan(&frame, &setup.caps, &Buffers(output.size)).expect("three layers plan");
    for a in plan.assignments() {
        table.set_plane(a.plane, Some(PROP));
    }
    let fence = socket();
    let raw = fence.as_raw_fd();
    let expected = inode(&fence);
    table.set_acquire_fence(OVERLAY, fence);

    let fences = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
    assert_eq!(fences.properties().len(), 2);
    assert_eq!(fences.duplicates().len(), 2);
    assert_eq!(fences.buffers(), [OVERLAY], "each buffer once");
    let numbers: Vec<i32> = fences.duplicates().iter().map(|d| d.as_raw_fd()).collect();
    assert_ne!(numbers[0], numbers[1]);
    for number in &numbers {
        assert_ne!(*number, raw, "not the backend's own descriptor");
    }
    for d in fences.duplicates() {
        assert_eq!(inode(d), expected, "same underlying fence");
    }
    // The property values are the duplicates, in assignment order.
    let values: Vec<u64> = fences.properties().iter().map(|p| p.value).collect();
    let expected_values: Vec<u64> = numbers.iter().map(|n| *n as u64).collect();
    assert_eq!(values, expected_values);
    // The table still owns the original.
    assert_eq!(table.acquire_fence(OVERLAY).unwrap().as_raw_fd(), raw);
}

#[test]
fn committed_closes_the_fences_the_request_used() {
    let setup = Setup::new();
    let mut table = setup.table();
    let background = socket();
    let kept = inode(&background);
    table.set_acquire_fence(OVERLAY, socket());

    let fences = table
        .in_fences(&setup.frame(), &setup.plan, Purpose::Commit)
        .unwrap();
    // Attached after the request was built: not part of it.
    table.set_acquire_fence(BACKGROUND, background);
    table.committed(&fences);
    assert!(table.acquire_fence(OVERLAY).is_none(), "used: consumed");
    assert_eq!(
        inode(table.acquire_fence(BACKGROUND).unwrap()),
        kept,
        "not in the request: kept"
    );
    // The next frame carries only what is still attached.
    let again = table
        .in_fences(&setup.frame(), &setup.plan, Purpose::Commit)
        .unwrap();
    assert_eq!(again.buffers(), [BACKGROUND]);
    table.committed(&again);
    assert!(table.acquire_fence(BACKGROUND).is_none());
}

#[test]
fn a_check_alone_keeps_the_fences() {
    let setup = Setup::new();
    let mut table = setup.table();
    table.set_acquire_fence(OVERLAY, socket());
    let check = table
        .in_fences(&setup.frame(), &setup.plan, Purpose::Check)
        .unwrap();
    drop(check);
    // Dropping the request closes only the duplicates.
    assert!(table.acquire_fence(OVERLAY).is_some());
    let commit = table
        .in_fences(&setup.frame(), &setup.plan, Purpose::Commit)
        .unwrap();
    assert!(!commit.is_empty(), "a retry is still fenced");
}

#[test]
fn committed_with_an_empty_request_changes_nothing() {
    let setup = Setup::new();
    let mut table = setup.table();
    table.set_acquire_fence(OVERLAY, socket());
    let none = FenceTable::new()
        .in_fences(&setup.frame(), &setup.plan, Purpose::Commit)
        .unwrap();
    table.committed(&none);
    assert!(table.acquire_fence(OVERLAY).is_some());
}

#[test]
fn set_plane_and_set_output_update_in_place() {
    let mut table = FenceTable::new();
    assert_eq!(table.plane_in_fence(PlaneId(3)), None);
    assert_eq!(table.output_out_fence(OutputId(7)), None);
    table.set_plane(PlaneId(3), Some(18));
    table.set_output(OutputId(7), Some(19));
    assert_eq!(table.plane_in_fence(PlaneId(3)), Some(18));
    assert_eq!(table.output_out_fence(OutputId(7)), Some(19));
    table.set_plane(PlaneId(3), Some(20));
    table.set_output(OutputId(7), None);
    assert_eq!(table.plane_in_fence(PlaneId(3)), Some(20));
    assert_eq!(table.output_out_fence(OutputId(7)), None);
}

#[test]
fn clear_topology_forgets_property_ids_and_keeps_fences() {
    let setup = Setup::new();
    let mut table = setup.table();
    table.set_output(OutputId(7), Some(19));
    let fence = socket();
    let expected = inode(&fence);
    table.set_acquire_fence(OVERLAY, fence);

    table.clear_topology();
    for a in setup.plan.assignments() {
        assert_eq!(table.plane_in_fence(a.plane), None);
    }
    assert_eq!(table.output_out_fence(OutputId(7)), None);
    assert_eq!(inode(table.acquire_fence(OVERLAY).unwrap()), expected);
    // With the planes forgotten the fenced buffer is refused.
    let result = table.in_fences(&setup.frame(), &setup.plan, Purpose::Commit);
    assert!(matches!(result, Err(BackendError::Rejected)));
}
