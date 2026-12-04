// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! A buffer that carries both a readiness token and a per-buffer acquire
//! fence on `FenceTable` (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: no DRM device is opened and nothing reaches a kernel.
//! Descriptors are one end of a `UnixStream::pair()` converted into an
//! `OwnedFd` (safe, own inode each, compared by inode). Not a hardware or
//! vkms result.
//!
//! Observed rule (the code today, `src/fence.rs`): both routes share ONE
//! slot per buffer, the entry of `acquire`.
//!  * `set_readiness(buffer, token)` stores a duplicate of the token's fence
//!    in that slot and replaces whatever was there, including a fence set
//!    by `set_acquire_fence`.
//!  * `set_acquire_fence(buffer, fd)` replaces the slot too, including the
//!    duplicate a token put there; the token itself stays known.
//!  * So `in_fences` sees at most one fd per buffer: for `Purpose::Commit`
//!    the slot's own fd, for `Purpose::Check` a duplicate of it (same inode,
//!    new number). The last writer wins; two fences are never merged into
//!    one `IN_FENCE_FD`.
//!  * `clear_readiness` and `readiness_failed` remove only the token's
//!    entry; a per-buffer fence stays (`fence_slot_split.rs`).
//!
//! (Updated: the two routes now keep separate entries; the most recently set
//! one is used when both are present.)

use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, PixelFormat, Plan,
    PlaneId, Rect, Size,
};
use composition_drm::fence::{FenceTable, InFences, Purpose};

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

/// The value the request gives `plane`.
fn value_of(fences: &InFences, plane: PlaneId) -> Option<u64> {
    let found: Vec<_> = fences
        .properties()
        .iter()
        .filter(|p| p.object == plane.0)
        .collect();
    assert!(found.len() <= 1, "one IN_FENCE_FD per plane");
    found.first().map(|p| p.value)
}

fn fences(setup: &Setup, table: &FenceTable, purpose: Purpose) -> InFences {
    table
        .in_fences(&setup.frame(), &setup.plan, purpose)
        .unwrap()
}

/// The inode behind the descriptor number `value` of a request: a
/// duplicate of the request, or (a commit) the table's own descriptor.
fn inode_of_value(table: &FenceTable, fences: &InFences, value: u64) -> (u64, u64) {
    if let Some(d) = fences
        .duplicates()
        .iter()
        .find(|d| d.as_raw_fd() as u64 == value)
    {
        return inode(d);
    }
    let own = [BACKGROUND, OVERLAY]
        .into_iter()
        .filter_map(|b| table.acquire_fence(b))
        .find(|fd| fd.as_raw_fd() as u64 == value)
        .expect("value is a live descriptor of the request or the table");
    inode(own)
}

#[test]
fn both_routes_on_one_buffer_last_writer_wins_token_first() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token_fd = socket();
    let token_inode = inode(&token_fd);
    let manual = socket();
    let manual_inode = inode(&manual);
    assert_ne!(token_inode, manual_inode);

    let token = table.import_fence(token_fd);
    table.set_readiness(OVERLAY, token).unwrap();
    // The slot holds a duplicate of the token's fence.
    assert_eq!(inode(table.acquire_fence(OVERLAY).unwrap()), token_inode);
    // The per-buffer route replaces it and gets the duplicate back.
    // The token's copy is a separate entry: nothing is replaced, it is
    // shadowed by the newer acquire fence.
    assert!(table.set_acquire_fence(OVERLAY, manual).is_none());
    assert!(table.knows_token(token));

    let plane = setup.plane_of(1);
    let own = table.acquire_fence(OVERLAY).unwrap().as_raw_fd() as u64;
    for purpose in [Purpose::Check, Purpose::Commit] {
        let f = fences(&setup, &table, purpose);
        assert_eq!(f.properties().len(), 1, "one fd, not two");
        assert_eq!(f.buffers(), &[OVERLAY]);
        let value = value_of(&f, plane).expect("overlay plane fenced");
        assert_eq!(
            inode_of_value(&table, &f, value),
            manual_inode,
            "{:?}",
            purpose
        );
        match purpose {
            Purpose::Check => {
                assert_eq!(f.duplicates().len(), 1);
                assert_ne!(value, own, "a check hands over a duplicate");
            }
            Purpose::Commit => {
                assert!(f.duplicates().is_empty());
                assert_eq!(value, own, "a commit hands over the table's own fd");
            }
        }
    }
}

#[test]
fn both_routes_on_one_buffer_last_writer_wins_acquire_first() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token_fd = socket();
    let token_inode = inode(&token_fd);
    assert!(table.set_acquire_fence(OVERLAY, socket()).is_none());

    let token = table.import_fence(token_fd);
    // The manual fence is dropped (closed) by the replacement.
    table.set_readiness(OVERLAY, token).unwrap();

    let plane = setup.plane_of(1);
    for purpose in [Purpose::Check, Purpose::Commit] {
        let f = fences(&setup, &table, purpose);
        assert_eq!(f.properties().len(), 1);
        let value = value_of(&f, plane).unwrap();
        assert_eq!(
            inode_of_value(&table, &f, value),
            token_inode,
            "{:?}",
            purpose
        );
    }
}

#[test]
fn clearing_readiness_keeps_a_per_buffer_fence_set_after_it() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token = table.import_fence(socket());
    table.set_readiness(OVERLAY, token).unwrap();
    let manual = socket();
    let manual_inode = inode(&manual);
    table.set_acquire_fence(OVERLAY, manual);

    table.clear_readiness(OVERLAY);
    // Separate entries: only the token's goes (see fence_slot_split.rs).
    assert_eq!(inode(table.acquire_fence(OVERLAY).unwrap()), manual_inode);
    assert!(!table.knows_token(token), "the only buffer left the token");
    for purpose in [Purpose::Check, Purpose::Commit] {
        assert_eq!(fences(&setup, &table, purpose).properties().len(), 1);
    }
}

#[test]
fn failing_readiness_keeps_a_per_buffer_fence_set_after_it() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token = table.import_fence(socket());
    table.set_readiness(OVERLAY, token).unwrap();
    let manual = socket();
    let manual_inode = inode(&manual);
    table.set_acquire_fence(OVERLAY, manual);

    table.readiness_failed(token);
    assert_eq!(inode(table.acquire_fence(OVERLAY).unwrap()), manual_inode);
    assert!(!table.knows_token(token));
    assert_eq!(
        fences(&setup, &table, Purpose::Commit).properties().len(),
        1
    );
}

#[test]
fn clearing_the_acquire_fence_leaves_the_token_known_and_reusable() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token_fd = socket();
    let token_inode = inode(&token_fd);
    let token = table.import_fence(token_fd);
    table.set_readiness(OVERLAY, token).unwrap();

    assert!(table.clear_acquire_fence(OVERLAY).is_some());
    assert!(
        table.knows_token(token),
        "the token outlives its fence copy"
    );
    assert!(fences(&setup, &table, Purpose::Commit).is_empty());

    // Binding it again hands out the token's fence once more.
    table.set_readiness(OVERLAY, token).unwrap();
    assert_eq!(inode(table.acquire_fence(OVERLAY).unwrap()), token_inode);
    let f = fences(&setup, &table, Purpose::Commit);
    assert_eq!(f.properties().len(), 1);
}

#[test]
fn failing_a_token_after_the_buffer_lost_its_slot_is_harmless() {
    let setup = Setup::new();
    let mut table = setup.table();
    let _ = &setup;
    let token = table.import_fence(socket());
    table.set_readiness(OVERLAY, token).unwrap();
    table.clear_acquire_fence(OVERLAY);
    table.set_acquire_fence(BACKGROUND, socket());

    table.readiness_failed(token);
    assert!(!table.knows_token(token));
    assert!(table.acquire_fence(BACKGROUND).is_some());
    // Failing it again is a no-op.
    table.readiness_failed(token);
}

#[test]
fn a_buffer_with_one_route_is_not_affected_by_the_other_buffer() {
    let setup = Setup::new();
    let mut table = setup.table();
    // OVERLAY: token and manual. BACKGROUND: manual only.
    let background = socket();
    let background_inode = inode(&background);
    table.set_acquire_fence(BACKGROUND, background);
    let token = table.import_fence(socket());
    table.set_readiness(OVERLAY, token).unwrap();
    table.set_acquire_fence(OVERLAY, socket());

    let f = fences(&setup, &table, Purpose::Commit);
    assert_eq!(f.properties().len(), 2);
    assert_eq!(f.buffers().len(), 2);

    table.clear_readiness(OVERLAY);
    assert_eq!(
        inode(table.acquire_fence(BACKGROUND).unwrap()),
        background_inode
    );
    // OVERLAY keeps its own fence; only the token's entry went.
    let f = fences(&setup, &table, Purpose::Commit);
    assert_eq!(f.buffers().len(), 2);
    assert!(value_of(&f, setup.plane_of(1)).is_some());
}

#[test]
fn a_token_only_buffer_survives_the_other_buffers_manual_fence_changes() {
    let setup = Setup::new();
    let mut table = setup.table();
    let _ = &setup;
    let token_fd = socket();
    let token_inode = inode(&token_fd);
    let token = table.import_fence(token_fd);
    table.set_readiness(BACKGROUND, token).unwrap();
    // OVERLAY: manual, replaced, then cleared.
    table.set_acquire_fence(OVERLAY, socket());
    table.set_acquire_fence(OVERLAY, socket());
    table.clear_acquire_fence(OVERLAY);

    assert!(table.knows_token(token));
    assert_eq!(inode(table.acquire_fence(BACKGROUND).unwrap()), token_inode);
    // Failing a token bound only to BACKGROUND keeps an OVERLAY fence.
    let keep = socket();
    let keep_inode = inode(&keep);
    table.set_acquire_fence(OVERLAY, keep);
    table.readiness_failed(token);
    assert!(table.acquire_fence(BACKGROUND).is_none());
    assert_eq!(inode(table.acquire_fence(OVERLAY).unwrap()), keep_inode);
}

#[test]
fn committed_clears_both_routes_and_nothing_carries_over() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token_fd = socket();
    let token_inode = inode(&token_fd);
    let token = table.import_fence(token_fd);
    // BACKGROUND: token route. OVERLAY: token then manual.
    table.set_readiness(BACKGROUND, token).unwrap();
    table.set_readiness(OVERLAY, token).unwrap();
    table.set_acquire_fence(OVERLAY, socket());

    let f = fences(&setup, &table, Purpose::Commit);
    assert_eq!(f.properties().len(), 2);
    table.committed(&f);
    drop(f);

    assert!(table.acquire_fence(BACKGROUND).is_none());
    assert!(table.acquire_fence(OVERLAY).is_none());
    for purpose in [Purpose::Check, Purpose::Commit] {
        let next = fences(&setup, &table, purpose);
        assert!(next.is_empty());
        assert!(next.duplicates().is_empty());
    }
    // The token itself is not consumed by a commit (the engine ends it with
    // clear_readiness or readiness_failed); only an explicit set_readiness
    // fences a later frame. The fd lifetime is covered by
    // fence_token_lifetime.rs.
    assert!(table.knows_token(token));
    table.set_readiness(OVERLAY, token).unwrap();
    let again = fences(&setup, &table, Purpose::Commit);
    assert_eq!(again.buffers(), &[OVERLAY]);
    let value = value_of(&again, setup.plane_of(1)).unwrap();
    assert_eq!(inode_of_value(&table, &again, value), token_inode);
}

#[test]
fn a_check_consumes_neither_route() {
    let setup = Setup::new();
    let mut table = setup.table();
    let token = table.import_fence(socket());
    table.set_readiness(BACKGROUND, token).unwrap();
    table.set_acquire_fence(OVERLAY, socket());
    drop(fences(&setup, &table, Purpose::Check));
    assert!(table.acquire_fence(BACKGROUND).is_some());
    assert!(table.acquire_fence(OVERLAY).is_some());
    assert!(table.knows_token(token));
}
