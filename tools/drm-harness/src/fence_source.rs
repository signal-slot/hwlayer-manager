//! Fence-source decision rule (docs/fences/imx95-board-check-design.md §3,
//! narrowed by plan #413). Pure: device and filesystem access come in as
//! arguments. A writeback connector is reported for information only and is
//! never used as a source.
//!
//! Two sources exist: a `sw_sync` timeline (debugfs) and, for kernels built
//! without `CONFIG_SW_SYNC`, the `vgem` driver ([`VgemSource`], asked for by
//! name with `--fence-source vgem`). A `vgem` fence is attached as a write
//! fence to a buffer of its own ([`composition_fd::vgem::FencedBuffer`]),
//! handed out as the `sync_file` the buffer's dma-buf exports for a reader,
//! and signalled through the same open DRM file. The kernel signals a `vgem`
//! fence by itself [`composition_fd::vgem::VGEM_FENCE_TIMEOUT`] (10 s) after
//! the attach, so a hold with it is capped ([`VGEM_HOLD_LIMIT_MS`]). Nothing
//! is loaded: no `vgem` card means no source.

use std::io;
use std::os::fd::OwnedFd;

/// What `--fence-source` asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requested {
    Auto,
    SwSync,
    Vgem,
    None,
}

impl Requested {
    /// Parses the `--fence-source` value; anything else is a usage error.
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "auto" => Ok(Self::Auto),
            "sw_sync" => Ok(Self::SwSync),
            "vgem" => Ok(Self::Vgem),
            "none" => Ok(Self::None),
            other => Err(format!(
                "--fence-source: expected auto, sw_sync, vgem or none, got '{other}'"
            )),
        }
    }
}

/// True when `/proc/mounts` text lists a `debugfs` mount at /sys/kernel/debug.
pub fn debugfs_mounted(proc_mounts: &str) -> bool {
    proc_mounts.lines().any(|line| {
        let mut fields = line.split_whitespace();
        let _source = fields.next();
        let target = fields.next();
        let fstype = fields.next();
        target == Some("/sys/kernel/debug") && fstype == Some("debugfs")
    })
}

/// Result of trying to open `/sys/kernel/debug/sync/sw_sync`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState {
    Missing,
    Opened,
    OpenError(io::ErrorKind),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    SwSync,
    Vgem,
    None { reason: String },
}

fn none(reason: impl Into<String>) -> Choice {
    Choice::None {
        reason: reason.into(),
    }
}

/// Picks the `sw_sync` source (for [`Requested::Vgem`] see
/// [`choose_vgem`]). No mount or configuration change is ever implied: an
/// unavailable sw_sync gives `None` with the reason, also when explicitly
/// requested.
pub fn choose(requested: Requested, debugfs_mounted: bool, node: NodeState) -> Choice {
    if requested == Requested::None {
        return none("not-requested");
    }
    if requested == Requested::Vgem {
        return none("vgem-not-tried");
    }
    if !debugfs_mounted {
        return none("debugfs-not-mounted");
    }
    match node {
        NodeState::Opened => Choice::SwSync,
        NodeState::Missing | NodeState::OpenError(io::ErrorKind::NotFound) => none("node-missing"),
        NodeState::OpenError(io::ErrorKind::PermissionDenied) => none("permission-denied"),
        NodeState::OpenError(kind) => none(format!(
            "open-failed-{}",
            format!("{kind:?}").to_lowercase()
        )),
    }
}

/// What looking for and opening the `vgem` card gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VgemState {
    /// `find_card_node` found no `vgem` card: the module is not loaded.
    NotLoaded,
    /// `find_card_node` failed (sysfs could not be read).
    LookupError(io::ErrorKind),
    /// `Vgem::open` failed on the card found.
    OpenError(io::ErrorKind),
    /// The card opened and its driver is `vgem`.
    Opened,
}

/// Picks the `vgem` source. Every state but [`VgemState::Opened`] is no
/// source, with the reason; nothing is loaded to make one.
pub fn choose_vgem(state: VgemState) -> Choice {
    let kind = |kind: io::ErrorKind| format!("{kind:?}").to_lowercase();
    match state {
        VgemState::Opened => Choice::Vgem,
        VgemState::NotLoaded => none("vgem-not-loaded"),
        VgemState::LookupError(k) => none(format!("vgem-lookup-failed-{}", kind(k))),
        VgemState::OpenError(io::ErrorKind::PermissionDenied) => none("vgem-permission-denied"),
        VgemState::OpenError(k) => none(format!("vgem-open-failed-{}", kind(k))),
    }
}

pub fn source_line(choice: &Choice) -> String {
    match choice {
        Choice::SwSync => "FENCE-SOURCE sw_sync reason=opened".to_string(),
        Choice::Vgem => "FENCE-SOURCE vgem reason=opened".to_string(),
        Choice::None { reason } => format!("FENCE-SOURCE none reason={reason}"),
    }
}

pub fn writeback_line(present: bool) -> String {
    let word = if present { "present" } else { "absent" };
    format!("FENCE-WRITEBACK {word} (not used)")
}

/// A fence source the harness controls. Exists so that every fence can be
/// signalled before exit.
pub trait FenceSource {
    /// Creates a fence that signals when the timeline reaches `point`.
    fn create(&mut self, point: u32) -> io::Result<OwnedFd>;
    /// Advances the timeline to `point`.
    fn signal_to(&mut self, point: u32) -> io::Result<()>;
    /// Signals every fence created so far.
    fn signal_all(&mut self) -> io::Result<()>;
    /// The longest a fence of this source can be held unsignalled, in
    /// milliseconds from its creation; `None` when the source sets no limit.
    fn hold_limit_ms(&self) -> Option<u64> {
        None
    }
}

/// How long before [`composition_fd::vgem::VGEM_FENCE_TIMEOUT`] a hold must
/// end: a fence is attached before frame B is planned and committed, so the
/// hold starts a little after the attach.
pub const VGEM_HOLD_MARGIN_MS: u64 = 1000;

/// The longest hold a `vgem` fence allows: 10 s from the attach, less
/// [`VGEM_HOLD_MARGIN_MS`].
pub const VGEM_HOLD_LIMIT_MS: u64 =
    composition_fd::vgem::VGEM_FENCE_TIMEOUT.as_millis() as u64 - VGEM_HOLD_MARGIN_MS;

/// Why a hold of `hold_ms` cannot be made with a source whose limit is
/// `limit_ms`, if it cannot: a limit of the source, never a pass.
pub fn hold_over_limit(source: &str, hold_ms: u64, limit_ms: Option<u64>) -> Option<String> {
    let limit = limit_ms?;
    (hold_ms > limit).then(|| {
        format!(
            "fence source {source} cannot hold {hold_ms} ms (the kernel signals its fences \
             itself after {} ms; holds up to {limit} ms)",
            limit + VGEM_HOLD_MARGIN_MS
        )
    })
}

/// One `vgem` fence as [`VgemSource`] uses it.
pub trait VgemFence {
    /// A new `sync_file` that waits for the fence.
    fn sync_file(&self) -> io::Result<OwnedFd>;
    /// Signals the fence.
    fn signal(&self) -> io::Result<()>;
}

/// What makes [`VgemFence`]s: one fence per new buffer, all on one open
/// DRM file (attach and signal go through the same file).
pub trait VgemDevice {
    type Fence: VgemFence;
    /// A new buffer with one pending write fence.
    fn fenced_buffer(&self) -> io::Result<Self::Fence>;
}

impl VgemFence for composition_fd::vgem::FencedBuffer {
    fn sync_file(&self) -> io::Result<OwnedFd> {
        composition_fd::vgem::FencedBuffer::sync_file(self)
    }
    fn signal(&self) -> io::Result<()> {
        composition_fd::vgem::FencedBuffer::signal(self)
    }
}

impl VgemDevice for composition_fd::vgem::Vgem {
    type Fence = composition_fd::vgem::FencedBuffer;
    fn fenced_buffer(&self) -> io::Result<Self::Fence> {
        self.create_fenced_buffer()
    }
}

/// The errno of `DRM_IOCTL_VGEM_FENCE_SIGNAL` on a fence the kernel's timer
/// had already signalled.
fn etimedout() -> i32 {
    rustix::io::Errno::TIMEDOUT.raw_os_error()
}

/// `vgem` fences as a [`FenceSource`]. Each point gets a fence on a new
/// buffer (a second attach on a buffer with an unsignalled fence is
/// `EBUSY`); `signal_to(p)` signals every pending fence of a point up to
/// `p`, in order, as a timeline would. The device (and with it the open
/// file every fence was attached on) lives as long as the source.
pub struct VgemSource<D: VgemDevice> {
    device: D,
    pending: Vec<(u32, D::Fence)>,
}

impl<D: VgemDevice> VgemSource<D> {
    pub fn new(device: D) -> Self {
        Self {
            device,
            pending: Vec::new(),
        }
    }

    /// Points whose fences are not signalled yet.
    #[cfg(test)]
    pub fn pending_points(&self) -> Vec<u32> {
        self.pending.iter().map(|(p, _)| *p).collect()
    }

    /// Signals the pending fences up to `point`. `ETIMEDOUT` (the kernel
    /// signalled the fence first) is an error unless `cleanup`: the hold
    /// was cut short by the source's limit.
    fn signal_up_to(&mut self, point: u32, cleanup: bool) -> io::Result<()> {
        let mut first_error = None;
        let mut kept = Vec::new();
        for (p, fence) in std::mem::take(&mut self.pending) {
            if p > point {
                kept.push((p, fence));
                continue;
            }
            match fence.signal() {
                Ok(()) => {}
                Err(e) if e.raw_os_error() == Some(etimedout()) => {
                    if !cleanup && first_error.is_none() {
                        first_error = Some(io::Error::new(
                            io::ErrorKind::TimedOut,
                            format!(
                                "vgem fence of point {p} had already signalled itself: the \
                                 kernel signals a vgem fence {} ms after the attach, a limit of \
                                 the source",
                                composition_fd::vgem::VGEM_FENCE_TIMEOUT.as_millis()
                            ),
                        ));
                    }
                }
                Err(e) => {
                    if first_error.is_none() {
                        first_error = Some(e);
                    }
                }
            }
            // Signalled, timed out or refused: the id is not signalled again.
        }
        self.pending = kept;
        first_error.map_or(Ok(()), Err)
    }
}

impl<D: VgemDevice> FenceSource for VgemSource<D> {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        let fence = self.device.fenced_buffer()?;
        match fence.sync_file() {
            Ok(fd) => {
                self.pending.push((point, fence));
                Ok(fd)
            }
            Err(e) => {
                // Not handed out: do not leave it pending until the timeout.
                let _ = fence.signal();
                Err(e)
            }
        }
    }

    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        self.signal_up_to(point, false)
    }

    fn signal_all(&mut self) -> io::Result<()> {
        self.signal_up_to(u32::MAX, true)
    }

    fn hold_limit_ms(&self) -> Option<u64> {
        Some(VGEM_HOLD_LIMIT_MS)
    }
}

/// Looks for the `vgem` card with `find` and opens it with `open`; never
/// loads anything. Returns the choice and, if it opened, the device.
pub fn open_vgem<S>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&std::path::Path) -> io::Result<S>,
) -> (Choice, Option<S>) {
    let state = match find() {
        Ok(None) => VgemState::NotLoaded,
        Err(e) => VgemState::LookupError(e.kind()),
        Ok(Some(path)) => match open(&path) {
            Ok(device) => return (choose_vgem(VgemState::Opened), Some(device)),
            Err(e) => VgemState::OpenError(e.kind()),
        },
    };
    (choose_vgem(state), None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    /// What the fake device saw: fences made and signalled, by id.
    #[derive(Default)]
    struct Seen {
        made: u32,
        signalled: Vec<u32>,
        /// Ids whose signal fails with this errno.
        fail: Vec<(u32, i32)>,
        /// Fail the `sync_file` export.
        export_fails: bool,
    }

    struct FakeFence {
        id: u32,
        seen: Rc<RefCell<Seen>>,
    }

    impl VgemFence for FakeFence {
        fn sync_file(&self) -> io::Result<OwnedFd> {
            if self.seen.borrow().export_fails {
                return Err(io::Error::from_raw_os_error(
                    rustix::io::Errno::NOTTY.raw_os_error(),
                ));
            }
            Ok(OwnedFd::from(std::fs::File::open("/dev/null")?))
        }
        fn signal(&self) -> io::Result<()> {
            let mut seen = self.seen.borrow_mut();
            seen.signalled.push(self.id);
            match seen.fail.iter().find(|(id, _)| *id == self.id) {
                Some((_, errno)) => Err(io::Error::from_raw_os_error(*errno)),
                None => Ok(()),
            }
        }
    }

    struct FakeDevice(Rc<RefCell<Seen>>);

    impl VgemDevice for FakeDevice {
        type Fence = FakeFence;
        fn fenced_buffer(&self) -> io::Result<FakeFence> {
            let mut seen = self.0.borrow_mut();
            seen.made += 1;
            Ok(FakeFence {
                id: seen.made,
                seen: Rc::clone(&self.0),
            })
        }
    }

    fn source() -> (VgemSource<FakeDevice>, Rc<RefCell<Seen>>) {
        let seen = Rc::new(RefCell::new(Seen::default()));
        (VgemSource::new(FakeDevice(Rc::clone(&seen))), seen)
    }

    #[test]
    fn vgem_parses_by_name_only() {
        assert_eq!(Requested::parse("vgem"), Ok(Requested::Vgem));
        for bad in ["VGEM", "vgem0", "v3d"] {
            let e = Requested::parse(bad).unwrap_err();
            assert!(e.contains("auto, sw_sync, vgem or none"), "{e}");
        }
        // The sw_sync rule never picks vgem.
        assert!(matches!(
            choose(Requested::Vgem, true, NodeState::Opened),
            Choice::None { .. }
        ));
    }

    #[test]
    fn vgem_choice_and_source_line() {
        assert_eq!(choose_vgem(VgemState::Opened), Choice::Vgem);
        assert_eq!(
            source_line(&Choice::Vgem),
            "FENCE-SOURCE vgem reason=opened"
        );
        for (state, reason) in [
            (VgemState::NotLoaded, "vgem-not-loaded"),
            (
                VgemState::LookupError(io::ErrorKind::NotFound),
                "vgem-lookup-failed-notfound",
            ),
            (
                VgemState::OpenError(io::ErrorKind::PermissionDenied),
                "vgem-permission-denied",
            ),
            (
                VgemState::OpenError(io::ErrorKind::InvalidInput),
                "vgem-open-failed-invalidinput",
            ),
        ] {
            assert_eq!(
                source_line(&choose_vgem(state)),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
    }

    #[test]
    fn no_vgem_card_is_no_source_and_nothing_is_opened() {
        let mut opened = 0;
        let (choice, device) = open_vgem(
            || Ok(None),
            |_: &Path| {
                opened += 1;
                Ok(())
            },
        );
        assert_eq!(
            choice,
            Choice::None {
                reason: "vgem-not-loaded".into()
            }
        );
        assert!(device.is_none());
        assert_eq!(opened, 0);
        let (choice, device) = open_vgem(
            || Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            |_: &Path| Ok(()),
        );
        assert!(matches!(choice, Choice::None { .. }) && device.is_none());
    }

    #[test]
    fn a_failed_vgem_open_is_no_source() {
        let (choice, device) = open_vgem::<()>(
            || Ok(Some(PathBuf::from("/dev/dri/card9"))),
            |p| {
                assert_eq!(p, Path::new("/dev/dri/card9"));
                Err(io::Error::from(io::ErrorKind::NotFound))
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=vgem-open-failed-notfound"
        );
        assert!(device.is_none());
        let (choice, device) = open_vgem(|| Ok(Some(PathBuf::from("/dev/dri/card1"))), |_| Ok(7));
        assert_eq!((choice, device), (Choice::Vgem, Some(7)));
    }

    #[test]
    fn one_buffer_per_fence_and_signals_in_timeline_order() {
        let (mut s, seen) = source();
        for point in 1..=3 {
            s.create(point).unwrap();
        }
        assert_eq!(seen.borrow().made, 3, "a new buffer for every fence");
        s.signal_to(2).unwrap();
        assert_eq!(seen.borrow().signalled, [1, 2]);
        assert_eq!(s.pending_points(), [3]);
        // Already signalled points are not signalled again.
        s.signal_to(2).unwrap();
        assert_eq!(seen.borrow().signalled, [1, 2]);
        s.signal_all().unwrap();
        s.signal_all().unwrap();
        assert_eq!(seen.borrow().signalled, [1, 2, 3]);
        assert!(s.pending_points().is_empty());
    }

    #[test]
    fn a_self_signalled_fence_is_reported_as_the_source_limit() {
        let (mut s, seen) = source();
        s.create(1).unwrap();
        s.create(2).unwrap();
        seen.borrow_mut()
            .fail
            .push((1, rustix::io::Errno::TIMEDOUT.raw_os_error()));
        let e = s.signal_to(1).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
        assert!(e.to_string().contains("limit of the source"), "{e}");
        assert_eq!(s.pending_points(), [2], "not signalled again");
        // At cleanup a fence the kernel signalled itself is fine.
        seen.borrow_mut()
            .fail
            .push((2, rustix::io::Errno::TIMEDOUT.raw_os_error()));
        s.signal_all().unwrap();
        assert!(s.pending_points().is_empty());
    }

    #[test]
    fn other_signal_errors_come_back_and_the_rest_is_still_signalled() {
        let (mut s, seen) = source();
        s.create(1).unwrap();
        s.create(2).unwrap();
        seen.borrow_mut()
            .fail
            .push((1, rustix::io::Errno::NOENT.raw_os_error()));
        let e = s.signal_all().unwrap_err();
        assert_eq!(
            e.raw_os_error(),
            Some(rustix::io::Errno::NOENT.raw_os_error())
        );
        assert_eq!(seen.borrow().signalled, [1, 2]);
    }

    #[test]
    fn a_failed_export_signals_the_fence_and_keeps_nothing() {
        let (mut s, seen) = source();
        seen.borrow_mut().export_fails = true;
        assert!(s.create(1).is_err());
        assert_eq!(seen.borrow().signalled, [1]);
        assert!(s.pending_points().is_empty());
    }

    #[test]
    fn the_hold_is_capped_under_the_kernel_timeout() {
        let (s, _) = source();
        assert_eq!(s.hold_limit_ms(), Some(VGEM_HOLD_LIMIT_MS));
        assert_eq!(VGEM_HOLD_LIMIT_MS, 9000);
        assert!(VGEM_HOLD_LIMIT_MS < composition_fd::vgem::VGEM_FENCE_TIMEOUT.as_millis() as u64);
        assert_eq!(hold_over_limit("vgem", 5000, s.hold_limit_ms()), None);
        assert_eq!(hold_over_limit("vgem", 9000, s.hold_limit_ms()), None);
        let why = hold_over_limit("vgem", 9001, s.hold_limit_ms()).unwrap();
        assert_eq!(
            why,
            "fence source vgem cannot hold 9001 ms (the kernel signals its fences itself \
             after 10000 ms; holds up to 9000 ms)"
        );
        assert_eq!(hold_over_limit("sw_sync", 60_000, None), None);
    }
}
