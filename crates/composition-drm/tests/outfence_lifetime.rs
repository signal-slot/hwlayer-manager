//! Lifetime of out-fence descriptors kept by [`OutFences`]
//! (`docs/sync-fences.md` §3.2, design (d) of
//! `docs/fences/out-fence-request.md`).
//!
//! The rules under test: at most one out-fence is kept per output; a newer
//! commit's fence replaces and closes the older one; `take` hands ownership
//! to the caller and leaves the output with none; the latch (page-flip
//! event) closes nothing, so a fence stays takeable after it (the first
//! commit on an output is a blocking modeset whose latch is dispatched
//! before the caller can take anything); outputs do not affect each other;
//! dropping the bookkeeping closes what is kept.
//!
//! Host tests only: no DRM device, not a hardware or vkms result. A
//! `DrmBackend` needs a kernel, so the tests drive the public
//! [`OutFences`] the way `commit` and the page-flip handler drive it.
//!
//! The kernel is simulated without `unsafe` code: after "the ioctl", the
//! test writes a descriptor number into the request's cell at the address
//! the `OUT_FENCE_PTR` value carries, through `/proc/self/mem`, which is how
//! the kernel's `put_user` reaches it too. Each stand-in fence is the write
//! end of a `UnixStream` pair whose ownership passes to the cell; the test
//! keeps the read end, which sees EOF exactly when the write end is closed
//! (no raw descriptor numbers are probed, so parallel tests cannot confuse
//! a reused number with an open one).

use std::fs::OpenOptions;
use std::io::{ErrorKind, Read};
use std::os::fd::{IntoRawFd, OwnedFd};
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use composition_core::OutputId;
use composition_drm::fence::{FenceTable, Purpose};
use composition_drm::outfence::{OutFenceRequest, OutFences};

const A: OutputId = OutputId(31);
const B: OutputId = OutputId(45);
const OUT_PROP: u32 = 27;

/// The read end of a stand-in fence: sees EOF once the write end closes.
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

/// Both outputs list `OUT_FENCE_PTR`.
fn table() -> FenceTable {
    let mut table = FenceTable::new();
    table.set_output(A, Some(OUT_PROP));
    table.set_output(B, Some(OUT_PROP));
    table
}

/// Plays the kernel for one successful commit: writes the number of `fd`
/// (whose ownership passes to the cell) to the address in the request's
/// `OUT_FENCE_PTR` value.
fn kernel_writes(request: &OutFenceRequest, fd: OwnedFd) {
    let address = request.property().value;
    let mem = OpenOptions::new()
        .write(true)
        .open("/proc/self/mem")
        .expect("open /proc/self/mem");
    let raw = fd.into_raw_fd();
    mem.write_all_at(&raw.to_ne_bytes(), address)
        .expect("write the descriptor number into the cell");
}

/// One real commit on `output` that the "kernel" accepted with `fd` as its
/// out-fence.
fn commit(outs: &mut OutFences, table: &FenceTable, output: OutputId, fd: OwnedFd) {
    let request = outs
        .request(table, output, Purpose::Commit)
        .unwrap()
        .expect("the CRTC lists OUT_FENCE_PTR");
    kernel_writes(&request, fd);
    outs.committed(Some(request));
}

#[test]
fn a_committed_out_fence_is_kept_open_for_its_output() {
    let t = table();
    let mut outs = OutFences::new();
    let (fd, mut watch) = fence();
    commit(&mut outs, &t, A, fd);
    assert_eq!(outs.held(), 1);
    assert!(outs.out_fence(A).is_some());
    assert!(watch.is_open());
}

#[test]
fn at_most_one_out_fence_per_output() {
    let t = table();
    let mut outs = OutFences::new();
    let mut watches = Vec::new();
    for _ in 0..5 {
        let (fd, watch) = fence();
        commit(&mut outs, &t, A, fd);
        watches.push(watch);
        assert_eq!(outs.held(), 1);
    }
    let (last, older) = watches.split_last_mut().unwrap();
    assert!(last.is_open());
    for w in older {
        assert!(!w.is_open(), "an older out-fence stayed open");
    }
}

#[test]
fn a_newer_commit_replaces_and_closes_the_older_fence() {
    let t = table();
    let mut outs = OutFences::new();
    let (old, mut old_watch) = fence();
    let (new, mut new_watch) = fence();
    commit(&mut outs, &t, A, old);
    assert!(old_watch.is_open());
    commit(&mut outs, &t, A, new);
    assert!(!old_watch.is_open());
    assert!(new_watch.is_open());
    assert_eq!(outs.held(), 1);
    // The kept one is the newer: dropping what `take` returns closes it.
    drop(outs.take(A).unwrap());
    assert!(!new_watch.is_open());
}

#[test]
fn a_failed_commit_keeps_the_previous_fence() {
    let t = table();
    let mut outs = OutFences::new();
    let (fd, mut watch) = fence();
    commit(&mut outs, &t, A, fd);
    let refused = outs.request(&t, A, Purpose::Commit).unwrap();
    outs.failed(refused);
    assert_eq!(outs.held(), 1);
    assert!(outs.out_fence(A).is_some());
    assert!(watch.is_open());
}

#[test]
fn take_hands_over_ownership_and_leaves_none() {
    let t = table();
    let mut outs = OutFences::new();
    let (fd, mut watch) = fence();
    commit(&mut outs, &t, A, fd);
    let taken = outs.take(A).expect("the out-fence is kept");
    assert_eq!(outs.held(), 0);
    assert!(outs.out_fence(A).is_none());
    assert!(outs.take(A).is_none());
    // The latch no longer touches a taken fence.
    outs.latched(A);
    assert!(watch.is_open());
    // The caller owns it now: dropping it closes it.
    drop(taken);
    assert!(!watch.is_open());
}

#[test]
fn the_latch_keeps_an_untaken_fence_open() {
    let t = table();
    let mut outs = OutFences::new();
    let (fd, mut watch) = fence();
    commit(&mut outs, &t, A, fd);
    outs.latched(A);
    assert!(watch.is_open());
    assert_eq!(outs.held(), 1);
    assert!(outs.out_fence(A).is_some());
    // A second latch changes nothing either.
    outs.latched(A);
    assert!(watch.is_open());
    assert_eq!(outs.held(), 1);
}

/// The blocking-modeset case: the latch is dispatched before the caller can
/// take the out-fence, and the take still gets it.
#[test]
fn a_latch_before_take_keeps_the_fence_takeable() {
    let t = table();
    let mut outs = OutFences::new();
    let (fd, mut watch) = fence();
    commit(&mut outs, &t, A, fd);
    outs.latched(A);
    let taken = outs.take(A).expect("the out-fence survives the latch");
    assert!(watch.is_open());
    assert_eq!(outs.held(), 0);
    assert!(outs.take(A).is_none());
    drop(taken);
    assert!(!watch.is_open());
}

/// A fence nobody took does not pile up: the next successful commit on the
/// output closes it, latched or not.
#[test]
fn the_next_commit_closes_a_latched_untaken_fence() {
    let t = table();
    let mut outs = OutFences::new();
    let mut watches = Vec::new();
    for _ in 0..4 {
        let (fd, watch) = fence();
        commit(&mut outs, &t, A, fd);
        outs.latched(A);
        watches.push(watch);
        assert_eq!(outs.held(), 1);
    }
    let (last, older) = watches.split_last_mut().unwrap();
    assert!(last.is_open());
    for w in older {
        assert!(!w.is_open(), "a latched out-fence stayed open");
    }
}

#[test]
fn outputs_are_independent() {
    let t = table();
    let mut outs = OutFences::new();
    let (fa, mut wa) = fence();
    let (fb, mut wb) = fence();
    commit(&mut outs, &t, A, fa);
    commit(&mut outs, &t, B, fb);
    assert_eq!(outs.held(), 2);

    // A newer commit on A closes A's old fence only.
    let (fa2, mut wa2) = fence();
    commit(&mut outs, &t, A, fa2);
    assert!(!wa.is_open());
    assert!(wb.is_open());
    assert_eq!(outs.held(), 2);

    // The latch of B closes nothing, on B or on A.
    outs.latched(B);
    assert!(wb.is_open());
    assert!(wa2.is_open());
    assert!(outs.out_fence(A).is_some());
    assert!(outs.out_fence(B).is_some());

    // Taking A leaves B as it was, and a commit on B closes B's old fence
    // and leaves A's taken fence alone.
    let taken = outs.take(A).unwrap();
    assert!(wb.is_open());
    let (fb2, mut wb2) = fence();
    commit(&mut outs, &t, B, fb2);
    assert!(!wb.is_open());
    assert_eq!(outs.held(), 1);
    assert!(outs.out_fence(A).is_none());
    assert!(wa2.is_open());
    assert!(wb2.is_open());
    outs.latched(A);
    assert!(wb2.is_open());
    drop(taken);
    assert!(!wa2.is_open());
}

#[test]
fn dropping_the_bookkeeping_closes_every_kept_fence() {
    let t = table();
    let mut outs = OutFences::new();
    let (fa, mut wa) = fence();
    let (fb, mut wb) = fence();
    commit(&mut outs, &t, A, fa);
    commit(&mut outs, &t, B, fb);
    drop(outs);
    assert!(!wa.is_open());
    assert!(!wb.is_open());
}
