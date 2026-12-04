// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Lifetime of readiness-token descriptors in the `FenceTable`
//! (`docs/sync-fences.md` §3.2).
//!
//! The rule: the descriptor of a token is released when its readiness is
//! signalled, when it fails (`readiness_failed`) or when its buffer is
//! removed; a frame that latched without the client reporting it changes
//! nothing. The backend maps the core's `readiness_signalled` and
//! `remove_buffer` both onto `FenceTable::clear_readiness` (there is no
//! table method of those names), so these two paths are tested through it.
//!
//! Host tests only: no DRM device. Each fence is the write end of a
//! `UnixStream` pair; the table owns it (and the duplicates it makes), the
//! test keeps the read end. The read end sees EOF exactly when every copy of
//! the write end is closed, which checks closing without `unsafe` code. Not
//! a hardware or vkms result.

use std::io::{ErrorKind, Read};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BufferId, BufferInfo, Frame, Layer, Modifier, PixelFormat, PlaneId, ReadyToken, Rect, Size,
};
use composition_drm::fence::{FenceTable, Purpose};

mod common;

const PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const PROP: u32 = 18;

/// The watcher of a fence: sees EOF once all copies of the write end close.
struct Watch(UnixStream);

impl Watch {
    fn is_open(&mut self) -> bool {
        let mut byte = [0u8; 1];
        match self.0.read(&mut byte) {
            Ok(0) => false,
            Ok(_) => panic!("nothing writes to the fence"),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => true,
            Err(e) => panic!("read: {e}"),
        }
    }
}

fn fence() -> (OwnedFd, Watch) {
    let (write, read) = UnixStream::pair().unwrap();
    read.set_read_timeout(Some(Duration::from_millis(20)))
        .unwrap();
    (write.into(), Watch(read))
}

fn table() -> FenceTable {
    let mut table = FenceTable::new();
    table.set_plane(PlaneId(1), Some(PROP));
    table
}

#[test]
fn import_makes_the_token_known_and_the_table_waiting() {
    let mut table = FenceTable::new();
    assert!(!table.waits_for_readiness());
    table.set_plane(PlaneId(1), Some(PROP));
    assert!(table.waits_for_readiness());
    let (fd, mut watch) = fence();
    let token = table.import_fence(fd);
    assert!(table.knows_token(token));
    assert!(watch.is_open());
    // Only tokens that were imported are known.
    assert!(!table.knows_token(ReadyToken(token.0 + 1)));
    // A plane list without IN_FENCE_FD does not wait.
    let mut none = FenceTable::new();
    none.set_plane(PlaneId(1), None);
    assert!(!none.waits_for_readiness());
}

#[test]
fn signalled_closes_the_token() {
    let mut table = table();
    let (fd, mut watch) = fence();
    let token = table.import_fence(fd);
    table.set_readiness(A, token).unwrap();
    assert!(table.acquire_fence(A).is_some());
    assert!(watch.is_open());
    // The core's readiness_signalled ends in clear_readiness(buffer).
    table.clear_readiness(A);
    assert!(!table.knows_token(token));
    assert!(table.acquire_fence(A).is_none());
    assert!(!watch.is_open());
}

#[test]
fn failed_closes_the_token_and_every_buffer_fence() {
    let mut table = table();
    let (fd, mut watch) = fence();
    let token = table.import_fence(fd);
    table.set_readiness(A, token).unwrap();
    table.set_readiness(B, token).unwrap();
    assert!(watch.is_open());
    table.readiness_failed(token);
    assert!(!table.knows_token(token));
    assert!(table.acquire_fence(A).is_none());
    assert!(table.acquire_fence(B).is_none());
    assert!(!watch.is_open());
    // A second failure of the same token is a no-op.
    table.readiness_failed(token);
}

#[test]
fn removed_buffer_closes_the_token_when_it_was_the_last_one() {
    let mut table = table();
    let (fd, mut watch) = fence();
    let token = table.import_fence(fd);
    table.set_readiness(A, token).unwrap();
    table.set_readiness(B, token).unwrap();
    // The backend's remove_buffer ends in clear_readiness(buffer). The token
    // is shared, so it stays while another buffer still waits for it.
    table.clear_readiness(A);
    assert!(table.knows_token(token));
    assert!(table.acquire_fence(A).is_none());
    assert!(table.acquire_fence(B).is_some());
    assert!(watch.is_open());
    table.clear_readiness(B);
    assert!(!table.knows_token(token));
    assert!(!watch.is_open());
}

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer == A).then_some(BufferInfo {
            size: Size::new(64, 64),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

#[test]
fn a_latched_but_unreported_token_stays_known_and_open() {
    let caps = common::recorded::load(PROBE).expect("recorded probe").caps;
    let output = caps.outputs[0];
    let layers = [Layer::new(
        A,
        Rect::new(0, 0, 64, 64),
        Rect::new(0, 0, 64, 64),
        0,
    )];
    let frame = Frame {
        output: output.id,
        layers: &layers,
    };
    let plan = plan(&frame, &caps, &Buffers).expect("one layer plans");
    let mut table = FenceTable::new();
    for a in plan.assignments() {
        table.set_plane(a.plane, Some(PROP));
    }
    let (fd, mut watch) = fence();
    let token = table.import_fence(fd);
    table.set_readiness(A, token).unwrap();

    // The commit succeeded: its fences are used up, the frame latched.
    let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
    assert_eq!(fences.buffers(), &[A]);
    table.committed(&fences);
    assert!(table.acquire_fence(A).is_none());

    // The client has not reported: the token and its descriptor remain.
    assert!(table.knows_token(token));
    assert!(watch.is_open());

    // Reporting it releases the descriptor.
    table.clear_readiness(A);
    assert!(!table.knows_token(token));
    assert!(!watch.is_open());
}

#[test]
fn unknown_tokens_and_buffers_change_nothing() {
    let mut table = table();
    let (fd, mut watch) = fence();
    let token = table.import_fence(fd);
    table.set_readiness(A, token).unwrap();

    table.clear_readiness(BufferId(99));
    table.readiness_failed(ReadyToken(999));
    assert!(table.set_readiness(B, ReadyToken(999)).is_err());

    assert!(table.knows_token(token));
    assert!(table.acquire_fence(A).is_some());
    assert!(table.acquire_fence(B).is_none());
    assert!(table.acquire_fence(BufferId(99)).is_none());
    assert!(!table.knows_token(ReadyToken(999)));
    assert!(watch.is_open());

    // On an empty table the same calls are harmless too.
    let mut empty = FenceTable::new();
    empty.clear_readiness(A);
    empty.readiness_failed(token);
    assert!(empty.set_readiness(A, token).is_err());
    assert!(!empty.knows_token(token));
}
