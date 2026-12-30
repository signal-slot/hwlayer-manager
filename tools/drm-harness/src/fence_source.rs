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
//!
//! A fourth source, asked for by name with `--fence-source v3d`, is the
//! Broadcom GPU of the Raspberry Pi 4 and 5 under `v3d` ([`V3dSource`],
//! `docs/fences/v3d-producer-design.md` §4 and §9.2): each fence is the
//! render-job fence of a `SUBMIT_CL` whose render list walks a long chain of
//! sub-list calls, released by CPU stores into the list's gate words, after
//! which every open sub-list returns before the job's no-op render
//! ([`composition_fd::v3d::Producer::release`]; why it must return is in
//! the `composition_fd::v3d` module docs). The chain is sized at open
//! from a calibration so that a job nobody releases runs out by itself after
//! about [`V3D_RUNOUT_MS`] with a plain signal, so its hold is capped
//! ([`V3D_HOLD_LIMIT_MS`]); a stalled list is reset by the kernel's hang
//! check and ends with `-ECANCELED`, so it can also end a fence with an
//! error on purpose ([`FenceSource::fail`]). Again only the safe half is
//! here, against the [`V3dDevice`] trait.
//!
//! A fifth source, asked for by name with `--fence-source kbase-kcpu`, is the
//! Arm vendor GPU driver `kbase` of the OK3572-C ([`KbaseKcpuSource`],
//! `docs/fences/kbase-kcpu-fence-design.md`). **Its fences are kernel
//! `dma_fence`s, not GPU job fences**: each is the `FENCE_SIGNAL` of a KCPU
//! queue, held behind a `FENCE_WAIT` on a `sw_sync` gate fence the harness
//! controls, and signalled by the kernel's KCPU queue code once the gate
//! signals. The kernel force-signals a pending KCPU fence with an error
//! (`ETIMEDOUT`) after `fence_signal_timeout_ms`, so its hold is capped
//! ([`KBASE_KCPU_HOLD_LIMIT_MS`], or the live debugfs value less the margin).
//! It cannot end a fence with an error on purpose. The safe half is here,
//! against the [`KcpuDevice`] trait; the raw uAPI is in
//! `composition_fd::kbase`.
//!
//! A sixth source, asked for by name with `--fence-source pvr-sw`, is the
//! TI `img-rogue` driver `pvrsrvkm` of the Verdin AM62P ([`PvrSwSource`],
//! `docs/fences/vendor-gpu-fence-sources-design.md` §3). **Its fences are
//! software counting fences on a `pvrsrvkm` software timeline, not GPU job
//! fences**: no GPU job, firmware command or Services connection takes
//! part. The kernel picks each fence's point (1, 2, ...), the harness
//! advances the timeline one step per `SW_SYNC_INC`, and closing the
//! timeline's fd signals every fence still pending. No timer ends a fence,
//! so there is no hold limit, and it cannot end a fence with an error. The
//! safe half is here, against the [`PvrSwDevice`] trait; the raw uAPI is in
//! `composition_fd::pvr`.
//!
//! A seventh source, asked for by name with `--fence-source galcore`, is the
//! Vivante `galcore` driver of the Armadillo-X2 (NXP 6.4.11) and the
//! STM32MP257F-DK (ST 6.4.21) ([`GalcoreSource`],
//! `docs/fences/vendor-gpu-fence-sources-design.md` §4, §5). **Its fences
//! are native fences on galcore user signals that the harness sets from the
//! CPU, not GPU job fences**: no GPU job and no command buffer take part.
//! Each point gets a fresh user signal and its one native fence, made while
//! the signal is unset; a signal sets, then destroys, the signal. No timer
//! ends a fence, so there is no hold limit, and it cannot end a fence with
//! an error. **It is not crash-safe**: closing `/dev/galcore` does not
//! signal a fence whose signal is unset, so a killed holder leaves orphaned
//! fences; every create prints a `galcore_fence point=<p> signal_id=<id>`
//! record, and `drm-harness galcore-release --signal-id <id>...` sets those
//! ids from a second process ([`run_galcore_release`]). The safe half is
//! here, against the [`GalcoreDevice`] trait; the raw uAPI is in
//! `composition_fd::galcore`.

use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::time::{Duration, Instant};

/// What `--fence-source` asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requested {
    Auto,
    SwSync,
    Vgem,
    Panthor,
    V3d,
    KbaseKcpu,
    PvrSw,
    Galcore,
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
            "v3d" => Ok(Self::V3d),
            "kbase-kcpu" => Ok(Self::KbaseKcpu),
            "pvr-sw" => Ok(Self::PvrSw),
            "galcore" => Ok(Self::Galcore),
            "none" => Ok(Self::None),
            other => Err(format!(
                "--fence-source: expected auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none, got '{other}'"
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
    V3d,
    KbaseKcpu,
    PvrSw,
    Galcore,
    None { reason: String },
}

fn none(reason: impl Into<String>) -> Choice {
    Choice::None {
        reason: reason.into(),
    }
}

/// Picks the `sw_sync` source (for [`Requested::Vgem`] see
/// [`choose_vgem`], for [`Requested::Panthor`] [`choose_panthor`], for
/// [`Requested::V3d`] [`choose_v3d`], for [`Requested::KbaseKcpu`]
/// [`choose_kbase`], for [`Requested::PvrSw`] [`choose_pvr_sw`], for
/// [`Requested::Galcore`] [`choose_galcore`]). No mount or configuration
/// change is ever implied: an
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
    if requested == Requested::V3d {
        return none("v3d-not-tried");
    }
    if requested == Requested::KbaseKcpu {
        return none("kbase-kcpu-not-tried");
    }
    if requested == Requested::PvrSw {
        return none("pvr-sw-not-tried");
    }
    if requested == Requested::Galcore {
        return none("galcore-not-tried");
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
        Choice::V3d => "FENCE-SOURCE v3d reason=opened".to_string(),
        Choice::KbaseKcpu => "FENCE-SOURCE kbase-kcpu reason=opened".to_string(),
        Choice::PvrSw => "FENCE-SOURCE pvr-sw reason=opened".to_string(),
        Choice::Galcore => "FENCE-SOURCE galcore reason=opened".to_string(),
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
    /// A line printed right after `FENCE-SOURCE <name> reason=opened` that
    /// says how the source was set up; `None` (the default: `sw_sync`,
    /// `vgem`, `panthor`) prints nothing (`V3D-SOURCE ...` for `v3d`,
    /// `KBASE-SOURCE ...` for `kbase-kcpu`, `PVR-SW-SOURCE ...` for
    /// `pvr-sw`, `GALCORE-SOURCE ...` for `galcore`).
    fn info_line(&self) -> Option<String> {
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
        "v3d" => (
            V3D_HOLD_MARGIN_MS,
            "the hold chain of a v3d job runs out and the job ends by itself (a signal, not an \
             error) after",
        ),
        "kbase-kcpu" => (
            KBASE_KCPU_HOLD_MARGIN_MS,
            "the kernel force-signals a pending KCPU fence with an error (ETIMEDOUT), not a \
             plain signal, after",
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

// --- v3d (docs/fences/v3d-producer-design.md §4, §6, §9.2) ---

/// The v3d hang check's period: every 500 ms the kernel compares the
/// control-list addresses of a running job with the previous sample (read
/// from source, `v3d_sched.c` at the Pi 4 and Pi 5 kernels; design §2.3).
pub const V3D_HANG_CHECK_MS: u64 = composition_fd::v3d::HANG_CHECK.as_millis() as u64;

/// The run-out target: a hold job nobody releases ends by itself, with a
/// plain signal, about this long after it starts (the chain is sized for
/// [`V3D_RUNOUT_FACTOR`] times this). A choice of the design (§4.4), not a
/// kernel limit.
pub const V3D_RUNOUT_MS: u64 = 12000;

/// How much longer than [`V3D_RUNOUT_MS`] the chain is sized for, to cover
/// calibration error.
pub const V3D_RUNOUT_FACTOR: f64 = 1.25;

/// How long before [`V3D_RUNOUT_MS`] a hold must end: the job is submitted
/// before frame B is committed, may queue behind its bin job, and the
/// calibration is an estimate (design §5).
pub const V3D_HOLD_MARGIN_MS: u64 = 2000;

/// The longest hold a v3d fence allows: the run-out target less
/// [`V3D_HOLD_MARGIN_MS`].
pub const V3D_HOLD_LIMIT_MS: u64 = V3D_RUNOUT_MS - V3D_HOLD_MARGIN_MS;

/// The shortest run-out `v3d-probe`'s `runout` check accepts for a chain
/// expected to run out after `expected_ms` ([`V3dSizing::runout_ms`]):
/// `expected_ms` / [`V3D_RUNOUT_FACTOR`], rounded down. The chain is sized
/// for [`V3D_RUNOUT_FACTOR`] times [`V3D_RUNOUT_MS`], so this is
/// [`V3D_RUNOUT_MS`] for a calibrated chain (12000 for the usual 15000):
/// a shorter run-out leaves a hold of [`V3D_HOLD_LIMIT_MS`] less than its
/// [`V3D_HOLD_MARGIN_MS`], so the source's limit no longer stands. A job
/// that ends after a few ms (the 2026-12-19 Pi 5 probe printed
/// `runout_ms=3` against 15000 and passed) is far below it.
pub fn v3d_runout_floor_ms(expected_ms: u64) -> u64 {
    (expected_ms as f64 / V3D_RUNOUT_FACTOR).floor() as u64
}

/// Whether a measured run-out of `measured_ms` is below
/// [`v3d_runout_floor_ms`] of `expected_ms`.
pub fn v3d_runout_too_short(expected_ms: u64, measured_ms: u64) -> bool {
    measured_ms < v3d_runout_floor_ms(expected_ms)
}

/// How long [`V3dSource::fail`] waits for a stalled job's fence to end: two
/// hang-check periods, the reset, and slack (design §4.4).
pub const V3D_FAIL_WAIT: Duration = Duration::from_millis(2500);

/// How long the self-test at open gives a released job to signal.
pub const V3D_RELEASE_WAIT: Duration = Duration::from_millis(100);

/// How long the self-test checks that a sized job still holds before it
/// releases it.
pub const V3D_SELF_TEST_HOLD: Duration = Duration::from_millis(50);

/// The largest program of one point ([`composition_fd::v3d::PROGRAM_CAP`]).
pub const V3D_PROGRAM_CAP: u64 = composition_fd::v3d::PROGRAM_CAP;

/// The NOP block of the calibration's long job, in bytes.
pub const V3D_CALIBRATION_BLOCK_BYTES: u32 = 4096;

/// The chain length of the calibration's long job.
pub const V3D_CALIBRATION_SEGMENTS: u32 = 1024;

/// How long the calibration waits for each of its two jobs to end. Not in
/// the design; a harness choice: a 1024-segment job slower than this would
/// release in more than 5 ms, and the job is released when it is reached.
pub const V3D_CALIBRATION_WAIT: Duration = Duration::from_millis(5000);

/// The NOP block sizes tried, smallest first (design §4.3).
pub const V3D_BLOCK_SIZES: [u32; 4] = [4096, 16384, 65536, 262144];

/// The setup step of a v3d device that failed (`v3d-setup-failed-<step>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V3dStep {
    /// `GET_PARAM` of `V3D_HUB_IDENT1`.
    GetParam,
    /// The hold program does not fit (never with the sizes the harness asks
    /// for; kept so that every composition-fd step has a name).
    Program,
    /// `CREATE_BO`.
    BoCreate,
    /// `GET_BO_OFFSET`.
    BoOffset,
    /// `MMAP_BO` or `mmap` of the program.
    Mmap,
    /// `SYNCOBJ_CREATE` of the `out_sync`.
    Syncobj,
}

impl V3dStep {
    /// The step as it appears in the reason (the composition-fd name).
    pub fn name(self) -> &'static str {
        match self {
            Self::GetParam => "get-param",
            Self::Program => "program",
            Self::BoCreate => "bo-create",
            Self::BoOffset => "bo-offset",
            Self::Mmap => "mmap",
            Self::Syncobj => "syncobj",
        }
    }
}

/// What looking for, opening, calibrating and self-testing the v3d render
/// node gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V3dState {
    /// No render node whose driver is `v3d`.
    NotPresent,
    /// Looking for the node failed (sysfs could not be read).
    LookupError(io::ErrorKind),
    /// Opening the node failed; `PermissionDenied` has its own reason.
    OpenError(io::ErrorKind),
    /// `DRM_CAP_SYNCOBJ` is 0.
    NoSyncobj,
    /// `HUB_IDENT1` gives a generation other than 42 or 71.
    UnknownGen(u32),
    /// A setup step failed.
    SetupFailed(V3dStep),
    /// The calibration failed: `submit`, `export`, `timeout`, `status` or
    /// `too-fast`.
    CalibrationFailed(&'static str),
    /// The self-test failed: `hold`, `release` or `status`.
    SelfTestFailed(&'static str),
    /// The node opened, the calibration sized the chain and the self-test
    /// held, released and signalled a job.
    Opened,
}

/// Picks the `v3d` source. Every state but [`V3dState::Opened`] is no
/// source, with the reason of design §6; nothing is loaded or configured to
/// make one.
pub fn choose_v3d(state: V3dState) -> Choice {
    let kind = |kind: io::ErrorKind| format!("{kind:?}").to_lowercase();
    match state {
        V3dState::Opened => Choice::V3d,
        V3dState::NotPresent => none("v3d-not-present"),
        V3dState::LookupError(k) => none(format!("v3d-lookup-failed-{}", kind(k))),
        V3dState::OpenError(io::ErrorKind::PermissionDenied) => none("v3d-permission-denied"),
        V3dState::OpenError(k) => none(format!("v3d-open-failed-{}", kind(k))),
        V3dState::NoSyncobj => none("v3d-no-syncobj"),
        V3dState::UnknownGen(n) => none(format!("v3d-unknown-gen-{n}")),
        V3dState::SetupFailed(step) => none(format!("v3d-setup-failed-{}", step.name())),
        V3dState::CalibrationFailed(what) => none(format!("v3d-calibration-failed-{what}")),
        V3dState::SelfTestFailed(what) => none(format!("v3d-self-test-failed-{what}")),
    }
}

/// Looks for the v3d render node with `find` and opens it with `open`
/// (on the board [`open_v3d_device`]: open, calibrate, self-test); never
/// loads or configures anything. Returns the choice and, if it opened, what
/// `open` gave.
pub fn open_v3d<S>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&std::path::Path) -> Result<S, V3dState>,
) -> (Choice, Option<S>) {
    let state = match find() {
        Ok(None) => V3dState::NotPresent,
        Err(e) => V3dState::LookupError(e.kind()),
        Ok(Some(path)) => match open(&path) {
            Ok(device) => return (choose_v3d(V3dState::Opened), Some(device)),
            // An opener that says "opened" without a device is no source.
            Err(V3dState::Opened) => V3dState::NotPresent,
            Err(state) => state,
        },
    };
    (choose_v3d(state), None)
}

/// The state a failed step of [`composition_fd::v3d::Producer::open`] or of
/// the calibration's [`composition_fd::v3d::Producer::hold_job`] stops at:
///
/// - `open`, `version`: `v3d-permission-denied` or `v3d-open-failed-<kind>`;
/// - `driver`: [`V3dState::NotPresent`];
/// - `syncobj-cap`: [`V3dState::NoSyncobj`];
/// - `gen`: [`V3dState::UnknownGen`] with the number the error carries;
/// - `get-param`, `program`, `bo-create`, `bo-offset`, `mmap`, `syncobj`:
///   [`V3dState::SetupFailed`];
/// - `submit`, `export`: [`V3dState::CalibrationFailed`] (the calibration
///   makes the first jobs; the self-test maps them itself).
pub fn v3d_state_of(step: composition_fd::v3d::SetupStep, error: &io::Error) -> V3dState {
    use composition_fd::v3d::SetupStep as S;
    match step {
        S::Open | S::Version => V3dState::OpenError(error.kind()),
        S::Driver => V3dState::NotPresent,
        S::SyncobjCap => V3dState::NoSyncobj,
        S::Gen => match error
            .get_ref()
            .and_then(|e| e.downcast_ref::<composition_fd::v3d::UnknownGen>())
        {
            Some(unknown) => V3dState::UnknownGen(unknown.0),
            None => V3dState::SetupFailed(V3dStep::GetParam),
        },
        S::GetParam => V3dState::SetupFailed(V3dStep::GetParam),
        S::Program => V3dState::SetupFailed(V3dStep::Program),
        S::BoCreate => V3dState::SetupFailed(V3dStep::BoCreate),
        S::BoOffset => V3dState::SetupFailed(V3dStep::BoOffset),
        S::Mmap => V3dState::SetupFailed(V3dStep::Mmap),
        S::Syncobj => V3dState::SetupFailed(V3dStep::Syncobj),
        S::Submit => V3dState::CalibrationFailed("submit"),
        S::Export => V3dState::CalibrationFailed("export"),
    }
}

/// A v3d device that makes hold jobs (design §4): the
/// [`composition_fd::v3d::Producer`] on the board, a fake in the tests.
pub trait V3dDevice {
    /// The token of one submitted job.
    type Job;
    /// The generation read at open: 42 (Pi 4) or 71 (Pi 5).
    fn gen(&self) -> u32;
    /// Submits a hold job with a NOP block of `block_bytes` and a chain of
    /// `segments` calls and returns its token and its fence as a
    /// `sync_file`. On an error after the submit (the export) the device
    /// itself has released and retired the job.
    fn hold_job(
        &mut self,
        block_bytes: u32,
        segments: u32,
    ) -> Result<(Self::Job, OwnedFd), composition_fd::v3d::SetupError>;
    /// Points every gate of the job at its `Return`: the job leaves the
    /// hold at its next pass through the block, returns from every open
    /// sub-list, renders nothing and its fence signals.
    fn release(&mut self, job: &Self::Job);
    /// Points the job's GATE at itself: the list spins, the hang check
    /// resets the GPU and the fence ends with `-ECANCELED`.
    fn stall(&mut self, job: &Self::Job);
    /// Unmaps the job's program and closes its buffers; does not release.
    fn retire(&mut self, job: Self::Job);
    /// Waits up to `wait` for `fence` to end and returns its `sync_file`
    /// status (1 signalled, negative an error, 0 still pending) and the
    /// time from the call to the end (or to `wait`). The default polls the
    /// fd and reads the status with `composition_fd::sync_file::file_info`.
    fn wait_fence(&self, fence: BorrowedFd<'_>, wait: Duration) -> io::Result<(i32, Duration)> {
        use rustix::event::{poll, PollFd, PollFlags, Timespec};
        let start = Instant::now();
        let timeout = Timespec {
            tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
            tv_nsec: i64::from(wait.subsec_nanos()),
        };
        let mut fds = [PollFd::new(&fence, PollFlags::IN)];
        poll(&mut fds, Some(&timeout)).map_err(io::Error::from)?;
        let elapsed = start.elapsed();
        Ok((composition_fd::sync_file::file_info(fence)?.status, elapsed))
    }
}

/// The real device: the composition-fd producer, one aligned store per gate
/// word on a release, one on a stall.
impl V3dDevice for composition_fd::v3d::Producer {
    type Job = composition_fd::v3d::HoldJob;
    fn gen(&self) -> u32 {
        composition_fd::v3d::Producer::gen(self).number()
    }
    fn hold_job(
        &mut self,
        block_bytes: u32,
        segments: u32,
    ) -> Result<(Self::Job, OwnedFd), composition_fd::v3d::SetupError> {
        composition_fd::v3d::Producer::hold_job(self, block_bytes, segments)
    }
    fn release(&mut self, job: &Self::Job) {
        composition_fd::v3d::Producer::release(self, job)
    }
    fn stall(&mut self, job: &Self::Job) {
        composition_fd::v3d::Producer::stall(self, job)
    }
    fn retire(&mut self, job: Self::Job) {
        composition_fd::v3d::Producer::retire(self, job)
    }
}

/// The size of the hold chain the calibration chose (design §4.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3dSizing {
    /// The NOP block, in bytes.
    pub block_bytes: u32,
    /// The number of sub-list calls in the chain.
    pub segments: u32,
    /// The measured time of one segment with this block, in microseconds.
    pub segment_us: f64,
    /// The expected run-out: `segments` times `segment_us`, in ms.
    pub runout_ms: u64,
}

/// Sizes the hold chain from the calibration's two times: `empty` of the
/// empty-chain job and `chain` of the job with
/// [`V3D_CALIBRATION_SEGMENTS`] segments of [`V3D_CALIBRATION_BLOCK_BYTES`].
/// One segment of block `B` is taken to last `B / 4096` times one of 4096
/// (inferred, linear). The smallest block of [`V3D_BLOCK_SIZES`] whose
/// chain for [`V3D_RUNOUT_FACTOR`] times [`V3D_RUNOUT_MS`] fits
/// [`V3D_PROGRAM_CAP`] wins; `None` when none does (`too-fast`), also when
/// the long job took no longer than the empty one.
pub fn v3d_size(empty: Duration, chain: Duration) -> Option<V3dSizing> {
    let delta_ns = chain.saturating_sub(empty).as_nanos() as f64;
    if delta_ns <= 0.0 {
        return None;
    }
    let seg_ns_4096 = delta_ns / f64::from(V3D_CALIBRATION_SEGMENTS);
    let target_ns = V3D_RUNOUT_FACTOR * V3D_RUNOUT_MS as f64 * 1e6;
    V3D_BLOCK_SIZES.iter().find_map(|&block_bytes| {
        let seg_ns = seg_ns_4096 * f64::from(block_bytes) / f64::from(V3D_CALIBRATION_BLOCK_BYTES);
        let segments = (target_ns / seg_ns).ceil();
        if !(1.0..=f64::from(u32::MAX)).contains(&segments) {
            return None;
        }
        let segments = segments as u32;
        let fits =
            composition_fd::v3d::program::image_len(block_bytes, segments) <= V3D_PROGRAM_CAP;
        fits.then(|| V3dSizing {
            block_bytes,
            segments,
            segment_us: seg_ns / 1e3,
            runout_ms: (f64::from(segments) * seg_ns / 1e6).round() as u64,
        })
    })
}

/// Submits one calibration job and waits for it to run out: its time, or
/// the state the calibration stops at. A job that has not ended within
/// [`V3D_CALIBRATION_WAIT`] is released.
fn calibration_job<D: V3dDevice>(device: &mut D, segments: u32) -> Result<Duration, V3dState> {
    let (job, fence) = device
        .hold_job(V3D_CALIBRATION_BLOCK_BYTES, segments)
        .map_err(|e| v3d_state_of(e.step, &e.error))?;
    let ended = device.wait_fence(fence.as_fd(), V3D_CALIBRATION_WAIT);
    let result = match ended {
        Ok((1, elapsed)) => Ok(elapsed),
        Ok((0, _)) => {
            device.release(&job);
            Err(V3dState::CalibrationFailed("timeout"))
        }
        Ok(_) | Err(_) => Err(V3dState::CalibrationFailed("status")),
    };
    device.retire(job);
    result
}

/// The calibration at open (design §4.3): an empty-chain job, then a job of
/// [`V3D_CALIBRATION_SEGMENTS`] segments, each timed from its submit to its
/// signal, and [`v3d_size`] on the two times.
pub fn v3d_calibrate<D: V3dDevice>(device: &mut D) -> Result<V3dSizing, V3dState> {
    let empty = calibration_job(device, 0)?;
    let chain = calibration_job(device, V3D_CALIBRATION_SEGMENTS)?;
    v3d_size(empty, chain).ok_or(V3dState::CalibrationFailed("too-fast"))
}

/// The self-test at open (design §4.3): one sized job must still be pending
/// after [`V3D_SELF_TEST_HOLD`], and once released must signal with status
/// 1 within [`V3D_RELEASE_WAIT`]. Returns the release-to-signal time.
/// A submit or export that fails here is `self-test-failed-hold`.
pub fn v3d_self_test<D: V3dDevice>(
    device: &mut D,
    sizing: V3dSizing,
) -> Result<Duration, V3dState> {
    use composition_fd::v3d::SetupStep as S;
    let (job, fence) = device
        .hold_job(sizing.block_bytes, sizing.segments)
        .map_err(|e| match e.step {
            S::Submit | S::Export => V3dState::SelfTestFailed("hold"),
            step => v3d_state_of(step, &e.error),
        })?;
    let held = device.wait_fence(fence.as_fd(), V3D_SELF_TEST_HOLD);
    device.release(&job);
    let result = match held {
        Ok((0, _)) => match device.wait_fence(fence.as_fd(), V3D_RELEASE_WAIT) {
            Ok((1, elapsed)) => Ok(elapsed),
            Ok((0, _)) => Err(V3dState::SelfTestFailed("release")),
            Ok(_) | Err(_) => Err(V3dState::SelfTestFailed("status")),
        },
        Ok((1, _)) => Err(V3dState::SelfTestFailed("hold")),
        Ok(_) | Err(_) => Err(V3dState::SelfTestFailed("status")),
    };
    device.retire(job);
    result
}

/// Opens the v3d render node `path` ([`composition_fd::v3d::Producer::open`]:
/// read-write, driver `v3d`, `DRM_CAP_SYNCOBJ` 1, generation 42 or 71), the
/// opener the board's `--fence-source v3d` hands to [`open_v3d`] before
/// [`V3dSource::calibrated`] (`crate::fences::open_v3d_source`).
pub fn open_v3d_producer(
    path: &std::path::Path,
) -> Result<composition_fd::v3d::Producer, V3dState> {
    composition_fd::v3d::Producer::open(path).map_err(|e| v3d_state_of(e.step, &e.error))
}

/// v3d hold jobs as a [`FenceSource`] (design §9.2). `create(p)` submits a
/// sized hold job and hands out its fence; `signal_to(p)` releases every
/// pending job up to `p`. The render jobs of one file run in submission
/// order, so points must be created in increasing order. A job nobody
/// releases runs out by itself after about [`V3dSizing::runout_ms`], with a
/// plain signal; `fail(p)` stalls the job of `p`, and the kernel's hang
/// check ends its fence with `-ECANCELED` (one GPU reset).
///
/// The source keeps each pending job with a duplicate of its fence's fd, to
/// read the status before a release (a fence that already signalled ran
/// out) and after a stall.
pub struct V3dSource<D: V3dDevice> {
    device: D,
    sizing: V3dSizing,
    /// The self-test's release-to-signal time.
    release: Duration,
    pending: Vec<(u32, D::Job, OwnedFd)>,
}

impl<D: V3dDevice> V3dSource<D> {
    /// A source with a given sizing and no calibration or self-test (the
    /// tests; the probe sizes its own jobs).
    pub fn with_sizing(device: D, sizing: V3dSizing, release: Duration) -> Self {
        Self {
            device,
            sizing,
            release,
            pending: Vec::new(),
        }
    }

    /// Calibrates the chain and self-tests one job on `device`
    /// ([`v3d_calibrate`], [`v3d_self_test`]); the state it stops at, or
    /// the source.
    pub fn calibrated(mut device: D) -> Result<Self, V3dState> {
        let sizing = v3d_calibrate(&mut device)?;
        let release = v3d_self_test(&mut device, sizing)?;
        Ok(Self::with_sizing(device, sizing, release))
    }

    /// Points whose jobs are not released or failed yet.
    #[cfg(test)]
    pub fn pending_points(&self) -> Vec<u32> {
        self.pending.iter().map(|(p, _, _)| *p).collect()
    }

    /// Releases and retires the pending jobs up to `point`. A fence found
    /// already ended before its release (it ran out, or was reset) is an
    /// error unless `cleanup`; the job is released and retired anyway.
    fn release_up_to(&mut self, point: u32, cleanup: bool) -> io::Result<()> {
        let mut first_error = None;
        let mut kept = Vec::new();
        for (p, job, fence) in std::mem::take(&mut self.pending) {
            if p > point {
                kept.push((p, job, fence));
                continue;
            }
            let before = self.device.wait_fence(fence.as_fd(), Duration::ZERO);
            self.device.release(&job);
            self.device.retire(job);
            if cleanup || first_error.is_some() {
                continue;
            }
            first_error = match before {
                Ok((0, _)) => None,
                Ok((1, _)) => Some(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "v3d fence of point {p} had already signalled before its release: its \
                         hold chain ran out (about {} ms), a limit of the source",
                        self.sizing.runout_ms
                    ),
                )),
                Ok((status, _)) => Some(io::Error::other(format!(
                    "v3d fence of point {p} had ended with status {status} before its release"
                ))),
                Err(e) => Some(e),
            };
        }
        self.pending = kept;
        first_error.map_or(Ok(()), Err)
    }
}

impl<D: V3dDevice> FenceSource for V3dSource<D> {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        if let Some((newest, _, _)) = self.pending.last() {
            if point <= *newest {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "v3d: point {point} is not after the newest pending point {newest} \
                         (render jobs of one file run in order)"
                    ),
                ));
            }
        }
        let (job, fd) = self
            .device
            .hold_job(self.sizing.block_bytes, self.sizing.segments)
            .map_err(io::Error::from)?;
        match fd.try_clone() {
            Ok(dup) => {
                self.pending.push((point, job, dup));
                Ok(fd)
            }
            Err(e) => {
                // Not handed out: do not leave it to its run-out.
                self.device.release(&job);
                self.device.retire(job);
                Err(e)
            }
        }
    }

    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        self.release_up_to(point, false)
    }

    fn signal_all(&mut self) -> io::Result<()> {
        self.release_up_to(u32::MAX, true)
    }

    fn hold_limit_ms(&self) -> Option<u64> {
        Some(V3D_HOLD_LIMIT_MS)
    }

    /// Releases every pending point below `point`, stalls the job of
    /// `point` and waits up to [`V3D_FAIL_WAIT`] for its fence to end; the
    /// error it ended with, positive. Points above `point` stay pending.
    /// An error if `point` is not pending, if the fence has not ended
    /// within the wait (the job is then released) or if it ended without an
    /// error.
    fn fail(&mut self, point: u32) -> io::Result<Option<i32>> {
        let not_pending = || {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("v3d: point {point} has no pending fence"),
            )
        };
        if !self.pending.iter().any(|(p, _, _)| *p == point) {
            return Err(not_pending());
        }
        if let Some(below) = point.checked_sub(1) {
            // Lower points are not what F3a looks at: a run-out there is no
            // error here.
            let _ = self.release_up_to(below, true);
        }
        let index = self
            .pending
            .iter()
            .position(|(p, _, _)| *p == point)
            .ok_or_else(not_pending)?;
        let (_, job, fence) = self.pending.remove(index);
        self.device.stall(&job);
        let ended = self.device.wait_fence(fence.as_fd(), V3D_FAIL_WAIT);
        if !matches!(ended, Ok((s, _)) if s < 0) {
            // Not reset (yet): do not leave the list spinning.
            self.device.release(&job);
        }
        self.device.retire(job);
        match ended? {
            (s, _) if s < 0 => Ok(Some(-s)),
            (0, _) => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "v3d: the fence of point {point} had not ended {} ms after the stall",
                    V3D_FAIL_WAIT.as_millis()
                ),
            )),
            _ => Err(io::Error::other(format!(
                "v3d: the fence of point {point} ended without an error after the stall"
            ))),
        }
    }

    fn info_line(&self) -> Option<String> {
        Some(v3d_info_line(self.device.gen(), self.sizing, self.release))
    }
}

/// The `V3D-SOURCE` line printed after `FENCE-SOURCE v3d reason=opened`
/// (design §6).
pub fn v3d_info_line(gen: u32, sizing: V3dSizing, release: Duration) -> String {
    format!(
        "V3D-SOURCE gen={gen} block_bytes={} segments={} segment_us={:.1} runout_ms={} \
         release_ms={:.3}",
        sizing.block_bytes,
        sizing.segments,
        sizing.segment_us,
        sizing.runout_ms,
        release.as_secs_f64() * 1e3
    )
}

// --- kbase KCPU (docs/fences/kbase-kcpu-fence-design.md §3-§7) ---

/// kbase's default `fence_signal_timeout_ms`: a pending KCPU `FENCE_SIGNAL`
/// is force-signalled with `-ETIMEDOUT` this long after its enqueue (read
/// from source, rk-6.12 `470f9dcc`, `mali_kbase_device.c:372-378`; 10000
/// and enabled on the OK3572-C, observed 2026-12-19, design §4).
pub const KBASE_KCPU_SIGNAL_TIMEOUT_MS: u64 = 10_000;

/// How long before the force-signal a hold must end: the fence is made
/// before frame B is planned and committed (design §4; a choice, as the
/// vgem margin, not a kernel value).
pub const KBASE_KCPU_HOLD_MARGIN_MS: u64 = 1000;

/// The longest hold a `kbase-kcpu` fence allows when the live timeout
/// cannot be read: [`KBASE_KCPU_SIGNAL_TIMEOUT_MS`] less
/// [`KBASE_KCPU_HOLD_MARGIN_MS`].
pub const KBASE_KCPU_HOLD_LIMIT_MS: u64 = KBASE_KCPU_SIGNAL_TIMEOUT_MS - KBASE_KCPU_HOLD_MARGIN_MS;

/// How long the self-test at open checks that a held fence is still
/// pending (a harness choice).
pub const KBASE_SELF_TEST_HOLD: Duration = Duration::from_millis(50);

/// How long the self-test at open gives a fence to signal once its gate
/// has: the kernel signals it from a work queue, so this is wider than the
/// v3d one (a harness choice; the real time is `release_ms`, not measured
/// before the first board run).
pub const KBASE_RELEASE_WAIT: Duration = Duration::from_millis(1000);

/// The name of the gate fences in the kernel's sync debug output.
pub const KBASE_GATE_NAME: &str = "kbase-gate";

/// The hold limit of a `kbase-kcpu` source whose device read
/// `signal_timeout_ms` from debugfs: that value less
/// [`KBASE_KCPU_HOLD_MARGIN_MS`]; [`KBASE_KCPU_HOLD_LIMIT_MS`] when it could
/// not be read or the timer is disabled (a setting someone may change, so
/// the default cap stays; design §4).
pub fn kbase_hold_limit_ms(signal_timeout_ms: Option<u64>) -> u64 {
    match signal_timeout_ms {
        Some(ms) => ms.saturating_sub(KBASE_KCPU_HOLD_MARGIN_MS),
        None => KBASE_KCPU_HOLD_LIMIT_MS,
    }
}

/// The live force-signal timeout of what debugfs showed: the value when
/// the timer is on (or its enable file could not be read), `None` when it
/// could not be read or `fence_signal_timeout_enable` reads 0.
pub fn kbase_live_timeout_ms(timeout: Option<composition_fd::kbase::SignalTimeout>) -> Option<u64> {
    timeout.filter(|t| t.enabled != Some(false)).map(|t| t.ms)
}

/// The setup step of a kbase device that failed
/// (`kbase-setup-failed-<step>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KbaseStep {
    /// `KBASE_IOCTL_VERSION_CHECK`, or a major other than 1.
    Handshake,
    /// `KBASE_IOCTL_SET_FLAGS`.
    SetFlags,
    /// `KBASE_IOCTL_KCPU_QUEUE_CREATE`.
    QueueCreate,
    /// `KBASE_IOCTL_KCPU_QUEUE_ENQUEUE` (other than `EINVAL`).
    Enqueue,
}

impl KbaseStep {
    /// The step as it appears in the reason (the composition-fd name).
    pub fn name(self) -> &'static str {
        match self {
            Self::Handshake => "handshake",
            Self::SetFlags => "set-flags",
            Self::QueueCreate => "queue-create",
            Self::Enqueue => "enqueue",
        }
    }
}

/// What looking for, opening and self-testing the kbase device gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KbaseState {
    /// No `mali0` misc device.
    NotPresent,
    /// Looking for the device failed (sysfs could not be read).
    LookupError(io::ErrorKind),
    /// Opening the device failed; `PermissionDenied` has its own reason.
    OpenError(io::ErrorKind),
    /// A fence command was refused with `EINVAL`: the reply of a kernel
    /// without `CONFIG_SYNC_FILE` (design §7.2).
    NoSyncFile,
    /// The `sw_sync` gate timeline did not open.
    NoGate,
    /// A setup step failed.
    SetupFailed(KbaseStep),
    /// The self-test failed: `hold`, `release` or `status`.
    SelfTestFailed(&'static str),
    /// The device opened and the self-test held, released and signalled a
    /// fence.
    Opened,
}

/// Picks the `kbase-kcpu` source. Every state but [`KbaseState::Opened`] is
/// no source, with the reason of design §7.2; nothing is loaded, mounted or
/// configured to make one.
pub fn choose_kbase(state: KbaseState) -> Choice {
    let kind = |kind: io::ErrorKind| format!("{kind:?}").to_lowercase();
    match state {
        KbaseState::Opened => Choice::KbaseKcpu,
        KbaseState::NotPresent => none("kbase-not-present"),
        KbaseState::LookupError(k) => none(format!("kbase-lookup-failed-{}", kind(k))),
        KbaseState::OpenError(io::ErrorKind::PermissionDenied) => none("kbase-permission-denied"),
        KbaseState::OpenError(k) => none(format!("kbase-open-failed-{}", kind(k))),
        KbaseState::NoSyncFile => none("kbase-no-sync-file"),
        KbaseState::NoGate => none("kbase-no-gate"),
        KbaseState::SetupFailed(step) => none(format!("kbase-setup-failed-{}", step.name())),
        KbaseState::SelfTestFailed(what) => none(format!("kbase-self-test-failed-{what}")),
    }
}

/// Looks for the kbase device with `find` and opens it with `open` (on the
/// board [`open_kbase_device`] and the self-test); never loads, mounts or
/// configures anything. Returns the choice and, if it opened, what `open`
/// gave.
pub fn open_kbase<S>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&std::path::Path) -> Result<S, KbaseState>,
) -> (Choice, Option<S>) {
    let state = match find() {
        Ok(None) => KbaseState::NotPresent,
        Err(e) => KbaseState::LookupError(e.kind()),
        Ok(Some(path)) => match open(&path) {
            Ok(device) => return (choose_kbase(KbaseState::Opened), Some(device)),
            // An opener that says "opened" without a device is no source.
            Err(KbaseState::Opened) => KbaseState::NotPresent,
            Err(state) => state,
        },
    };
    (choose_kbase(state), None)
}

/// The state a failed step of [`composition_fd::kbase::Kbase::open`] or
/// [`composition_fd::kbase::Kbase::hold`] stops at: `open` is
/// `kbase-permission-denied` or `kbase-open-failed-<kind>`, an `enqueue`
/// refused with `EINVAL` is [`KbaseState::NoSyncFile`], every other step
/// [`KbaseState::SetupFailed`].
pub fn kbase_state_of(step: composition_fd::kbase::SetupStep, error: &io::Error) -> KbaseState {
    use composition_fd::kbase::SetupStep as S;
    match step {
        S::Open => KbaseState::OpenError(error.kind()),
        S::Handshake => KbaseState::SetupFailed(KbaseStep::Handshake),
        S::SetFlags => KbaseState::SetupFailed(KbaseStep::SetFlags),
        S::QueueCreate => KbaseState::SetupFailed(KbaseStep::QueueCreate),
        S::Enqueue if error.raw_os_error() == Some(rustix::io::Errno::INVAL.raw_os_error()) => {
            KbaseState::NoSyncFile
        }
        S::Enqueue => KbaseState::SetupFailed(KbaseStep::Enqueue),
    }
}

/// A kbase context with a gate timeline (design §7.2): the
/// [`KbaseDevice`] on the board, a fake in the tests. Gate and queue sit
/// behind one trait on purpose: the real device owns both.
pub trait KcpuDevice {
    /// The token of one KCPU queue.
    type Queue;
    /// A new queue, `FENCE_WAIT` on `gate`, `FENCE_SIGNAL`: the queue and
    /// the exported fence. On an error after the queue was made the device
    /// itself has deleted it.
    fn hold(
        &mut self,
        gate: BorrowedFd<'_>,
    ) -> Result<(Self::Queue, OwnedFd), composition_fd::kbase::SetupError>;
    /// Deletes the queue: a pending wait is cancelled, a pending signal
    /// signalled without an error.
    fn delete(&mut self, queue: Self::Queue) -> io::Result<()>;
    /// A gate fence at timeline value `value`.
    fn gate_fence(&mut self, value: u32) -> io::Result<OwnedFd>;
    /// Advances the gate timeline to `value` (nothing when it is there
    /// already), signalling every gate fence up to it.
    fn gate_to(&mut self, value: u32) -> io::Result<()>;
    /// Waits up to `wait` for `fence` to end and returns its `sync_file`
    /// status (1 signalled, negative an error, 0 still pending) and the
    /// time from the call to the end (or to `wait`). The default polls the
    /// fd and reads the status with `composition_fd::sync_file::file_info`.
    fn wait_fence(&self, fence: BorrowedFd<'_>, wait: Duration) -> io::Result<(i32, Duration)> {
        use rustix::event::{poll, PollFd, PollFlags, Timespec};
        let start = Instant::now();
        let timeout = Timespec {
            tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
            tv_nsec: i64::from(wait.subsec_nanos()),
        };
        let mut fds = [PollFd::new(&fence, PollFlags::IN)];
        poll(&mut fds, Some(&timeout)).map_err(io::Error::from)?;
        let elapsed = start.elapsed();
        Ok((composition_fd::sync_file::file_info(fence)?.status, elapsed))
    }
    /// The live force-signal timeout in ms; `None` when it could not be
    /// read or the timer is disabled.
    fn signal_timeout_ms(&self) -> Option<u64>;
    /// The API minor version the handshake settled on (major is 1).
    fn api_minor(&self) -> u16;
    /// The kernel's DDK release string, if it could be read.
    fn ddk_version(&self) -> Option<String>;
}

/// The real device: a [`composition_fd::kbase::Kbase`] context and a
/// `sw_sync` timeline as the gate. Dropping it closes the timeline, then
/// the kbase device (which terminates any queue still allocated).
pub struct KbaseDevice {
    gate: composition_fd::sw_sync::Timeline,
    gate_at: u32,
    kbase: composition_fd::kbase::Kbase,
    signal_timeout_ms: Option<u64>,
    ddk: Option<String>,
}

impl KbaseDevice {
    /// Wraps an open context and gate; `timeout` is what debugfs showed
    /// (an enabled-file that reads 0 means no live limit).
    pub fn new(
        kbase: composition_fd::kbase::Kbase,
        gate: composition_fd::sw_sync::Timeline,
        timeout: Option<composition_fd::kbase::SignalTimeout>,
    ) -> Self {
        let ddk = kbase.ddk_version();
        Self {
            gate,
            gate_at: 0,
            kbase,
            signal_timeout_ms: kbase_live_timeout_ms(timeout),
            ddk,
        }
    }
}

impl KcpuDevice for KbaseDevice {
    type Queue = composition_fd::kbase::KcpuQueue;
    fn hold(
        &mut self,
        gate: BorrowedFd<'_>,
    ) -> Result<(Self::Queue, OwnedFd), composition_fd::kbase::SetupError> {
        self.kbase.hold(gate)
    }
    fn delete(&mut self, queue: Self::Queue) -> io::Result<()> {
        self.kbase.delete_queue(queue)
    }
    fn gate_fence(&mut self, value: u32) -> io::Result<OwnedFd> {
        self.gate.create_fence(value, KBASE_GATE_NAME)
    }
    fn gate_to(&mut self, value: u32) -> io::Result<()> {
        if value > self.gate_at {
            self.gate.inc(value - self.gate_at)?;
            self.gate_at = value;
        }
        Ok(())
    }
    fn signal_timeout_ms(&self) -> Option<u64> {
        self.signal_timeout_ms
    }
    fn api_minor(&self) -> u16 {
        self.kbase.version().1
    }
    fn ddk_version(&self) -> Option<String> {
        self.ddk.clone()
    }
}

/// Opens the kbase device `path` ([`composition_fd::kbase::Kbase::open`]:
/// read-write, handshake 1.38, `SET_FLAGS 0`), the `sw_sync` gate timeline
/// and reads the force-signal timeout from debugfs (read only). The opener
/// the board's `--fence-source kbase-kcpu` hands to [`open_kbase`] before
/// [`KbaseKcpuSource::self_tested`] (`crate::fences::open_kbase_source`).
pub fn open_kbase_device(path: &std::path::Path) -> Result<KbaseDevice, KbaseState> {
    use composition_fd::{kbase, sw_sync};
    let context = kbase::Kbase::open(path).map_err(|e| kbase_state_of(e.step, &e.error))?;
    let gate = sw_sync::Timeline::open(std::path::Path::new(sw_sync::SW_SYNC_PATH))
        .map_err(|_| KbaseState::NoGate)?;
    let timeout = kbase::read_signal_timeout(std::path::Path::new(kbase::DEBUGFS_DIR)).ok();
    Ok(KbaseDevice::new(context, gate, timeout))
}

/// The self-test at open (design §7.2): a fence held at gate value 1 must
/// still be pending after [`KBASE_SELF_TEST_HOLD`] and, once the gate is
/// at 1, signal with status 1 within [`KBASE_RELEASE_WAIT`]. Returns the
/// gate-to-signal time. Leaves the gate at 1 and the queue deleted. A hold
/// refused with `EINVAL` is [`KbaseState::NoSyncFile`]; other setup
/// failures name their step.
pub fn kbase_self_test<D: KcpuDevice>(device: &mut D) -> Result<Duration, KbaseState> {
    let gate = device
        .gate_fence(1)
        .map_err(|_| KbaseState::SelfTestFailed("hold"))?;
    let (queue, fence) = device
        .hold(gate.as_fd())
        .map_err(|e| kbase_state_of(e.step, &e.error))?;
    drop(gate);
    let held = device.wait_fence(fence.as_fd(), KBASE_SELF_TEST_HOLD);
    let gated = device.gate_to(1);
    let result = match held {
        Ok((0, _)) if gated.is_err() => Err(KbaseState::SelfTestFailed("release")),
        Ok((0, _)) => match device.wait_fence(fence.as_fd(), KBASE_RELEASE_WAIT) {
            Ok((1, elapsed)) => Ok(elapsed),
            Ok((0, _)) => Err(KbaseState::SelfTestFailed("release")),
            Ok(_) | Err(_) => Err(KbaseState::SelfTestFailed("status")),
        },
        Ok((1, _)) => Err(KbaseState::SelfTestFailed("hold")),
        Ok(_) | Err(_) => Err(KbaseState::SelfTestFailed("status")),
    };
    let _ = device.delete(queue);
    result
}

/// kbase KCPU fences as a [`FenceSource`] (design §5). `create(p)` makes a
/// gate fence at `base + p` on the device's timeline, a new KCPU queue with
/// `FENCE_WAIT` on it and `FENCE_SIGNAL`, and hands out the signal's fence:
/// **a kernel `dma_fence`, not a GPU job fence**. `signal_to(p)` advances
/// the gate to `base + p`; the kernel then signals every exported fence up
/// to `p` from its work queue (so not yet at return). One queue per point,
/// so every fence has its own force-signal timer; points must be created in
/// increasing order, above every point already signalled. A queue whose
/// fence was released is deleted at the next `create` or `signal_to`.
///
/// It cannot end a fence with an error on purpose ([`FenceSource::fail`] is
/// the default `Ok(None)`; design §5): F3a stays BLOCKED.
///
/// Dropping the source advances the gate to the highest point made and
/// deletes every queue (a delete signals a pending fence without error);
/// [`FenceSource::signal_all`] does the same and may run any number of
/// times.
pub struct KbaseKcpuSource<D: KcpuDevice> {
    device: D,
    /// The gate timeline value of point 0 (1 after the self-test).
    base: u32,
    /// The highest point the gate was advanced to.
    at: u32,
    /// The highest point a fence was made (or tried) for.
    created: u32,
    /// The self-test's gate-to-signal time.
    release: Duration,
    /// The hold limit, from the device's timeout at construction.
    limit_ms: u64,
    /// Pending fences: point, queue and a duplicate of the fd handed out.
    pending: Vec<(u32, D::Queue, OwnedFd)>,
    /// Queues whose gate has signalled, to delete.
    retired: Vec<D::Queue>,
}

impl<D: KcpuDevice> KbaseKcpuSource<D> {
    /// A source on `device` whose points start at gate value `base`, with
    /// the self-test's `release` time; no self-test (the tests).
    pub fn with_base(device: D, base: u32, release: Duration) -> Self {
        let limit_ms = kbase_hold_limit_ms(device.signal_timeout_ms());
        Self {
            device,
            base,
            at: 0,
            created: 0,
            release,
            limit_ms,
            pending: Vec::new(),
            retired: Vec::new(),
        }
    }

    /// Self-tests one fence on `device` ([`kbase_self_test`], gate value 1)
    /// and makes the source above it; the state the self-test stops at, or
    /// the source.
    pub fn self_tested(mut device: D) -> Result<Self, KbaseState> {
        let release = kbase_self_test(&mut device)?;
        Ok(Self::with_base(device, 1, release))
    }

    /// Points whose fences are not released yet.
    #[cfg(test)]
    pub fn pending_points(&self) -> Vec<u32> {
        self.pending.iter().map(|(p, _, _)| *p).collect()
    }

    /// The gate value of `point`.
    fn value_of(&self, point: u32) -> io::Result<u32> {
        self.base.checked_add(point).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("kbase-kcpu: point {point} is past the gate timeline"),
            )
        })
    }

    /// Deletes the queues of released fences (errors ignored: the kernel
    /// ends every queue when the device closes).
    fn delete_retired(&mut self) {
        for queue in std::mem::take(&mut self.retired) {
            let _ = self.device.delete(queue);
        }
    }

    /// Advances the gate to `point` and retires the pending fences up to
    /// it. A fence found already ended before its gate (force-signalled
    /// with `ETIMEDOUT`, or otherwise) is an error, naming the source's
    /// limit for `ETIMEDOUT`; the gate advances anyway. If the gate cannot
    /// be advanced the fences stay pending (teardown deletes them).
    fn release_up_to(&mut self, point: u32) -> io::Result<()> {
        let mut first_error = None;
        for (p, _, fence) in self.pending.iter().filter(|(p, _, _)| *p <= point) {
            if first_error.is_some() {
                break;
            }
            first_error = match self.device.wait_fence(fence.as_fd(), Duration::ZERO) {
                Ok((0, _)) => None,
                Ok((s, _)) if s == -etimedout() => Some(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "kbase-kcpu fence of point {p} was force-signalled with ETIMEDOUT before \
                         its gate: the kernel ends a pending KCPU fence {} ms after its enqueue, \
                         a limit of the source (holds up to {} ms)",
                        self.limit_ms + KBASE_KCPU_HOLD_MARGIN_MS,
                        self.limit_ms
                    ),
                )),
                Ok((s, _)) => Some(io::Error::other(format!(
                    "kbase-kcpu fence of point {p} had ended with status {s} before its gate"
                ))),
                Err(e) => Some(e),
            };
        }
        if point > self.at {
            let value = self.value_of(point)?;
            self.device.gate_to(value)?;
            self.at = point;
        }
        let mut kept = Vec::new();
        for (p, queue, fence) in std::mem::take(&mut self.pending) {
            if p > point {
                kept.push((p, queue, fence));
            } else {
                self.retired.push(queue);
            }
        }
        self.pending = kept;
        first_error.map_or(Ok(()), Err)
    }

    /// Advances the gate to the highest point made, then deletes every
    /// queue, pending or retired, also when the advance or a delete fails;
    /// the first error. Repeatable: a second call does nothing.
    fn teardown(&mut self) -> io::Result<()> {
        let mut first_error = None;
        if self.created > self.at {
            match self
                .value_of(self.created)
                .and_then(|v| self.device.gate_to(v))
            {
                Ok(()) => self.at = self.created,
                Err(e) => first_error = Some(e),
            }
        }
        let queues: Vec<D::Queue> = std::mem::take(&mut self.pending)
            .into_iter()
            .map(|(_, queue, _)| queue)
            .chain(std::mem::take(&mut self.retired))
            .collect();
        for queue in queues {
            if let Err(e) = self.device.delete(queue) {
                first_error.get_or_insert(e);
            }
        }
        first_error.map_or(Ok(()), Err)
    }
}

impl<D: KcpuDevice> FenceSource for KbaseKcpuSource<D> {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        self.delete_retired();
        let newest = self.at.max(self.created);
        if point <= newest {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "kbase-kcpu: point {point} is not after the newest point {newest} made or \
                     signalled (its gate fence would be signalled already)"
                ),
            ));
        }
        if self.pending.len() >= composition_fd::kbase::MAX_KCPU_QUEUES {
            return Err(io::Error::from_raw_os_error(
                rustix::io::Errno::NOSPC.raw_os_error(),
            ));
        }
        let value = self.value_of(point)?;
        // From here the gate must pass this point at teardown.
        self.created = point;
        let gate = self.device.gate_fence(value)?;
        // On an error the device has deleted the queue it made: nothing
        // pends to the force-signal, and earlier points stay held.
        let (queue, fd) = self.device.hold(gate.as_fd()).map_err(io::Error::from)?;
        drop(gate);
        match fd.try_clone() {
            Ok(dup) => {
                self.pending.push((point, queue, dup));
                Ok(fd)
            }
            Err(e) => {
                // Not handed out: the delete signals it.
                let _ = self.device.delete(queue);
                Err(e)
            }
        }
    }

    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        self.delete_retired();
        self.release_up_to(point)
    }

    fn signal_all(&mut self) -> io::Result<()> {
        self.teardown()
    }

    fn hold_limit_ms(&self) -> Option<u64> {
        Some(self.limit_ms)
    }

    fn info_line(&self) -> Option<String> {
        Some(kbase_info_line(
            self.device.api_minor(),
            self.device.ddk_version().as_deref(),
            self.device.signal_timeout_ms(),
            self.release,
        ))
    }
}

impl<D: KcpuDevice> Drop for KbaseKcpuSource<D> {
    fn drop(&mut self) {
        let _ = self.teardown();
    }
}

/// The `KBASE-SOURCE` line printed after `FENCE-SOURCE kbase-kcpu
/// reason=opened` (design §5). Whitespace and `=` in the DDK string become
/// `_` so that the line stays `key=value` pairs.
pub fn kbase_info_line(
    api_minor: u16,
    ddk: Option<&str>,
    signal_timeout_ms: Option<u64>,
    release: Duration,
) -> String {
    let ddk = ddk.filter(|d| !d.is_empty()).map_or_else(
        || "unknown".to_string(),
        |d| {
            d.chars()
                .map(|c| {
                    if c.is_whitespace() || c == '=' {
                        '_'
                    } else {
                        c
                    }
                })
                .collect()
        },
    );
    let timeout = signal_timeout_ms.map_or_else(|| "default".to_string(), |ms| ms.to_string());
    format!(
        "KBASE-SOURCE api=1.{api_minor} ddk={ddk} signal_timeout_ms={timeout} gate=sw_sync \
         release_ms={:.3}",
        release.as_secs_f64() * 1e3
    )
}

/// A simulated kbase device for the host tests of [`KbaseKcpuSource`]:
/// gate fences and exported fences are one end of a socket pair each, told
/// apart by inode; an exported fence signals `release_latency` after its
/// gate value is reached (never when `None`), at once when
/// `signals_at_once`, on a delete (the drain), or with an error through
/// [`fake_kbase::Sim::force`].
#[cfg(test)]
pub(crate) mod fake_kbase {
    use super::*;
    use composition_fd::kbase::{SetupError, SetupStep};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Call {
        GateFence(u32),
        QueueCreate(u8),
        FenceWait(u8, u32),
        FenceSignal(u8),
        Delete(u8),
        GateTo(u32),
        Wait(u8, Duration),
    }

    pub struct Queue {
        pub id: u8,
        gate: u32,
        ino: u64,
        pub deleted: bool,
        /// Set once the fence ended: its status.
        pub ended: Option<i32>,
    }

    pub struct Sim {
        pub calls: Vec<Call>,
        pub queues: Vec<Queue>,
        pub gates: Vec<(u64, u32)>,
        pub gate_at: u32,
        pub signal_timeout_ms: Option<u64>,
        pub release_latency: Option<Duration>,
        pub signals_at_once: bool,
        /// `hold` fails at this step with this errno (for `Enqueue` after
        /// the queue was made, which the device then deletes).
        pub fail_step: Option<(SetupStep, i32)>,
        /// Queue ids whose delete returns an error (the queue still goes).
        pub fail_delete: Vec<u8>,
        pub fail_gate_to: bool,
        pub api_minor: u16,
        pub ddk: Option<String>,
    }

    impl Default for Sim {
        fn default() -> Self {
            Self {
                calls: Vec::new(),
                queues: Vec::new(),
                gates: Vec::new(),
                gate_at: 0,
                signal_timeout_ms: None,
                release_latency: Some(Duration::from_micros(300)),
                signals_at_once: false,
                fail_step: None,
                fail_delete: Vec::new(),
                fail_gate_to: false,
                // `api_minor` and `ddk` were read from source, not copied from a board
                // run: docs/fences/kbase-kcpu-fence-design.md §2 and
                // docs/fences/gpu-driver-ok3572-c-2026-12-19.md §3.1. The OK3572-C later
                // printed the same two values (observed 2026-12-21,
                // docs/fences/kbase-kcpu-fences-ok3572-c-2026-12-21.md). The other
                // values of this fake are synthetic.
                api_minor: 38,
                ddk: Some("K:g29p1-11eac0(GPL)".into()),
            }
        }
    }

    impl Sim {
        /// The kernel's force-signal of queue `id`: `-ETIMEDOUT`.
        pub fn force(&mut self, id: u8) {
            let q = self
                .queues
                .iter_mut()
                .find(|q| q.id == id && !q.deleted)
                .expect("queue");
            q.ended = Some(-etimedout());
        }
        /// The calls but the waits.
        pub fn actions(&self) -> Vec<Call> {
            self.calls
                .iter()
                .filter(|c| !matches!(c, Call::Wait(..)))
                .cloned()
                .collect()
        }
        /// Ids of queues not deleted.
        pub fn live(&self) -> Vec<u8> {
            self.queues
                .iter()
                .filter(|q| !q.deleted)
                .map(|q| q.id)
                .collect()
        }
    }

    #[derive(Clone)]
    pub struct FakeKbase(pub Rc<RefCell<Sim>>);

    /// The fake's queue token (not `Clone`, as `KcpuQueue`).
    #[derive(Debug)]
    pub struct FakeQueue(pub u8);

    pub fn new(sim: Sim) -> (FakeKbase, Rc<RefCell<Sim>>) {
        let sim = Rc::new(RefCell::new(sim));
        (FakeKbase(Rc::clone(&sim)), sim)
    }

    fn ino(fd: BorrowedFd<'_>) -> io::Result<u64> {
        Ok(rustix::fs::fstat(fd).map_err(io::Error::from)?.st_ino)
    }

    fn end_of_socket_pair() -> io::Result<OwnedFd> {
        let (fd, _) = std::os::unix::net::UnixStream::pair()?;
        Ok(OwnedFd::from(fd))
    }

    impl KcpuDevice for FakeKbase {
        type Queue = FakeQueue;
        fn hold(&mut self, gate: BorrowedFd<'_>) -> Result<(FakeQueue, OwnedFd), SetupError> {
            let mut sim = self.0.borrow_mut();
            let fail = |step, errno| SetupError {
                step,
                error: io::Error::from_raw_os_error(errno),
            };
            let gate_ino = ino(gate).map_err(|e| SetupError {
                step: SetupStep::Enqueue,
                error: e,
            })?;
            let value = sim
                .gates
                .iter()
                .find(|(i, _)| *i == gate_ino)
                .map(|(_, v)| *v)
                .ok_or_else(|| fail(SetupStep::Enqueue, rustix::io::Errno::NOENT.raw_os_error()))?;
            if let Some((SetupStep::QueueCreate, errno)) = sim.fail_step {
                return Err(fail(SetupStep::QueueCreate, errno));
            }
            let live = sim.live();
            let id = (0..=u8::MAX)
                .find(|i| !live.contains(i))
                .ok_or_else(|| fail(SetupStep::QueueCreate, 12))?;
            sim.calls.push(Call::QueueCreate(id));
            sim.calls.push(Call::FenceWait(id, value));
            if let Some((SetupStep::Enqueue, errno)) = sim.fail_step {
                // The device deletes the queue it made.
                sim.calls.push(Call::Delete(id));
                return Err(fail(SetupStep::Enqueue, errno));
            }
            sim.calls.push(Call::FenceSignal(id));
            let fd = end_of_socket_pair().map_err(|e| SetupError {
                step: SetupStep::Enqueue,
                error: e,
            })?;
            sim.queues.push(Queue {
                id,
                gate: value,
                ino: ino(fd.as_fd()).expect("fstat"),
                deleted: false,
                ended: None,
            });
            Ok((FakeQueue(id), fd))
        }
        fn delete(&mut self, queue: FakeQueue) -> io::Result<()> {
            let mut sim = self.0.borrow_mut();
            sim.calls.push(Call::Delete(queue.0));
            let q = sim
                .queues
                .iter_mut()
                .find(|q| q.id == queue.0 && !q.deleted)
                .expect("live queue");
            q.deleted = true;
            // The drain signals a pending fence without an error.
            q.ended.get_or_insert(1);
            if sim.fail_delete.contains(&queue.0) {
                return Err(io::Error::from_raw_os_error(
                    rustix::io::Errno::INVAL.raw_os_error(),
                ));
            }
            Ok(())
        }
        fn gate_fence(&mut self, value: u32) -> io::Result<OwnedFd> {
            let mut sim = self.0.borrow_mut();
            sim.calls.push(Call::GateFence(value));
            let fd = end_of_socket_pair()?;
            sim.gates.push((ino(fd.as_fd())?, value));
            Ok(fd)
        }
        fn gate_to(&mut self, value: u32) -> io::Result<()> {
            let mut sim = self.0.borrow_mut();
            sim.calls.push(Call::GateTo(value));
            if sim.fail_gate_to {
                return Err(io::Error::from_raw_os_error(
                    rustix::io::Errno::BADF.raw_os_error(),
                ));
            }
            sim.gate_at = sim.gate_at.max(value);
            Ok(())
        }
        fn wait_fence(&self, fence: BorrowedFd<'_>, wait: Duration) -> io::Result<(i32, Duration)> {
            let ino = ino(fence)?;
            let mut guard = self.0.borrow_mut();
            let sim = &mut *guard;
            let at = sim
                .queues
                .iter()
                .rposition(|q| q.ino == ino)
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            sim.calls.push(Call::Wait(sim.queues[at].id, wait));
            if let Some(status) = sim.queues[at].ended {
                return Ok((status, Duration::ZERO));
            }
            if sim.signals_at_once {
                sim.queues[at].ended = Some(1);
                return Ok((1, Duration::ZERO));
            }
            if sim.gate_at >= sim.queues[at].gate {
                if let Some(latency) = sim.release_latency {
                    if wait >= latency {
                        sim.queues[at].ended = Some(1);
                        return Ok((1, latency));
                    }
                }
            }
            Ok((0, wait))
        }
        fn signal_timeout_ms(&self) -> Option<u64> {
            self.0.borrow().signal_timeout_ms
        }
        fn api_minor(&self) -> u16 {
            self.0.borrow().api_minor
        }
        fn ddk_version(&self) -> Option<String> {
            self.0.borrow().ddk.clone()
        }
    }
}

// --- pvr-sw (docs/fences/vendor-gpu-fence-sources-design.md §3, §8.1) ---

/// How long the self-test at open checks that a fresh fence is still
/// pending (a harness choice, as the kbase and v3d ones).
pub const PVR_SW_SELF_TEST_HOLD: Duration = Duration::from_millis(50);

/// How long the self-test at open gives a fence to signal after its INC.
/// The kernel signals inside the ioctl (design §3.4, `read from source`),
/// so this only covers scheduling (a harness choice; the real time is
/// `release_ms`, not measured before the first board run).
pub const PVR_SW_RELEASE_WAIT: Duration = Duration::from_millis(100);

/// What looking for, opening and self-testing the `pvrsrvkm` render node
/// gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PvrSwState {
    /// No render node whose driver is `pvrsrvkm`.
    NotPresent,
    /// Looking for the node failed (sysfs could not be read).
    LookupError(io::ErrorKind),
    /// Opening the node failed; `PermissionDenied` has its own reason.
    OpenError(io::ErrorKind),
    /// `SRVKM_INIT{SYNC}` or `FORCE_SW_ONLY` answered `ENOTTY` or `EINVAL`:
    /// the module has no native sync (design §8.1).
    NoNativeSync,
    /// A setup step failed otherwise (`sync-init`, `force-sw-only`,
    /// `create`, `inc`).
    SetupFailed(composition_fd::pvr::SetupStep),
    /// The self-test failed: `hold`, `release` or `status`.
    SelfTestFailed(&'static str),
    /// The node opened and the self-test held, released and signalled a
    /// fence.
    Opened,
}

/// Picks the `pvr-sw` source. Every state but [`PvrSwState::Opened`] is no
/// source, with the reason of design §8.1; nothing is loaded, mounted or
/// configured to make one.
pub fn choose_pvr_sw(state: PvrSwState) -> Choice {
    let kind = |kind: io::ErrorKind| format!("{kind:?}").to_lowercase();
    match state {
        PvrSwState::Opened => Choice::PvrSw,
        PvrSwState::NotPresent => none("pvr-sw-not-present"),
        PvrSwState::LookupError(k) => none(format!("pvr-sw-lookup-failed-{}", kind(k))),
        PvrSwState::OpenError(io::ErrorKind::PermissionDenied) => none("pvr-sw-permission-denied"),
        PvrSwState::OpenError(k) => none(format!("pvr-sw-open-failed-{}", kind(k))),
        PvrSwState::NoNativeSync => none("pvr-sw-no-native-sync"),
        PvrSwState::SetupFailed(step) => none(format!("pvr-sw-setup-failed-{}", step.as_str())),
        PvrSwState::SelfTestFailed(what) => none(format!("pvr-sw-self-test-failed-{what}")),
    }
}

/// Looks for the `pvrsrvkm` render node with `find` and opens it with
/// `open` (on the board [`open_pvr_sw_device`] and the self-test); never
/// loads, mounts or configures anything. Returns the choice and, if it
/// opened, what `open` gave.
pub fn open_pvr_sw<S>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&std::path::Path) -> Result<S, PvrSwState>,
) -> (Choice, Option<S>) {
    let state = match find() {
        Ok(None) => PvrSwState::NotPresent,
        Err(e) => PvrSwState::LookupError(e.kind()),
        Ok(Some(path)) => match open(&path) {
            Ok(device) => return (choose_pvr_sw(PvrSwState::Opened), Some(device)),
            // An opener that says "opened" without a device is no source.
            Err(PvrSwState::Opened) => PvrSwState::NotPresent,
            Err(state) => state,
        },
    };
    (choose_pvr_sw(state), None)
}

/// The state a failed step of [`composition_fd::pvr::SwTimeline`] stops at:
/// `open` is `pvr-sw-permission-denied` or `pvr-sw-open-failed-<kind>`,
/// `ENOTTY`/`EINVAL` at `sync-init` or `force-sw-only` is
/// [`PvrSwState::NoNativeSync`], every other failure
/// [`PvrSwState::SetupFailed`] with its step.
pub fn pvr_sw_state_of(error: &composition_fd::pvr::SetupError) -> PvrSwState {
    use composition_fd::pvr::SetupStep as S;
    match error.step {
        S::Open => PvrSwState::OpenError(error.source.kind()),
        _ if error.is_no_native_sync() => PvrSwState::NoNativeSync,
        step => PvrSwState::SetupFailed(step),
    }
}

/// One `pvrsrvkm` software timeline (design §3.2): the real
/// [`composition_fd::pvr::SwTimeline`] on the board, a fake in the tests.
/// Dropping it closes its fd, which signals every fence still pending on
/// it (`L/pvr_sync_file.c:200-233`, `read from source`).
pub trait PvrSwDevice {
    /// `SW_SYNC_CREATE_FENCE`: the point the kernel gave the new fence (the
    /// timeline's next value, from 1) and its `sync_file`.
    fn create(&mut self) -> io::Result<(u64, OwnedFd)>;
    /// `SW_SYNC_INC`: advances the timeline by one and returns the new
    /// current value. With nothing pending the kernel answers `EPERM` and
    /// logs a `pr_err`, so the source never calls it then.
    fn inc(&mut self) -> io::Result<u64>;
    /// Waits up to `wait` for `fence` to end and returns its `sync_file`
    /// status (1 signalled, negative an error, 0 still pending). The default
    /// polls the fd and reads the status with
    /// `composition_fd::sync_file::file_info`.
    fn wait_fence(&self, fence: BorrowedFd<'_>, wait: Duration) -> io::Result<i32> {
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

impl PvrSwDevice for composition_fd::pvr::SwTimeline {
    fn create(&mut self) -> io::Result<(u64, OwnedFd)> {
        composition_fd::pvr::SwTimeline::create(self)
    }
    fn inc(&mut self) -> io::Result<u64> {
        composition_fd::pvr::SwTimeline::inc(self)
    }
}

/// Opens one software timeline on the `pvrsrvkm` render node `path`
/// ([`composition_fd::pvr::SwTimeline::open`]: a fresh fd, read-write,
/// `SRVKM_INIT{SYNC}`, `FORCE_SW_ONLY`). The opener the board's
/// `--fence-source pvr-sw` hands to [`PvrSwSource::self_tested`], once for
/// the source and once for the self-test (`crate::fences::open_pvr_sw_source`).
pub fn open_pvr_sw_device(
    path: &std::path::Path,
) -> Result<composition_fd::pvr::SwTimeline, PvrSwState> {
    composition_fd::pvr::SwTimeline::open(path).map_err(|e| pvr_sw_state_of(&e))
}

/// The self-test at open (design §8.1), on a timeline of its own: one fence
/// must be the timeline's point 1, still pending after
/// [`PVR_SW_SELF_TEST_HOLD`], and after one INC (which must report 1) end
/// with status 1 within [`PVR_SW_RELEASE_WAIT`]. Returns the time from just
/// before the INC to the status read. The caller closes the timeline. A
/// create that fails is `pvr-sw-setup-failed-create`; a wrong point or a
/// fence that is not pending is `hold`, an INC that fails or reports
/// another value or a fence still pending after it is `release`, and an
/// error status or a status that cannot be read is `status`.
pub fn pvr_sw_self_test<D: PvrSwDevice>(timeline: &mut D) -> Result<Duration, PvrSwState> {
    use composition_fd::pvr::SetupStep;
    let (point, fence) = timeline
        .create()
        .map_err(|_| PvrSwState::SetupFailed(SetupStep::Create))?;
    if point != 1 {
        return Err(PvrSwState::SelfTestFailed("hold"));
    }
    match timeline.wait_fence(fence.as_fd(), PVR_SW_SELF_TEST_HOLD) {
        Ok(0) => {}
        Ok(1) => return Err(PvrSwState::SelfTestFailed("hold")),
        Ok(_) | Err(_) => return Err(PvrSwState::SelfTestFailed("status")),
    }
    let start = Instant::now();
    match timeline.inc() {
        Ok(1) => {}
        Ok(_) | Err(_) => return Err(PvrSwState::SelfTestFailed("release")),
    }
    match timeline.wait_fence(fence.as_fd(), PVR_SW_RELEASE_WAIT) {
        Ok(1) => Ok(start.elapsed()),
        Ok(0) => Err(PvrSwState::SelfTestFailed("release")),
        Ok(_) | Err(_) => Err(PvrSwState::SelfTestFailed("status")),
    }
}

/// `pvrsrvkm` software-timeline fences as a [`FenceSource`] (design §3.3,
/// §3.4). **A software counting fence, not a GPU job fence.**
///
/// One timeline per source, so the kernel's points are the harness's:
/// `create(p)` makes the next fence and checks that the kernel gave it `p`
/// (`InvalidData` otherwise; the fence made is dropped, pending, and the
/// timeline passes it later). `signal_to(p)` runs INC while the timeline is
/// below `p`, never past the last point made (an INC with nothing pending
/// is the kernel's `EPERM` and `pr_err`), and keeps the current value from
/// INC's reply. [`FenceSource::signal_all`] runs INC to the last point
/// made, and may run any number of times. Dropping the source closes the
/// timeline's fd, and the kernel then signals whatever is still pending.
///
/// No timer ends a fence ([`FenceSource::hold_limit_ms`] is `None`) and it
/// cannot end a fence with an error ([`FenceSource::fail`] is the default
/// `Ok(None)`): F3a stays BLOCKED.
pub struct PvrSwSource<D: PvrSwDevice> {
    timeline: D,
    /// The timeline's current value, as INC last reported it.
    current: u64,
    /// The highest point the kernel gave a fence on this timeline.
    created: u64,
    /// The point the first fence of this source gets.
    first_point: u64,
    /// The self-test's INC-to-status time.
    release: Duration,
}

impl<D: PvrSwDevice> PvrSwSource<D> {
    /// A source on a fresh `timeline` (current value 0, first point 1) with
    /// the self-test's `release` time; no self-test (the tests).
    pub fn new(timeline: D, release: Duration) -> Self {
        Self {
            timeline,
            current: 0,
            created: 0,
            first_point: 1,
            release,
        }
    }

    /// Opens the source's timeline with `open`, then a second one with
    /// `open` for the self-test ([`pvr_sw_self_test`]), which is closed
    /// before this returns (closing signals its fence). The source's own
    /// timeline is never touched by the self-test, so its first point stays
    /// 1. The state the open or the self-test stops at, or the source.
    pub fn self_tested(
        mut open: impl FnMut() -> Result<D, PvrSwState>,
    ) -> Result<Self, PvrSwState> {
        let timeline = open()?;
        let release = {
            let mut test = open()?;
            pvr_sw_self_test(&mut test)?
        };
        Ok(Self::new(timeline, release))
    }

    /// The timeline's current value as last reported.
    #[cfg(test)]
    pub fn current(&self) -> u64 {
        self.current
    }

    /// Runs INC until the timeline reaches `target`, which must not be past
    /// the last point made.
    fn advance_to(&mut self, target: u64) -> io::Result<()> {
        while self.current < target {
            let value = self.timeline.inc()?;
            if value <= self.current {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "pvr-sw: INC reported {value}, not past the current value {}",
                        self.current
                    ),
                ));
            }
            self.current = value;
        }
        Ok(())
    }
}

impl<D: PvrSwDevice> FenceSource for PvrSwSource<D> {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        let (index, fd) = self.timeline.create()?;
        // The kernel made this point whatever was asked: teardown passes it.
        self.created = self.created.max(index);
        if index != u64::from(point) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "pvr-sw: the kernel gave point {index} where {point} was asked for (the \
                     timeline picks its points; they must stay dense from 1)"
                ),
            ));
        }
        Ok(fd)
    }

    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        self.advance_to(u64::from(point).min(self.created))
    }

    fn signal_all(&mut self) -> io::Result<()> {
        self.advance_to(self.created)
    }

    fn info_line(&self) -> Option<String> {
        Some(pvr_sw_info_line(self.first_point, self.release))
    }
}

/// The `PVR-SW-SOURCE` line printed after `FENCE-SOURCE pvr-sw
/// reason=opened` (design §8.1): the first point of the source's timeline
/// and the self-test's INC-to-status time.
pub fn pvr_sw_info_line(first_point: u64, release: Duration) -> String {
    format!(
        "PVR-SW-SOURCE first_point={first_point} release_ms={:.3}",
        release.as_secs_f64() * 1e3
    )
}

/// A simulated `pvrsrvkm` driver for the host tests of [`PvrSwSource`]:
/// every [`fake_pvr::FakePvr`] is one timeline of the shared
/// [`fake_pvr::Sim`]; fences are one end of a socket pair each, told apart
/// by inode, and follow the kernel's counting rules (design §3.3): points
/// from `first_index`, INC by one, `EPERM` with nothing pending, every fence
/// signalled when its timeline closes.
#[cfg(test)]
pub(crate) mod fake_pvr {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    pub const EPERM: i32 = 1;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Call {
        /// Timeline `t` opened.
        Open(usize),
        /// Timeline `t` made a fence at this point.
        Create(usize, u64),
        /// Timeline `t` advanced to this value.
        Inc(usize, u64),
        /// INC refused with `EPERM` (nothing pending): must never happen.
        IncRefused(usize),
        /// Timeline `t` closed.
        Close(usize),
    }

    pub struct Timeline {
        pub next: u64,
        pub current: u64,
        pub closed: bool,
        /// Fences: inode and point.
        pub fences: Vec<(u64, u64)>,
    }

    pub struct Sim {
        pub calls: Vec<Call>,
        pub timelines: Vec<Timeline>,
        /// The point the first fence of a timeline gets (1 in the kernel).
        pub first_index: u64,
        /// `create` fails with this errno.
        pub fail_create: Option<i32>,
        /// `inc` fails with this errno.
        pub fail_inc: Option<i32>,
        /// INC reports this value instead of the new current value.
        pub inc_reports: Option<u64>,
        /// INC advances but its fences are not seen to signal.
        pub inc_unseen: bool,
        /// Fences read as signalled from the start.
        pub signals_at_once: bool,
        /// A signalled fence reads this status instead of 1.
        pub end_status: i32,
    }

    impl Default for Sim {
        fn default() -> Self {
            Self {
                calls: Vec::new(),
                timelines: Vec::new(),
                first_index: 1,
                fail_create: None,
                fail_inc: None,
                inc_reports: None,
                inc_unseen: false,
                signals_at_once: false,
                end_status: 1,
            }
        }
    }

    impl Sim {
        /// Whether fence `ino` reads as signalled.
        pub fn signalled(&self, ino: u64) -> Option<bool> {
            self.timelines.iter().find_map(|t| {
                t.fences
                    .iter()
                    .find(|(i, _)| *i == ino)
                    .map(|(_, p)| t.closed || *p <= t.current)
            })
        }
        /// Timelines not closed.
        pub fn open_timelines(&self) -> Vec<usize> {
            (0..self.timelines.len())
                .filter(|&t| !self.timelines[t].closed)
                .collect()
        }
    }

    /// One open timeline of the simulated driver.
    pub struct FakePvr {
        pub sim: Rc<RefCell<Sim>>,
        pub id: usize,
    }

    /// The simulated driver; [`open`] opens timelines on it.
    pub fn new(sim: Sim) -> Rc<RefCell<Sim>> {
        Rc::new(RefCell::new(sim))
    }

    /// Opens a new timeline (`SwTimeline::open`).
    pub fn open(sim: &Rc<RefCell<Sim>>) -> FakePvr {
        let mut s = sim.borrow_mut();
        let id = s.timelines.len();
        let next = s.first_index;
        s.timelines.push(Timeline {
            next,
            current: next - 1,
            closed: false,
            fences: Vec::new(),
        });
        s.calls.push(Call::Open(id));
        FakePvr {
            sim: Rc::clone(sim),
            id,
        }
    }

    pub fn ino(fd: BorrowedFd<'_>) -> u64 {
        rustix::fs::fstat(fd).expect("fstat").st_ino
    }

    impl Drop for FakePvr {
        fn drop(&mut self) {
            let mut s = self.sim.borrow_mut();
            // The last close force-completes every pending fence.
            s.timelines[self.id].closed = true;
            s.calls.push(Call::Close(self.id));
        }
    }

    impl PvrSwDevice for FakePvr {
        fn create(&mut self) -> io::Result<(u64, OwnedFd)> {
            let mut s = self.sim.borrow_mut();
            if let Some(errno) = s.fail_create {
                return Err(io::Error::from_raw_os_error(errno));
            }
            let (fd, _) = std::os::unix::net::UnixStream::pair()?;
            let fd = OwnedFd::from(fd);
            let t = &mut s.timelines[self.id];
            let point = t.next;
            t.next += 1;
            t.fences.push((ino(fd.as_fd()), point));
            s.calls.push(Call::Create(self.id, point));
            Ok((point, fd))
        }
        fn inc(&mut self) -> io::Result<u64> {
            let mut s = self.sim.borrow_mut();
            if let Some(errno) = s.fail_inc {
                return Err(io::Error::from_raw_os_error(errno));
            }
            let t = &mut s.timelines[self.id];
            if t.current == t.next - 1 {
                s.calls.push(Call::IncRefused(self.id));
                return Err(io::Error::from_raw_os_error(EPERM));
            }
            t.current += 1;
            let value = t.current;
            s.calls.push(Call::Inc(self.id, value));
            Ok(s.inc_reports.unwrap_or(value))
        }
        fn wait_fence(&self, fence: BorrowedFd<'_>, _wait: Duration) -> io::Result<i32> {
            let s = self.sim.borrow();
            let signalled = s
                .signalled(ino(fence))
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            if s.signals_at_once || (signalled && !s.inc_unseen) {
                Ok(s.end_status)
            } else {
                Ok(0)
            }
        }
    }
}

// --- galcore (docs/fences/vendor-gpu-fence-sources-design.md §4, §5, §8.2, §8.5) ---

/// How long the self-test at open checks that a fresh fence is still
/// pending (a harness choice, as the pvr-sw, kbase and v3d ones).
pub const GALCORE_SELF_TEST_HOLD: Duration = Duration::from_millis(50);

/// How long the self-test at open gives a fence to signal after its signal
/// was set. The kernel signals inside the ioctl (design §4.4, `read from
/// source`), so this only covers scheduling (a harness choice; the real
/// time is `release_ms`, not measured before the first board run).
pub const GALCORE_RELEASE_WAIT: Duration = Duration::from_millis(100);

/// What opening, probing and self-testing `/dev/galcore` gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GalcoreState {
    /// `/dev/galcore` does not exist.
    NotPresent,
    /// Opening the node failed otherwise; `PermissionDenied` (the X2's node
    /// is root only) has its own reason.
    OpenError(io::ErrorKind),
    /// The `VERSION` probe matched neither known ABI (design §5.3).
    AbiUnknown,
    /// `CREATE_NATIVE_FENCE` answered a non-OK status.
    NoNativeFence,
    /// Another step failed (`version`, `hw-type`, `create`,
    /// `native-fence`, `signal`, `destroy`).
    SetupFailed(composition_fd::galcore::Step),
    /// The self-test failed: `hold`, `release` or `status`.
    SelfTestFailed(&'static str),
    /// The node opened, its ABI is known and the self-test held, released
    /// and signalled a fence.
    Opened,
}

/// Picks the `galcore` source. Every state but [`GalcoreState::Opened`] is
/// no source, with the reason of design §8.2; nothing is loaded or
/// configured to make one.
pub fn choose_galcore(state: GalcoreState) -> Choice {
    let kind = |kind: io::ErrorKind| format!("{kind:?}").to_lowercase();
    match state {
        GalcoreState::Opened => Choice::Galcore,
        GalcoreState::NotPresent => none("galcore-not-present"),
        GalcoreState::OpenError(io::ErrorKind::PermissionDenied) => {
            none("galcore-permission-denied")
        }
        GalcoreState::OpenError(io::ErrorKind::NotFound) => none("galcore-not-present"),
        GalcoreState::OpenError(k) => none(format!("galcore-open-failed-{}", kind(k))),
        GalcoreState::AbiUnknown => none("galcore-abi-unknown"),
        GalcoreState::NoNativeFence => none("galcore-no-native-fence"),
        GalcoreState::SetupFailed(step) => none(format!("galcore-setup-failed-{}", step.as_str())),
        GalcoreState::SelfTestFailed(what) => none(format!("galcore-self-test-failed-{what}")),
    }
}

/// The state a failed step of [`composition_fd::galcore::Galcore`] stops
/// at: `open` with `NotFound` is [`GalcoreState::NotPresent`], with another
/// error [`GalcoreState::OpenError`]; a `VERSION` probe that matched no ABI
/// is [`GalcoreState::AbiUnknown`]; `CREATE_NATIVE_FENCE` with a non-OK
/// status is [`GalcoreState::NoNativeFence`]; every other failure is
/// [`GalcoreState::SetupFailed`] with its step.
pub fn galcore_state_of(error: &composition_fd::galcore::GalcoreError) -> GalcoreState {
    use composition_fd::galcore::Step;
    match error.step {
        Step::Open => match error.os_error().map(io::Error::kind) {
            Some(io::ErrorKind::NotFound) => GalcoreState::NotPresent,
            Some(k) => GalcoreState::OpenError(k),
            None => GalcoreState::SetupFailed(Step::Open),
        },
        _ if error.is_abi_unknown() => GalcoreState::AbiUnknown,
        Step::NativeFence if error.status().is_some() => GalcoreState::NoNativeFence,
        step => GalcoreState::SetupFailed(step),
    }
}

/// Opens the `galcore` device with `open` (on the board
/// [`open_galcore_device`] and the self-test); never loads or configures
/// anything. Returns the choice and, if it opened, what `open` gave.
pub fn open_galcore<S>(open: impl FnOnce() -> Result<S, GalcoreState>) -> (Choice, Option<S>) {
    let state = match open() {
        Ok(device) => return (choose_galcore(GalcoreState::Opened), Some(device)),
        // An opener that says "opened" without a device is no source.
        Err(GalcoreState::Opened) => GalcoreState::NotPresent,
        Err(state) => state,
    };
    (choose_galcore(state), None)
}

/// One `/dev/galcore` client after its ABI and `hardwareType` probes
/// (design §4.2, §5.2): the real [`composition_fd::galcore::Galcore`] on
/// the board, a fake in the tests. Dropping it closes the fd; the driver
/// then destroys the client's signals but **does not signal a fence whose
/// signal is unset** (design §4.6), so every signal with a fence must be
/// set first.
pub trait GalcoreDevice {
    /// `USER_SIGNAL` `CREATE` (manual reset): a new signal id.
    fn create_signal(&self) -> Result<i32, composition_fd::galcore::GalcoreError>;
    /// `CREATE_NATIVE_FENCE` on `id`: its `sync_file`. Only while the
    /// signal is unset, and only once per signal (design §4.2).
    fn native_fence(&self, id: i32) -> Result<OwnedFd, composition_fd::galcore::GalcoreError>;
    /// `USER_SIGNAL` `SIGNAL` with `state = 1`: signals the fence of `id`
    /// inside the ioctl.
    fn set_signal(&self, id: i32) -> Result<(), composition_fd::galcore::GalcoreError>;
    /// `USER_SIGNAL` `DESTROY` on `id`.
    fn destroy_signal(&self, id: i32) -> Result<(), composition_fd::galcore::GalcoreError>;
    /// The ABI the `VERSION` probe found.
    fn abi(&self) -> composition_fd::galcore::Abi;
    /// `major.minor.patch` of the `VERSION` reply.
    fn version(&self) -> (i32, i32, i32);
    /// The build number of the `VERSION` reply.
    fn build(&self) -> u32;
    /// The `hardwareType` that answered the probe.
    fn hw_type(&self) -> u32;
    /// Waits up to `wait` for `fence` to end and returns its `sync_file`
    /// status (1 signalled, negative an error, 0 still pending). The default
    /// polls the fd and reads the status with
    /// `composition_fd::sync_file::file_info`.
    fn wait_fence(&self, fence: BorrowedFd<'_>, wait: Duration) -> io::Result<i32> {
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

impl<T: composition_fd::galcore::Ioctl> GalcoreDevice for composition_fd::galcore::Galcore<T> {
    fn create_signal(&self) -> Result<i32, composition_fd::galcore::GalcoreError> {
        self.user_signal_create()
    }
    fn native_fence(&self, id: i32) -> Result<OwnedFd, composition_fd::galcore::GalcoreError> {
        composition_fd::galcore::Galcore::native_fence(self, id)
    }
    fn set_signal(&self, id: i32) -> Result<(), composition_fd::galcore::GalcoreError> {
        self.user_signal_set(id)
    }
    fn destroy_signal(&self, id: i32) -> Result<(), composition_fd::galcore::GalcoreError> {
        self.user_signal_destroy(id)
    }
    fn abi(&self) -> composition_fd::galcore::Abi {
        composition_fd::galcore::Galcore::abi(self)
    }
    fn version(&self) -> (i32, i32, i32) {
        composition_fd::galcore::Galcore::version(self)
    }
    fn build(&self) -> u32 {
        composition_fd::galcore::Galcore::build(self)
    }
    fn hw_type(&self) -> u32 {
        composition_fd::galcore::Galcore::hw_type(self)
    }
}

/// Opens `path` ([`composition_fd::galcore::Galcore::open`]: read-write,
/// the `VERSION` probe of design §5.3, then the `hardwareType` probe). The
/// opener the board's `--fence-source galcore` hands to
/// [`GalcoreSource::self_tested`] (`crate::fences::open_galcore_source`).
pub fn open_galcore_device(
    path: &std::path::Path,
) -> Result<composition_fd::galcore::Galcore, GalcoreState> {
    composition_fd::galcore::Galcore::open(path).map_err(|e| galcore_state_of(&e))
}

/// Sets, then destroys, `id`, ignoring failures: the clean-up of a signal
/// whose fence is not handed out (setting first, so that a fence the kernel
/// may have made is never left unsignalled).
fn galcore_discard<D: GalcoreDevice>(device: &D, id: i32) {
    let _ = device.set_signal(id);
    let _ = device.destroy_signal(id);
}

/// The self-test at open (design §8.2), on a signal of its own: the fence
/// made on a fresh signal must still be pending after
/// [`GALCORE_SELF_TEST_HOLD`], and after the signal is set end with status
/// 1 within [`GALCORE_RELEASE_WAIT`]; then the signal is destroyed. Returns
/// the time from just before the set to the status read. A failed create,
/// native fence or destroy is that step's state ([`galcore_state_of`]); a
/// fence that is not pending is `hold`, a set that fails or a fence still
/// pending after it is `release`, and an error status or a status that
/// cannot be read is `status`. On every failure the signal is set and
/// destroyed before this returns.
pub fn galcore_self_test<D: GalcoreDevice>(device: &D) -> Result<Duration, GalcoreState> {
    let id = device.create_signal().map_err(|e| galcore_state_of(&e))?;
    let fence = match device.native_fence(id) {
        Ok(fence) => fence,
        Err(e) => {
            galcore_discard(device, id);
            return Err(galcore_state_of(&e));
        }
    };
    let fail = |what: &'static str| {
        galcore_discard(device, id);
        Err(GalcoreState::SelfTestFailed(what))
    };
    match device.wait_fence(fence.as_fd(), GALCORE_SELF_TEST_HOLD) {
        Ok(0) => {}
        Ok(1) => return fail("hold"),
        Ok(_) | Err(_) => return fail("status"),
    }
    let start = Instant::now();
    if device.set_signal(id).is_err() {
        return fail("release");
    }
    let release = match device.wait_fence(fence.as_fd(), GALCORE_RELEASE_WAIT) {
        Ok(1) => start.elapsed(),
        Ok(0) => return fail("release"),
        Ok(_) | Err(_) => return fail("status"),
    };
    device
        .destroy_signal(id)
        .map_err(|e| galcore_state_of(&e))?;
    Ok(release)
}

/// Where [`GalcoreSource`] writes its `galcore_fence` records (on the
/// board, standard output: the harness log).
pub type GalcoreLog = Box<dyn FnMut(&str)>;

/// The record [`GalcoreSource`] prints for every fence it makes, before the
/// fence is used (design §4.6): what `galcore-release` needs after a kill.
pub fn galcore_fence_record(point: u32, signal_id: i32) -> String {
    format!("galcore_fence point={point} signal_id={signal_id}")
}

/// galcore user-signal native fences as a [`FenceSource`] (design §4, §5).
/// **A fence the harness sets from the CPU, not a GPU job fence.**
///
/// One fresh user signal per point: `create(p)` makes the signal, makes its
/// one native fence while it is still unset (`CREATE_NATIVE_FENCE` on a set
/// signal gives no fence, and a second fence on a signal detaches the
/// first), then logs a [`galcore_fence_record`] before handing the fence
/// out. `signal_to(p)` sets, then destroys, every pending signal of a point
/// `<= p`, in order; [`FenceSource::signal_all`] and dropping the source do
/// the same for every pending signal, before the device closes. A signal
/// whose set failed stays pending and is tried again by the next
/// `signal_all` (and on drop).
///
/// No timer ends a fence ([`FenceSource::hold_limit_ms`] is `None`) and it
/// cannot end a fence with an error ([`FenceSource::fail`] is the default
/// `Ok(None)`): F3a stays BLOCKED. **Not crash-safe**: a holder killed
/// between a create and its signal leaves a fence that never signals until
/// `galcore-release` sets its id ([`run_galcore_release`]).
pub struct GalcoreSource<D: GalcoreDevice> {
    device: D,
    /// Points made and not yet released, with their signal ids, in order.
    pending: Vec<(u32, i32)>,
    /// The highest point asked for.
    last: u32,
    /// The self-test's set-to-status time.
    release: Duration,
    /// Where the `galcore_fence` records go (the harness log, standard
    /// output, on the board).
    log: GalcoreLog,
}

impl<D: GalcoreDevice> GalcoreSource<D> {
    /// A source on `device` with the self-test's `release` time, logging
    /// its records with `log`; no self-test (the tests).
    pub fn new(device: D, release: Duration, log: GalcoreLog) -> Self {
        Self {
            device,
            pending: Vec::new(),
            last: 0,
            release,
            log,
        }
    }

    /// Runs the self-test ([`galcore_self_test`]) on its own signal of
    /// `device`, then gives the source. The state the self-test stops at,
    /// or the source; on a failure the device is closed.
    pub fn self_tested(device: D, log: GalcoreLog) -> Result<Self, GalcoreState> {
        let release = galcore_self_test(&device)?;
        Ok(Self::new(device, release, log))
    }

    /// The signal ids still pending, in point order.
    #[cfg(test)]
    pub fn pending_ids(&self) -> Vec<i32> {
        self.pending.iter().map(|&(_, id)| id).collect()
    }

    /// Sets, then destroys, every pending signal of a point `<= upto` (all
    /// of them for `None`), in order, going on past failures; the first
    /// error. A signal whose set failed stays pending; one whose destroy
    /// failed does not (it is set: its fence has signalled, and closing the
    /// device destroys it).
    fn release(&mut self, upto: Option<u32>) -> io::Result<()> {
        let mut first_error: Option<io::Error> = None;
        let mut kept = Vec::new();
        for (point, id) in std::mem::take(&mut self.pending) {
            if upto.is_some_and(|upto| point > upto) {
                kept.push((point, id));
                continue;
            }
            match self.device.set_signal(id) {
                Ok(()) => {
                    if let Err(e) = self.device.destroy_signal(id) {
                        first_error.get_or_insert(e.into());
                    }
                }
                Err(e) => {
                    first_error.get_or_insert(e.into());
                    kept.push((point, id));
                }
            }
        }
        self.pending = kept;
        first_error.map_or(Ok(()), Err)
    }
}

impl<D: GalcoreDevice> FenceSource for GalcoreSource<D> {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        if point <= self.last {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "galcore: point {point} is not after the last point {} asked for",
                    self.last
                ),
            ));
        }
        self.last = point;
        let id = self.device.create_signal()?;
        let fence = match self.device.native_fence(id) {
            Ok(fence) => fence,
            Err(e) => {
                galcore_discard(&self.device, id);
                return Err(e.into());
            }
        };
        self.pending.push((point, id));
        (self.log)(&galcore_fence_record(point, id));
        Ok(fence)
    }

    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        self.release(Some(point))
    }

    fn signal_all(&mut self) -> io::Result<()> {
        self.release(None)
    }

    fn info_line(&self) -> Option<String> {
        Some(galcore_info_line(
            self.device.abi(),
            self.device.version(),
            self.device.build(),
            self.device.hw_type(),
            self.release,
        ))
    }
}

impl<D: GalcoreDevice> Drop for GalcoreSource<D> {
    fn drop(&mut self) {
        // Before the device closes: closing does not signal an unset fence.
        let _ = self.release(None);
    }
}

/// The `GALCORE-SOURCE` line printed after `FENCE-SOURCE galcore
/// reason=opened` (design §8.2): the ABI, the `VERSION` reply, the
/// `hardwareType` that answered and the self-test's set-to-status time.
pub fn galcore_info_line(
    abi: composition_fd::galcore::Abi,
    version: (i32, i32, i32),
    build: u32,
    hw_type: u32,
    release: Duration,
) -> String {
    let (major, minor, patch) = version;
    format!(
        "GALCORE-SOURCE abi={} version={major}.{minor}.{patch} build={build} hw_type={hw_type} \
         release_ms={:.3}",
        abi.name(),
        release.as_secs_f64() * 1e3
    )
}

/// `key=value` fields that say why a galcore step failed, without free
/// text: `step=<step>` and one of `status=<n>`, `errno=<n>`,
/// `error=<kind>`, `cause=abi-unknown` or `cause=no-descriptor`.
pub fn galcore_error_fields(error: &composition_fd::galcore::GalcoreError) -> String {
    use composition_fd::galcore::Cause;
    let why = match &error.cause {
        Cause::Status(s) => format!("status={s}"),
        Cause::Os(e) => match e.raw_os_error() {
            Some(errno) => format!("errno={errno}"),
            None => format!("error={}", format!("{:?}", e.kind()).to_lowercase()),
        },
        Cause::AbiUnknown { .. } => "cause=abi-unknown".to_string(),
        Cause::NoDescriptor => "cause=no-descriptor".to_string(),
        Cause::Untouched(field) => format!("cause=untouched field={field}"),
    };
    format!("step={} {why}", error.step.as_str())
}

/// `drm-harness galcore-release` (design §4.6, §8.5): opens the device at
/// `path` with `open` and sets each of `ids` in order, going on past
/// failures. Only sets: never destroys an id, since it did not create
/// them. `out` gets one line per id,
/// `galcore_release signal_id=<id> result=set` or `result=failed
/// <`[`galcore_error_fields`]`>`, or, if the device does not open, the one
/// line `galcore_release result=open-failed reason=<galcore reason>
/// <fields>`. True when every id was set.
pub fn run_galcore_release<D: GalcoreDevice>(
    path: &std::path::Path,
    ids: &[i32],
    open: impl FnOnce(&std::path::Path) -> Result<D, composition_fd::galcore::GalcoreError>,
    out: &mut dyn FnMut(&str),
) -> bool {
    let device = match open(path) {
        Ok(device) => device,
        Err(e) => {
            let reason = match choose_galcore(galcore_state_of(&e)) {
                Choice::None { reason } => reason,
                _ => "galcore-open-failed".to_string(),
            };
            out(&format!(
                "galcore_release result=open-failed reason={reason} {}",
                galcore_error_fields(&e)
            ));
            return false;
        }
    };
    let mut all = true;
    for &id in ids {
        match device.set_signal(id) {
            Ok(()) => out(&format!("galcore_release signal_id={id} result=set")),
            Err(e) => {
                all = false;
                out(&format!(
                    "galcore_release signal_id={id} result=failed {}",
                    galcore_error_fields(&e)
                ));
            }
        }
    }
    all
}

// --- galcore-abi-probe (design §4.3, §5.3, §9): read-only ---

/// The first size of the `galcore-abi-probe` size scan.
pub const GALCORE_SCAN_MIN: usize = 64;
/// The step of the size scan (both known `sizeof(gcsHAL_INTERFACE)` are
/// multiples of 8: the struct holds `u64` members).
pub const GALCORE_SCAN_STEP: usize = 8;
/// The default last size of the size scan.
pub const GALCORE_SCAN_DEFAULT_MAX: usize = 512;
/// Sizes always scanned, whatever `--max-size`: the ST host-compile
/// `sizeof` and the NXP host-compile full size (design §4.3, §5.3).
pub const GALCORE_SCAN_CANDIDATES: [usize; 2] = [376, 384];

/// Which checks of `galcore-abi-probe` run after the `VERSION` probe,
/// which always runs (every other check needs its ABI).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GalcoreProbeChecks {
    /// The NXP-form refusal side-effect check (ST build only).
    pub refusal: bool,
    /// The `VERSION` size scan.
    pub size_scan: bool,
    /// The `hardwareType` report.
    pub hw_type: bool,
}

impl GalcoreProbeChecks {
    /// Every check.
    pub const ALL: GalcoreProbeChecks = GalcoreProbeChecks {
        refusal: true,
        size_scan: true,
        hw_type: true,
    };

    /// Parses a `--checks` list: comma-separated `refusal`, `size-scan`,
    /// `hw-type` or `all`; at least one.
    pub fn parse(list: &str) -> Result<GalcoreProbeChecks, String> {
        let mut checks = GalcoreProbeChecks {
            refusal: false,
            size_scan: false,
            hw_type: false,
        };
        for name in list.split(',') {
            match name {
                "all" => checks = GalcoreProbeChecks::ALL,
                "refusal" => checks.refusal = true,
                "size-scan" => checks.size_scan = true,
                "hw-type" => checks.hw_type = true,
                other => {
                    return Err(format!(
                        "galcore-abi-probe: --checks: expected refusal, size-scan, hw-type or all, got '{other}'"
                    ))
                }
            }
        }
        Ok(checks)
    }
}

/// What `drm-harness galcore-abi-probe` was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GalcoreAbiProbe {
    /// The galcore device.
    pub device: std::path::PathBuf,
    /// The checks after the `VERSION` probe.
    pub checks: GalcoreProbeChecks,
    /// The last size of the stepped size scan.
    pub max_size: usize,
}

/// The sizes the scan sends, ascending, each once:
/// [`GALCORE_SCAN_MIN`]`..=max` in [`GALCORE_SCAN_STEP`] steps, plus
/// [`GALCORE_SCAN_CANDIDATES`].
pub fn galcore_scan_sizes(max: usize) -> Vec<usize> {
    let mut sizes: Vec<usize> = (GALCORE_SCAN_MIN..=max)
        .step_by(GALCORE_SCAN_STEP)
        .collect();
    sizes.extend(GALCORE_SCAN_CANDIDATES);
    sizes.sort_unstable();
    sizes.dedup();
    sizes
}

/// `ret=-1 errno=<n>` (or `error=<kind>`) for a refused call; `ret=0
/// status=<n> version=<maj.min.patch> build=<n>` for an answered one.
pub fn galcore_reply_fields(reply: &composition_fd::galcore::VersionReply) -> String {
    use composition_fd::galcore::VersionReply;
    match reply {
        VersionReply::Refused {
            errno: Some(errno), ..
        } => format!("ret=-1 errno={errno}"),
        VersionReply::Refused { errno: None, kind } => {
            format!("ret=-1 error={}", format!("{kind:?}").to_lowercase())
        }
        VersionReply::Answered { status, version } => format!(
            "ret=0 status={status} version={}.{}.{} build={}",
            version.major, version.minor, version.patch, version.build
        ),
    }
}

/// What the accepted sizes of a scan say about `sizeof(gcsHAL_INTERFACE)`,
/// an inference from accepted sizes, not a reading of the struct:
/// `inference=none` (nothing accepted), `inference=exact sizeof=<n>` (one
/// size accepted: the ST rule, exactly the sizeof), `inference=upper-bound
/// sizeof=<n>` (every scanned size up to `n` accepted and none above, `n`
/// below the scan's last size: the NXP rule, any size up to the sizeof),
/// `inference=open-ended` (accepted up to the scan's last size: raise
/// `--max-size`) or `inference=irregular` (any other pattern).
pub fn galcore_scan_inference(sizes: &[usize], accepted: &[bool]) -> String {
    let taken: Vec<usize> = sizes
        .iter()
        .zip(accepted)
        .filter(|(_, &a)| a)
        .map(|(&s, _)| s)
        .collect();
    // Accepted exactly the first `taken.len()` scanned sizes.
    let prefix = accepted.iter().take(taken.len()).all(|&a| a);
    match taken.as_slice() {
        [] => "inference=none".to_string(),
        _ if taken.len() == sizes.len() => "inference=open-ended".to_string(),
        [one] => format!("inference=exact sizeof={one}"),
        [.., last] if prefix => format!("inference=upper-bound sizeof={last}"),
        _ => "inference=irregular".to_string(),
    }
}

/// The accepted sizes as runs of scanned sizes [`GALCORE_SCAN_STEP`]
/// apart: `376`, `64..=384`, `64..=256,376..=384`; `-` when none.
pub fn galcore_size_runs(sizes: &[usize], accepted: &[bool]) -> String {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (&size, _) in sizes.iter().zip(accepted).filter(|(_, &a)| a) {
        match runs.last_mut() {
            Some((_, end)) if size - *end == GALCORE_SCAN_STEP => *end = size,
            _ => runs.push((size, size)),
        }
    }
    if runs.is_empty() {
        return "-".to_string();
    }
    runs.iter()
        .map(|&(a, b)| {
            if a == b {
                a.to_string()
            } else {
                format!("{a}..={b}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// `drm-harness galcore-abi-probe` (design §4.3, §5.3, §9): opens the
/// device at `options.device` with `open` (no probe; on the board
/// [`composition_fd::galcore::Device::open`]) and measures, read-only, what
/// design §9 leaves `not measured`. It sends only `VERSION` and
/// `USER_SIGNAL` `CREATE`/`DESTROY`: no GPU command, no native fence, no
/// debugfs, no DRM device. Every line starts `galcore_abi_probe`; in order:
///
/// 1. `check=version`: one line per form sent (`form=<abi> size=<n>` and
///    [`galcore_reply_fields`]) in the probe order of design §5.3 (the ST
///    form only if the NXP form was refused), then `result=<abi>` or
///    `result=abi-unknown`, which ends the probe (nothing more is sent).
/// 2. `check=refusal` (ST build only; `result=not-applicable` on the NXP
///    build, which is never sent the ST form): the ST form (`step=st-before`),
///    the marker `mark=dmesg-before-nxp-form`, the NXP form with the
///    `status` sentinel preset (`step=nxp-form ... untouched=<yes|no>`,
///    whether the buffer came back as sent), `mark=dmesg-after-nxp-form`,
///    the ST form again (`step=st-after`), then
///    `result=no-side-effect|side-effect|not-refused refused=<yes|no>
///    same_reply=<yes|no> usable=<yes|no> untouched=<yes|no>`.
/// 3. `check=size-scan`: one `size=<n>` line per size of
///    [`galcore_scan_sizes`], the reply read at the found ABI's offsets;
///    then `result=done sizes=<count> accepted=<runs>` and
///    [`galcore_scan_inference`].
/// 4. `check=hw-type`: one line per `hardwareType` of
///    [`composition_fd::galcore::HW_TYPE_PROBE_ORDER`] (both are tried),
///    `hw_type=<n> create=ok signal_id=<id> destroy=ok|failed ...` or
///    `create=failed ...` (`cause=untouched field=status|id` when the
///    driver left a preset sentinel: a silent rejection); then `result=answered answered=<first that
///    answered> answering=<list>` or `result=none`. Every created signal is
///    destroyed.
///
/// The last line is `galcore_abi_probe result=done abi=<abi>` or
/// `result=failed abi=<abi|unknown>` (or `result=open-failed ...` alone).
/// True when the ABI is known, the refusal check (if run) saw no side
/// effect, a `hardwareType` answered (if run) and every destroy succeeded.
pub fn run_galcore_abi_probe<T: composition_fd::galcore::Ioctl>(
    options: &GalcoreAbiProbe,
    open: impl FnOnce(&std::path::Path) -> io::Result<T>,
    out: &mut dyn FnMut(&str),
) -> bool {
    use composition_fd::galcore::{self as gc, Abi};
    const P: &str = "galcore_abi_probe";
    let dev = match open(&options.device) {
        Ok(dev) => dev,
        Err(e) => {
            let why = match e.raw_os_error() {
                Some(errno) => format!("errno={errno}"),
                None => format!("error={}", format!("{:?}", e.kind()).to_lowercase()),
            };
            out(&format!("{P} result=open-failed {why}"));
            return false;
        }
    };

    // 1. VERSION, in the probe order of design §5.3.
    let mut lines = Vec::new();
    let found = gc::probe_abi_with(&dev, |abi, reply| {
        lines.push(format!(
            "{P} check=version form={} size={} {}",
            abi.name(),
            abi.buffer_size(),
            galcore_reply_fields(reply)
        ));
    });
    for line in &lines {
        out(line);
    }
    let abi = match found {
        Ok((abi, _)) => {
            out(&format!("{P} check=version result={}", abi.name()));
            abi
        }
        Err(_) => {
            out(&format!("{P} check=version result=abi-unknown"));
            out(&format!("{P} result=failed abi=unknown"));
            return false;
        }
    };
    let mut ok = true;
    let yes = |b: bool| if b { "yes" } else { "no" };

    // 2. The NXP-form refusal, ST build only.
    if options.checks.refusal {
        if abi == Abi::St6_4_21 {
            let send = |step: &str, form: Abi, out: &mut dyn FnMut(&str)| {
                let reply = gc::send_version(&dev, form);
                out(&format!(
                    "{P} check=refusal step={step} size={} {}",
                    form.buffer_size(),
                    galcore_reply_fields(&reply)
                ));
                reply
            };
            let before = send("st-before", Abi::St6_4_21, out);
            out(&format!("{P} check=refusal mark=dmesg-before-nxp-form"));
            // The NXP form with the status sentinel preset: a refusal must
            // leave the whole buffer as sent.
            let (nxp, untouched) = gc::send_version_preset(&dev, Abi::Nxp6_4_11);
            out(&format!(
                "{P} check=refusal step=nxp-form size={} {} untouched={}",
                Abi::Nxp6_4_11.buffer_size(),
                galcore_reply_fields(&nxp),
                yes(untouched)
            ));
            out(&format!("{P} check=refusal mark=dmesg-after-nxp-form"));
            let after = send("st-after", Abi::St6_4_21, out);
            let refused = !nxp.accepted();
            let same = before == after;
            let usable = after.is_version_of(Abi::St6_4_21);
            let result = if !refused {
                "not-refused"
            } else if same && usable && untouched {
                "no-side-effect"
            } else {
                "side-effect"
            };
            ok &= result == "no-side-effect";
            out(&format!(
                "{P} check=refusal result={result} refused={} same_reply={} usable={} \
                 untouched={}",
                yes(refused),
                yes(same),
                yes(usable),
                yes(untouched)
            ));
        } else {
            out(&format!(
                "{P} check=refusal result=not-applicable abi={}",
                abi.name()
            ));
        }
    }

    // 3. The size scan.
    if options.checks.size_scan {
        let sizes = galcore_scan_sizes(options.max_size);
        let mut accepted = Vec::with_capacity(sizes.len());
        for &size in &sizes {
            match gc::send_version_sized(&dev, abi, size) {
                Ok(reply) => {
                    out(&format!(
                        "{P} check=size-scan size={size} {}",
                        galcore_reply_fields(&reply)
                    ));
                    accepted.push(reply.accepted());
                }
                Err(_) => {
                    // Out of composition-fd's bounds: not sent.
                    out(&format!("{P} check=size-scan size={size} not-sent"));
                    accepted.push(false);
                }
            }
        }
        out(&format!(
            "{P} check=size-scan result=done sizes={} accepted={} {}",
            sizes.len(),
            galcore_size_runs(&sizes, &accepted),
            galcore_scan_inference(&sizes, &accepted)
        ));
    }

    // 4. The hardwareType that answers USER_SIGNAL.
    if options.checks.hw_type {
        let mut answering = Vec::new();
        for hw_type in gc::HW_TYPE_PROBE_ORDER {
            let attempt = gc::try_hw_type(&dev, abi, hw_type);
            let line = match (&attempt.create, &attempt.destroy) {
                (Ok(id), Some(Ok(()))) => format!("create=ok signal_id={id} destroy=ok"),
                (Ok(id), Some(Err(e))) => {
                    ok = false;
                    format!(
                        "create=ok signal_id={id} destroy=failed {}",
                        galcore_error_fields(e)
                    )
                }
                (Ok(id), None) => {
                    ok = false;
                    format!("create=ok signal_id={id} destroy=not-sent")
                }
                (Err(e), _) => format!("create=failed {}", galcore_error_fields(e)),
            };
            if attempt.answered() {
                answering.push(hw_type.to_string());
            }
            out(&format!("{P} check=hw-type hw_type={hw_type} {line}"));
        }
        if let Some(first) = answering.first() {
            out(&format!(
                "{P} check=hw-type result=answered answered={first} answering={}",
                answering.join(",")
            ));
        } else {
            ok = false;
            out(&format!("{P} check=hw-type result=none"));
        }
    }

    out(&format!(
        "{P} result={} abi={}",
        if ok { "done" } else { "failed" },
        abi.name()
    ));
    ok
}

/// A simulated galcore driver for the host tests of [`GalcoreSource`] and
/// `galcore-release`: every [`fake_galcore::FakeGalcore`] is one client of
/// the shared [`fake_galcore::Sim`], whose signal ids are global as the
/// driver's (design §4.6). Fences are one end of a socket pair each, told
/// apart by inode, and follow the driver's rules (design §4.2, §4.6): a
/// fence on a set signal is not made, a second fence on a signal detaches
/// the first (which then never signals), setting a signal signals its
/// fence, and closing a client does **not** signal an unset fence.
#[cfg(test)]
pub(crate) mod fake_galcore {
    use super::*;
    use composition_fd::galcore::{Abi, Cause, GalcoreError, Step};
    use std::cell::RefCell;
    use std::rc::Rc;

    /// `gcvSTATUS_INVALID_ARGUMENT`, the status of a set on an unknown id.
    pub const INVALID_ARGUMENT: i32 = -1;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Call {
        /// Client `c` made signal `id`.
        Create(usize, i32),
        /// Client `c` made a fence on `id`.
        Fence(usize, i32),
        /// Client `c` set `id`.
        Set(usize, i32),
        /// Client `c` destroyed `id`.
        Destroy(usize, i32),
        /// A native fence asked for on a set signal: must never happen.
        FenceOnSet(i32),
        /// A second fence asked for on a signal: must never happen.
        SecondFence(i32),
        /// Client `c` closed.
        Close(usize),
    }

    /// How a step fails.
    #[derive(Clone, Copy, Debug)]
    pub enum Fail {
        Os(i32),
        Status(i32),
        NoDescriptor,
    }

    impl Fail {
        fn error(self, step: Step) -> GalcoreError {
            let cause = match self {
                Fail::Os(errno) => Cause::Os(io::Error::from_raw_os_error(errno)),
                Fail::Status(s) => Cause::Status(s),
                Fail::NoDescriptor => Cause::NoDescriptor,
            };
            GalcoreError { step, cause }
        }
    }

    pub struct Signal {
        pub id: i32,
        pub owner: usize,
        pub set: bool,
        pub destroyed: bool,
        /// The fence's inode; `None` before a fence or once detached.
        pub fence: Option<u64>,
    }

    pub struct Sim {
        pub calls: Vec<Call>,
        pub signals: Vec<Signal>,
        pub next_id: i32,
        pub clients: usize,
        pub closed: Vec<usize>,
        pub abi: Abi,
        pub version: (i32, i32, i32),
        pub build: u32,
        pub hw_type: u32,
        pub fail_create: Option<Fail>,
        pub fail_fence: Option<Fail>,
        /// `set` fails for these ids.
        pub fail_set: Vec<i32>,
        pub fail_destroy: Option<Fail>,
        /// A set signals the fence but it is not seen to.
        pub set_unseen: bool,
        /// Fences read as signalled from the start.
        pub signals_at_once: bool,
        /// A signalled fence reads this status instead of 1.
        pub end_status: i32,
    }

    impl Default for Sim {
        fn default() -> Self {
            Self {
                calls: Vec::new(),
                signals: Vec::new(),
                next_id: 1,
                clients: 0,
                closed: Vec::new(),
                // `abi`, `version`, `build` and `hw_type` are recorded board values:
                // docs/platform-capabilities.md, "galcore ABI" of the i.MX 8M Nano
                // (observed 2026-12-25), has the same ones. That row is newer than this
                // fake; the version and build were first taken for the Armadillo-X2
                // (docs/fences/vendor-gpu-fence-sources-design.md §4). The other values
                // of this fake are synthetic.
                abi: Abi::Nxp6_4_11,
                version: (6, 4, 11),
                build: 1190909,
                hw_type: 2,
                fail_create: None,
                fail_fence: None,
                fail_set: Vec::new(),
                fail_destroy: None,
                set_unseen: false,
                signals_at_once: false,
                end_status: 1,
            }
        }
    }

    impl Sim {
        /// Whether fence `ino` reads as signalled.
        pub fn signalled(&self, ino: u64) -> Option<bool> {
            self.signals
                .iter()
                .find(|s| s.fence == Some(ino))
                .map(|s| s.set)
        }
        /// Ids whose fence never signals: unset, whatever their client.
        pub fn orphans(&self) -> Vec<i32> {
            self.signals
                .iter()
                .filter(|s| s.fence.is_some() && !s.set)
                .map(|s| s.id)
                .collect()
        }
        /// The calls that change a signal (no opens or closes).
        pub fn actions(&self) -> Vec<Call> {
            self.calls
                .iter()
                .filter(|c| !matches!(c, Call::Close(_)))
                .cloned()
                .collect()
        }
        fn signal(&mut self, id: i32) -> Option<&mut Signal> {
            self.signals.iter_mut().find(|s| s.id == id && !s.destroyed)
        }
    }

    /// One client of the simulated driver.
    pub struct FakeGalcore {
        pub sim: Rc<RefCell<Sim>>,
        pub client: usize,
    }

    /// The simulated driver; [`open`] opens clients on it.
    pub fn new(sim: Sim) -> Rc<RefCell<Sim>> {
        Rc::new(RefCell::new(sim))
    }

    /// Opens a new client (`Galcore::open`).
    pub fn open(sim: &Rc<RefCell<Sim>>) -> FakeGalcore {
        let mut s = sim.borrow_mut();
        let client = s.clients;
        s.clients += 1;
        FakeGalcore {
            sim: Rc::clone(sim),
            client,
        }
    }

    pub fn ino(fd: BorrowedFd<'_>) -> u64 {
        rustix::fs::fstat(fd).expect("fstat").st_ino
    }

    impl Drop for FakeGalcore {
        fn drop(&mut self) {
            let mut s = self.sim.borrow_mut();
            // The process DB destroys the client's signals; an unset
            // fence stays unsignalled (design §4.6).
            for sig in s.signals.iter_mut().filter(|g| g.owner == self.client) {
                sig.destroyed = true;
            }
            s.closed.push(self.client);
            s.calls.push(Call::Close(self.client));
        }
    }

    impl GalcoreDevice for FakeGalcore {
        fn create_signal(&self) -> Result<i32, GalcoreError> {
            let mut s = self.sim.borrow_mut();
            if let Some(f) = s.fail_create {
                return Err(f.error(Step::Create));
            }
            let id = s.next_id;
            s.next_id += 1;
            s.signals.push(Signal {
                id,
                owner: self.client,
                set: false,
                destroyed: false,
                fence: None,
            });
            s.calls.push(Call::Create(self.client, id));
            Ok(id)
        }
        fn native_fence(&self, id: i32) -> Result<OwnedFd, GalcoreError> {
            let mut s = self.sim.borrow_mut();
            if let Some(f) = s.fail_fence {
                return Err(f.error(Step::NativeFence));
            }
            let (fd, _) = std::os::unix::net::UnixStream::pair().expect("socket pair");
            let fd = OwnedFd::from(fd);
            let client = self.client;
            let Some(sig) = s.signal(id) else {
                return Err(Fail::Status(INVALID_ARGUMENT).error(Step::NativeFence));
            };
            if sig.set {
                s.calls.push(Call::FenceOnSet(id));
                return Err(Fail::NoDescriptor.error(Step::NativeFence));
            }
            let second = sig.fence.is_some();
            // A second fence detaches the first, which never signals.
            sig.fence = Some(ino(fd.as_fd()));
            if second {
                s.calls.push(Call::SecondFence(id));
            }
            s.calls.push(Call::Fence(client, id));
            Ok(fd)
        }
        fn set_signal(&self, id: i32) -> Result<(), GalcoreError> {
            let mut s = self.sim.borrow_mut();
            if s.fail_set.contains(&id) {
                return Err(Fail::Os(22).error(Step::Signal));
            }
            // Global ids, no owner check (design §4.6). A destroyed signal
            // whose fence still holds it stays in the table.
            let client = self.client;
            let Some(sig) = s
                .signals
                .iter_mut()
                .find(|g| g.id == id && (!g.destroyed || (g.fence.is_some() && !g.set)))
            else {
                return Err(Fail::Status(INVALID_ARGUMENT).error(Step::Signal));
            };
            sig.set = true;
            s.calls.push(Call::Set(client, id));
            Ok(())
        }
        fn destroy_signal(&self, id: i32) -> Result<(), GalcoreError> {
            let mut s = self.sim.borrow_mut();
            if let Some(f) = s.fail_destroy {
                return Err(f.error(Step::Destroy));
            }
            let client = self.client;
            let Some(sig) = s.signal(id) else {
                return Err(Fail::Status(INVALID_ARGUMENT).error(Step::Destroy));
            };
            sig.destroyed = true;
            s.calls.push(Call::Destroy(client, id));
            Ok(())
        }
        fn abi(&self) -> Abi {
            self.sim.borrow().abi
        }
        fn version(&self) -> (i32, i32, i32) {
            self.sim.borrow().version
        }
        fn build(&self) -> u32 {
            self.sim.borrow().build
        }
        fn hw_type(&self) -> u32 {
            self.sim.borrow().hw_type
        }
        fn wait_fence(&self, fence: BorrowedFd<'_>, _wait: Duration) -> io::Result<i32> {
            let s = self.sim.borrow();
            let signalled = s
                .signalled(ino(fence))
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            if s.signals_at_once || (signalled && !s.set_unseen) {
                Ok(s.end_status)
            } else {
                Ok(0)
            }
        }
    }
}

/// A simulated v3d device for the host tests of [`V3dSource`] and the
/// `v3d-probe`: jobs are told apart by the inode of their `sync_file`
/// stand-in (one end of a socket pair), a job's chain runs out after
/// `empty + segments * segment(block)`, a release ends it after
/// `release_latency` (never when `None`: the CPU store is not seen) and a
/// stall after `stall_after` with `stall_status` (never when 0).
#[cfg(test)]
pub(crate) mod fake_v3d {
    use super::*;
    use composition_fd::v3d::{SetupError, SetupStep};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Call {
        HoldJob(u32, u32),
        Release(u32),
        Stall(u32),
        Retire(u32),
        Wait(u32, Duration),
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Gate {
        Hold,
        Released,
        Stalled,
    }

    pub struct Job {
        pub id: u32,
        ino: u64,
        block: u32,
        segments: u32,
        pub gate: Gate,
        /// Set once the fence ended: its status and when.
        pub ended: Option<(i32, Duration)>,
    }

    pub struct Sim {
        pub calls: Vec<Call>,
        pub jobs: Vec<Job>,
        pub gen: u32,
        pub empty: Duration,
        pub segment_4096: Duration,
        pub release_latency: Option<Duration>,
        pub stall_status: i32,
        pub stall_after: Duration,
        /// `hold_job` fails at this step (after the submit for `Export`).
        pub fail_step: Option<SetupStep>,
        /// The reset counter; `None` as on 6.12.
        pub resets: Option<u64>,
        pub params: Vec<(u32, u64)>,
    }

    impl Default for Sim {
        fn default() -> Self {
            Self {
                calls: Vec::new(),
                jobs: Vec::new(),
                gen: 71,
                empty: Duration::from_millis(1),
                segment_4096: Duration::from_micros(100),
                release_latency: Some(Duration::from_micros(120)),
                stall_status: -125,
                stall_after: Duration::from_millis(700),
                fail_step: None,
                resets: Some(0),
                params: vec![(8, 1), (11, 1), (12, 1)],
            }
        }
    }

    impl Sim {
        /// The run-out time of a job of `segments` segments of `block`.
        pub fn runout(&self, block: u32, segments: u32) -> Duration {
            self.empty + self.segment_4096.mul_f64(f64::from(block) / 4096.0) * segments
        }
        /// Ends job `id` now with `status` (a run-out, a reset).
        pub fn end(&mut self, id: u32, status: i32) {
            let job = self.jobs.iter_mut().find(|j| j.id == id).expect("job");
            job.ended = Some((status, Duration::ZERO));
        }
        /// The calls but the waits.
        pub fn actions(&self) -> Vec<Call> {
            self.calls
                .iter()
                .filter(|c| !matches!(c, Call::Wait(..)))
                .cloned()
                .collect()
        }
    }

    pub struct FakeV3d(pub Rc<RefCell<Sim>>);

    /// The fake's job token (not `Clone`, as `HoldJob`).
    #[derive(Debug)]
    pub struct FakeJob(pub u32);

    pub fn new(sim: Sim) -> (FakeV3d, Rc<RefCell<Sim>>) {
        let sim = Rc::new(RefCell::new(sim));
        (FakeV3d(Rc::clone(&sim)), sim)
    }

    fn ino(fd: BorrowedFd<'_>) -> io::Result<u64> {
        Ok(rustix::fs::fstat(fd).map_err(io::Error::from)?.st_ino)
    }

    impl V3dDevice for FakeV3d {
        type Job = FakeJob;
        fn gen(&self) -> u32 {
            self.0.borrow().gen
        }
        fn hold_job(
            &mut self,
            block_bytes: u32,
            segments: u32,
        ) -> Result<(FakeJob, OwnedFd), SetupError> {
            let mut sim = self.0.borrow_mut();
            sim.calls.push(Call::HoldJob(block_bytes, segments));
            let fail = |step| SetupError {
                step,
                error: io::Error::from_raw_os_error(rustix::io::Errno::INVAL.raw_os_error()),
            };
            match sim.fail_step {
                Some(SetupStep::Export) => {
                    // composition-fd releases and retires the submitted job.
                    let id = sim.jobs.len() as u32 + 1;
                    sim.calls.push(Call::Release(id));
                    sim.calls.push(Call::Retire(id));
                    return Err(fail(SetupStep::Export));
                }
                Some(step) => return Err(fail(step)),
                None => {}
            }
            let (fd, _) = std::os::unix::net::UnixStream::pair().map_err(|e| SetupError {
                step: SetupStep::Submit,
                error: e,
            })?;
            let fd = OwnedFd::from(fd);
            let id = sim.jobs.len() as u32 + 1;
            sim.jobs.push(Job {
                id,
                ino: ino(fd.as_fd()).expect("fstat"),
                block: block_bytes,
                segments,
                gate: Gate::Hold,
                ended: None,
            });
            Ok((FakeJob(id), fd))
        }
        fn release(&mut self, job: &FakeJob) {
            let mut sim = self.0.borrow_mut();
            sim.calls.push(Call::Release(job.0));
            let j = sim.jobs.iter_mut().find(|j| j.id == job.0).expect("job");
            j.gate = Gate::Released;
        }
        fn stall(&mut self, job: &FakeJob) {
            let mut sim = self.0.borrow_mut();
            sim.calls.push(Call::Stall(job.0));
            let j = sim.jobs.iter_mut().find(|j| j.id == job.0).expect("job");
            j.gate = Gate::Stalled;
        }
        fn retire(&mut self, job: FakeJob) {
            self.0.borrow_mut().calls.push(Call::Retire(job.0));
        }
        fn wait_fence(&self, fence: BorrowedFd<'_>, wait: Duration) -> io::Result<(i32, Duration)> {
            let ino = ino(fence)?;
            let mut guard = self.0.borrow_mut();
            let sim = &mut *guard;
            let at = sim
                .jobs
                .iter()
                .position(|j| j.ino == ino)
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            let id = sim.jobs[at].id;
            sim.calls.push(Call::Wait(id, wait));
            if let Some((status, _)) = sim.jobs[at].ended {
                return Ok((status, Duration::ZERO));
            }
            let (block, segments, gate) = {
                let j = &sim.jobs[at];
                (j.block, j.segments, j.gate)
            };
            let runout = sim.runout(block, segments);
            let end = match gate {
                Gate::Released => match sim.release_latency {
                    Some(latency) => Some((1, latency)),
                    None => (wait >= runout).then_some((1, runout)),
                },
                Gate::Hold => (wait >= runout).then_some((1, runout)),
                Gate::Stalled => (sim.stall_status != 0 && wait >= sim.stall_after)
                    .then_some((sim.stall_status, sim.stall_after)),
            };
            match end {
                Some((status, after)) => {
                    if gate == Gate::Stalled {
                        sim.resets = sim.resets.map(|r| r + 1);
                    }
                    sim.jobs[at].ended = Some((status, after));
                    Ok((status, after))
                }
                None => Ok((0, wait)),
            }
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
        for bad in ["VGEM", "vgem0", "v3d0"] {
            let e = Requested::parse(bad).unwrap_err();
            assert!(
                e.contains(
                    "auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none"
                ),
                "{e}"
            );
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
                e.contains(
                    "expected auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none"
                ),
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

    // --- v3d (docs/fences/v3d-producer-design.md §9.3, drm-harness 1-10) ---

    use super::fake_v3d::{self, Call as V3dCall, FakeV3d, Sim};

    /// The sizing the default simulated device calibrates to: 100 us per
    /// 4096-byte segment, so 150000 segments for 1.25 x 12000 ms.
    fn default_sizing() -> V3dSizing {
        V3dSizing {
            block_bytes: 4096,
            segments: 150_000,
            segment_us: 100.0,
            runout_ms: 15_000,
        }
    }

    fn v3d_with(sim: Sim) -> (V3dSource<FakeV3d>, Rc<RefCell<Sim>>) {
        let (dev, sim) = fake_v3d::new(sim);
        (
            V3dSource::with_sizing(dev, default_sizing(), Duration::from_micros(120)),
            sim,
        )
    }

    fn v3d() -> (V3dSource<FakeV3d>, Rc<RefCell<Sim>>) {
        v3d_with(Sim::default())
    }

    fn v3d_reason(state: V3dState) -> String {
        source_line(&choose_v3d(state))
    }

    #[test]
    fn v3d_parses_by_name_only_and_auto_never_picks_it() {
        assert_eq!(Requested::parse("v3d"), Ok(Requested::V3d));
        for bad in ["V3D", "v3d0", "vc4", "broadcom"] {
            let e = Requested::parse(bad).unwrap_err();
            assert!(
                e.contains(
                    "expected auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none"
                ),
                "{e}"
            );
        }
        assert_eq!(
            choose(Requested::V3d, true, NodeState::Opened),
            Choice::None {
                reason: "v3d-not-tried".into()
            }
        );
        assert_eq!(
            source_line(&choose(Requested::V3d, false, NodeState::Missing)),
            "FENCE-SOURCE none reason=v3d-not-tried"
        );
    }

    #[test]
    fn every_v3d_state_has_its_reason_line() {
        assert_eq!(choose_v3d(V3dState::Opened), Choice::V3d);
        assert_eq!(source_line(&Choice::V3d), "FENCE-SOURCE v3d reason=opened");
        for (state, reason) in [
            (V3dState::NotPresent, "v3d-not-present"),
            (
                V3dState::LookupError(io::ErrorKind::PermissionDenied),
                "v3d-lookup-failed-permissiondenied",
            ),
            (
                V3dState::OpenError(io::ErrorKind::PermissionDenied),
                "v3d-permission-denied",
            ),
            (
                V3dState::OpenError(io::ErrorKind::NotFound),
                "v3d-open-failed-notfound",
            ),
            (V3dState::NoSyncobj, "v3d-no-syncobj"),
            (V3dState::UnknownGen(33), "v3d-unknown-gen-33"),
            (
                V3dState::SetupFailed(V3dStep::GetParam),
                "v3d-setup-failed-get-param",
            ),
            (
                V3dState::SetupFailed(V3dStep::BoCreate),
                "v3d-setup-failed-bo-create",
            ),
            (
                V3dState::SetupFailed(V3dStep::BoOffset),
                "v3d-setup-failed-bo-offset",
            ),
            (
                V3dState::SetupFailed(V3dStep::Mmap),
                "v3d-setup-failed-mmap",
            ),
            (
                V3dState::SetupFailed(V3dStep::Syncobj),
                "v3d-setup-failed-syncobj",
            ),
            (
                V3dState::SetupFailed(V3dStep::Program),
                "v3d-setup-failed-program",
            ),
            (
                V3dState::CalibrationFailed("submit"),
                "v3d-calibration-failed-submit",
            ),
            (
                V3dState::CalibrationFailed("too-fast"),
                "v3d-calibration-failed-too-fast",
            ),
            (
                V3dState::SelfTestFailed("release"),
                "v3d-self-test-failed-release",
            ),
        ] {
            assert_eq!(
                v3d_reason(state),
                format!("FENCE-SOURCE none reason={reason}"),
                "{state:?}"
            );
        }
    }

    #[test]
    fn every_v3d_setup_step_maps_to_its_reason() {
        use composition_fd::v3d::{SetupError, SetupStep as S, UnknownGen};
        let reason = |step, kind: io::ErrorKind| match choose_v3d(v3d_state_of(
            step,
            &io::Error::from(kind),
        )) {
            Choice::None { reason } => reason,
            other => panic!("{other:?}"),
        };
        let other = io::ErrorKind::Other;
        assert_eq!(
            reason(S::Open, io::ErrorKind::PermissionDenied),
            "v3d-permission-denied"
        );
        assert_eq!(
            reason(S::Open, io::ErrorKind::NotFound),
            "v3d-open-failed-notfound"
        );
        assert_eq!(reason(S::Version, other), "v3d-open-failed-other");
        assert_eq!(
            reason(S::Driver, io::ErrorKind::InvalidInput),
            "v3d-not-present"
        );
        assert_eq!(
            reason(S::SyncobjCap, io::ErrorKind::Unsupported),
            "v3d-no-syncobj"
        );
        assert_eq!(reason(S::Submit, other), "v3d-calibration-failed-submit");
        assert_eq!(reason(S::Export, other), "v3d-calibration-failed-export");
        for (step, name) in [
            (S::GetParam, "get-param"),
            (S::Program, "program"),
            (S::BoCreate, "bo-create"),
            (S::BoOffset, "bo-offset"),
            (S::Mmap, "mmap"),
            (S::Syncobj, "syncobj"),
        ] {
            assert_eq!(reason(step, other), format!("v3d-setup-failed-{name}"));
            // The harness's step names are the module's.
            assert_eq!(step.as_str(), name);
        }
        // The generation the composition-fd error carries.
        for n in [33, 41] {
            let e = SetupError::from_unknown_gen(UnknownGen(n));
            assert_eq!(e.unknown_gen(), Some(n));
            assert_eq!(
                v3d_reason(v3d_state_of(e.step, &e.error)),
                format!("FENCE-SOURCE none reason=v3d-unknown-gen-{n}")
            );
        }
    }

    #[test]
    fn no_v3d_node_is_no_source_and_nothing_is_opened() {
        let mut opened = 0;
        let (choice, device) = open_v3d(
            || Ok(None),
            |_: &Path| {
                opened += 1;
                Ok(())
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=v3d-not-present"
        );
        assert!(device.is_none());
        let (choice, device) = open_v3d(
            || Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            |_: &Path| {
                opened += 1;
                Ok(())
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=v3d-lookup-failed-permissiondenied"
        );
        assert!(device.is_none());
        assert_eq!(opened, 0);
        let node = || Ok(Some(PathBuf::from("/dev/dri/renderD128")));
        let (choice, device) = open_v3d::<()>(node, |p| {
            assert_eq!(p, Path::new("/dev/dri/renderD128"));
            Err(V3dState::SelfTestFailed("hold"))
        });
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=v3d-self-test-failed-hold"
        );
        assert!(device.is_none());
        let (choice, device) = open_v3d::<()>(node, |_| Err(V3dState::Opened));
        assert!(matches!(choice, Choice::None { .. }) && device.is_none());
        let (choice, device) = open_v3d(node, |_| Ok(3));
        assert_eq!((choice, device), (Choice::V3d, Some(3)));
    }

    #[test]
    fn the_chain_is_sized_from_the_calibration() {
        // 1024 segments of 4096 bytes took 102.4 ms more than the empty job.
        let sizing = v3d_size(
            Duration::from_millis(1),
            Duration::from_micros(1000 + 102_400),
        )
        .unwrap();
        assert_eq!(sizing, default_sizing());
        // Faster: a larger block keeps the program under the cap.
        let fast = v3d_size(Duration::ZERO, Duration::from_micros(1024)).unwrap();
        assert!(fast.block_bytes > 4096, "{fast:?}");
        assert!(
            composition_fd::v3d::program::image_len(fast.block_bytes, fast.segments)
                <= V3D_PROGRAM_CAP
        );
        assert!((14_900..=15_100).contains(&fast.runout_ms), "{fast:?}");
        // Too fast for every block size, or no difference at all.
        assert_eq!(
            v3d_size(Duration::ZERO, Duration::from_nanos(102_400)),
            None
        );
        assert_eq!(
            v3d_size(Duration::from_millis(5), Duration::from_millis(5)),
            None
        );
        assert_eq!(
            v3d_size(Duration::from_millis(5), Duration::from_millis(4)),
            None
        );
    }

    #[test]
    fn the_run_out_floor_is_the_design_target_of_a_calibrated_chain() {
        // A calibrated chain expects 1.25 x V3D_RUNOUT_MS; the floor is the
        // target itself, the hold limit plus its margin.
        let sizing = default_sizing();
        assert_eq!(sizing.runout_ms, 15000);
        assert_eq!(v3d_runout_floor_ms(sizing.runout_ms), V3D_RUNOUT_MS);
        assert_eq!(
            v3d_runout_floor_ms(sizing.runout_ms),
            V3D_HOLD_LIMIT_MS + V3D_HOLD_MARGIN_MS
        );
        assert_eq!(v3d_runout_floor_ms(14_982), 11_985);
        assert_eq!(v3d_runout_floor_ms(0), 0);
        // The 2026-12-19 Pi 5 values: 14982 passes, 3 does not.
        // 3 is recorded (first Pi 5 run of 2026-12-19, comparison table of
        // docs/fences/v3d-producer-run-rpi5-2026-12-20.md). No page under docs/
        // has 14982; that table gives 14965 for the 2026-12-19 rerun.
        assert!(!v3d_runout_too_short(15000, 14_982));
        assert!(v3d_runout_too_short(15000, 3));
        assert!(!v3d_runout_too_short(15000, 12_000));
        assert!(v3d_runout_too_short(15000, 11_999));
        // Longer than expected is not this check's business.
        assert!(!v3d_runout_too_short(15000, 29_000));
    }

    #[test]
    fn a_calibrated_v3d_source_self_tests_then_opens() {
        let (dev, sim) = fake_v3d::new(Sim::default());
        let s = V3dSource::calibrated(dev).map_err(|_| ()).unwrap();
        assert_eq!(s.sizing, default_sizing());
        assert_eq!(
            sim.borrow().calls,
            [
                V3dCall::HoldJob(4096, 0),
                V3dCall::Wait(1, V3D_CALIBRATION_WAIT),
                V3dCall::Retire(1),
                V3dCall::HoldJob(4096, 1024),
                V3dCall::Wait(2, V3D_CALIBRATION_WAIT),
                V3dCall::Retire(2),
                V3dCall::HoldJob(4096, 150_000),
                V3dCall::Wait(3, V3D_SELF_TEST_HOLD),
                V3dCall::Release(3),
                V3dCall::Wait(3, V3D_RELEASE_WAIT),
                V3dCall::Retire(3),
            ]
        );
        assert_eq!(
            s.info_line().unwrap(),
            "V3D-SOURCE gen=71 block_bytes=4096 segments=150000 segment_us=100.0 \
             runout_ms=15000 release_ms=0.120"
        );
    }

    #[test]
    fn a_failed_calibration_or_self_test_gives_its_reason() {
        use composition_fd::v3d::SetupStep as S;
        let reason = |sim: Sim| match V3dSource::calibrated(fake_v3d::new(sim).0) {
            Ok(_) => "opened".to_string(),
            Err(state) => v3d_reason(state),
        };
        let none = |r: &str| format!("FENCE-SOURCE none reason={r}");
        for (step, r) in [
            (S::BoCreate, "v3d-setup-failed-bo-create"),
            (S::Mmap, "v3d-setup-failed-mmap"),
            (S::Syncobj, "v3d-setup-failed-syncobj"),
            (S::Submit, "v3d-calibration-failed-submit"),
            (S::Export, "v3d-calibration-failed-export"),
        ] {
            assert_eq!(
                reason(Sim {
                    fail_step: Some(step),
                    ..Sim::default()
                }),
                none(r)
            );
        }
        // The long job does not end within the calibration's wait.
        assert_eq!(
            reason(Sim {
                segment_4096: Duration::from_millis(10),
                ..Sim::default()
            }),
            none("v3d-calibration-failed-timeout")
        );
        // Too fast to size.
        assert_eq!(
            reason(Sim {
                segment_4096: Duration::from_nanos(100),
                ..Sim::default()
            }),
            none("v3d-calibration-failed-too-fast")
        );
        // The CPU store is never seen: the self-test's release fails.
        assert_eq!(
            reason(Sim {
                release_latency: None,
                ..Sim::default()
            }),
            none("v3d-self-test-failed-release")
        );
    }

    #[test]
    fn a_self_test_job_that_does_not_hold_fails() {
        let sizing = default_sizing();
        // A chain that runs out within 50 ms does not hold.
        let (mut dev, sim) = fake_v3d::new(Sim::default());
        let short = V3dSizing {
            segments: 10,
            ..sizing
        };
        assert_eq!(
            v3d_self_test(&mut dev, short),
            Err(V3dState::SelfTestFailed("hold"))
        );
        assert_eq!(sim.borrow().actions().last(), Some(&V3dCall::Retire(1)));
        // A release that the GPU sees: the release-to-signal time.
        let (mut dev, _) = fake_v3d::new(Sim {
            release_latency: Some(Duration::from_micros(50)),
            ..Sim::default()
        });
        assert_eq!(
            v3d_self_test(&mut dev, sizing),
            Ok(Duration::from_micros(50))
        );
        // A submit failure in the self-test is a hold failure.
        let (mut dev, _) = fake_v3d::new(Sim {
            fail_step: Some(composition_fd::v3d::SetupStep::Submit),
            ..Sim::default()
        });
        assert_eq!(
            v3d_self_test(&mut dev, sizing),
            Err(V3dState::SelfTestFailed("hold"))
        );
    }

    #[test]
    fn v3d_points_are_created_in_order_and_released_up_to_the_point() {
        let (mut s, sim) = v3d();
        for point in 1..=3 {
            s.create(point).unwrap();
        }
        assert_eq!(s.pending_points(), [1, 2, 3]);
        s.signal_to(2).unwrap();
        assert_eq!(
            sim.borrow().actions(),
            [
                V3dCall::HoldJob(4096, 150_000),
                V3dCall::HoldJob(4096, 150_000),
                V3dCall::HoldJob(4096, 150_000),
                V3dCall::Release(1),
                V3dCall::Retire(1),
                V3dCall::Release(2),
                V3dCall::Retire(2),
            ]
        );
        assert_eq!(s.pending_points(), [3]);
        // Repeated or lower calls do nothing.
        s.signal_to(2).unwrap();
        s.signal_to(1).unwrap();
        assert_eq!(sim.borrow().actions().len(), 7);
        // A point not after the newest pending one is refused, nothing submitted.
        for bad in [2, 3] {
            let e = s.create(bad).unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
        }
        assert_eq!(sim.borrow().actions().len(), 7);
        s.create(4).unwrap();
        assert_eq!(s.pending_points(), [3, 4]);
    }

    #[test]
    fn v3d_signal_all_is_idempotent_and_new_points_still_work() {
        let (mut s, sim) = v3d();
        s.create(1).unwrap();
        s.create(2).unwrap();
        s.signal_all().unwrap();
        s.signal_all().unwrap();
        let released = |sim: &Rc<RefCell<Sim>>| {
            sim.borrow()
                .actions()
                .iter()
                .filter(|c| matches!(c, V3dCall::Release(_)))
                .count()
        };
        assert_eq!(released(&sim), 2);
        assert!(s.pending_points().is_empty());
        s.create(3).unwrap();
        s.signal_to(3).unwrap();
        assert_eq!(released(&sim), 3);
        assert!(s.pending_points().is_empty());
    }

    #[test]
    fn a_failed_v3d_export_keeps_nothing_and_the_next_point_works() {
        let (mut s, sim) = v3d();
        sim.borrow_mut().fail_step = Some(composition_fd::v3d::SetupStep::Export);
        let e = s.create(1).unwrap_err();
        assert!(e.to_string().contains("export"), "{e}");
        // The job was released and retired (by composition-fd), nothing pending.
        assert_eq!(
            sim.borrow().actions(),
            [
                V3dCall::HoldJob(4096, 150_000),
                V3dCall::Release(1),
                V3dCall::Retire(1)
            ]
        );
        assert!(s.pending_points().is_empty());
        sim.borrow_mut().fail_step = None;
        s.create(2).unwrap();
        assert_eq!(s.pending_points(), [2]);
    }

    #[test]
    fn a_v3d_fence_that_ran_out_is_reported_as_the_source_limit() {
        let (mut s, sim) = v3d();
        s.create(1).unwrap();
        s.create(2).unwrap();
        sim.borrow_mut().end(1, 1);
        let e = s.signal_to(1).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
        assert!(e.to_string().contains("ran out"), "{e}");
        assert!(e.to_string().contains("limit of the source"), "{e}");
        assert_eq!(s.pending_points(), [2], "released and forgotten anyway");
        // At cleanup a run-out is fine.
        sim.borrow_mut().end(2, 1);
        s.signal_all().unwrap();
        assert!(s.pending_points().is_empty());
        assert_eq!(
            sim.borrow().actions()[2..],
            [
                V3dCall::Release(1),
                V3dCall::Retire(1),
                V3dCall::Release(2),
                V3dCall::Retire(2)
            ]
        );
    }

    #[test]
    fn the_v3d_hold_is_capped_under_the_run_out() {
        let (s, _) = v3d();
        assert_eq!(s.hold_limit_ms(), Some(10_000));
        assert_eq!(V3D_HOLD_LIMIT_MS, V3D_RUNOUT_MS - V3D_HOLD_MARGIN_MS);
        assert_eq!(V3D_HANG_CHECK_MS, 500);
        assert_eq!(hold_over_limit("v3d", 10_000, s.hold_limit_ms()), None);
        assert_eq!(
            hold_over_limit("v3d", 12_000, s.hold_limit_ms()).unwrap(),
            "fence source v3d cannot hold 12000 ms (the hold chain of a v3d job runs out and \
             the job ends by itself (a signal, not an error) after 12000 ms; holds up to \
             10000 ms)"
        );
    }

    #[test]
    fn v3d_fail_releases_lower_points_stalls_and_reports_the_errno() {
        let (mut s, sim) = v3d();
        for point in 1..=3 {
            s.create(point).unwrap();
        }
        sim.borrow_mut().calls.clear();
        assert_eq!(
            s.fail(2).unwrap(),
            Some(rustix::io::Errno::CANCELED.raw_os_error())
        );
        assert_eq!(
            sim.borrow().calls,
            [
                V3dCall::Wait(1, Duration::ZERO),
                V3dCall::Release(1),
                V3dCall::Retire(1),
                V3dCall::Stall(2),
                V3dCall::Wait(2, V3D_FAIL_WAIT),
                V3dCall::Retire(2),
            ]
        );
        // The higher point is still pending and still released later.
        assert_eq!(s.pending_points(), [3]);
        s.signal_to(3).unwrap();
        assert!(s.pending_points().is_empty());
        assert_eq!(sim.borrow().actions().last(), Some(&V3dCall::Retire(3)));
        assert_eq!(sim.borrow().resets, Some(1));
    }

    #[test]
    fn v3d_fail_needs_a_pending_point_and_an_error() {
        let (mut s, sim) = v3d();
        let e = s.fail(1).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
        assert!(sim.borrow().calls.is_empty(), "nothing stalled");
        // Not ended within the wait: TimedOut, and the job is released.
        sim.borrow_mut().stall_status = 0;
        s.create(1).unwrap();
        assert_eq!(s.fail(1).unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert_eq!(
            sim.borrow().actions()[1..],
            [V3dCall::Stall(1), V3dCall::Release(1), V3dCall::Retire(1)]
        );
        // Ended with a signal (status 1): an error, not a pass.
        s.create(2).unwrap();
        sim.borrow_mut().end(2, 1);
        let e = s.fail(2).unwrap_err();
        assert!(e.to_string().contains("without an error"), "{e}");
        assert!(s.pending_points().is_empty());
    }
}

/// Host tests of the `kbase-kcpu` source with the simulated device (no
/// kbase GPU here; design §7.3).
#[cfg(test)]
mod kbase_tests {
    use super::fake_kbase::{self, Call, FakeKbase, Sim};
    use super::*;
    use composition_fd::kbase::SetupStep;
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    const EINVAL: i32 = 22;

    fn source(sim: Sim) -> (KbaseKcpuSource<FakeKbase>, FakeKbase, Rc<RefCell<Sim>>) {
        let (dev, sim) = fake_kbase::new(sim);
        let probe = dev.clone();
        (
            KbaseKcpuSource::with_base(dev, 0, Duration::from_micros(300)),
            probe,
            sim,
        )
    }

    fn status(probe: &FakeKbase, fd: &OwnedFd, wait: Duration) -> i32 {
        probe.wait_fence(fd.as_fd(), wait).expect("wait").0
    }

    #[test]
    fn kbase_parses_by_name_only_and_auto_never_picks_it() {
        assert_eq!(Requested::parse("kbase-kcpu"), Ok(Requested::KbaseKcpu));
        for bad in ["kbase", "KBASE-KCPU", "kbase_kcpu", "mali", "kcpu"] {
            let e = Requested::parse(bad).unwrap_err();
            assert!(
                e.contains(
                    "expected auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none"
                ),
                "{e}"
            );
        }
        // The sw_sync rule never gives kbase-kcpu, whatever it sees.
        for requested in [Requested::Auto, Requested::SwSync, Requested::KbaseKcpu] {
            for node in [NodeState::Opened, NodeState::Missing] {
                assert_ne!(choose(requested, true, node), Choice::KbaseKcpu);
            }
        }
        assert_eq!(
            source_line(&choose(Requested::KbaseKcpu, true, NodeState::Opened)),
            "FENCE-SOURCE none reason=kbase-kcpu-not-tried"
        );
    }

    #[test]
    fn kbase_choice_reasons() {
        assert_eq!(choose_kbase(KbaseState::Opened), Choice::KbaseKcpu);
        assert_eq!(
            source_line(&Choice::KbaseKcpu),
            "FENCE-SOURCE kbase-kcpu reason=opened"
        );
        for (state, reason) in [
            (KbaseState::NotPresent, "kbase-not-present"),
            (
                KbaseState::LookupError(io::ErrorKind::NotFound),
                "kbase-lookup-failed-notfound",
            ),
            (
                KbaseState::OpenError(io::ErrorKind::PermissionDenied),
                "kbase-permission-denied",
            ),
            (
                KbaseState::OpenError(io::ErrorKind::NotFound),
                "kbase-open-failed-notfound",
            ),
            (KbaseState::NoSyncFile, "kbase-no-sync-file"),
            (KbaseState::NoGate, "kbase-no-gate"),
            (
                KbaseState::SetupFailed(KbaseStep::Handshake),
                "kbase-setup-failed-handshake",
            ),
            (
                KbaseState::SetupFailed(KbaseStep::SetFlags),
                "kbase-setup-failed-set-flags",
            ),
            (
                KbaseState::SetupFailed(KbaseStep::QueueCreate),
                "kbase-setup-failed-queue-create",
            ),
            (
                KbaseState::SetupFailed(KbaseStep::Enqueue),
                "kbase-setup-failed-enqueue",
            ),
            (
                KbaseState::SelfTestFailed("release"),
                "kbase-self-test-failed-release",
            ),
        ] {
            assert_eq!(
                source_line(&choose_kbase(state)),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
    }

    #[test]
    fn kbase_setup_steps_map_to_states() {
        let e = |errno| io::Error::from_raw_os_error(errno);
        assert_eq!(
            kbase_state_of(
                SetupStep::Open,
                &io::Error::from(io::ErrorKind::PermissionDenied)
            ),
            KbaseState::OpenError(io::ErrorKind::PermissionDenied)
        );
        assert_eq!(
            kbase_state_of(SetupStep::Handshake, &e(25)),
            KbaseState::SetupFailed(KbaseStep::Handshake)
        );
        assert_eq!(
            kbase_state_of(SetupStep::SetFlags, &e(EINVAL)),
            KbaseState::SetupFailed(KbaseStep::SetFlags)
        );
        assert_eq!(
            kbase_state_of(SetupStep::QueueCreate, &e(1)),
            KbaseState::SetupFailed(KbaseStep::QueueCreate)
        );
        assert_eq!(
            kbase_state_of(SetupStep::Enqueue, &e(EINVAL)),
            KbaseState::NoSyncFile
        );
        assert_eq!(
            kbase_state_of(SetupStep::Enqueue, &e(2)),
            KbaseState::SetupFailed(KbaseStep::Enqueue)
        );
    }

    #[test]
    fn kbase_open_finds_and_opens_or_gives_the_reason() {
        let mut opened = 0;
        let (choice, device) = open_kbase(
            || Ok(None),
            |_: &Path| {
                opened += 1;
                Ok(())
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=kbase-not-present"
        );
        assert!(device.is_none());
        assert_eq!(opened, 0, "nothing opened without a device");
        let (choice, _) = open_kbase::<()>(
            || Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            |_| Ok(()),
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=kbase-lookup-failed-permissiondenied"
        );
        let (choice, _) = open_kbase::<()>(
            || Ok(Some(PathBuf::from("/dev/mali0"))),
            |p| {
                assert_eq!(p, Path::new("/dev/mali0"));
                Err(KbaseState::NoGate)
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=kbase-no-gate"
        );
        let (choice, device) = open_kbase(|| Ok(Some(PathBuf::from("/dev/mali0"))), |_| Ok(7));
        assert_eq!((choice, device), (Choice::KbaseKcpu, Some(7)));
    }

    #[test]
    fn kbase_create_holds_and_signal_to_ends_points_up_to_p_only() {
        let (mut src, probe, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        let f2 = src.create(2).unwrap();
        let f3 = src.create(3).unwrap();
        assert_eq!(src.pending_points(), vec![1, 2, 3]);
        // Gate fence, then FENCE_WAIT on it, then FENCE_SIGNAL; one queue
        // per point.
        assert_eq!(
            sim.borrow().actions(),
            vec![
                Call::GateFence(1),
                Call::QueueCreate(0),
                Call::FenceWait(0, 1),
                Call::FenceSignal(0),
                Call::GateFence(2),
                Call::QueueCreate(1),
                Call::FenceWait(1, 2),
                Call::FenceSignal(1),
                Call::GateFence(3),
                Call::QueueCreate(2),
                Call::FenceWait(2, 3),
                Call::FenceSignal(2),
            ]
        );
        let long = Duration::from_millis(10);
        for f in [&f1, &f2, &f3] {
            assert_eq!(status(&probe, f, long), 0, "pending before the gate");
        }
        src.signal_to(2).unwrap();
        assert_eq!(src.pending_points(), vec![3]);
        assert!(sim.borrow().actions().ends_with(&[Call::GateTo(2)]));
        assert_eq!(status(&probe, &f1, long), 1);
        assert_eq!(status(&probe, &f2, long), 1);
        assert_eq!(status(&probe, &f3, long), 0, "point 3 still held");
        // A signal to a point already passed advances nothing.
        let before = sim.borrow().actions().len();
        src.signal_to(1).unwrap();
        // The two released queues are deleted at the next call, nothing else.
        assert_eq!(
            sim.borrow().actions()[before..],
            [Call::Delete(0), Call::Delete(1)]
        );
        src.signal_to(3).unwrap();
        assert_eq!(status(&probe, &f3, long), 1);
        assert!(src.pending_points().is_empty());
    }

    #[test]
    fn kbase_points_sit_above_the_self_tests_gate_value() {
        let (dev, sim) = fake_kbase::new(Sim::default());
        let mut src = KbaseKcpuSource::with_base(dev, 1, Duration::ZERO);
        let _f = src.create(1).unwrap();
        src.signal_to(1).unwrap();
        let actions = sim.borrow().actions();
        assert_eq!(actions[0], Call::GateFence(2));
        assert_eq!(actions[2], Call::FenceWait(0, 2));
        assert_eq!(actions.last(), Some(&Call::GateTo(2)));
    }

    #[test]
    fn kbase_points_must_increase() {
        let (mut src, _, _) = source(Sim::default());
        let _f2 = src.create(2).unwrap();
        for p in [1, 2] {
            assert_eq!(
                src.create(p).unwrap_err().kind(),
                io::ErrorKind::InvalidInput,
                "point {p}"
            );
        }
        src.signal_to(5).unwrap();
        assert_eq!(
            src.create(4).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            src.create(5).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(src.create(6).is_ok());
    }

    #[test]
    fn kbase_an_enqueue_error_deletes_its_queue_and_keeps_earlier_points_held() {
        let (mut src, probe, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        sim.borrow_mut().fail_step = Some((SetupStep::Enqueue, 2));
        let e = src.create(2).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::NotFound);
        assert_eq!(
            sim.borrow().actions()[4..],
            [
                Call::GateFence(2),
                Call::QueueCreate(1),
                Call::FenceWait(1, 2),
                Call::Delete(1),
            ]
        );
        assert_eq!(src.pending_points(), vec![1]);
        assert_eq!(sim.borrow().gate_at, 0, "the gate did not move");
        assert_eq!(status(&probe, &f1, Duration::from_millis(5)), 0);
        // The failed point is used up and the teardown passes it.
        sim.borrow_mut().fail_step = None;
        assert_eq!(
            src.create(2).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        src.signal_all().unwrap();
        assert_eq!(sim.borrow().gate_at, 2);
        assert!(sim.borrow().live().is_empty());
        // A queue that cannot be made leaves nothing either.
        sim.borrow_mut().fail_step = Some((SetupStep::QueueCreate, 1));
        assert!(src.create(3).is_err());
        assert!(sim.borrow().live().is_empty());
    }

    #[test]
    fn kbase_a_force_signalled_fence_is_timed_out_naming_the_limit() {
        let (mut src, _, sim) = source(Sim::default());
        let _f1 = src.create(1).unwrap();
        sim.borrow_mut().force(0);
        let e = src.signal_to(1).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
        let text = e.to_string();
        assert!(
            text.contains("point 1 was force-signalled with ETIMEDOUT"),
            "{text}"
        );
        assert!(text.contains("10000 ms after its enqueue"), "{text}");
        assert!(text.contains("holds up to 9000 ms"), "{text}");
        // The gate advanced anyway and nothing stays pending.
        assert_eq!(sim.borrow().gate_at, 1);
        assert!(src.pending_points().is_empty());
        // In cleanup a force-signalled fence is no error.
        let _f2 = src.create(2).unwrap();
        // The released queue was deleted first, so its id is free again.
        let live = sim.borrow().live();
        assert_eq!(live, [0]);
        sim.borrow_mut().force(live[0]);
        assert!(src.signal_all().is_ok());
        assert!(sim.borrow().live().is_empty());
    }

    #[test]
    fn kbase_a_fence_that_ended_by_itself_is_an_error() {
        let (mut src, _, sim) = source(Sim::default());
        let _f1 = src.create(1).unwrap();
        sim.borrow_mut().signals_at_once = true;
        let e = src.signal_to(1).unwrap_err();
        assert!(
            e.to_string()
                .contains("ended with status 1 before its gate"),
            "{e}"
        );
    }

    #[test]
    fn kbase_hold_limit_follows_the_debugfs_timeout() {
        assert_eq!(KBASE_KCPU_HOLD_LIMIT_MS, 9000);
        for (timeout, limit) in [
            (None, 9000),
            (Some(10_000), 9000),
            (Some(4000), 3000),
            (Some(30_000), 29_000),
            (Some(500), 0),
        ] {
            let (src, _, _) = source(Sim {
                signal_timeout_ms: timeout,
                ..Sim::default()
            });
            assert_eq!(src.hold_limit_ms(), Some(limit), "{timeout:?}");
        }
        let why = hold_over_limit("kbase-kcpu", 9500, Some(9000)).expect("blocked");
        assert_eq!(
            why,
            "fence source kbase-kcpu cannot hold 9500 ms (the kernel force-signals a pending \
             KCPU fence with an error (ETIMEDOUT), not a plain signal, after 10000 ms; holds up \
             to 9000 ms)"
        );
        assert_eq!(hold_over_limit("kbase-kcpu", 9000, Some(9000)), None);
        let why = hold_over_limit("kbase-kcpu", 3500, Some(3000)).expect("blocked");
        assert!(why.contains("after 4000 ms; holds up to 3000 ms"), "{why}");
    }

    #[test]
    fn kbase_fail_cannot_signal_an_error_and_changes_nothing() {
        let (mut src, probe, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        let calls = sim.borrow().calls.len();
        assert_eq!(src.fail(1).unwrap(), None);
        assert_eq!(sim.borrow().calls.len(), calls, "no device call");
        assert_eq!(src.pending_points(), vec![1]);
        assert_eq!(status(&probe, &f1, Duration::from_millis(5)), 0);
    }

    #[test]
    fn kbase_teardown_advances_the_gate_and_deletes_every_queue_once() {
        let (mut src, probe, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        let f2 = src.create(2).unwrap();
        let f3 = src.create(3).unwrap();
        src.signal_to(1).unwrap();
        let before = sim.borrow().actions().len();
        src.signal_all().unwrap();
        let mut tail = sim.borrow().actions()[before..].to_vec();
        assert_eq!(tail.remove(0), Call::GateTo(3));
        tail.sort_by_key(|c| format!("{c:?}"));
        assert_eq!(tail, [Call::Delete(0), Call::Delete(1), Call::Delete(2)]);
        for f in [&f1, &f2, &f3] {
            assert_eq!(status(&probe, f, Duration::ZERO), 1);
        }
        // Twice: nothing more.
        let n = sim.borrow().calls.len();
        src.signal_all().unwrap();
        drop(src);
        assert_eq!(sim.borrow().calls.len(), n);
        assert!(sim.borrow().live().is_empty());
    }

    #[test]
    fn kbase_drop_tears_down_and_a_failed_delete_spares_the_others() {
        let (mut src, _, sim) = source(Sim::default());
        for p in 1..=3 {
            let _ = src.create(p).unwrap();
        }
        sim.borrow_mut().fail_delete = vec![1];
        sim.borrow_mut().fail_gate_to = true;
        // The gate cannot move: the deletes still signal every fence.
        let e = src.signal_all().unwrap_err();
        assert_eq!(e.raw_os_error(), Some(9), "the first error, the gate's");
        assert!(sim.borrow().live().is_empty());
        let (mut src, _, sim) = source(Sim::default());
        for p in 1..=2 {
            let _ = src.create(p).unwrap();
        }
        drop(src);
        let actions = sim.borrow().actions();
        assert!(actions.contains(&Call::GateTo(2)));
        assert!(sim.borrow().live().is_empty());
    }

    #[test]
    fn kbase_self_test_passes_and_sets_the_base() {
        let (dev, sim) = fake_kbase::new(Sim {
            signal_timeout_ms: Some(10_000),
            ..Sim::default()
        });
        let mut src = KbaseKcpuSource::self_tested(dev).expect("self-test");
        assert_eq!(
            sim.borrow().actions(),
            vec![
                Call::GateFence(1),
                Call::QueueCreate(0),
                Call::FenceWait(0, 1),
                Call::FenceSignal(0),
                Call::GateTo(1),
                Call::Delete(0),
            ]
        );
        assert_eq!(
            src.info_line().unwrap(),
            "KBASE-SOURCE api=1.38 ddk=K:g29p1-11eac0(GPL) signal_timeout_ms=10000 \
             gate=sw_sync release_ms=0.300"
        );
        let _f = src.create(1).unwrap();
        assert_eq!(sim.borrow().actions()[6], Call::GateFence(2));
    }

    #[test]
    fn kbase_self_test_failures_name_what_failed() {
        let state = |sim: Sim| KbaseKcpuSource::self_tested(fake_kbase::new(sim).0).err();
        assert_eq!(
            state(Sim {
                signals_at_once: true,
                ..Sim::default()
            }),
            Some(KbaseState::SelfTestFailed("hold"))
        );
        assert_eq!(
            state(Sim {
                release_latency: None,
                ..Sim::default()
            }),
            Some(KbaseState::SelfTestFailed("release"))
        );
        assert_eq!(
            state(Sim {
                fail_gate_to: true,
                ..Sim::default()
            }),
            Some(KbaseState::SelfTestFailed("release"))
        );
        assert_eq!(
            state(Sim {
                fail_step: Some((SetupStep::Enqueue, EINVAL)),
                ..Sim::default()
            }),
            Some(KbaseState::NoSyncFile)
        );
        assert_eq!(
            state(Sim {
                fail_step: Some((SetupStep::QueueCreate, 1)),
                ..Sim::default()
            }),
            Some(KbaseState::SetupFailed(KbaseStep::QueueCreate))
        );
        // A failed self-test leaves no queue behind.
        let (dev, sim) = fake_kbase::new(Sim {
            release_latency: None,
            ..Sim::default()
        });
        assert!(KbaseKcpuSource::self_tested(dev).is_err());
        assert!(sim.borrow().live().is_empty());
    }

    #[test]
    fn kbase_info_line_defaults_and_keeps_key_value_pairs() {
        assert_eq!(
            kbase_info_line(22, None, None, Duration::from_micros(1500)),
            "KBASE-SOURCE api=1.22 ddk=unknown signal_timeout_ms=default gate=sw_sync \
             release_ms=1.500"
        );
        assert!(
            kbase_info_line(38, Some("r1 p0=x"), Some(4000), Duration::ZERO)
                .contains("ddk=r1_p0_x signal_timeout_ms=4000 ")
        );
    }

    #[test]
    fn kbase_a_disabled_timer_keeps_the_default_cap() {
        use composition_fd::kbase::SignalTimeout;
        let t = |ms, enabled| Some(SignalTimeout { ms, enabled });
        assert_eq!(kbase_live_timeout_ms(t(4000, Some(true))), Some(4000));
        assert_eq!(kbase_live_timeout_ms(t(4000, None)), Some(4000));
        assert_eq!(kbase_live_timeout_ms(t(4000, Some(false))), None);
        assert_eq!(kbase_live_timeout_ms(None), None);
        assert_eq!(
            kbase_hold_limit_ms(kbase_live_timeout_ms(t(4000, Some(false)))),
            9000
        );
    }
}

/// Host tests of the `pvr-sw` source with the simulated driver (no
/// `pvrsrvkm` here; design §8.1).
#[cfg(test)]
mod pvr_sw_tests {
    use super::fake_pvr::{self, Call, FakePvr, Sim, EPERM};
    use super::*;
    use composition_fd::pvr::{SetupError, SetupStep};
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    const ENOTTY: i32 = 25;
    const EINVAL: i32 = 22;

    fn source(sim: Sim) -> (PvrSwSource<FakePvr>, Rc<RefCell<Sim>>) {
        let sim = fake_pvr::new(sim);
        let timeline = fake_pvr::open(&sim);
        (PvrSwSource::new(timeline, Duration::from_micros(250)), sim)
    }

    fn signalled(sim: &Rc<RefCell<Sim>>, fd: &OwnedFd) -> bool {
        sim.borrow()
            .signalled(fake_pvr::ino(fd.as_fd()))
            .expect("a fence of the sim")
    }

    fn incs(sim: &Rc<RefCell<Sim>>) -> Vec<u64> {
        sim.borrow()
            .calls
            .iter()
            .filter_map(|c| match c {
                Call::Inc(0, v) => Some(*v),
                _ => None,
            })
            .collect()
    }

    fn never_refused(sim: &Rc<RefCell<Sim>>) {
        assert!(
            !sim.borrow()
                .calls
                .iter()
                .any(|c| matches!(c, Call::IncRefused(_))),
            "an INC with nothing pending reached the kernel"
        );
    }

    #[test]
    fn pvr_sw_parses_by_name_only_and_auto_never_picks_it() {
        assert_eq!(Requested::parse("pvr-sw"), Ok(Requested::PvrSw));
        for bad in ["pvr", "PVR-SW", "pvr_sw", "pvrsw", "pvrsrvkm", "pvr-sw "] {
            let e = Requested::parse(bad).unwrap_err();
            assert!(
                e.contains(
                    "expected auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none"
                ),
                "{e}"
            );
        }
        // The sw_sync rule never gives pvr-sw, whatever it sees.
        for requested in [Requested::Auto, Requested::SwSync, Requested::PvrSw] {
            for node in [NodeState::Opened, NodeState::Missing] {
                for mounted in [true, false] {
                    assert_ne!(choose(requested, mounted, node), Choice::PvrSw);
                }
            }
        }
        assert_eq!(
            source_line(&choose(Requested::PvrSw, true, NodeState::Opened)),
            "FENCE-SOURCE none reason=pvr-sw-not-tried"
        );
    }

    #[test]
    fn pvr_sw_choice_reasons() {
        assert_eq!(choose_pvr_sw(PvrSwState::Opened), Choice::PvrSw);
        assert_eq!(
            source_line(&Choice::PvrSw),
            "FENCE-SOURCE pvr-sw reason=opened"
        );
        for (state, reason) in [
            (PvrSwState::NotPresent, "pvr-sw-not-present"),
            (
                PvrSwState::LookupError(io::ErrorKind::NotFound),
                "pvr-sw-lookup-failed-notfound",
            ),
            (
                PvrSwState::LookupError(io::ErrorKind::PermissionDenied),
                "pvr-sw-lookup-failed-permissiondenied",
            ),
            (
                PvrSwState::OpenError(io::ErrorKind::PermissionDenied),
                "pvr-sw-permission-denied",
            ),
            (
                PvrSwState::OpenError(io::ErrorKind::NotFound),
                "pvr-sw-open-failed-notfound",
            ),
            (PvrSwState::NoNativeSync, "pvr-sw-no-native-sync"),
            (
                PvrSwState::SetupFailed(SetupStep::SyncInit),
                "pvr-sw-setup-failed-sync-init",
            ),
            (
                PvrSwState::SetupFailed(SetupStep::ForceSwOnly),
                "pvr-sw-setup-failed-force-sw-only",
            ),
            (
                PvrSwState::SetupFailed(SetupStep::Create),
                "pvr-sw-setup-failed-create",
            ),
            (
                PvrSwState::SelfTestFailed("hold"),
                "pvr-sw-self-test-failed-hold",
            ),
            (
                PvrSwState::SelfTestFailed("release"),
                "pvr-sw-self-test-failed-release",
            ),
            (
                PvrSwState::SelfTestFailed("status"),
                "pvr-sw-self-test-failed-status",
            ),
        ] {
            assert_eq!(
                source_line(&choose_pvr_sw(state)),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
    }

    #[test]
    fn pvr_sw_setup_errors_map_to_states() {
        let e = |step, errno| SetupError {
            step,
            source: io::Error::from_raw_os_error(errno),
        };
        assert_eq!(
            pvr_sw_state_of(&SetupError {
                step: SetupStep::Open,
                source: io::Error::from(io::ErrorKind::PermissionDenied),
            }),
            PvrSwState::OpenError(io::ErrorKind::PermissionDenied)
        );
        assert_eq!(
            pvr_sw_state_of(&e(SetupStep::Open, ENOTTY)),
            PvrSwState::OpenError(io::Error::from_raw_os_error(ENOTTY).kind())
        );
        for step in [SetupStep::SyncInit, SetupStep::ForceSwOnly] {
            for errno in [ENOTTY, EINVAL] {
                assert_eq!(
                    pvr_sw_state_of(&e(step, errno)),
                    PvrSwState::NoNativeSync,
                    "{step} {errno}"
                );
            }
            // EBUSY (a setup ioctl after a sync ioctl) is a setup failure.
            assert_eq!(pvr_sw_state_of(&e(step, 16)), PvrSwState::SetupFailed(step));
        }
        assert_eq!(
            pvr_sw_state_of(&e(SetupStep::Create, EINVAL)),
            PvrSwState::SetupFailed(SetupStep::Create)
        );
        // The real opener on a path that is not a pvr node.
        assert_eq!(
            open_pvr_sw_device(Path::new("/nonexistent/renderD128")).err(),
            Some(PvrSwState::OpenError(io::ErrorKind::NotFound))
        );
    }

    #[test]
    fn pvr_sw_open_finds_and_opens_or_gives_the_reason() {
        let mut opened = 0;
        let (choice, device) = open_pvr_sw(
            || Ok(None),
            |_: &Path| {
                opened += 1;
                Ok(())
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=pvr-sw-not-present"
        );
        assert!(device.is_none());
        assert_eq!(opened, 0, "nothing opened without a node");
        let (choice, _) = open_pvr_sw::<()>(
            || Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            |_| Ok(()),
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=pvr-sw-lookup-failed-permissiondenied"
        );
        let (choice, _) = open_pvr_sw::<()>(
            || Ok(Some(PathBuf::from("/dev/dri/renderD128"))),
            |p| {
                assert_eq!(p, Path::new("/dev/dri/renderD128"));
                Err(PvrSwState::NoNativeSync)
            },
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=pvr-sw-no-native-sync"
        );
        let (choice, _) = open_pvr_sw::<()>(
            || Ok(Some(PathBuf::from("/dev/dri/renderD128"))),
            |_| Err(PvrSwState::Opened),
        );
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=pvr-sw-not-present"
        );
        let (choice, device) =
            open_pvr_sw(|| Ok(Some(PathBuf::from("/dev/dri/renderD128"))), |_| Ok(7));
        assert_eq!((choice, device), (Choice::PvrSw, Some(7)));
    }

    #[test]
    fn pvr_sw_create_holds_and_signal_to_ends_points_up_to_p_only() {
        let (mut src, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        let f2 = src.create(2).unwrap();
        let f3 = src.create(3).unwrap();
        for f in [&f1, &f2, &f3] {
            assert!(!signalled(&sim, f), "pending before any INC");
        }
        src.signal_to(2).unwrap();
        assert_eq!(incs(&sim), [1, 2], "one INC per point, in order");
        assert_eq!(src.current(), 2);
        assert!(signalled(&sim, &f1) && signalled(&sim, &f2));
        assert!(!signalled(&sim, &f3), "point 3 still held");
        // A point already passed advances nothing.
        src.signal_to(1).unwrap();
        src.signal_to(2).unwrap();
        assert_eq!(incs(&sim), [1, 2]);
        src.signal_to(3).unwrap();
        assert!(signalled(&sim, &f3));
        assert_eq!(incs(&sim), [1, 2, 3]);
        never_refused(&sim);
        assert_eq!(src.hold_limit_ms(), None, "no timer ends a pvr-sw fence");
    }

    #[test]
    fn pvr_sw_never_advances_past_the_last_point_made() {
        let (mut src, sim) = source(Sim::default());
        // Nothing made: no INC at all.
        src.signal_to(5).unwrap();
        src.signal_all().unwrap();
        assert!(incs(&sim).is_empty());
        let _f1 = src.create(1).unwrap();
        let _f2 = src.create(2).unwrap();
        // Asked for 7, the timeline stops at 2.
        src.signal_to(7).unwrap();
        assert_eq!(incs(&sim), [1, 2]);
        src.signal_to(u32::MAX).unwrap();
        src.signal_all().unwrap();
        assert_eq!(incs(&sim), [1, 2]);
        never_refused(&sim);
        // The guard's next point still lines up with the kernel's.
        let f3 = src.create(3).unwrap();
        src.signal_to(3).unwrap();
        assert!(signalled(&sim, &f3));
        never_refused(&sim);
    }

    #[test]
    fn pvr_sw_a_kernel_point_other_than_asked_is_invalid_data() {
        // A timeline whose first point is not 1 (not the kernel's rule).
        let (mut src, sim) = source(Sim {
            first_index: 3,
            ..Sim::default()
        });
        let e = src.create(1).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidData);
        assert!(
            e.to_string()
                .contains("the kernel gave point 3 where 1 was asked for"),
            "{e}"
        );
        // The fence the kernel made is passed at teardown, nothing more.
        src.signal_all().unwrap();
        assert_eq!(incs(&sim), [3]);
        never_refused(&sim);
        // Asking for a point out of order is refused the same way.
        let (mut src, sim) = source(Sim::default());
        let _f1 = src.create(1).unwrap();
        assert_eq!(
            src.create(5).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        src.signal_all().unwrap();
        assert_eq!(incs(&sim), [1, 2]);
        never_refused(&sim);
    }

    #[test]
    fn pvr_sw_keeps_the_current_value_from_incs_reply() {
        let (mut src, sim) = source(Sim::default());
        for p in 1..=3 {
            let _ = src.create(p).unwrap();
        }
        // INC says the timeline is at 3 already: no more INC for point 3.
        sim.borrow_mut().inc_reports = Some(3);
        src.signal_to(3).unwrap();
        assert_eq!(src.current(), 3);
        assert_eq!(incs(&sim), [1]);
        // An INC whose reply does not move on is an error, not a loop.
        let (mut src, sim) = source(Sim::default());
        let _ = src.create(1).unwrap();
        let _ = src.create(2).unwrap();
        sim.borrow_mut().inc_reports = Some(0);
        assert_eq!(
            src.signal_to(2).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn pvr_sw_signal_all_runs_inc_to_the_last_point_and_repeats() {
        let (mut src, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        let f2 = src.create(2).unwrap();
        let f3 = src.create(3).unwrap();
        src.signal_to(1).unwrap();
        src.signal_all().unwrap();
        assert_eq!(incs(&sim), [1, 2, 3]);
        for f in [&f1, &f2, &f3] {
            assert!(signalled(&sim, f));
        }
        let n = sim.borrow().calls.len();
        src.signal_all().unwrap();
        assert_eq!(sim.borrow().calls.len(), n, "twice: nothing more");
        // After a cleanup the guard goes on with the next points.
        let f4 = src.create(4).unwrap();
        assert!(!signalled(&sim, &f4));
        src.signal_all().unwrap();
        assert!(signalled(&sim, &f4));
        never_refused(&sim);
    }

    #[test]
    fn pvr_sw_drop_closes_the_timeline_which_signals_the_rest() {
        let (mut src, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        let f2 = src.create(2).unwrap();
        // INC fails: signal_all reports it, the fences still pend.
        sim.borrow_mut().fail_inc = Some(EPERM);
        assert_eq!(src.signal_all().unwrap_err().raw_os_error(), Some(EPERM));
        assert!(!signalled(&sim, &f1));
        drop(src);
        assert!(sim.borrow().calls.ends_with(&[Call::Close(0)]));
        assert!(signalled(&sim, &f1) && signalled(&sim, &f2));
        assert!(sim.borrow().open_timelines().is_empty());
    }

    #[test]
    fn pvr_sw_fail_cannot_signal_an_error_and_changes_nothing() {
        let (mut src, sim) = source(Sim::default());
        let f1 = src.create(1).unwrap();
        let calls = sim.borrow().calls.len();
        assert_eq!(src.fail(1).unwrap(), None);
        assert_eq!(sim.borrow().calls.len(), calls, "no driver call");
        assert!(!signalled(&sim, &f1));
    }

    #[test]
    fn pvr_sw_self_test_runs_on_a_separate_timeline_and_closes_it() {
        let sim = fake_pvr::new(Sim::default());
        let mut src = PvrSwSource::self_tested(|| Ok(fake_pvr::open(&sim))).expect("self-test");
        assert_eq!(
            sim.borrow().calls,
            [
                Call::Open(0),
                Call::Open(1),
                Call::Create(1, 1),
                Call::Inc(1, 1),
                Call::Close(1),
            ]
        );
        assert_eq!(sim.borrow().open_timelines(), [0]);
        let line = src.info_line().unwrap();
        assert!(
            line.starts_with("PVR-SW-SOURCE first_point=1 release_ms="),
            "{line}"
        );
        // The source's own timeline starts at point 1, untouched.
        let f1 = src.create(1).unwrap();
        src.signal_to(1).unwrap();
        assert!(signalled(&sim, &f1));
        assert_eq!(
            sim.borrow().calls[5..],
            [Call::Create(0, 1), Call::Inc(0, 1)]
        );
        never_refused(&sim);
    }

    #[test]
    fn pvr_sw_self_test_failures_name_what_failed() {
        let state = |s: Sim| {
            let sim = fake_pvr::new(s);
            let r = PvrSwSource::self_tested(|| Ok(fake_pvr::open(&sim))).err();
            // Every timeline is closed again, pass or fail.
            assert!(sim.borrow().open_timelines().is_empty());
            r
        };
        assert_eq!(
            state(Sim {
                signals_at_once: true,
                ..Sim::default()
            }),
            Some(PvrSwState::SelfTestFailed("hold"))
        );
        assert_eq!(
            state(Sim {
                first_index: 2,
                ..Sim::default()
            }),
            Some(PvrSwState::SelfTestFailed("hold"))
        );
        assert_eq!(
            state(Sim {
                inc_unseen: true,
                ..Sim::default()
            }),
            Some(PvrSwState::SelfTestFailed("release"))
        );
        assert_eq!(
            state(Sim {
                fail_inc: Some(EPERM),
                ..Sim::default()
            }),
            Some(PvrSwState::SelfTestFailed("release"))
        );
        assert_eq!(
            state(Sim {
                inc_reports: Some(2),
                ..Sim::default()
            }),
            Some(PvrSwState::SelfTestFailed("release"))
        );
        assert_eq!(
            state(Sim {
                end_status: -5,
                ..Sim::default()
            }),
            Some(PvrSwState::SelfTestFailed("status"))
        );
        assert_eq!(
            state(Sim {
                fail_create: Some(EINVAL),
                ..Sim::default()
            }),
            Some(PvrSwState::SetupFailed(SetupStep::Create))
        );
        // An open that fails, for the source or for the test timeline.
        assert_eq!(
            PvrSwSource::<FakePvr>::self_tested(|| Err(PvrSwState::NoNativeSync)).err(),
            Some(PvrSwState::NoNativeSync)
        );
        let sim = fake_pvr::new(Sim::default());
        let mut n = 0;
        let r = PvrSwSource::self_tested(|| {
            n += 1;
            if n == 1 {
                Ok(fake_pvr::open(&sim))
            } else {
                Err(PvrSwState::OpenError(io::ErrorKind::PermissionDenied))
            }
        });
        assert_eq!(
            r.err(),
            Some(PvrSwState::OpenError(io::ErrorKind::PermissionDenied))
        );
        assert!(sim.borrow().open_timelines().is_empty());
    }

    #[test]
    fn pvr_sw_info_line_format() {
        assert_eq!(
            pvr_sw_info_line(1, Duration::from_micros(1500)),
            "PVR-SW-SOURCE first_point=1 release_ms=1.500"
        );
        let (src, _) = source(Sim::default());
        assert_eq!(
            src.info_line().unwrap(),
            "PVR-SW-SOURCE first_point=1 release_ms=0.250"
        );
    }
}

/// Host tests of the `galcore` source and of `galcore-release` with the
/// simulated driver (no `/dev/galcore` here; design §8.2, §8.5).
#[cfg(test)]
mod galcore_tests {
    use super::fake_galcore::{self, Call, Fail, FakeGalcore, Sim, INVALID_ARGUMENT};
    use super::*;
    use composition_fd::galcore::{Abi, Cause, GalcoreError, Step};
    use std::cell::RefCell;
    use std::path::Path;
    use std::rc::Rc;

    type Log = Rc<RefCell<Vec<String>>>;

    fn logger() -> (Log, GalcoreLog) {
        let log: Log = Rc::default();
        let sink = Rc::clone(&log);
        (
            log,
            Box::new(move |line| sink.borrow_mut().push(line.into())),
        )
    }

    fn source(sim: Sim) -> (GalcoreSource<FakeGalcore>, Rc<RefCell<Sim>>, Log) {
        let sim = fake_galcore::new(sim);
        let (log, sink) = logger();
        let device = fake_galcore::open(&sim);
        (
            GalcoreSource::new(device, Duration::from_micros(250), sink),
            sim,
            log,
        )
    }

    fn signalled(sim: &Rc<RefCell<Sim>>, fd: &OwnedFd) -> bool {
        sim.borrow()
            .signalled(fake_galcore::ino(fd.as_fd()))
            .expect("a fence of the sim")
    }

    fn err(step: Step, cause: Cause) -> GalcoreError {
        GalcoreError { step, cause }
    }

    #[test]
    fn galcore_parses_by_name_only_and_auto_never_picks_it() {
        assert_eq!(Requested::parse("galcore"), Ok(Requested::Galcore));
        for bad in ["Galcore", "gal-core", "galcore ", "vivante", "gc"] {
            assert!(Requested::parse(bad).unwrap_err().contains(
                "expected auto, sw_sync, vgem, panthor, v3d, kbase-kcpu, pvr-sw, galcore or none"
            ));
        }
        // The sw_sync rule never gives galcore, whatever it sees.
        for requested in [Requested::Auto, Requested::SwSync, Requested::Galcore] {
            for mounted in [true, false] {
                for node in [NodeState::Opened, NodeState::Missing] {
                    assert_ne!(choose(requested, mounted, node), Choice::Galcore);
                }
            }
        }
        assert_eq!(
            source_line(&choose(Requested::Galcore, true, NodeState::Opened)),
            "FENCE-SOURCE none reason=galcore-not-tried"
        );
    }

    #[test]
    fn galcore_choice_reasons() {
        assert_eq!(choose_galcore(GalcoreState::Opened), Choice::Galcore);
        assert_eq!(
            source_line(&Choice::Galcore),
            "FENCE-SOURCE galcore reason=opened"
        );
        for (state, reason) in [
            (GalcoreState::NotPresent, "galcore-not-present"),
            (
                GalcoreState::OpenError(io::ErrorKind::NotFound),
                "galcore-not-present",
            ),
            (
                GalcoreState::OpenError(io::ErrorKind::PermissionDenied),
                "galcore-permission-denied",
            ),
            (
                GalcoreState::OpenError(io::ErrorKind::Other),
                "galcore-open-failed-other",
            ),
            (GalcoreState::AbiUnknown, "galcore-abi-unknown"),
            (GalcoreState::NoNativeFence, "galcore-no-native-fence"),
            (
                GalcoreState::SetupFailed(Step::HwType),
                "galcore-setup-failed-hw-type",
            ),
            (
                GalcoreState::SetupFailed(Step::Create),
                "galcore-setup-failed-create",
            ),
            (
                GalcoreState::SetupFailed(Step::NativeFence),
                "galcore-setup-failed-native-fence",
            ),
            (
                GalcoreState::SetupFailed(Step::Destroy),
                "galcore-setup-failed-destroy",
            ),
            (
                GalcoreState::SelfTestFailed("hold"),
                "galcore-self-test-failed-hold",
            ),
            (
                GalcoreState::SelfTestFailed("release"),
                "galcore-self-test-failed-release",
            ),
            (
                GalcoreState::SelfTestFailed("status"),
                "galcore-self-test-failed-status",
            ),
        ] {
            assert_eq!(
                source_line(&choose_galcore(state)),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
    }

    #[test]
    fn galcore_errors_map_to_states() {
        let os = |errno| Cause::Os(io::Error::from_raw_os_error(errno));
        assert_eq!(
            galcore_state_of(&err(Step::Open, os(2))),
            GalcoreState::NotPresent
        );
        assert_eq!(
            galcore_state_of(&err(Step::Open, os(13))),
            GalcoreState::OpenError(io::ErrorKind::PermissionDenied)
        );
        assert_eq!(
            galcore_state_of(&err(Step::Open, os(6))),
            GalcoreState::OpenError(io::Error::from_raw_os_error(6).kind())
        );
        assert_eq!(
            galcore_state_of(&err(
                Step::Version,
                Cause::AbiUnknown {
                    nxp: composition_fd::galcore::ProbeReply::Status(-1),
                    st: None,
                }
            )),
            GalcoreState::AbiUnknown
        );
        assert_eq!(
            galcore_state_of(&err(Step::NativeFence, Cause::Status(-13))),
            GalcoreState::NoNativeFence
        );
        assert_eq!(
            galcore_state_of(&err(Step::NativeFence, Cause::NoDescriptor)),
            GalcoreState::SetupFailed(Step::NativeFence)
        );
        assert_eq!(
            galcore_state_of(&err(Step::NativeFence, os(25))),
            GalcoreState::SetupFailed(Step::NativeFence)
        );
        for step in [Step::HwType, Step::Create, Step::Signal, Step::Destroy] {
            assert_eq!(
                galcore_state_of(&err(step, Cause::Status(-1))),
                GalcoreState::SetupFailed(step)
            );
        }
        // The real opener on a path that does not exist.
        assert_eq!(
            open_galcore_device(Path::new("/nonexistent/galcore")).err(),
            Some(GalcoreState::NotPresent)
        );
        // open_galcore: an opener that says opened without a device.
        let (choice, device) = open_galcore::<()>(|| Err(GalcoreState::Opened));
        assert_eq!(
            source_line(&choice),
            "FENCE-SOURCE none reason=galcore-not-present"
        );
        assert!(device.is_none());
        assert_eq!(open_galcore(|| Ok(7)), (Choice::Galcore, Some(7)));
    }

    #[test]
    fn galcore_one_fresh_signal_per_point_fenced_before_it_is_set() {
        let (mut src, sim, log) = source(Sim::default());
        let fences: Vec<OwnedFd> = (1..=3).map(|p| src.create(p).unwrap()).collect();
        assert!(fences.iter().all(|f| !signalled(&sim, f)));
        assert_eq!(
            sim.borrow().actions(),
            [
                Call::Create(0, 1),
                Call::Fence(0, 1),
                Call::Create(0, 2),
                Call::Fence(0, 2),
                Call::Create(0, 3),
                Call::Fence(0, 3),
            ]
        );
        // One galcore_fence record per create, in order.
        assert_eq!(
            *log.borrow(),
            [
                "galcore_fence point=1 signal_id=1",
                "galcore_fence point=2 signal_id=2",
                "galcore_fence point=3 signal_id=3",
            ]
        );
        assert_eq!(src.pending_ids(), [1, 2, 3]);
        assert_eq!(src.hold_limit_ms(), None, "no timer ends a galcore fence");
    }

    #[test]
    fn galcore_record_is_logged_before_the_fence_is_handed_out() {
        let (mut src, sim, log) = source(Sim::default());
        let fd = src.create(1).unwrap();
        // The record is out by the time the caller holds the fence.
        assert_eq!(log.borrow().len(), 1);
        assert!(!signalled(&sim, &fd));
        // Ids follow the driver's (global) table, not the points.
        sim.borrow_mut().next_id = 40;
        src.create(2).unwrap();
        assert_eq!(log.borrow()[1], "galcore_fence point=2 signal_id=40");
        assert_eq!(
            galcore_fence_record(9, 77),
            "galcore_fence point=9 signal_id=77"
        );
    }

    #[test]
    fn galcore_signal_to_sets_then_destroys_points_up_to_p_in_order() {
        let (mut src, sim, _log) = source(Sim::default());
        let fences: Vec<OwnedFd> = (1..=3).map(|p| src.create(p).unwrap()).collect();
        sim.borrow_mut().calls.clear();
        src.signal_to(2).unwrap();
        assert_eq!(
            sim.borrow().actions(),
            [
                Call::Set(0, 1),
                Call::Destroy(0, 1),
                Call::Set(0, 2),
                Call::Destroy(0, 2),
            ]
        );
        assert!(signalled(&sim, &fences[0]) && signalled(&sim, &fences[1]));
        assert!(!signalled(&sim, &fences[2]));
        assert_eq!(src.pending_ids(), [3]);
        // Again, or lower: nothing left to do.
        sim.borrow_mut().calls.clear();
        src.signal_to(2).unwrap();
        src.signal_to(1).unwrap();
        assert!(sim.borrow().calls.is_empty());
        src.signal_to(3).unwrap();
        assert!(signalled(&sim, &fences[2]));
        assert!(sim.borrow().orphans().is_empty());
    }

    #[test]
    fn galcore_signal_all_and_drop_set_every_pending_id_before_the_close() {
        let (mut src, sim, _log) = source(Sim::default());
        let fences: Vec<OwnedFd> = (1..=3).map(|p| src.create(p).unwrap()).collect();
        src.signal_to(1).unwrap();
        sim.borrow_mut().calls.clear();
        src.signal_all().unwrap();
        assert_eq!(
            sim.borrow().calls,
            [
                Call::Set(0, 2),
                Call::Destroy(0, 2),
                Call::Set(0, 3),
                Call::Destroy(0, 3),
            ]
        );
        assert!(fences.iter().all(|f| signalled(&sim, f)));
        // Repeatable.
        src.signal_all().unwrap();
        // Drop with fences pending: set before the close.
        let f4 = src.create(4).unwrap();
        let f5 = src.create(5).unwrap();
        sim.borrow_mut().calls.clear();
        drop(src);
        assert_eq!(
            sim.borrow().calls,
            [
                Call::Set(0, 4),
                Call::Destroy(0, 4),
                Call::Set(0, 5),
                Call::Destroy(0, 5),
                Call::Close(0),
            ]
        );
        assert!(signalled(&sim, &f4) && signalled(&sim, &f5));
        assert!(sim.borrow().orphans().is_empty());
    }

    #[test]
    fn galcore_a_failed_set_stays_pending_and_is_retried() {
        let (mut src, sim, _log) = source(Sim::default());
        let fences: Vec<OwnedFd> = (1..=3).map(|p| src.create(p).unwrap()).collect();
        sim.borrow_mut().fail_set = vec![2];
        sim.borrow_mut().calls.clear();
        let e = src.signal_all().unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidInput, "{e}");
        assert!(e.to_string().starts_with("signal: "), "{e}");
        // Past the failure: 3 is set as well.
        assert_eq!(
            sim.borrow().calls,
            [
                Call::Set(0, 1),
                Call::Destroy(0, 1),
                Call::Set(0, 3),
                Call::Destroy(0, 3),
            ]
        );
        assert_eq!(src.pending_ids(), [2]);
        assert!(!signalled(&sim, &fences[1]));
        sim.borrow_mut().fail_set.clear();
        src.signal_all().unwrap();
        assert!(fences.iter().all(|f| signalled(&sim, f)));
        assert!(src.pending_ids().is_empty());
    }

    #[test]
    fn galcore_a_failed_destroy_is_reported_but_the_fence_is_released() {
        let (mut src, sim, _log) = source(Sim::default());
        let fd = src.create(1).unwrap();
        sim.borrow_mut().fail_destroy = Some(Fail::Status(-1));
        assert!(src.signal_to(1).is_err());
        assert!(signalled(&sim, &fd));
        assert!(src.pending_ids().is_empty(), "set: not tried again");
    }

    #[test]
    fn galcore_a_failed_native_fence_leaves_nothing_pending_and_no_record() {
        let (mut src, sim, log) = source(Sim {
            fail_fence: Some(Fail::Status(-13)),
            ..Sim::default()
        });
        let e = src.create(1).unwrap_err();
        assert!(e.to_string().contains("native-fence"), "{e}");
        // The signal made is set and destroyed; nothing logged or pending.
        assert_eq!(
            sim.borrow().actions(),
            [Call::Create(0, 1), Call::Set(0, 1), Call::Destroy(0, 1)]
        );
        assert!(log.borrow().is_empty());
        assert!(src.pending_ids().is_empty());
        // The point is used up; the next one works once the kernel does.
        sim.borrow_mut().fail_fence = None;
        assert!(src.create(1).is_err(), "a point is never asked twice");
        src.create(2).unwrap();
        assert_eq!(*log.borrow(), ["galcore_fence point=2 signal_id=2"]);
    }

    #[test]
    fn galcore_never_makes_a_fence_on_a_set_signal_or_two_on_one() {
        let (mut src, sim, _log) = source(Sim::default());
        for p in 1..=4 {
            let _fd = src.create(p).unwrap();
            src.signal_to(p).unwrap();
        }
        drop(src);
        let calls = sim.borrow().calls.clone();
        assert!(
            !calls
                .iter()
                .any(|c| matches!(c, Call::FenceOnSet(_) | Call::SecondFence(_))),
            "{calls:?}"
        );
    }

    #[test]
    fn galcore_fail_cannot_signal_an_error_and_changes_nothing() {
        let (mut src, sim, _log) = source(Sim::default());
        let fd = src.create(1).unwrap();
        sim.borrow_mut().calls.clear();
        assert_eq!(src.fail(1).unwrap(), None);
        assert!(sim.borrow().calls.is_empty());
        assert!(!signalled(&sim, &fd));
    }

    // 6.4.21 and build 1058597 are the STM32MP257F-DK's, as in
    // docs/fences/vendor-gpu-fence-sources-design.md §5 (observed
    // 2026-12-21). `hw_type: 1` is synthetic: the board answered 2
    // (docs/fences/in-fence-stm32mp257f-dk-2026-12-22.md).
    #[test]
    fn galcore_self_test_uses_its_own_signal_and_leaves_the_source_fresh() {
        let sim = fake_galcore::new(Sim {
            abi: Abi::St6_4_21,
            version: (6, 4, 21),
            build: 1058597,
            hw_type: 1,
            ..Sim::default()
        });
        let (log, sink) = logger();
        let mut src =
            GalcoreSource::self_tested(fake_galcore::open(&sim), sink).expect("self-test");
        assert_eq!(
            sim.borrow().actions(),
            [
                Call::Create(0, 1),
                Call::Fence(0, 1),
                Call::Set(0, 1),
                Call::Destroy(0, 1),
            ]
        );
        // The self-test logs no galcore_fence record: it releases its own.
        assert!(log.borrow().is_empty());
        let line = src.info_line().unwrap();
        assert!(
            line.starts_with(
                "GALCORE-SOURCE abi=st-6.4.21 version=6.4.21 build=1058597 hw_type=1 release_ms="
            ),
            "{line}"
        );
        // The source's first point is 1, on a fresh signal.
        src.create(1).unwrap();
        assert_eq!(*log.borrow(), ["galcore_fence point=1 signal_id=2"]);
    }

    #[test]
    fn galcore_info_line_format() {
        assert_eq!(
            galcore_info_line(
                Abi::Nxp6_4_11,
                (6, 4, 11),
                1190909,
                2,
                Duration::from_micros(250)
            ),
            "GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.250"
        );
        let (src, _sim, _log) = source(Sim::default());
        assert_eq!(
            src.info_line().unwrap(),
            "GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.250"
        );
    }

    #[test]
    fn galcore_self_test_failures_name_what_failed_and_release_the_signal() {
        let run = |s: Sim| {
            let sim = fake_galcore::new(s);
            let (_log, sink) = logger();
            let r = GalcoreSource::self_tested(fake_galcore::open(&sim), sink).err();
            // Whatever failed, no fence was left unset and the device closed.
            assert!(sim.borrow().orphans().is_empty());
            assert_eq!(sim.borrow().closed, [0]);
            r
        };
        assert_eq!(
            run(Sim {
                signals_at_once: true,
                ..Sim::default()
            }),
            Some(GalcoreState::SelfTestFailed("hold"))
        );
        assert_eq!(
            run(Sim {
                set_unseen: true,
                ..Sim::default()
            }),
            Some(GalcoreState::SelfTestFailed("release"))
        );
        assert_eq!(
            run(Sim {
                end_status: -22,
                ..Sim::default()
            }),
            Some(GalcoreState::SelfTestFailed("status"))
        );
        assert_eq!(
            run(Sim {
                fail_create: Some(Fail::Status(-1)),
                ..Sim::default()
            }),
            Some(GalcoreState::SetupFailed(Step::Create))
        );
        assert_eq!(
            run(Sim {
                fail_fence: Some(Fail::Status(-13)),
                ..Sim::default()
            }),
            Some(GalcoreState::NoNativeFence)
        );
        assert_eq!(
            run(Sim {
                fail_fence: Some(Fail::NoDescriptor),
                ..Sim::default()
            }),
            Some(GalcoreState::SetupFailed(Step::NativeFence))
        );
        assert_eq!(
            run(Sim {
                fail_destroy: Some(Fail::Status(-1)),
                ..Sim::default()
            }),
            Some(GalcoreState::SetupFailed(Step::Destroy))
        );
        // A set that fails: release; the fence stays unset in the fake,
        // since its set fails every time.
        let sim = fake_galcore::new(Sim {
            fail_set: vec![1],
            ..Sim::default()
        });
        let (_log, sink) = logger();
        assert_eq!(
            GalcoreSource::self_tested(fake_galcore::open(&sim), sink).err(),
            Some(GalcoreState::SelfTestFailed("release"))
        );
    }

    #[test]
    fn galcore_a_killed_holder_leaves_orphans_that_release_by_id_recovers() {
        let sim = fake_galcore::new(Sim::default());
        let (log, sink) = logger();
        let mut src = GalcoreSource::new(fake_galcore::open(&sim), Duration::ZERO, sink);
        let fences: Vec<OwnedFd> = (1..=2).map(|p| src.create(p).unwrap()).collect();
        // A SIGKILL: nothing of the source runs, the device just closes
        // (the process DB destroys its signals; their fences stay unset).
        std::mem::forget(src);
        {
            let mut s = sim.borrow_mut();
            for sig in s.signals.iter_mut() {
                sig.destroyed = true;
            }
        }
        assert_eq!(sim.borrow().orphans(), [1, 2]);
        // The ids come from the killed run's log.
        let ids: Vec<i32> = log
            .borrow()
            .iter()
            .map(|l| l.rsplit("signal_id=").next().unwrap().parse().unwrap())
            .collect();
        let mut out = Vec::new();
        let all = run_galcore_release(
            Path::new("/dev/galcore"),
            &ids,
            |_| Ok(fake_galcore::open(&sim)),
            &mut |l| out.push(l.to_string()),
        );
        assert!(all);
        assert_eq!(
            out,
            [
                "galcore_release signal_id=1 result=set",
                "galcore_release signal_id=2 result=set",
            ]
        );
        assert!(fences.iter().all(|f| signalled(&sim, f)));
        assert!(sim.borrow().orphans().is_empty());
        // Only sets: the release never destroys an id.
        assert!(!sim
            .borrow()
            .calls
            .iter()
            .any(|c| matches!(c, Call::Destroy(1, _))));
    }

    #[test]
    fn galcore_release_reports_each_id_and_goes_on_past_failures() {
        let sim = fake_galcore::new(Sim {
            fail_set: vec![5],
            ..Sim::default()
        });
        // Three ids of a "killed" client: 1, 2 exist; 5 fails; 9 unknown.
        let holder = fake_galcore::open(&sim);
        let _a = {
            let id = holder.create_signal().unwrap();
            holder.native_fence(id).unwrap()
        };
        let mut out = Vec::new();
        let all = run_galcore_release(
            Path::new("/dev/galcore"),
            &[1, 5, 9],
            |p| {
                assert_eq!(p, Path::new("/dev/galcore"));
                Ok(fake_galcore::open(&sim))
            },
            &mut |l| out.push(l.to_string()),
        );
        assert!(!all);
        assert_eq!(
            out,
            [
                "galcore_release signal_id=1 result=set".to_string(),
                "galcore_release signal_id=5 result=failed step=signal errno=22".to_string(),
                format!(
                    "galcore_release signal_id=9 result=failed step=signal \
                     status={INVALID_ARGUMENT}"
                ),
            ]
        );
        drop(holder);
    }

    #[test]
    fn galcore_release_open_failures_give_one_line_and_no_id_lines() {
        for (error, line) in [
            (
                err(Step::Open, Cause::Os(io::Error::from_raw_os_error(2))),
                "galcore_release result=open-failed reason=galcore-not-present step=open errno=2",
            ),
            (
                err(Step::Open, Cause::Os(io::Error::from_raw_os_error(13))),
                "galcore_release result=open-failed reason=galcore-permission-denied step=open \
                 errno=13",
            ),
            (
                err(
                    Step::Version,
                    Cause::AbiUnknown {
                        nxp: composition_fd::galcore::ProbeReply::Status(-1),
                        st: None,
                    },
                ),
                "galcore_release result=open-failed reason=galcore-abi-unknown step=version \
                 cause=abi-unknown",
            ),
            (
                err(Step::HwType, Cause::Status(-1)),
                "galcore_release result=open-failed reason=galcore-setup-failed-hw-type \
                 step=hw-type status=-1",
            ),
        ] {
            let mut out = Vec::new();
            let mut error = Some(error);
            let all = run_galcore_release::<FakeGalcore>(
                Path::new("/dev/galcore"),
                &[1, 2],
                |_| Err(error.take().unwrap()),
                &mut |l| out.push(l.to_string()),
            );
            assert!(!all);
            assert_eq!(out, [line]);
        }
    }

    #[test]
    fn galcore_error_fields_have_no_free_text() {
        assert_eq!(
            galcore_error_fields(&err(Step::NativeFence, Cause::NoDescriptor)),
            "step=native-fence cause=no-descriptor"
        );
        assert_eq!(
            galcore_error_fields(&err(Step::Signal, Cause::Os(io::Error::other("x y")))),
            "step=signal error=other"
        );
    }
}
