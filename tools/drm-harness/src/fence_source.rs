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
//!
//! A third source, asked for by name with `--fence-source panthor`, is the
//! Mali GPU under `panthor` ([`PanthorSource`],
//! `docs/fences/panthor-producer-nanopc-t6-2026-12-15.md` §5): each fence is
//! the out-fence of a GPU job that waits for a 64-bit value in a buffer the
//! harness owns, and is released by setting that value. Its fences end with
//! an error by themselves when panthor's job timeout runs out, so its hold is
//! capped too ([`PANTHOR_HOLD_LIMIT_MS`]), and it is the one source that can
//! end a fence with an error on purpose ([`FenceSource::fail`]). This module
//! holds only the safe half, against the [`PanthorDevice`] trait; the raw
//! uAPI is in `composition_fd`.

use std::io;
use std::os::fd::OwnedFd;

/// What `--fence-source` asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requested {
    Auto,
    SwSync,
    Vgem,
    Panthor,
    None,
}

impl Requested {
    /// Parses the `--fence-source` value; anything else is a usage error.
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "auto" => Ok(Self::Auto),
            "sw_sync" => Ok(Self::SwSync),
            "vgem" => Ok(Self::Vgem),
            "panthor" => Ok(Self::Panthor),
            "none" => Ok(Self::None),
            other => Err(format!(
                "--fence-source: expected auto, sw_sync, vgem, panthor or none, got '{other}'"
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
    Panthor,
    None { reason: String },
}

fn none(reason: impl Into<String>) -> Choice {
    Choice::None {
        reason: reason.into(),
    }
}

/// Picks the `sw_sync` source (for [`Requested::Vgem`] see
/// [`choose_vgem`], for [`Requested::Panthor`] [`choose_panthor`]). No mount or configuration change is ever implied: an
/// unavailable sw_sync gives `None` with the reason, also when explicitly
/// requested.
pub fn choose(requested: Requested, debugfs_mounted: bool, node: NodeState) -> Choice {
    if requested == Requested::None {
        return none("not-requested");
    }
    if requested == Requested::Vgem {
        return none("vgem-not-tried");
    }
    if requested == Requested::Panthor {
        return none("panthor-not-tried");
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

/// The setup step of a panthor device that failed
/// (`panthor-setup-failed-<step>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanthorStep {
    /// `DEV_QUERY` of the GPU info.
    DevQuery,
    /// `VM_CREATE`.
    VmCreate,
    /// `BO_CREATE` of the buffer with the wait value and command streams.
    BoCreate,
    /// The synchronous `VM_BIND` of that buffer.
    VmBind,
    /// `BO_MMAP_OFFSET` and `mmap` of that buffer.
    Mmap,
    /// `GROUP_CREATE` of the two-queue group.
    GroupCreate,
}

impl PanthorStep {
    /// The step as it appears in the reason.
    pub fn name(self) -> &'static str {
        match self {
            Self::DevQuery => "dev-query",
            Self::VmCreate => "vm-create",
            Self::BoCreate => "bo-create",
            Self::VmBind => "vm-bind",
            Self::Mmap => "mmap",
            Self::GroupCreate => "group-create",
        }
    }
}

/// What looking for, opening and setting up the panthor render node gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanthorState {
    /// No render node whose driver is `panthor`.
    NotPresent,
    /// Looking for the node failed (sysfs could not be read).
    LookupError(io::ErrorKind),
    /// Opening the node failed; `PermissionDenied` has its own reason.
    OpenError(io::ErrorKind),
    /// `DRM_CAP_SYNCOBJ` is 0.
    NoSyncobj,
    /// A setup step failed (for example the GPU firmware is not loaded).
    SetupFailed(PanthorStep),
    /// `GROUP_GET_STATE` reports the group timed out or fatal and a new
    /// group cannot be made.
    GroupUnusable,
    /// The node opened and the device is set up.
    Opened,
}

impl PanthorState {
    /// The state of an open that failed with `error`.
    pub fn from_open_error(error: &io::Error) -> Self {
        Self::OpenError(error.kind())
    }
}

/// Picks the `panthor` source. Every state but [`PanthorState::Opened`] is
/// no source, with the reason; nothing is loaded or configured to make one.
pub fn choose_panthor(state: PanthorState) -> Choice {
    let kind = |kind: io::ErrorKind| format!("{kind:?}").to_lowercase();
    match state {
        PanthorState::Opened => Choice::Panthor,
        PanthorState::NotPresent => none("panthor-not-present"),
        PanthorState::LookupError(k) => none(format!("panthor-lookup-failed-{}", kind(k))),
        PanthorState::OpenError(io::ErrorKind::PermissionDenied) => {
            none("panthor-permission-denied")
        }
        PanthorState::OpenError(k) => none(format!("panthor-open-failed-{}", kind(k))),
        PanthorState::NoSyncobj => none("panthor-no-syncobj"),
        PanthorState::SetupFailed(step) => none(format!("panthor-setup-failed-{}", step.name())),
        PanthorState::GroupUnusable => none("panthor-group-unusable"),
    }
}

pub fn source_line(choice: &Choice) -> String {
    match choice {
        Choice::SwSync => "FENCE-SOURCE sw_sync reason=opened".to_string(),
        Choice::Vgem => "FENCE-SOURCE vgem reason=opened".to_string(),
        Choice::Panthor => "FENCE-SOURCE panthor reason=opened".to_string(),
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
    /// Ends the unsignalled fence of `point` with an error. `Ok(None)` when
    /// this source cannot signal an error (the default: `sw_sync` and
    /// `vgem`); then nothing was done and the fence is still pending.
    /// `Ok(Some(errno))` when the fence has ended with that error; `errno`
    /// is positive (`ECANCELED` is 125), the negated `sync_file` status.
    fn fail(&mut self, point: u32) -> io::Result<Option<i32>> {
        let _ = point;
        Ok(None)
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

/// panthor's `JOB_TIMEOUT_MS`: a job still waiting this long after it
/// started is ended by the kernel with `-ETIMEDOUT` (read from source,
/// v6.18.55, `panthor_sched.c`; the docs page §2.6).
pub const PANTHOR_JOB_TIMEOUT_MS: u64 = 5000;

/// How long before [`PANTHOR_JOB_TIMEOUT_MS`] a hold must end: the job is
/// submitted before frame B is planned and committed, and the timeout runs
/// from when the job starts on the GPU, which the harness does not see.
pub const PANTHOR_HOLD_MARGIN_MS: u64 = 1000;

/// The longest hold a panthor fence allows: 5000 ms less
/// [`PANTHOR_HOLD_MARGIN_MS`].
pub const PANTHOR_HOLD_LIMIT_MS: u64 = PANTHOR_JOB_TIMEOUT_MS - PANTHOR_HOLD_MARGIN_MS;

/// How a source with a hold limit ends a fence by itself: the margin
/// between its limit and that end, and the wording of the reason.
fn hold_end(source: &str) -> (u64, &'static str) {
    match source {
        "panthor" => (
            PANTHOR_HOLD_MARGIN_MS,
            "the kernel ends a waiting GPU job with an error (ETIMEDOUT), not a signal, after",
        ),
        // vgem; the wording is that of the existing vgem pages.
        _ => (
            VGEM_HOLD_MARGIN_MS,
            "the kernel signals its fences itself after",
        ),
    }
}

/// Why a hold of `hold_ms` cannot be made with a source whose limit is
/// `limit_ms`, if it cannot: a limit of the source, never a pass. The
/// margin and the wording are the source's ([`hold_end`]).
pub fn hold_over_limit(source: &str, hold_ms: u64, limit_ms: Option<u64>) -> Option<String> {
    let limit = limit_ms?;
    let (margin, how) = hold_end(source);
    (hold_ms > limit).then(|| {
        format!(
            "fence source {source} cannot hold {hold_ms} ms ({how} {} ms; holds up to {limit} ms)",
            limit + margin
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

/// Looks for the panthor render node with `find` and opens and sets it up
/// with `open`; never loads or configures anything. `open` gives the state
/// it stopped at when it fails ([`PanthorState::OpenError`] for the open
/// itself, see [`PanthorState::from_open_error`], or
/// [`PanthorState::NoSyncobj`], [`PanthorState::SetupFailed`] or
/// [`PanthorState::GroupUnusable`]). Returns the choice and, if it opened,
/// the device.
pub fn open_panthor<S>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&std::path::Path) -> Result<S, PanthorState>,
) -> (Choice, Option<S>) {
    let state = match find() {
        Ok(None) => PanthorState::NotPresent,
        Err(e) => PanthorState::LookupError(e.kind()),
        Ok(Some(path)) => match open(&path) {
            Ok(device) => return (choose_panthor(PanthorState::Opened), Some(device)),
            // An opener that says "opened" without a device is no source.
            Err(PanthorState::Opened) => PanthorState::GroupUnusable,
            Err(state) => state,
        },
    };
    (choose_panthor(state), None)
}

/// The state a failed step of [`composition_fd::panthor::Producer::open`]
/// stops at, which [`choose_panthor`] turns into the reason:
///
/// - `open`, and `version` (the node answers no `DRM_IOCTL_VERSION`, so it
///   did not open as a DRM device): [`PanthorState::from_open_error`],
///   `panthor-permission-denied` or `panthor-open-failed-<kind>`;
/// - `driver` (the node's DRM driver name is not `panthor`, although sysfs
///   said so): [`PanthorState::NotPresent`], there is no panthor node;
/// - `syncobj-cap` (`DRM_CAP_SYNCOBJ` is 0 or cannot be read):
///   [`PanthorState::NoSyncobj`];
/// - every later step: [`PanthorState::SetupFailed`] with that step.
pub fn panthor_state_of(
    step: composition_fd::panthor::SetupStep,
    error: &io::Error,
) -> PanthorState {
    use composition_fd::panthor::SetupStep as S;
    match step {
        S::Open | S::Version => PanthorState::from_open_error(error),
        S::Driver => PanthorState::NotPresent,
        S::SyncobjCap => PanthorState::NoSyncobj,
        S::DevQuery => PanthorState::SetupFailed(PanthorStep::DevQuery),
        S::VmCreate => PanthorState::SetupFailed(PanthorStep::VmCreate),
        S::BoCreate => PanthorState::SetupFailed(PanthorStep::BoCreate),
        S::VmBind => PanthorState::SetupFailed(PanthorStep::VmBind),
        S::Mmap => PanthorState::SetupFailed(PanthorStep::Mmap),
        S::GroupCreate => PanthorState::SetupFailed(PanthorStep::GroupCreate),
    }
}

/// Checks that a freshly set up device's group can take jobs: `usable`
/// reads `GROUP_GET_STATE` (`Ok(false)` when it reports timed out or a
/// fatal fault). If the group is not usable (or its state cannot be read),
/// one new group is made with `recreate` and checked again; when that also
/// fails, [`PanthorState::GroupUnusable`].
pub fn ensure_group_usable<T>(
    device: &mut T,
    usable: impl Fn(&T) -> io::Result<bool>,
    recreate: impl FnOnce(&mut T) -> io::Result<()>,
) -> Result<(), PanthorState> {
    if matches!(usable(device), Ok(true)) {
        return Ok(());
    }
    recreate(device).map_err(|_| PanthorState::GroupUnusable)?;
    match usable(device) {
        Ok(true) => Ok(()),
        _ => Err(PanthorState::GroupUnusable),
    }
}

/// Opens the panthor render node `path` and sets it up
/// ([`composition_fd::panthor::Producer::open`]: read-write, driver
/// `panthor`, `DRM_CAP_SYNCOBJ` 1, VM, buffer, mapping, group), then checks
/// the group ([`ensure_group_usable`]). The opener [`open_panthor`] takes
/// on the board. Dropping the device destroys the group and the VM and
/// closes the file.
pub fn open_panthor_device(
    path: &std::path::Path,
) -> Result<composition_fd::panthor::Producer, PanthorState> {
    open_panthor_device_with(path, composition_fd::panthor::ProducerOptions::default())
}

/// [`open_panthor_device`] with [`composition_fd::panthor::ProducerOptions`].
pub fn open_panthor_device_with(
    path: &std::path::Path,
    options: composition_fd::panthor::ProducerOptions,
) -> Result<composition_fd::panthor::Producer, PanthorState> {
    use composition_fd::panthor::Producer;
    let mut device =
        Producer::open_with(path, options).map_err(|e| panthor_state_of(e.step, &e.error))?;
    ensure_group_usable(
        &mut device,
        |d| d.group_state().map(|s| s.usable()),
        |d| d.recreate().map_err(io::Error::from),
    )?;
    Ok(device)
}

/// The real device: wait jobs on queue 0, releases as `SYNC_SET64` jobs on
/// queue 1 (so the kernel sees the sync update that re-checks the waits),
/// `GROUP_DESTROY` as the cancel. The CPU-write release is the probe's.
impl PanthorDevice for composition_fd::panthor::Producer {
    fn wait_job(&mut self, value: u64) -> io::Result<OwnedFd> {
        composition_fd::panthor::Producer::wait_job(self, value)
    }
    fn release(&mut self, value: u64) -> io::Result<()> {
        self.release_gpu(value)
    }
    fn cancel(&mut self) -> io::Result<()> {
        composition_fd::panthor::Producer::cancel(self)
    }
    fn recreate(&mut self) -> io::Result<()> {
        composition_fd::panthor::Producer::recreate(self).map_err(io::Error::from)
    }
}

/// How long [`PanthorSource::fail`] waits for a cancelled fence to end: the
/// group is torn down by the kernel's scheduler after `GROUP_DESTROY`
/// returns, so the error reaches the fence a little later.
pub const PANTHOR_CANCEL_WAIT: std::time::Duration = std::time::Duration::from_millis(1000);

/// A panthor device set up for wait jobs: one VM, one buffer with the 64-bit
/// wait value and the command streams, mapped for the CPU, and one group
/// with queue 0 for wait jobs and queue 1 for release jobs
/// (`docs/fences/panthor-producer-nanopc-t6-2026-12-15.md` §5). The real
/// one is in `composition_fd`; the host tests use a fake.
///
/// Values are 64 bits: [`PanthorSource`] puts a point in the low 32 bits
/// and an epoch, raised after each [`FenceSource::signal_all`], in the high
/// bits, so the wait value only ever grows. They stay below 2^48 (the
/// `MOVE48` immediate) for fewer than 65536 epochs.
pub trait PanthorDevice {
    /// Submits on queue 0 a job that waits until the wait value is at least
    /// `value` (`SYNC_WAIT64`, greater than `value - 1`), with a signal op
    /// on a new syncobj, exports that syncobj as a `sync_file` and destroys
    /// the handle. An error after the submit leaves the job waiting; the
    /// caller then releases it.
    fn wait_job(&mut self, value: u64) -> io::Result<OwnedFd>;
    /// Sets the wait value to `value` (`SYNC_SET64` on queue 1, or a CPU
    /// write), ending every job that waits for at most `value`.
    fn release(&mut self, value: u64) -> io::Result<()>;
    /// Ends every job still waiting with an error (`GROUP_DESTROY`: the
    /// kernel ends their fences with `-ECANCELED`, read from source). The
    /// group takes no jobs after this.
    fn cancel(&mut self) -> io::Result<()>;
    /// A new group on the same VM and buffer, after [`Self::cancel`].
    fn recreate(&mut self) -> io::Result<()>;
    /// The `sync_file` status of `fence` once it has ended, waiting up to
    /// `wait` for it: 1 signalled, negative an error, 0 still pending after
    /// `wait`. The default polls the fd and reads the status with
    /// `composition_fd::sync_file::file_info`.
    fn fence_status(
        &self,
        fence: std::os::fd::BorrowedFd<'_>,
        wait: std::time::Duration,
    ) -> io::Result<i32> {
        use rustix::event::{poll, PollFd, PollFlags, Timespec};
        let timeout = Timespec {
            tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
            tv_nsec: i64::from(wait.subsec_nanos()),
        };
        let mut fds = [PollFd::new(&fence, PollFlags::IN)];
        poll(&mut fds, Some(&timeout)).map_err(io::Error::from)?;
        Ok(composition_fd::sync_file::file_info(fence)?.status)
    }
}

/// panthor wait jobs as a [`FenceSource`]. The wait value is the timeline:
/// `create(p)` hands out the fence of a job that waits for the value to
/// reach `p`, and `signal_to(p)` sets the value to `p`, which ends every
/// such job up to `p` (jobs of one queue run in order, so points must be
/// created in increasing order, as the scenarios do). `signal_all` sets the
/// low 32 bits to `u32::MAX`; the next `create` then starts a new epoch in
/// the high bits, so the guard can hand out fences after a cleanup.
///
/// The source keeps a duplicate of each pending fence's fd, so that
/// [`FenceSource::fail`] can read the error the fence ended with (through
/// [`PanthorDevice::fence_status`]) and return it as a positive errno.
pub struct PanthorSource<D: PanthorDevice> {
    device: D,
    /// Pending fences: the 64-bit value that ends each, its point and a
    /// duplicate of the fd handed out.
    pending: Vec<(u64, u32, OwnedFd)>,
    /// The wait value as last set.
    value: u64,
    /// The high bits of the values of new points.
    epoch: u64,
}

impl<D: PanthorDevice> PanthorSource<D> {
    pub fn new(device: D) -> Self {
        Self {
            device,
            pending: Vec::new(),
            value: 0,
            epoch: 0,
        }
    }

    /// The 64-bit value of `point` in the current epoch.
    fn value_of(&self, point: u32) -> u64 {
        (self.epoch << 32) | u64::from(point)
    }

    /// Points whose fences are not released or cancelled yet.
    #[cfg(test)]
    pub fn pending_points(&self) -> Vec<u32> {
        self.pending.iter().map(|(_, p, _)| *p).collect()
    }

    /// Sets the wait value to `value` if that raises it, and forgets the
    /// fences it ends.
    fn release_to(&mut self, value: u64) -> io::Result<()> {
        if value <= self.value {
            return Ok(());
        }
        self.device.release(value)?;
        self.value = value;
        self.pending.retain(|(v, _, _)| *v > value);
        Ok(())
    }
}

impl<D: PanthorDevice> FenceSource for PanthorSource<D> {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        if self.value == self.value_of(u32::MAX) {
            // The epoch was closed by `signal_all`: start the next one.
            self.epoch += 1;
        }
        let value = self.value_of(point);
        let newest = self.pending.last().map_or(self.value, |(v, _, _)| *v);
        if value <= newest {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "panthor: point {point} is not after the last point created or released \
                     (wait jobs of one queue run in order)"
                ),
            ));
        }
        let fd = self
            .device
            .wait_job(value)
            .and_then(|fd| fd.try_clone().map(|dup| (fd, dup)));
        match fd {
            Ok((fd, dup)) => {
                self.pending.push((value, point, dup));
                Ok(fd)
            }
            Err(e) => {
                // Not handed out: release the job (it may have been
                // submitted) rather than leave it to the job timeout, which
                // would make the group unusable. This also releases earlier
                // pending points: the value is one timeline.
                let _ = self.release_to(value);
                Err(e)
            }
        }
    }

    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        self.release_to(self.value_of(point))
    }

    fn signal_all(&mut self) -> io::Result<()> {
        let all = self.value_of(u32::MAX);
        let result = self.release_to(all);
        if result.is_ok() {
            self.pending.clear();
        }
        result
    }

    fn hold_limit_ms(&self) -> Option<u64> {
        Some(PANTHOR_HOLD_LIMIT_MS)
    }

    /// Cancels the group while the fence of `point` waits, reads the error
    /// that fence ended with, and makes a new group so that later points
    /// work. Every other pending fence ends with the same error (the whole
    /// group is destroyed) and is forgotten. An error if `point` is not
    /// pending, if the fence did not end within [`PANTHOR_CANCEL_WAIT`], or
    /// if it ended without an error.
    fn fail(&mut self, point: u32) -> io::Result<Option<i32>> {
        let Some(index) = self.pending.iter().position(|(_, p, _)| *p == point) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("panthor: point {point} has no waiting fence"),
            ));
        };
        self.device.cancel()?;
        let (_, _, fence) = self.pending.swap_remove(index);
        let others = std::mem::take(&mut self.pending);
        let status = self
            .device
            .fence_status(std::os::fd::AsFd::as_fd(&fence), PANTHOR_CANCEL_WAIT);
        drop(others);
        let recreated = self.device.recreate();
        let status = status?;
        recreated.map_err(|e| {
            io::Error::new(
                e.kind(),
                format!("panthor: a new group after the cancel failed: {e}"),
            )
        })?;
        match status {
            s if s < 0 => Ok(Some(-s)),
            0 => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "panthor: the fence of point {point} had not ended {} ms after the cancel",
                    PANTHOR_CANCEL_WAIT.as_millis()
                ),
            )),
            _ => Err(io::Error::other(format!(
                "panthor: the fence of point {point} signalled without an error after the cancel"
            ))),
        }
    }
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
            assert!(e.contains("auto, sw_sync, vgem, panthor or none"), "{e}");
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

    // --- panthor (docs/fences/panthor-producer-nanopc-t6-2026-12-15.md §5) ---

    /// A call the fake panthor device saw.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Call {
        WaitJob(u64),
        Release(u64),
        Cancel,
        Recreate,
        Status,
    }

    #[derive(Default)]
    struct PanthorSeen {
        calls: Vec<Call>,
        /// The export of a wait job fails (after the submit).
        export_fails: bool,
        /// The status the cancelled fence reads with.
        cancel_status: i32,
    }

    struct FakePanthor(Rc<RefCell<PanthorSeen>>);

    impl PanthorDevice for FakePanthor {
        fn wait_job(&mut self, value: u64) -> io::Result<OwnedFd> {
            let mut seen = self.0.borrow_mut();
            seen.calls.push(Call::WaitJob(value));
            if seen.export_fails {
                return Err(io::Error::from_raw_os_error(
                    rustix::io::Errno::INVAL.raw_os_error(),
                ));
            }
            Ok(OwnedFd::from(std::fs::File::open("/dev/null")?))
        }
        fn release(&mut self, value: u64) -> io::Result<()> {
            self.0.borrow_mut().calls.push(Call::Release(value));
            Ok(())
        }
        fn cancel(&mut self) -> io::Result<()> {
            self.0.borrow_mut().calls.push(Call::Cancel);
            Ok(())
        }
        fn recreate(&mut self) -> io::Result<()> {
            self.0.borrow_mut().calls.push(Call::Recreate);
            Ok(())
        }
        fn fence_status(
            &self,
            _fence: std::os::fd::BorrowedFd<'_>,
            wait: std::time::Duration,
        ) -> io::Result<i32> {
            assert_eq!(wait, PANTHOR_CANCEL_WAIT);
            let mut seen = self.0.borrow_mut();
            seen.calls.push(Call::Status);
            Ok(seen.cancel_status)
        }
    }

    fn panthor() -> (PanthorSource<FakePanthor>, Rc<RefCell<PanthorSeen>>) {
        let seen = Rc::new(RefCell::new(PanthorSeen {
            cancel_status: -rustix::io::Errno::CANCELED.raw_os_error(),
            ..PanthorSeen::default()
        }));
        (PanthorSource::new(FakePanthor(Rc::clone(&seen))), seen)
    }

    fn releases(seen: &Rc<RefCell<PanthorSeen>>) -> Vec<u64> {
        seen.borrow()
            .calls
            .iter()
            .filter_map(|c| match c {
                Call::Release(v) => Some(*v),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn panthor_parses_by_name_only() {
        assert_eq!(Requested::parse("panthor"), Ok(Requested::Panthor));
        for bad in ["PANTHOR", "panthor0", "panfrost", "mali", "gpu"] {
            let e = Requested::parse(bad).unwrap_err();
            assert!(
                e.contains("expected auto, sw_sync, vgem, panthor or none"),
                "{e}"
            );
        }
        // The sw_sync rule (and so `auto`) never picks panthor.
        assert_eq!(
            choose(Requested::Panthor, true, NodeState::Opened),
            Choice::None {
                reason: "panthor-not-tried".into()
            }
        );
        assert_eq!(
            choose(Requested::Auto, true, NodeState::Opened),
            Choice::SwSync
        );
    }

    #[test]
    fn every_panthor_state_has_its_reason_line() {
        assert_eq!(choose_panthor(PanthorState::Opened), Choice::Panthor);
        assert_eq!(
            source_line(&Choice::Panthor),
            "FENCE-SOURCE panthor reason=opened"
        );
        let open_error = PanthorState::from_open_error(&io::Error::from(io::ErrorKind::NotFound));
        assert_eq!(open_error, PanthorState::OpenError(io::ErrorKind::NotFound));
        for (state, reason) in [
            (PanthorState::NotPresent, "panthor-not-present"),
            (
                PanthorState::LookupError(io::ErrorKind::PermissionDenied),
                "panthor-lookup-failed-permissiondenied",
            ),
            (
                PanthorState::OpenError(io::ErrorKind::PermissionDenied),
                "panthor-permission-denied",
            ),
            (open_error, "panthor-open-failed-notfound"),
            (PanthorState::NoSyncobj, "panthor-no-syncobj"),
            (
                PanthorState::SetupFailed(PanthorStep::DevQuery),
                "panthor-setup-failed-dev-query",
            ),
            (
                PanthorState::SetupFailed(PanthorStep::VmCreate),
                "panthor-setup-failed-vm-create",
            ),
            (
                PanthorState::SetupFailed(PanthorStep::BoCreate),
                "panthor-setup-failed-bo-create",
            ),
            (
                PanthorState::SetupFailed(PanthorStep::VmBind),
                "panthor-setup-failed-vm-bind",
            ),
            (
                PanthorState::SetupFailed(PanthorStep::Mmap),
                "panthor-setup-failed-mmap",
            ),
            (
                PanthorState::SetupFailed(PanthorStep::GroupCreate),
                "panthor-setup-failed-group-create",
            ),
            (PanthorState::GroupUnusable, "panthor-group-unusable"),
        ] {
            assert_eq!(
                source_line(&choose_panthor(state)),
                format!("FENCE-SOURCE none reason={reason}"),
                "{state:?}"
            );
        }
    }

    #[test]
    fn no_panthor_node_is_no_source_and_nothing_is_opened() {
        let mut opened = 0;
        let (choice, device) = open_panthor(
            || Ok(None),
            |_: &Path| {
                opened += 1;
                Ok(())
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=panthor-not-present"
        );
        assert!(device.is_none());
        assert_eq!(opened, 0);
        let (choice, device) = open_panthor(
            || Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            |_: &Path| {
                opened += 1;
                Ok(())
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=panthor-lookup-failed-permissiondenied"
        );
        assert!(device.is_none());
        assert_eq!(opened, 0);
    }

    #[test]
    fn a_failed_panthor_open_or_setup_is_no_source() {
        let node = || Ok(Some(PathBuf::from("/dev/dri/renderD128")));
        let (choice, device) = open_panthor::<()>(node, |p| {
            assert_eq!(p, Path::new("/dev/dri/renderD128"));
            Err(PanthorState::SetupFailed(PanthorStep::GroupCreate))
        });
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=panthor-setup-failed-group-create"
        );
        assert!(device.is_none());
        let (choice, device) = open_panthor::<()>(node, |_| {
            Err(PanthorState::from_open_error(&io::Error::from(
                io::ErrorKind::PermissionDenied,
            )))
        });
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=panthor-permission-denied"
        );
        assert!(device.is_none());
        let (choice, device) = open_panthor::<()>(node, |_| Err(PanthorState::Opened));
        assert!(matches!(choice, Choice::None { .. }) && device.is_none());
        let (choice, device) = open_panthor(node, |_| Ok(5));
        assert_eq!((choice, device), (Choice::Panthor, Some(5)));
    }

    #[test]
    fn panthor_points_follow_the_wait_value_timeline() {
        let (mut s, seen) = panthor();
        for point in 1..=3 {
            s.create(point).unwrap();
        }
        assert_eq!(
            seen.borrow().calls,
            [Call::WaitJob(1), Call::WaitJob(2), Call::WaitJob(3)]
        );
        s.signal_to(2).unwrap();
        assert_eq!(releases(&seen), [2], "one release ends points 1 and 2");
        assert_eq!(s.pending_points(), [3]);
        // Repeated or lower calls do not release again.
        s.signal_to(2).unwrap();
        s.signal_to(1).unwrap();
        assert_eq!(releases(&seen), [2]);
        assert_eq!(s.pending_points(), [3]);
        // Points must rise: a point already passed is refused, nothing submitted.
        let e = s.create(2).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(seen.borrow().calls.len(), 4);
    }

    #[test]
    fn panthor_signal_all_is_idempotent_and_new_points_still_work() {
        let (mut s, seen) = panthor();
        s.create(1).unwrap();
        s.create(2).unwrap();
        s.signal_all().unwrap();
        s.signal_all().unwrap();
        assert_eq!(releases(&seen), [u64::from(u32::MAX)]);
        assert!(s.pending_points().is_empty());
        // After a cleanup the guard goes on with point 3: a new epoch, so
        // the job waits for more than the value u32::MAX already set.
        s.create(3).unwrap();
        assert_eq!(
            seen.borrow().calls.last(),
            Some(&Call::WaitJob((1 << 32) | 3))
        );
        s.signal_to(3).unwrap();
        assert_eq!(releases(&seen), [u64::from(u32::MAX), (1 << 32) | 3]);
        s.signal_all().unwrap();
        s.signal_all().unwrap();
        assert_eq!(
            releases(&seen),
            [
                u64::from(u32::MAX),
                (1 << 32) | 3,
                (1 << 32) | u64::from(u32::MAX)
            ]
        );
    }

    #[test]
    fn a_failed_panthor_export_releases_and_keeps_nothing() {
        let (mut s, seen) = panthor();
        s.create(1).unwrap();
        seen.borrow_mut().export_fails = true;
        assert!(s.create(2).is_err());
        assert_eq!(
            releases(&seen),
            [2],
            "the job is released, not left to time out"
        );
        assert!(s.pending_points().is_empty());
        // Nothing left to release.
        s.signal_all().unwrap();
        assert_eq!(releases(&seen), [2, u64::from(u32::MAX)]);
        // The next point works.
        seen.borrow_mut().export_fails = false;
        s.create(3).unwrap();
        assert_eq!(s.pending_points(), [3]);
    }

    #[test]
    fn the_panthor_hold_is_capped_under_the_job_timeout() {
        let (s, _) = panthor();
        assert_eq!(s.hold_limit_ms(), Some(4000));
        assert_eq!(PANTHOR_HOLD_LIMIT_MS, PANTHOR_JOB_TIMEOUT_MS - 1000);
        assert_eq!(hold_over_limit("panthor", 4000, s.hold_limit_ms()), None);
        let why = hold_over_limit("panthor", 5000, s.hold_limit_ms()).unwrap();
        assert_eq!(
            why,
            "fence source panthor cannot hold 5000 ms (the kernel ends a waiting GPU job with \
             an error (ETIMEDOUT), not a signal, after 5000 ms; holds up to 4000 ms)"
        );
    }

    #[test]
    fn panthor_fail_cancels_reports_the_errno_and_recreates() {
        let (mut s, seen) = panthor();
        s.create(1).unwrap();
        s.create(2).unwrap();
        seen.borrow_mut().calls.clear();
        assert_eq!(
            s.fail(2).unwrap(),
            Some(rustix::io::Errno::CANCELED.raw_os_error())
        );
        assert_eq!(
            seen.borrow().calls,
            [Call::Cancel, Call::Status, Call::Recreate]
        );
        // The whole group was cancelled: nothing is pending, nothing released.
        assert!(s.pending_points().is_empty());
        assert!(releases(&seen).is_empty());
        // The next create works on the new group.
        s.create(3).unwrap();
        assert_eq!(s.pending_points(), [3]);
        assert_eq!(seen.borrow().calls.last(), Some(&Call::WaitJob(3)));
        s.signal_to(3).unwrap();
        assert_eq!(releases(&seen), [3]);
    }

    #[test]
    fn panthor_fail_needs_a_waiting_point_and_an_error() {
        let (mut s, seen) = panthor();
        let e = s.fail(1).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
        assert!(seen.borrow().calls.is_empty(), "nothing cancelled");
        s.create(1).unwrap();
        seen.borrow_mut().cancel_status = 0;
        assert_eq!(s.fail(1).unwrap_err().kind(), io::ErrorKind::TimedOut);
        s.create(2).unwrap();
        seen.borrow_mut().cancel_status = 1;
        assert!(s.fail(2).is_err(), "a signal without an error is no error");
        // Recreated each time.
        let recreated = seen
            .borrow()
            .calls
            .iter()
            .filter(|c| **c == Call::Recreate)
            .count();
        assert_eq!(recreated, 2);
    }

    #[test]
    fn sw_sync_and_vgem_cannot_fail_a_fence() {
        let (mut s, seen) = source();
        s.create(1).unwrap();
        assert_eq!(s.fail(1).unwrap(), None);
        assert!(seen.borrow().signalled.is_empty(), "fail() did nothing");
        assert_eq!(s.pending_points(), [1]);
        // The default (sw_sync in fences.rs has no override).
        struct Plain;
        impl FenceSource for Plain {
            fn create(&mut self, _: u32) -> io::Result<OwnedFd> {
                Ok(OwnedFd::from(std::fs::File::open("/dev/null")?))
            }
            fn signal_to(&mut self, _: u32) -> io::Result<()> {
                Ok(())
            }
            fn signal_all(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        assert_eq!(Plain.fail(1).unwrap(), None);
    }

    #[test]
    fn every_panthor_setup_step_maps_to_its_reason() {
        use composition_fd::panthor::SetupStep as S;
        let reason = |step, kind: io::ErrorKind| match choose_panthor(panthor_state_of(
            step,
            &io::Error::from(kind),
        )) {
            Choice::None { reason } => reason,
            other => panic!("{other:?}"),
        };
        let other = io::ErrorKind::Other;
        assert_eq!(
            reason(S::Open, io::ErrorKind::PermissionDenied),
            "panthor-permission-denied"
        );
        assert_eq!(
            reason(S::Open, io::ErrorKind::NotFound),
            "panthor-open-failed-notfound"
        );
        assert_eq!(reason(S::Version, other), "panthor-open-failed-other");
        assert_eq!(
            reason(S::Driver, io::ErrorKind::InvalidInput),
            "panthor-not-present"
        );
        assert_eq!(
            reason(S::SyncobjCap, io::ErrorKind::Unsupported),
            "panthor-no-syncobj"
        );
        for (step, name) in [
            (S::DevQuery, "dev-query"),
            (S::VmCreate, "vm-create"),
            (S::BoCreate, "bo-create"),
            (S::VmBind, "vm-bind"),
            (S::Mmap, "mmap"),
            (S::GroupCreate, "group-create"),
        ] {
            assert_eq!(reason(step, other), format!("panthor-setup-failed-{name}"));
            // The harness's step names are the module's.
            assert_eq!(step.as_str(), name);
        }
    }

    #[test]
    fn an_unusable_group_is_recreated_once_then_unusable() {
        /// State reads still to come, and how many recreates were made.
        struct Dev {
            states: Vec<io::Result<bool>>,
            recreates: u32,
            recreate_ok: bool,
        }
        let run = |states: Vec<io::Result<bool>>, recreate_ok: bool| {
            let mut dev = Dev {
                states: states.into_iter().rev().collect(),
                recreates: 0,
                recreate_ok,
            };
            let reads = std::cell::Cell::new(0);
            let result = ensure_group_usable(
                &mut dev,
                |d| {
                    reads.set(reads.get() + 1);
                    let i = d.states.len() - reads.get();
                    match &d.states[i] {
                        Ok(b) => Ok(*b),
                        Err(e) => Err(io::Error::new(e.kind(), "state")),
                    }
                },
                |d| {
                    d.recreates += 1;
                    if d.recreate_ok {
                        Ok(())
                    } else {
                        Err(io::Error::other("group-create"))
                    }
                },
            );
            (result, dev.recreates, reads.get())
        };
        let gone = || Err(io::Error::from(io::ErrorKind::NotConnected));
        assert_eq!(run(vec![Ok(true)], true), (Ok(()), 0, 1));
        assert_eq!(run(vec![Ok(false), Ok(true)], true), (Ok(()), 1, 2));
        assert_eq!(run(vec![gone(), Ok(true)], true), (Ok(()), 1, 2));
        assert_eq!(
            run(vec![Ok(false)], false),
            (Err(PanthorState::GroupUnusable), 1, 1)
        );
        assert_eq!(
            run(vec![Ok(false), Ok(false)], true),
            (Err(PanthorState::GroupUnusable), 1, 2)
        );
        assert_eq!(
            run(vec![Ok(false), gone()], true),
            (Err(PanthorState::GroupUnusable), 1, 2)
        );
        let (choice, _) = open_panthor(
            || Ok(Some(PathBuf::from("/dev/dri/renderD128"))),
            |_| -> Result<(), _> { Err(PanthorState::GroupUnusable) },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=panthor-group-unusable"
        );
    }
}
