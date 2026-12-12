// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/imx8mp-x2/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27, 2026-11-28 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Release fences handed to producers ([`ReleaseFences`]): the out-fence
//! of the commit that takes a buffer off screen (`docs/sync-fences.md`
//! §3.2 and §3.4, `docs/fences/out-fence-request.md`).
//!
//! Host tests only: no DRM device, not a hardware or vkms result. A
//! `DrmBackend` needs a kernel, so the tests drive the public pieces the
//! way its `commit` and page-flip handler drive them, on every CRTC of the
//! recorded topologies: [`OutFences::request`] on a [`FenceTable`] filled
//! from the recorded `props` dump, a simulated kernel write of the
//! out-fence descriptor, [`OutFences::committed`], a duplicate of the kept
//! out-fence into [`ReleaseFences::committed`], and
//! [`ReleaseFences::latched`] for the page-flip event.
//!
//! The kernel is simulated as in `outfence_lifetime.rs`: the test writes a
//! descriptor number into the request's cell through `/proc/self/mem`. Each
//! stand-in fence is the write end of a `UnixStream` pair; the test keeps
//! the read end, which sees EOF exactly when every descriptor of the write
//! end (the kernel's and all duplicates) is closed, and which receives what
//! is written through a taken fence, which shows whose fence it is.
//!
//! Groups:
//! 1. mapping: a buffer a commit takes off screen gets that commit's
//!    out-fence; buffers it shows get none; one descriptor is shared by the
//!    buffers of one commit; a buffer still used by another output gets the
//!    fence of the latch that finally releases it;
//! 2. one handoff: a release hands its fence out at most once, a latch does
//!    not give a taken buffer another one, and a recommit closes an untaken
//!    fence;
//! 3. no leak: a failed commit changes nothing, and clearing (device lost),
//!    forgetting a buffer, or dropping the bookkeeping closes every fence;
//! 4. a CRTC without `OUT_FENCE_PTR`: no fence for any buffer.

mod common;

use std::fs::OpenOptions;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{IntoRawFd, OwnedFd};
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use common::props::{lookup, parse_props};
use composition_core::{BufferId, OutputId};
use composition_drm::fence::{FenceTable, Purpose, OUT_FENCE_PTR};
use composition_drm::outfence::{OutFenceRequest, OutFences};
use composition_drm::releasefence::ReleaseFences;

struct Soc {
    name: &'static str,
    props: &'static str,
}

const SOCS: [Soc; 4] = [
    Soc {
        name: "BCM2711",
        props: include_str!("data/bcm2711/props-2026-11-27.txt"),
    },
    Soc {
        name: "BCM2712",
        props: include_str!("data/bcm2712/props-2026-11-27.txt"),
    },
    Soc {
        name: "RK3588",
        props: include_str!("data/rk3588/props-2026-11-27.txt"),
    },
    Soc {
        name: "i.MX8MP",
        props: include_str!("data/imx8mp-x2/props-2026-11-28.txt"),
    },
];

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const D: BufferId = BufferId(4);

/// The fence table the backend would build from the dump, with
/// `OUT_FENCE_PTR` hidden on the CRTCs for which `hide` is true, and the
/// recorded CRTCs that list it.
fn table(soc: &Soc, hide: impl Fn(u32) -> bool) -> (FenceTable, Vec<OutputId>) {
    let (_, crtcs) = parse_props(soc.props);
    let mut table = FenceTable::new();
    let mut listed = Vec::new();
    for (id, list) in &crtcs {
        let found = lookup(list, OUT_FENCE_PTR).filter(|_| !hide(*id));
        if found.is_some() {
            listed.push(OutputId(*id));
        }
        table.set_output(OutputId(*id), found);
    }
    (table, listed)
}

/// The recorded CRTCs of `soc`.
fn all_crtcs(soc: &Soc) -> Vec<OutputId> {
    parse_props(soc.props)
        .1
        .iter()
        .map(|(id, _)| OutputId(*id))
        .collect()
}

/// The read end of a stand-in fence.
struct Watch(UnixStream);

impl Watch {
    /// Whether any descriptor of the write end is still open.
    fn is_open(&mut self) -> bool {
        let mut byte = [0u8; 1];
        match self.0.read(&mut byte) {
            Ok(0) => false,
            Ok(_) => panic!("unexpected byte; use `received`"),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => true,
            Err(e) => panic!("read: {e}"),
        }
    }

    /// The byte written through a descriptor of the write end.
    fn received(&mut self) -> u8 {
        let mut byte = [0u8; 1];
        self.0.read_exact(&mut byte).expect("a byte");
        byte[0]
    }
}

fn fence() -> (OwnedFd, Watch) {
    let (write, read) = UnixStream::pair().unwrap();
    read.set_read_timeout(Some(Duration::from_millis(20)))
        .unwrap();
    (write.into(), Watch(read))
}

/// Writes `tag` through `fd`, to identify which stand-in fence it is.
fn mark(fd: OwnedFd, tag: u8) {
    UnixStream::from(fd).write_all(&[tag]).unwrap();
}

/// Plays the kernel for a successful commit carrying `request`.
fn kernel_writes(request: &OutFenceRequest, fd: OwnedFd) {
    let mem = OpenOptions::new()
        .write(true)
        .open("/proc/self/mem")
        .expect("open /proc/self/mem");
    mem.write_all_at(&fd.into_raw_fd().to_ne_bytes(), request.property().value)
        .expect("write the descriptor number into the cell");
}

/// The backend's bookkeeping for one device.
struct Backend {
    table: FenceTable,
    outs: OutFences,
    rels: ReleaseFences,
}

impl Backend {
    fn new(table: FenceTable) -> Self {
        Self {
            table,
            outs: OutFences::new(),
            rels: ReleaseFences::new(),
        }
    }

    /// One real commit on `output` showing `buffers`, accepted by the
    /// "kernel", with `fd` as its out-fence where the CRTC lists
    /// `OUT_FENCE_PTR` (otherwise `fd` is dropped: no request was made).
    /// Returns whether an out-fence was requested. Mirrors
    /// `DrmBackend::commit`.
    fn commit(&mut self, output: OutputId, buffers: &[BufferId], fd: OwnedFd) -> bool {
        let request = self
            .outs
            .request(&self.table, output, Purpose::Commit)
            .unwrap();
        let requested = request.is_some();
        if let Some(r) = &request {
            kernel_writes(r, fd);
        }
        self.outs.committed(request);
        let release = if requested {
            self.outs
                .out_fence(output)
                .map(|fd| fd.try_clone_to_owned().unwrap())
        } else {
            None
        };
        self.rels.committed(output, buffers, release);
        requested
    }

    /// A commit the "kernel" refused. Mirrors `DrmBackend::commit`.
    fn commit_fails(&mut self, output: OutputId) {
        let request = self
            .outs
            .request(&self.table, output, Purpose::Commit)
            .unwrap();
        self.outs.failed(request);
    }

    /// The page-flip event of `output`'s pending commit.
    fn latch(&mut self, output: OutputId) {
        self.rels.latched(output);
    }

    fn take(&mut self, buffer: BufferId) -> Option<OwnedFd> {
        self.rels.take(buffer).unwrap()
    }
}

// 1. Mapping.

#[test]
fn a_replaced_buffer_gets_the_out_fence_of_the_commit_that_replaced_it() {
    for soc in &SOCS {
        let (_, listed) = table(soc, |_| false);
        assert!(
            !listed.is_empty(),
            "{}: a CRTC lists OUT_FENCE_PTR",
            soc.name
        );
        for &output in &listed {
            let mut be = Backend::new(table(soc, |_| false).0);
            let (first, mut first_watch) = fence();
            let (second, mut second_watch) = fence();
            assert!(be.commit(output, &[A, B], first));
            be.latch(output);
            // Nothing was replaced by the first commit.
            assert!(!be.rels.has_fence(A) && !be.rels.has_fence(B));
            assert!(be.commit(output, &[C, B], second));
            // A leaves the screen with the second commit; B and C stay.
            assert!(be.rels.has_fence(A), "{} {output:?}", soc.name);
            assert!(!be.rels.has_fence(B) && !be.rels.has_fence(C));
            assert!(be.take(B).is_none() && be.take(C).is_none());
            // Taken at the replacing commit, before the latch: it is the
            // second commit's out-fence, not the first's.
            let fd = be.take(A).expect("A's release fence");
            mark(fd, 0xa1);
            assert_eq!(second_watch.received(), 0xa1, "{} {output:?}", soc.name);
            be.latch(output);
            drop(be);
            assert!(!first_watch.is_open() && !second_watch.is_open());
        }
    }
}

#[test]
fn the_buffers_of_one_commit_share_one_descriptor() {
    for soc in &SOCS {
        let (t, listed) = table(soc, |_| false);
        let output = listed[0];
        let mut be = Backend::new(t);
        let (first, _w1) = fence();
        let (second, mut second_watch) = fence();
        be.commit(output, &[A, B, C], first);
        be.latch(output);
        be.commit(output, &[D], second);
        for b in [A, B, C] {
            assert!(be.rels.has_fence(b), "{}", soc.name);
        }
        // The pending commit and the three releases hold one duplicate.
        assert_eq!(be.rels.open_descriptors(), 1, "{}", soc.name);
        // Each take gives a working descriptor of that same fence.
        for (b, tag) in [(A, 1u8), (B, 2), (C, 3)] {
            mark(be.take(b).unwrap(), tag);
            assert_eq!(second_watch.received(), tag);
        }
        assert_eq!(be.rels.open_descriptors(), 1, "the pending commit's");
        be.latch(output);
        assert_eq!(be.rels.open_descriptors(), 0);
    }
}

#[test]
fn a_buffer_another_output_uses_gets_the_fence_of_the_latch_that_frees_it() {
    for soc in &SOCS {
        let (t, listed) = table(soc, |_| false);
        if listed.len() < 2 {
            continue;
        }
        let (x, y) = (listed[0], listed[1]);
        let mut be = Backend::new(t);
        let fds: Vec<_> = (0..4).map(|_| fence()).collect();
        let mut watches = Vec::new();
        let mut fds = fds.into_iter().map(|(fd, w)| {
            watches.push(w);
            fd
        });
        // A on both outputs.
        be.commit(x, &[A], fds.next().unwrap());
        be.commit(y, &[A, B], fds.next().unwrap());
        be.latch(x);
        be.latch(y);
        // x replaces A; y still shows it: no fence yet.
        be.commit(x, &[C], fds.next().unwrap());
        assert!(!be.rels.has_fence(A), "{}", soc.name);
        // y replaces A before x's commit latched: x still shows A.
        be.commit(y, &[B], fds.next().unwrap());
        assert!(!be.rels.has_fence(A));
        be.latch(x);
        // y's current frame still shows A.
        assert!(!be.rels.has_fence(A));
        be.latch(y);
        // Released by y's latch: y's second commit's fence (index 3).
        let fd = be.take(A).expect("fence at the freeing latch");
        mark(fd, 7);
        assert_eq!(watches[3].received(), 7, "{}", soc.name);
        assert!(be.take(A).is_none());
    }
}

#[test]
fn with_the_other_output_already_moved_on_the_fence_is_given_at_the_commit() {
    for soc in &SOCS {
        let (t, listed) = table(soc, |_| false);
        if listed.len() < 2 {
            continue;
        }
        let (x, y) = (listed[0], listed[1]);
        let mut be = Backend::new(t);
        let (f0, _w0) = fence();
        let (f1, _w1) = fence();
        let (f2, _w2) = fence();
        let (f3, mut w3) = fence();
        be.commit(x, &[A], f0);
        be.commit(y, &[A], f1);
        be.latch(x);
        be.latch(y);
        be.commit(y, &[B], f2);
        be.latch(y);
        // Only x shows A now; x's commit frees it.
        be.commit(x, &[C], f3);
        mark(be.take(A).expect("fence at the commit"), 9);
        assert_eq!(w3.received(), 9, "{}", soc.name);
    }
}

// 2. One handoff per release.

#[test]
fn a_release_hands_its_fence_out_once() {
    for soc in &SOCS {
        let (t, listed) = table(soc, |_| false);
        let output = listed[0];
        let mut be = Backend::new(t);
        let (f0, _w0) = fence();
        let (f1, _w1) = fence();
        be.commit(output, &[A], f0);
        be.latch(output);
        be.commit(output, &[B], f1);
        let taken = be.take(A).expect("first take");
        assert!(be.rels.is_taken(A));
        assert!(be.take(A).is_none(), "{}: a second fence", soc.name);
        // The latch that reports A released does not give it another one.
        be.latch(output);
        assert!(
            be.take(A).is_none(),
            "{}: a fence after the latch",
            soc.name
        );
        drop(taken);
    }
}

#[test]
fn showing_a_buffer_again_closes_its_untaken_fence() {
    for soc in &SOCS {
        let (t, listed) = table(soc, |_| false);
        let output = listed[0];
        let mut be = Backend::new(t);
        let (f0, _w0) = fence();
        let (f1, mut w1) = fence();
        let (f2, _w2) = fence();
        be.commit(output, &[A], f0);
        be.latch(output);
        be.commit(output, &[B], f1);
        be.latch(output);
        assert!(be.rels.has_fence(A));
        // B's commit's fence is held by A's release and by nothing else
        // in the release table once its commit has latched; OutFences
        // still keeps the kernel's descriptor until the next commit.
        be.commit(output, &[A], f2);
        assert!(!be.rels.has_fence(A), "{}", soc.name);
        // f1: OutFences replaced it, and A's untaken release was closed.
        assert!(
            !w1.is_open(),
            "{}: the stale release fence leaked",
            soc.name
        );
        // B left with this commit and has its fence now; A has none.
        assert!(be.rels.has_fence(B));
        assert!(be.take(A).is_none());
    }
}

// 3. No leak.

#[test]
fn a_failed_commit_changes_nothing_and_leaks_nothing() {
    for soc in &SOCS {
        let (_, listed) = table(soc, |_| false);
        for &output in &listed {
            let mut be = Backend::new(table(soc, |_| false).0);
            let (f0, mut w0) = fence();
            be.commit(output, &[A], f0);
            be.latch(output);
            for _ in 0..10 {
                be.commit_fails(output);
            }
            assert!(!be.rels.has_fence(A), "{}", soc.name);
            assert_eq!(be.rels.open_descriptors(), 0);
            assert_eq!(be.outs.held(), 1);
            // The next good commit still maps A to its own fence.
            let (f1, mut w1) = fence();
            be.commit(output, &[B], f1);
            mark(be.take(A).unwrap(), 5);
            assert_eq!(w1.received(), 5);
            drop(be);
            assert!(!w0.is_open() && !w1.is_open());
        }
    }
}

#[test]
fn dropping_the_bookkeeping_closes_every_fence() {
    for soc in &SOCS {
        let (t, listed) = table(soc, |_| false);
        let mut be = Backend::new(t);
        let mut watches = Vec::new();
        for (i, &output) in listed.iter().enumerate() {
            for round in 0..4u32 {
                let (fd, w) = fence();
                watches.push(w);
                let base = 10 * i as u32 + 1;
                be.commit(output, &[BufferId(base + round % 3)], fd);
                if round % 2 == 0 {
                    be.latch(output);
                }
            }
        }
        assert!(be.rels.open_descriptors() > 0, "{}", soc.name);
        drop(be);
        for w in &mut watches {
            assert!(!w.is_open(), "{}: a fence stayed open", soc.name);
        }
    }
}

#[test]
fn a_lost_device_and_a_removed_buffer_close_their_fences() {
    for soc in &SOCS {
        let (t, listed) = table(soc, |_| false);
        let output = listed[0];
        let mut be = Backend::new(t);
        let (f0, _w0) = fence();
        let (f1, mut w1) = fence();
        be.commit(output, &[A, B], f0);
        be.latch(output);
        be.commit(output, &[C], f1);
        be.latch(output);
        assert_eq!(be.rels.open_descriptors(), 1);
        be.rels.forget_buffer(A);
        assert!(!be.rels.has_fence(A));
        assert_eq!(be.rels.open_descriptors(), 1, "B still holds it");
        be.rels.clear();
        assert_eq!(be.rels.open_descriptors(), 0);
        assert!(be.take(B).is_none());
        // OutFences still keeps the kernel's descriptor until taken.
        drop(be.outs.take(output));
        assert!(!w1.is_open(), "{}", soc.name);
    }
}

#[test]
fn a_taken_fence_outlives_the_bookkeeping_and_closes_with_its_owner() {
    let (t, listed) = table(&SOCS[2], |_| false);
    let output = listed[0];
    let mut be = Backend::new(t);
    let (f0, _w0) = fence();
    let (f1, mut w1) = fence();
    be.commit(output, &[A], f0);
    be.latch(output);
    be.commit(output, &[B], f1);
    let taken = be.take(A).unwrap();
    drop(be);
    assert!(w1.is_open(), "the producer's descriptor stays open");
    drop(taken);
    assert!(!w1.is_open());
}

// 4. A CRTC without OUT_FENCE_PTR.

#[test]
fn a_crtc_without_out_fence_ptr_gives_no_release_fence() {
    for soc in &SOCS {
        assert!(table(soc, |_| true).1.is_empty());
        for output in all_crtcs(soc) {
            let mut be = Backend::new(table(soc, |_| true).0);
            let (f0, mut w0) = fence();
            let (f1, mut w1) = fence();
            assert!(!be.commit(output, &[A], f0), "{}: requested", soc.name);
            be.latch(output);
            assert!(!be.commit(output, &[B], f1));
            assert!(!be.rels.has_fence(A));
            assert!(be.take(A).is_none(), "{} {output:?}", soc.name);
            be.latch(output);
            assert!(be.take(A).is_none());
            assert_eq!(be.rels.open_descriptors(), 0);
            assert_eq!(be.outs.held(), 0);
            // No request: the stand-ins were never handed to anyone.
            assert!(!w0.is_open() && !w1.is_open());
        }
    }
}

#[test]
fn only_the_crtc_without_the_property_goes_without() {
    for soc in &SOCS {
        let (_, full) = table(soc, |_| false);
        if full.len() < 2 {
            continue;
        }
        let hidden = full[0];
        let (t, _) = table(soc, |id| OutputId(id) == hidden);
        let other = full[1];
        let mut be = Backend::new(t);
        for (output, first, second) in [(hidden, A, B), (other, C, D)] {
            let (f0, _w0) = fence();
            let (f1, _w1) = fence();
            be.commit(output, &[first], f0);
            be.latch(output);
            be.commit(output, &[second], f1);
        }
        assert!(be.take(A).is_none(), "{}", soc.name);
        assert!(be.take(C).is_some(), "{}", soc.name);
    }
}
