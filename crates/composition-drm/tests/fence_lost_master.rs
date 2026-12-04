// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! A frame with acquire fences when the commit fails because DRM master was
//! lost (`docs/sync-fences.md` §3.2), on the recorded topologies.
//!
//! `tests/lost_master.rs` pins the real error path against vkms. Here no
//! device is opened: there is no mock card that can refuse a commit, so the
//! kernel's answer is simulated by the test (`EACCES`, as `NotMaster` gives)
//! and only the public fence bookkeeping is driven for real, in the order
//! the backend uses it: a `TEST_ONLY` check with duplicated descriptors,
//! then the commit with the backend's own, then `FenceTable::committed`
//! after success. The kernel's master check itself, and the backend's
//! mapping to `DrmFailure::NotMaster` and `BackendError::Platform`, are not
//! exercised here; the vkms test does that. Host result only.
//!
//! The fences are one end of a unix socket pair, so that closing can be
//! observed without racing descriptor numbers: the other end reads end of
//! file once every copy of the fence is closed.
//!
//! Topologies: the recorded BCM2711, BCM2712 and RK3588 dumps in
//! `tests/data/` (`IN_FENCE_FD` is property 18 on every plane there).

mod common;

use std::io::{ErrorKind, Read};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier,
    PixelFormat, Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{FenceTable, Purpose};

struct Soc {
    name: &'static str,
    probe: &'static str,
}

const SOCS: [Soc; 3] = [
    Soc {
        name: "BCM2711",
        probe: include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "BCM2712",
        probe: include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "RK3588",
        probe: include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    },
];

/// `IN_FENCE_FD` on every plane of the recorded dumps.
const IN_FENCE_FD_ID: u32 = 18;

const BACKGROUND: BufferId = BufferId(1);
const OVERLAY: BufferId = BufferId(2);

fn eacces() -> BackendError {
    BackendError::Platform(rustix::io::Errno::ACCESS.raw_os_error())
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

struct Scene {
    caps: Capabilities,
    layers: [Layer; 2],
    plan: Plan,
    table: FenceTable,
}

impl Scene {
    fn new(soc: &Soc) -> Scene {
        let caps = recorded::load(soc.probe).expect(soc.name).caps;
        let output = caps.outputs[0];
        let layers = layers(output.size);
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &Buffers(output.size)).expect("two layers plan");
        let mut table = FenceTable::new();
        for assignment in plan.assignments() {
            table.set_plane(assignment.plane, Some(IN_FENCE_FD_ID));
        }
        Scene {
            caps,
            layers,
            plan,
            table,
        }
    }

    fn frame(&self) -> Frame<'_> {
        Frame {
            output: self.caps.outputs[0].id,
            layers: &self.layers,
        }
    }

    fn overlay_plane(&self) -> PlaneId {
        self.plan
            .assignments()
            .iter()
            .find(|a| a.layer == 1)
            .unwrap()
            .plane
    }

    /// What the backend does for one `present`, with the kernel simulated:
    /// the check duplicates the fences, a lost master refuses it with
    /// `EACCES`, otherwise the commit uses the backend's own descriptors
    /// (`raw` records the values it was given) and the table closes them.
    fn present(&mut self, master: bool, raw: &mut Vec<u64>) -> Result<(), BackendError> {
        let frame = self.frame();
        let check = self.table.in_fences(&frame, &self.plan, Purpose::Check)?;
        if !master {
            return Err(eacces());
        }
        drop(check);
        let commit = self.table.in_fences(&frame, &self.plan, Purpose::Commit)?;
        raw.extend(commit.properties().iter().map(|p| p.value));
        self.table.committed(&commit);
        Ok(())
    }
}

/// A fence and the end that sees it close.
fn fence() -> (OwnedFd, UnixStream) {
    let (fence, watcher) = UnixStream::pair().unwrap();
    watcher.set_nonblocking(true).unwrap();
    (fence.into(), watcher)
}

/// Whether every copy of the fence is closed.
fn closed(mut watcher: &UnixStream) -> bool {
    match watcher.read(&mut [0u8; 1]) {
        Ok(0) => true,
        Err(e) if e.kind() == ErrorKind::WouldBlock => false,
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_refused_check_closes_its_duplicates_and_keeps_the_fence() {
    for soc in &SOCS {
        let mut scene = Scene::new(soc);
        let (fd, watcher) = fence();
        let original = fd.as_raw_fd();
        scene.table.set_acquire_fence(OVERLAY, fd);

        // While a check is alive its duplicate holds the fence open.
        let frame = scene.frame();
        let check = scene
            .table
            .in_fences(&frame, &scene.plan, Purpose::Check)
            .unwrap();
        assert_eq!(check.duplicates().len(), 1, "{}", soc.name);
        assert_ne!(check.duplicates()[0].as_raw_fd(), original);
        drop(check);

        let mut raw = Vec::new();
        assert_eq!(
            scene.present(false, &mut raw),
            Err(eacces()),
            "{}",
            soc.name
        );
        assert!(raw.is_empty(), "nothing reached the commit");
        // The backend's own descriptor is still attached and open: the
        // duplicates are gone, a failure does not consume the fence.
        assert_eq!(
            scene.table.acquire_fence(OVERLAY).unwrap().as_raw_fd(),
            original
        );
        assert!(!closed(&watcher), "{}", soc.name);
    }
}

#[test]
fn the_fence_is_closed_when_the_frame_is_given_up() {
    for soc in &SOCS {
        let mut scene = Scene::new(soc);
        let (fd, watcher) = fence();
        scene.table.set_acquire_fence(OVERLAY, fd);
        assert_eq!(scene.present(false, &mut Vec::new()), Err(eacces()));
        assert!(!closed(&watcher));
        // A caller that abandons the frame detaches and drops the fence.
        drop(scene.table.clear_acquire_fence(OVERLAY).unwrap());
        assert!(closed(&watcher), "{}", soc.name);
        // The next commit carries no fence property.
        let mut raw = Vec::new();
        scene.present(true, &mut raw).unwrap();
        assert!(raw.is_empty());
    }
}

#[test]
fn the_next_commit_after_master_returns_uses_the_fence_once() {
    for soc in &SOCS {
        let mut scene = Scene::new(soc);
        let (fd, watcher) = fence();
        let original = fd.as_raw_fd();
        scene.table.set_acquire_fence(OVERLAY, fd);

        for _ in 0..3 {
            assert_eq!(scene.present(false, &mut Vec::new()), Err(eacces()));
        }
        assert!(!closed(&watcher), "repeated refusals keep it");

        // Master is back: the same fence is passed as IN_FENCE_FD, not a
        // stale duplicate, and closed after the commit.
        let mut raw = Vec::new();
        scene.present(true, &mut raw).unwrap();
        assert_eq!(raw, [original as u64], "{}", soc.name);
        assert!(scene.table.acquire_fence(OVERLAY).is_none());
        assert!(closed(&watcher), "{}", soc.name);

        // The frame after that is not fenced.
        let mut raw = Vec::new();
        scene.present(true, &mut raw).unwrap();
        assert!(raw.is_empty(), "{}", soc.name);
    }
}

#[test]
fn a_replacement_fence_after_a_refusal_closes_the_old_one() {
    for soc in &SOCS {
        let mut scene = Scene::new(soc);
        let (old, old_watcher) = fence();
        scene.table.set_acquire_fence(OVERLAY, old);
        assert_eq!(scene.present(false, &mut Vec::new()), Err(eacces()));

        let (new, new_watcher) = fence();
        let new_raw = new.as_raw_fd();
        // The table hands back the fence it replaces; dropping closes it.
        drop(scene.table.set_acquire_fence(OVERLAY, new).unwrap());
        assert!(closed(&old_watcher), "{}", soc.name);
        assert!(!closed(&new_watcher));

        let mut raw = Vec::new();
        scene.present(true, &mut raw).unwrap();
        assert_eq!(raw, [new_raw as u64]);
        assert!(closed(&new_watcher));
    }
}

#[test]
fn only_the_overlay_plane_is_fenced() {
    for soc in &SOCS {
        let mut scene = Scene::new(soc);
        let (fd, _watcher) = fence();
        scene.table.set_acquire_fence(OVERLAY, fd);
        let frame = scene.frame();
        let check = scene
            .table
            .in_fences(&frame, &scene.plan, Purpose::Check)
            .unwrap();
        assert_eq!(check.properties().len(), 1);
        assert_eq!(check.properties()[0].object, scene.overlay_plane().0);
    }
}
