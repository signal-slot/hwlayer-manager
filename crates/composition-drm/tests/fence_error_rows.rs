//! Host tests for rows A7 to A13 of `docs/fences/error-catalogue.md`.
//!
//! Host tests only: no DRM device, no kernel, no vkms. They are not a
//! hardware result (M1 to M3 are not claimed). Planes come from the recorded
//! `probe --raw` dumps under `tests/data`; the fence table is the public
//! `FenceTable`. Public API used: `FenceTable::{new, set_plane,
//! set_acquire_fence, acquire_fence, in_fences, committed}`,
//! `InFences::{is_empty, properties, buffers, duplicates}`, `Purpose`.
//!
//! - A7 (descriptor used by a successful commit, same buffer shown again):
//!   tested (host), `a7_*`, on the table's side of the rule.
//! - A8 (`set_acquire_fence` for a buffer that is not imported):
//!   not host-testable: `DrmBackend::set_acquire_fence` needs a `DrmBackend`,
//!   which only `open`/`from_fd` build, with real DRM ioctls on a device; a
//!   buffer can only be imported through the same device.
//!   `FenceTable::set_acquire_fence` has no import check.
//! - A9 (buffer removed while a fence is attached): not host-testable:
//!   `DrmBackend::remove_buffer` needs a `DrmBackend` (a device). The table's
//!   `clear_acquire_fence` is covered in `fence_recorded.rs`.
//! - A10 (kernel `EINVAL`/`ERANGE`/`NOSPC` that also fails without fences):
//!   not host-testable: needs the atomic ioctl (`fence_refusal` re-tests the
//!   request); `class_of` and `DrmBackend::fail` are crate-private.
//! - A11 (kernel `EBUSY`): not host-testable: needs the atomic ioctl;
//!   `class_of` and `DrmBackend::fail` are crate-private.
//! - A12 (kernel `ENODEV`, `EACCES`/`EPERM`/`ENOENT`): not host-testable:
//!   needs the atomic ioctl and the device's object list (`mark_lost`).
//! - A13 (fence never signals or signals with an error): not host-testable:
//!   the kernel decides; `DrmBackend::check_overdue` needs a `DrmBackend`.
//!   That the backend has no wait or status call is a source reading.

mod common;

use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{BufferId, BufferInfo, Frame, Layer, Modifier, PixelFormat, Rect, Size};
use composition_drm::fence::{FenceTable, Purpose};

const PROBES: [(&str, &str); 3] = [
    (
        "BCM2711",
        include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    ),
    (
        "BCM2712",
        include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    ),
    (
        "RK3588",
        include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    ),
];

const IN_FENCE_ID: u32 = 18;
const BUFFER: BufferId = BufferId(1);

struct One(Size);

impl BufferLookup for One {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer == BUFFER).then_some(BufferInfo {
            size: self.0,
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

#[test]
fn a7_a_fence_applies_to_one_commit_only() {
    for (name, probe) in PROBES {
        let caps = recorded::load(probe).expect(name).caps;
        let output = caps.outputs[0];
        let layers = [Layer::new(
            BUFFER,
            Rect::new(0, 0, output.size.width, output.size.height),
            Rect::new(0, 0, output.size.width, output.size.height),
            0,
        )];
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &One(output.size)).expect(name);
        let mut table = FenceTable::new();
        for assignment in plan.assignments() {
            table.set_plane(assignment.plane, Some(IN_FENCE_ID));
        }
        let fd = stand_in();
        let raw = fd.as_raw_fd();
        table.set_acquire_fence(BUFFER, fd);

        // A failed commit never calls `committed`: the retry is fenced too.
        let retry = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(retry.properties().len(), 1, "{name}");
        assert_eq!(retry.properties()[0].value, raw as u64, "{name}");
        assert!(table.acquire_fence(BUFFER).is_some(), "{name}");

        // The successful commit: the descriptor is closed and detached.
        let used = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(used.buffers(), &[BUFFER]);
        table.committed(&used);
        assert!(table.acquire_fence(BUFFER).is_none(), "{name}");

        // The same buffer shown again: no error, no IN_FENCE_FD.
        let again = table
            .in_fences(&frame, &plan, Purpose::Commit)
            .expect("no error");
        assert!(again.is_empty(), "{name}");
        let check = table
            .in_fences(&frame, &plan, Purpose::Check)
            .expect("no error");
        assert!(check.is_empty() && check.duplicates().is_empty(), "{name}");
    }
}
