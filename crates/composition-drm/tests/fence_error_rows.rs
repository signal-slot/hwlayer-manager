// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Host tests for rows of `docs/fences/error-catalogue.md` that had no host
//! test, on the recorded BCM2711 topology.
//!
//! Host only: no device is opened and nothing here is a hardware or vkms
//! result. Public API used: `FenceTable::{new, set_plane, set_acquire_fence,
//! acquire_fence, in_fences, committed}`, `InFences::{is_empty, properties,
//! buffers, duplicates}`, `Purpose`.
//!
//! - A4: tested (host), `a4_*`.
//! - A5, A6: not host-testable here (A5 has an ignored vkms test).
//! - A7 (descriptor used by a successful commit, same buffer shown again):
//!   tested (host), `a7_*`, on the table's side of the rule.
//! - A8 (`set_acquire_fence` for a buffer that is not imported):
//!   not host-testable: `DrmBackend::set_acquire_fence` needs a `DrmBackend`,
//!   which only `open`/`from_fd` build, with real DRM ioctls on a device.
//!   `FenceTable::set_acquire_fence` has no import check.
//! - A9 (buffer removed while a fence is attached): not host-testable:
//!   `DrmBackend::remove_buffer` needs a `DrmBackend` (a device).
//! - A10 (kernel `EINVAL`/`ERANGE`/`NOSPC`): not host-testable: needs the
//!   atomic ioctl; `class_of` and `DrmBackend::fail` are crate-private.
//! - A11 (kernel `EBUSY`): not host-testable: same reason as A10.
//! - A12 (kernel `ENODEV`, `EACCES`/`EPERM`/`ENOENT`): not host-testable:
//!   needs the atomic ioctl and the device's object list (`mark_lost`).
//! - A13 (fence never signals or signals with an error): not host-testable:
//!   the kernel decides; `DrmBackend::check_overdue` needs a `DrmBackend`.

mod common;

use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};
use std::process::Command;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Frame, Layer, Modifier, PixelFormat, Rect, Size,
};
use composition_drm::fence::{FenceTable, Purpose};

const PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");
const BACKGROUND: BufferId = BufferId(1);
const OVERLAY: BufferId = BufferId(2);
const PROP: u32 = 18;

const CHILD: &str = "FENCE_ERROR_ROWS_A4_CHILD";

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

// Catalogue row A4: the backend cannot duplicate the descriptor for a
// TEST_ONLY check (`try_clone_to_owned` fails with EMFILE). Expected:
// `BackendError::Platform(EMFILE)` for `Purpose::Check` only; the original
// descriptor stays attached and a commit (no duplicate) still succeeds.
#[test]
fn a4_check_that_cannot_duplicate_the_descriptor_is_a_platform_error() {
    if std::env::var_os(CHILD).is_none() {
        // Re-run this test under a low descriptor limit set by the shell,
        // which needs neither unsafe code nor a libc binding.
        let exe = std::env::current_exe().unwrap();
        let status = Command::new("sh")
            .arg("-c")
            .arg("ulimit -n 64 && exec \"$0\" --exact a4_check_that_cannot_duplicate_the_descriptor_is_a_platform_error")
            .arg(exe)
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success(), "child run failed: {status}");
        return;
    }
    let caps = recorded::load(PROBE).expect("recorded probe").caps;
    let output = caps.outputs[0];
    let background = Layer::new(
        BACKGROUND,
        Rect::new(0, 0, output.size.width, output.size.height),
        Rect::new(0, 0, output.size.width, output.size.height),
        0,
    );
    let mut overlay = Layer::new(
        OVERLAY,
        Rect::new(0, 0, 128, 128),
        Rect::new(64, 64, 128, 128),
        1,
    );
    overlay.blend = BlendMode::Premultiplied;
    let layers = [background, overlay];
    let frame = Frame {
        output: output.id,
        layers: &layers,
    };
    let plan = plan(&frame, &caps, &Buffers(output.size)).expect("two layers plan");

    let mut table = FenceTable::new();
    for a in plan.assignments() {
        table.set_plane(a.plane, Some(PROP));
    }
    let fence: OwnedFd = File::open("/dev/null").unwrap().into();
    let raw = fence.as_raw_fd();
    table.set_acquire_fence(OVERLAY, fence);

    // Use up every descriptor the limit allows.
    let mut held = Vec::new();
    while let Ok(file) = File::open("/dev/null") {
        held.push(file);
    }
    let check = table.in_fences(&frame, &plan, Purpose::Check);
    drop(held);
    let commit = table.in_fences(&frame, &plan, Purpose::Commit);

    assert!(
        matches!(check, Err(BackendError::Platform(e)) if e == rustix::io::Errno::MFILE.raw_os_error()),
        "check: {check:?}"
    );
    let commit = commit.expect("a commit needs no duplicate");
    assert_eq!(commit.properties().len(), 1);
    assert_eq!(commit.properties()[0].value, raw as u64);
    assert_eq!(
        table.acquire_fence(OVERLAY).map(|f| f.as_raw_fd()),
        Some(raw)
    );
}

// Catalogue row A7: a descriptor used by a successful commit is closed and
// detached; the same buffer shown again is not an error and gets no
// IN_FENCE_FD. A failed commit never calls `committed`, so a retry is fenced.
#[test]
fn a7_a_fence_applies_to_one_commit_only() {
    let caps = recorded::load(PROBE).expect("recorded probe").caps;
    let output = caps.outputs[0];
    let layers = [Layer::new(
        BACKGROUND,
        Rect::new(0, 0, output.size.width, output.size.height),
        Rect::new(0, 0, output.size.width, output.size.height),
        0,
    )];
    let frame = Frame {
        output: output.id,
        layers: &layers,
    };
    let plan = plan(&frame, &caps, &Buffers(output.size)).expect("one layer plans");
    let mut table = FenceTable::new();
    for a in plan.assignments() {
        table.set_plane(a.plane, Some(PROP));
    }
    let fd: OwnedFd = File::open("/dev/null").unwrap().into();
    let raw = fd.as_raw_fd();
    table.set_acquire_fence(BACKGROUND, fd);

    let retry = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
    assert_eq!(retry.properties().len(), 1);
    assert_eq!(retry.properties()[0].value, raw as u64);
    assert!(table.acquire_fence(BACKGROUND).is_some());

    let used = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
    assert_eq!(used.buffers(), &[BACKGROUND]);
    table.committed(&used);
    assert!(table.acquire_fence(BACKGROUND).is_none());

    let again = table
        .in_fences(&frame, &plan, Purpose::Commit)
        .expect("no error");
    assert!(again.is_empty());
    let check = table
        .in_fences(&frame, &plan, Purpose::Check)
        .expect("no error");
    assert!(check.is_empty() && check.duplicates().is_empty());
}
