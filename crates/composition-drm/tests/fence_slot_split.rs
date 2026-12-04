// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! A readiness token and an acquire fence on one buffer are separate
//! entries of `FenceTable`: clearing or failing the token keeps the acquire
//! fence, so the plane still goes out with `IN_FENCE_FD` (SoW §7).
//!
//! Rule (documented on `FenceTable::acquire_fence`): at most one fd per
//! plane; when both entries exist the most recently set one is used; once
//! the token is gone the acquire fence is the one in effect.
//!
//! Host tests only: no DRM device, no vkms, no hardware. Descriptors are
//! `UnixStream` ends compared by inode.

use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, PixelFormat, Plan, Rect, Size,
};
use composition_drm::fence::{FenceTable, InFences, Purpose};

mod common;

const PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");
const BUFFER: BufferId = BufferId(1);
const PROP: u32 = 18;

fn socket() -> OwnedFd {
    UnixStream::pair().unwrap().0.into()
}

fn inode(fd: impl AsFd) -> (u64, u64) {
    let file = File::from(fd.as_fd().try_clone_to_owned().unwrap());
    let meta = file.metadata().unwrap();
    (meta.dev(), meta.ino())
}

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

struct Setup {
    caps: Capabilities,
    layers: [Layer; 1],
    plan: Plan,
}

impl Setup {
    fn new() -> Self {
        let caps = recorded::load(PROBE).expect("recorded probe").caps;
        let output = caps.outputs[0];
        let size = output.size;
        let layers = [Layer::new(
            BUFFER,
            Rect::new(0, 0, size.width, size.height),
            Rect::new(0, 0, size.width, size.height),
            0,
        )];
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &One(size)).expect("one layer plans");
        Setup { caps, layers, plan }
    }

    fn table(&self) -> FenceTable {
        let mut table = FenceTable::new();
        for a in self.plan.assignments() {
            table.set_plane(a.plane, Some(PROP));
        }
        table
    }

    fn fences(&self, table: &FenceTable, purpose: Purpose) -> InFences {
        let frame = Frame {
            output: self.caps.outputs[0].id,
            layers: &self.layers,
        };
        table.in_fences(&frame, &self.plan, purpose).unwrap()
    }

    /// The inode of the one fence a request sets, if any.
    fn requested(&self, table: &FenceTable, purpose: Purpose) -> Option<(u64, u64)> {
        let f = self.fences(table, purpose);
        assert!(f.properties().len() <= 1, "one IN_FENCE_FD per plane");
        let value = f.properties().first()?.value;
        let found = match f
            .duplicates()
            .iter()
            .find(|d| d.as_raw_fd() as u64 == value)
        {
            Some(d) => inode(d),
            None => {
                let own = table.acquire_fence(BUFFER).expect("table's own fd");
                assert_eq!(own.as_raw_fd() as u64, value);
                inode(own)
            }
        };
        Some(found)
    }
}

#[test]
fn token_cleared_keeps_the_acquire_fence() {
    let setup = Setup::new();
    let mut table = setup.table();
    let acquire = socket();
    let acquire_inode = inode(&acquire);
    let token = table.import_fence(socket());
    table.set_readiness(BUFFER, token).unwrap();
    table.set_acquire_fence(BUFFER, acquire);

    table.clear_readiness(BUFFER);
    assert!(!table.knows_token(token));
    for purpose in [Purpose::Check, Purpose::Commit] {
        assert_eq!(setup.requested(&table, purpose), Some(acquire_inode));
    }
}

#[test]
fn token_cleared_keeps_the_acquire_fence_set_before_it_too() {
    let setup = Setup::new();
    let mut table = setup.table();
    let acquire = socket();
    let acquire_inode = inode(&acquire);
    table.set_acquire_fence(BUFFER, acquire);
    let token_fd = socket();
    let token_inode = inode(&token_fd);
    let token = table.import_fence(token_fd);
    table.set_readiness(BUFFER, token).unwrap();
    // Most recently set wins while both exist.
    assert_eq!(setup.requested(&table, Purpose::Commit), Some(token_inode));

    table.clear_readiness(BUFFER);
    assert_eq!(
        setup.requested(&table, Purpose::Commit),
        Some(acquire_inode)
    );
}

#[test]
fn token_failed_keeps_the_acquire_fence() {
    let setup = Setup::new();
    let mut table = setup.table();
    let acquire = socket();
    let acquire_inode = inode(&acquire);
    let token = table.import_fence(socket());
    table.set_readiness(BUFFER, token).unwrap();
    table.set_acquire_fence(BUFFER, acquire);

    table.readiness_failed(token);
    assert!(!table.knows_token(token));
    for purpose in [Purpose::Check, Purpose::Commit] {
        assert_eq!(setup.requested(&table, purpose), Some(acquire_inode));
    }
    // A token alone is still removed completely.
    let lone = table.import_fence(socket());
    table.clear_acquire_fence(BUFFER);
    table.set_readiness(BUFFER, lone).unwrap();
    table.readiness_failed(lone);
    assert!(table.acquire_fence(BUFFER).is_none());
    assert!(setup.fences(&table, Purpose::Commit).is_empty());
}

#[test]
fn acquire_fence_replaced_while_a_token_is_pending() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token_fd = socket();
    let token_inode = inode(&token_fd);
    let first = socket();
    let second = socket();
    let second_inode = inode(&second);
    let token = table.import_fence(token_fd);
    assert!(table.set_acquire_fence(BUFFER, first).is_none());
    table.set_readiness(BUFFER, token).unwrap();

    // Replacing the acquire fence returns the old acquire fence, not the
    // token's copy, and the token stays pending and known.
    let old = table.set_acquire_fence(BUFFER, second);
    assert!(old.is_some());
    assert!(table.knows_token(token));
    assert_eq!(setup.requested(&table, Purpose::Commit), Some(second_inode));

    // Clearing the token leaves the replacement, not the replaced fence.
    table.clear_readiness(BUFFER);
    assert_eq!(setup.requested(&table, Purpose::Commit), Some(second_inode));
    assert_ne!(second_inode, token_inode);
}
