// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! An acquire fence applies only to the frame and plane it was given for
//! (`docs/sync-fences.md` §3.2, SoW §7: no scanout of an unready buffer).
//!
//! Host tests only, on the recorded BCM2711, BCM2712 and RK3588 topologies:
//! nothing reaches a kernel and no DRM node is opened. `/dev/null`
//! descriptors stand in for `sync_file`s, since only descriptor numbers and
//! their lifetime are checked. Not a hardware or vkms result.
//!
//! API gaps, documented rather than worked around:
//! - `FenceTable::committed` is how a successful commit closes the fences
//!   it used. `DrmBackend::commit` itself is not reachable without a
//!   device, so "the next frame" is modelled as `in_fences(Commit)` +
//!   `committed` on the table, which is what `DrmBackend::commit` calls.
//! - The planes come from the core planner, so "buffer A moves from plane P
//!   to plane Q" is produced by swapping the layers' stacking order; the
//!   test asserts that A really changed plane and fails otherwise.
//! - A *failed* commit keeps the fence by design (a retry is fenced); the
//!   table has no failure hook, so that case is just "no `committed` call".
//! - `clear_topology` is the only topology-change entry; the backend calls
//!   it from `discover_fences`, then `set_plane` again.

mod common;

use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::Path;
use std::sync::Mutex;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, PixelFormat, Plan,
    PlaneId, Rect, Size,
};
use composition_drm::fence::{FenceTable, InFences, Purpose};

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const IN_FENCE_PROP: u32 = 18;

/// (name, recorded probe, recorded props)
const SOCS: [(&str, &str, &str); 3] = [
    (
        "BCM2711",
        include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
        include_str!("data/bcm2711/props-2026-11-27.txt"),
    ),
    (
        "BCM2712",
        include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
        include_str!("data/bcm2712/props-2026-11-27.txt"),
    ),
    (
        "RK3588",
        include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
        include_str!("data/rk3588/props-2026-11-27.txt"),
    ),
];

/// Descriptor numbers are process-wide: tests that check "this number is
/// free again" must not run while another test opens descriptors.
static FDS: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    FDS.lock().unwrap_or_else(|e| e.into_inner())
}

fn open() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

fn is_open(raw: i32) -> bool {
    Path::new(&format!("/proc/self/fd/{raw}")).exists()
}

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(128, 128),
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

/// Two disjoint 128x128 layers; `first` is lowest.
fn layers(first: BufferId, second: BufferId) -> [Layer; 2] {
    let at = |buffer, x, z| {
        Layer::new(
            buffer,
            Rect::new(0, 0, 128, 128),
            Rect::new(x, 0, 128, 128),
            z,
        )
    };
    [at(first, 0, 0), at(second, 256, 1)]
}

struct Setup {
    name: &'static str,
    caps: Capabilities,
    table: FenceTable,
    planes: Vec<PlaneId>,
}

/// A table the way `discover_fences` builds it from the recorded dump: every
/// plane the backend keeps gets the recorded `IN_FENCE_FD` id.
fn setup(soc: &(&'static str, &str, &str)) -> Setup {
    let caps = recorded::load(soc.1).expect(soc.0).caps;
    assert!(soc.2.contains(&format!("IN_FENCE_FD (id {IN_FENCE_PROP})")));
    let mut table = FenceTable::new();
    let mut planes = Vec::new();
    for p in caps.planes.iter() {
        table.set_plane(p.id, Some(IN_FENCE_PROP));
        planes.push(p.id);
    }
    Setup {
        name: soc.0,
        caps,
        table,
        planes,
    }
}

fn frame<'a>(caps: &Capabilities, layers: &'a [Layer]) -> Frame<'a> {
    Frame {
        output: caps.outputs[0].id,
        layers,
    }
}

fn planned(caps: &Capabilities, layers: &[Layer]) -> Plan {
    plan(&frame(caps, layers), caps, &Buffers).expect("two layers plan")
}

fn plane_of(plan: &Plan, layer: usize) -> PlaneId {
    plan.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .plane
}

fn carrying(fences: &InFences) -> Vec<u32> {
    let mut planes: Vec<u32> = fences.properties().iter().map(|p| p.object).collect();
    planes.sort_unstable();
    planes
}

#[test]
fn a_fence_is_not_carried_into_the_next_frame_that_shows_the_same_buffer() {
    let _guard = serial();
    for soc in &SOCS {
        let mut s = setup(soc);
        let ls = layers(A, B);
        let p = planned(&s.caps, &ls);
        let f = frame(&s.caps, &ls);
        let plane_a = plane_of(&p, 0);

        let fence = open();
        let raw = fence.as_raw_fd();
        s.table.set_acquire_fence(A, fence);

        // Frame 1: A is fenced on its plane, with the backend's own fd.
        let f1 = s.table.in_fences(&f, &p, Purpose::Commit).unwrap();
        assert_eq!(carrying(&f1), [plane_a.0], "{}", s.name);
        assert_eq!(f1.properties()[0].value, raw as u64);
        s.table.committed(&f1);
        assert!(!is_open(raw), "{}: commit closes the backend's fd", s.name);
        assert!(s.table.acquire_fence(A).is_none());

        // Frame 2: A again, no new fence: nothing in the request.
        for purpose in [Purpose::Check, Purpose::Commit] {
            let f2 = s.table.in_fences(&f, &p, purpose).unwrap();
            assert!(f2.is_empty(), "{} {purpose:?}", s.name);
            assert!(f2.duplicates().is_empty());
        }
    }
}

#[test]
fn a_fence_does_not_follow_its_buffer_to_another_plane_without_being_set_again() {
    let _guard = serial();
    for soc in &SOCS {
        let mut s = setup(soc);
        let ls1 = layers(A, B);
        let ls2 = layers(B, A);
        let p1 = planned(&s.caps, &ls1);
        let p2 = planned(&s.caps, &ls2);
        let (p, q) = (plane_of(&p1, 0), plane_of(&p2, 1));
        assert_ne!(p, q, "{}: the swap must move A to another plane", s.name);
        let f1 = frame(&s.caps, &ls1);
        let f2 = frame(&s.caps, &ls2);

        // The fence is on A at frame 1 (plane P) and committed.
        s.table.set_acquire_fence(A, open());
        let in1 = s.table.in_fences(&f1, &p1, Purpose::Commit).unwrap();
        assert_eq!(carrying(&in1), [p.0], "{}", s.name);
        s.table.committed(&in1);

        // Frame 2 shows A on Q: no fence on P (now B's) or on Q.
        let in2 = s.table.in_fences(&f2, &p2, Purpose::Commit).unwrap();
        assert!(in2.is_empty(), "{}", s.name);

        // A fence set again follows A to Q, and only Q.
        let again = open();
        let raw = again.as_raw_fd();
        s.table.set_acquire_fence(A, again);
        let in3 = s.table.in_fences(&f2, &p2, Purpose::Commit).unwrap();
        assert_eq!(carrying(&in3), [q.0], "{}", s.name);
        assert_eq!(in3.properties()[0].value, raw as u64);
    }
}

#[test]
fn a_fence_for_a_buffer_not_in_the_frame_stays_and_marks_no_plane() {
    let _guard = serial();
    for soc in &SOCS {
        let mut s = setup(soc);
        let ls = layers(A, B);
        let p = planned(&s.caps, &ls);
        let f = frame(&s.caps, &ls);
        let stray = open();
        let raw = stray.as_raw_fd();
        let stray_id = BufferId(99);
        s.table.set_acquire_fence(stray_id, stray);

        for purpose in [Purpose::Check, Purpose::Commit] {
            let r = s.table.in_fences(&f, &p, purpose).unwrap();
            assert!(r.is_empty(), "{} {purpose:?}", s.name);
            assert!(r.buffers().is_empty());
            assert!(r.duplicates().is_empty());
            s.table.committed(&r);
        }
        // A commit of other buffers did not consume it...
        assert!(is_open(raw), "{}", s.name);
        assert_eq!(s.table.acquire_fence(stray_id).unwrap().as_raw_fd(), raw);

        // ...and it belongs to that buffer only: when the buffer is shown
        // later it is fenced, on the plane of that frame.
        let later = layers(stray_id, B);
        let p2 = planned(&s.caps, &later);
        let f2 = frame(&s.caps, &later);
        let r = s.table.in_fences(&f2, &p2, Purpose::Commit).unwrap();
        assert_eq!(carrying(&r), [plane_of(&p2, 0).0], "{}", s.name);
    }
}

#[test]
fn clear_topology_then_a_new_frame_keeps_the_fence_on_the_buffer_only() {
    let _guard = serial();
    for soc in &SOCS {
        let mut s = setup(soc);
        let ls = layers(A, B);
        let p = planned(&s.caps, &ls);
        let f = frame(&s.caps, &ls);
        let plane_a = plane_of(&p, 0);
        let fence = open();
        let raw = fence.as_raw_fd();
        s.table.set_acquire_fence(A, fence);

        // Topology forgotten (as a rediscovery does): the fence is still A's
        // but no plane lists IN_FENCE_FD, so the frame is refused rather
        // than shown unfenced.
        s.table.clear_topology();
        assert!(s.table.acquire_fence(A).is_some(), "{}", s.name);
        assert!(
            matches!(
                s.table.in_fences(&f, &p, Purpose::Commit),
                Err(BackendError::Rejected)
            ),
            "{}",
            s.name
        );
        assert!(is_open(raw));

        // Rediscovered for every plane but A's: still refused, the fence is
        // never dropped silently.
        for plane in s.planes.iter().filter(|pl| **pl != plane_a) {
            s.table.set_plane(*plane, Some(IN_FENCE_PROP));
        }
        assert!(s.table.in_fences(&f, &p, Purpose::Commit).is_err());

        // Rediscovered fully: the fence applies once to the new frame, then
        // is gone.
        s.table.set_plane(plane_a, Some(IN_FENCE_PROP));
        let r = s.table.in_fences(&f, &p, Purpose::Commit).unwrap();
        assert_eq!(carrying(&r), [plane_a.0], "{}", s.name);
        s.table.committed(&r);
        assert!(!is_open(raw), "{}", s.name);
        let next = s.table.in_fences(&f, &p, Purpose::Commit).unwrap();
        assert!(next.is_empty(), "{}", s.name);
    }
}

#[test]
fn duplicates_belong_to_the_request_and_are_closed_with_it() {
    let _guard = serial();
    for soc in &SOCS {
        let mut s = setup(soc);
        let ls = layers(A, B);
        let p = planned(&s.caps, &ls);
        let f = frame(&s.caps, &ls);
        let fence = open();
        let own = fence.as_raw_fd();
        s.table.set_acquire_fence(A, fence);

        let check = s.table.in_fences(&f, &p, Purpose::Check).unwrap();
        assert_eq!(check.duplicates().len(), 1, "{}", s.name);
        let dup = check.duplicates()[0].as_raw_fd();
        assert_ne!(dup, own);
        assert_eq!(check.properties()[0].value, dup as u64);
        assert!(is_open(dup));
        drop(check);
        assert!(!is_open(dup), "{}: duplicate closed with request", s.name);

        // The check did not consume the backend's fence.
        assert!(is_open(own));
        let commit = s.table.in_fences(&f, &p, Purpose::Commit).unwrap();
        assert_eq!(commit.properties()[0].value, own as u64);
        assert!(commit.duplicates().is_empty());
        // Dropping the request alone would not close the backend's fd; a
        // successful commit does.
        s.table.committed(&commit);
        assert!(!is_open(own), "{}", s.name);
    }
}
