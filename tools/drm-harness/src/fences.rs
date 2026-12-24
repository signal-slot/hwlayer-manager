//! The in-fence scenarios F1-F4 of `docs/fences/imx95-board-check-design.md`
//! §4: `fence-hold`, `fence-signal`, `fence-error`, `fence-badfd`,
//! `fence-timeout`, and the group `fences` that runs them in that order.
//!
//! The pieces come from the pure modules: the fence-source decision rule
//! ([`crate::fence_source`]), the verdicts and statistics
//! ([`crate::fence_judge`]), the bad-descriptor cases
//! ([`crate::fence_badfd`]) and the presence lines ([`crate::fence_caps`]).
//! This module does the I/O and drives the engine.
//!
//! The fence source is a `sw_sync` timeline, and only when its node already
//! exists and opens (debugfs already mounted), or, with `--fence-source
//! vgem`, the `vgem` driver when its card already exists and opens
//! ([`fence_source::VgemSource`]), or, with `--fence-source panthor`, wait
//! jobs on the Mali GPU when a render node driven by `panthor` exists, opens
//! read-write, has `DRM_CAP_SYNCOBJ` 1 and sets up
//! ([`open_panthor_source`]), or, with `--fence-source v3d`, hold jobs on
//! the Raspberry Pi GPU when a render node driven by `v3d` exists, opens,
//! calibrates and passes its self-test ([`open_v3d_source`]), or, with
//! `--fence-source kbase-kcpu`, KCPU queue fences of the Arm vendor driver
//! `kbase` (kernel `dma_fence`s held behind a `sw_sync` gate, not GPU job
//! fences) when `/dev/mali0` exists, opens and passes its self-test
//! ([`open_kbase_source`]), or, with `--fence-source pvr-sw`, software
//! counting fences on a `pvrsrvkm` software timeline (not GPU job fences)
//! when a render node driven by `pvrsrvkm` exists, opens, switches to
//! sync-only software mode and passes its self-test on a second timeline
//! ([`open_pvr_sw_source`]), or, with `--fence-source galcore`, native
//! fences on Vivante `galcore` user signals that the harness sets from the
//! CPU (not GPU job fences) when `/dev/galcore` opens, answers a known ABI
//! and passes its self-test ([`open_galcore_source`]). Nothing is
//! mounted, loaded or configured. Otherwise the source is `none`, and the scenarios that need a
//! fence are BLOCKED `no fence source`. A writeback connector is reported
//! (`FENCE-WRITEBACK`), never used. `fence-error` (F3a) runs only with a
//! source whose [`FenceSource::fail`] can end a fence with an error (the
//! `panthor` source, [`fence_source::PanthorSource`], and the `v3d` source,
//! [`fence_source::V3dSource`]); `sw_sync`, `vgem`, `kbase-kcpu`, `pvr-sw`
//! and `galcore` cannot, so with them it is BLOCKED `no fence source that can signal an
//! error` ([`prepare_error`]). `fence-badfd` (F3b) needs no source. A `vgem`
//! fence signals itself 10 s after it was made, a `panthor` fence ends
//! with an error at the 5 s job timeout, and a `v3d` hold job runs out by
//! itself about 12 s after it starts, and the kernel force-signals a
//! `kbase-kcpu` fence with an error after its `fence_signal_timeout_ms`
//! (10 s by default), so a hold (`--hold-ms`) above the
//! source's limit ([`fence_source::VGEM_HOLD_LIMIT_MS`],
//! [`fence_source::PANTHOR_HOLD_LIMIT_MS`],
//! [`fence_source::V3D_HOLD_LIMIT_MS`],
//! [`fence_source::KBASE_KCPU_HOLD_LIMIT_MS`]) is BLOCKED as a limit of that
//! source ([`blocked_by_hold_limit`]).
//!
//! All scenarios of one run share one engine session, so that submission
//! ids never repeat within a log (`scripts/check-fence-order.sh`). Every
//! fence created is signalled before that session is closed, on every
//! path: [`run_one`] signals the timeline up to its last point after each
//! scenario (also after an error or a stop by SIGTERM or SIGINT) and waits
//! for a commit still pending to latch, [`run`] does it again at the end,
//! and [`FenceGuard`] signals again when dropped. A software timeline is not a producer: a pass says how the
//! kernel treats `IN_FENCE_FD`, nothing about a GPU, decoder or camera.

use std::fs::OpenOptions;
use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::Path;
use std::time::{Duration, Instant};

use composition_core::{
    BackendError, BufferId, BufferState, DisplayEvent, Error, Layer, Plan, PlaneId, PlaneKind,
    ReadyToken, Rect, Size, SubmissionId,
};
use composition_drm::{Card, DrmFailure};
use drm::control::{connector, Device as ControlDevice};
use drm::{ClientCapability, Device as BasicDevice};

use crate::draw::Op;
use crate::fence_badfd;
use crate::fence_caps;
use crate::fence_judge::{self, HoldObservation, SignalSample, TimeoutObservation, Verdict};
use crate::fence_source::{
    self, Choice, FenceSource, GalcoreDevice, GalcoreSource, KbaseKcpuSource, KcpuDevice,
    NodeState, PanthorDevice, PanthorSource, PvrSwDevice, PvrSwSource, Requested, V3dDevice,
    V3dSource, VgemSource,
};
use crate::record::{list, Record};
use crate::session::{describe, planes_of, Options, Session, LATCH_TIMEOUT};
use crate::trace::now_ns;

/// The fence scenarios in the order `fences` runs them, with their help.
pub const SCENARIOS: [(&str, &str); 5] = [
    (
        "fence-hold",
        "F1: frame A, then frame B with an unsignalled fence held --hold-ms;\n\
         \x20                 B must not latch and A's buffers must stay",
    ),
    (
        "fence-signal",
        "F2: --repeats times frame A, fenced frame B, signal; order and\n\
         \x20                 signal-to-presented latency",
    ),
    (
        "fence-error",
        "F3a: frame B with a fence that ended with an error (panthor, v3d);\n\
         \x20                 BLOCKED with sw_sync and vgem, which cannot signal one",
    ),
    (
        "fence-badfd",
        "F3b: negative, closed and not-sync_file IN_FENCE_FD must be refused;\n\
         \x20                 needs no fence source",
    ),
    (
        "fence-timeout",
        "F4: F1 and F2 with the engine's latch timeout below, then above\n\
         \x20                 --hold-ms",
    ),
];

/// The group that runs every fence scenario.
pub const GROUP: &str = "fences";

/// Step label printed by `fence-hold --hold-after-signal-ms` once frame B is
/// on screen.
pub const FRAME_B_SHOWN: &str = "fence-hold-frame-b-shown";
/// Step label printed when that after-signal hold ends.
pub const FRAME_B_HOLD_END: &str = "fence-hold-frame-b-hold-end";

/// Default `--hold-ms`.
pub const HOLD_MS: u64 = 5000;
/// Default `--repeats`.
pub const REPEATS: u32 = 20;
/// Largest `--repeats`.
pub const MAX_REPEATS: u32 = 1000;
/// How long `fence-signal` leaves frame B pending before the signal.
pub const PRE_SIGNAL_MS: u64 = 100;
/// Name of the fences in the kernel's sync debug output.
const FENCE_NAME: &str = "drm-harness";

/// Whether `name` is a fence scenario or the group.
pub fn is_fence_scenario(name: &str) -> bool {
    name == GROUP || SCENARIOS.iter().any(|(n, _)| *n == name)
}

/// The scenarios `name` runs, in order.
pub fn selected(name: &str) -> Vec<&'static str> {
    SCENARIOS
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| name == GROUP || *n == name)
        .collect()
}

/// The fence options of the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FenceOptions {
    /// `--fence-source`.
    pub requested: Requested,
    /// `--hold-ms`: how long F1 and F4 keep the fence unsignalled.
    pub hold_ms: u64,
    /// `--repeats`: F2 repetitions.
    pub repeats: u32,
    /// `--latch-timeout-ms`, first value: the engine's latch timeout of F4's
    /// first run, below the hold.
    pub latch_below_ms: u64,
    /// `--latch-timeout-ms`, second value: that of F4's second run, above it.
    pub latch_above_ms: u64,
    /// `--hold-after-signal-ms`: how long `fence-hold` keeps frame B on
    /// screen after it latched; 0 (the default) ends the scenario at once
    /// and prints no extra step line.
    pub hold_after_signal_ms: u64,
    /// `--frame-layers`: how many layers each frame of F1, F2 and F4 has
    /// (two, the default, or one on the primary plane).
    pub frame_layers: FrameLayers,
}

/// How many layers the frames of a fence scenario have (`--frame-layers`).
///
/// [`FrameLayers::Two`], the default, is the `two-planes` geometry every
/// fence scenario has always used: a full-screen bottom layer and a
/// half-size top layer in the middle. [`FrameLayers::One`] draws the same
/// picture into one full-screen buffer on the primary plane, for outputs
/// with one plane per CRTC (`imx-drm` on the Armadillo-X2); that buffer
/// carries the `IN_FENCE_FD`. Only F1, F2 and F4 have a one-layer form
/// ([`ONE_LAYER_SCENARIOS`]); F3a and F3b keep two layers. F5
/// (`readiness-latch`) takes the option too, for all three of its cases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameLayers {
    /// One full-screen layer on the primary plane.
    One,
    /// Two layers (the default).
    #[default]
    Two,
}

/// The scenarios that run with one layer under `--frame-layers 1`.
pub const ONE_LAYER_SCENARIOS: [&str; 3] = ["fence-hold", "fence-signal", "fence-timeout"];

impl FrameLayers {
    /// Parses the value of `--frame-layers`.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "1" => Ok(Self::One),
            "2" => Ok(Self::Two),
            other => Err(format!("--frame-layers: expected 1 or 2, not {other}")),
        }
    }

    /// The number of layers.
    pub fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
        }
    }

    /// The layers `scenario` runs with: these for F1, F2 and F4, always two
    /// for the others (F3a and F3b behave as without the option).
    pub fn for_scenario(self, scenario: &str) -> Self {
        if ONE_LAYER_SCENARIOS.contains(&scenario) {
            self
        } else {
            Self::Two
        }
    }
}

impl FenceOptions {
    /// Sets `--hold-after-signal-ms` (0 to 86400000, checked).
    pub fn with_hold_after_signal_ms(mut self, ms: u64) -> Result<Self, String> {
        let max_ms = crate::stop::MAX_SECONDS * 1000;
        if ms > max_ms {
            return Err(format!(
                "--hold-after-signal-ms: must be between 0 and {max_ms}"
            ));
        }
        self.hold_after_signal_ms = ms;
        Ok(self)
    }

    /// Sets `--frame-layers`.
    pub fn with_frame_layers(mut self, layers: FrameLayers) -> Self {
        self.frame_layers = layers;
        self
    }

    /// Checks and completes the options; `latch` is the parsed
    /// `--latch-timeout-ms BELOW[,ABOVE]` (defaults hold/2 and hold*2).
    pub fn new(
        requested: Requested,
        hold_ms: u64,
        repeats: u32,
        latch: (Option<u64>, Option<u64>),
    ) -> Result<Self, String> {
        let max_ms = crate::stop::MAX_SECONDS * 1000;
        if hold_ms == 0 || hold_ms > max_ms {
            return Err(format!("--hold-ms: must be between 1 and {max_ms}"));
        }
        if repeats == 0 || repeats > MAX_REPEATS {
            return Err(format!("--repeats: must be between 1 and {MAX_REPEATS}"));
        }
        let below = latch.0.unwrap_or(hold_ms / 2);
        let above = latch.1.unwrap_or(hold_ms.saturating_mul(2));
        if below == 0 || below >= hold_ms {
            return Err(format!(
                "--latch-timeout-ms: the first value ({below}) must be between 1 and \
                 --hold-ms ({hold_ms}), exclusive"
            ));
        }
        if above <= hold_ms || above > max_ms.saturating_mul(2) {
            return Err(format!(
                "--latch-timeout-ms: the second value ({above}) must be above --hold-ms \
                 ({hold_ms})"
            ));
        }
        Ok(Self {
            requested,
            hold_ms,
            repeats,
            latch_below_ms: below,
            latch_above_ms: above,
            hold_after_signal_ms: 0,
            frame_layers: FrameLayers::Two,
        })
    }
}

impl Default for FenceOptions {
    fn default() -> Self {
        Self::new(Requested::Auto, HOLD_MS, REPEATS, (None, None)).expect("defaults are valid")
    }
}

/// Parses `--latch-timeout-ms BELOW[,ABOVE]`; an empty part keeps its
/// default (`,12000` sets only the second).
pub fn parse_latch(text: &str) -> Result<(Option<u64>, Option<u64>), String> {
    let number = |part: &str| -> Result<Option<u64>, String> {
        if part.is_empty() {
            return Ok(None);
        }
        part.parse::<u64>()
            .map(Some)
            .map_err(|_| format!("--latch-timeout-ms: not a number: {part}"))
    };
    match text.split_once(',') {
        Some((below, above)) if !above.contains(',') => Ok((number(below)?, number(above)?)),
        Some(_) => Err("--latch-timeout-ms: give BELOW or BELOW,ABOVE".into()),
        None => Ok((number(text)?, None)),
    }
}

/// A `sw_sync` timeline as a [`FenceSource`]: remembers the point it is at
/// and the highest point a fence was created for, which
/// `composition_fd::sw_sync::Timeline` does not.
pub struct SwSync {
    timeline: composition_fd::sw_sync::Timeline,
    at: u32,
    created: u32,
}

impl SwSync {
    /// Opens a new timeline on the existing node. Never creates, mounts or
    /// loads anything (see `composition_fd::sw_sync::Timeline::open`).
    pub fn open() -> io::Result<Self> {
        let timeline = composition_fd::sw_sync::Timeline::open(Path::new(
            composition_fd::sw_sync::SW_SYNC_PATH,
        ))?;
        Ok(Self {
            timeline,
            at: 0,
            created: 0,
        })
    }
}

impl FenceSource for SwSync {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        let fd = self.timeline.create_fence(point, FENCE_NAME)?;
        self.created = self.created.max(point);
        Ok(fd)
    }

    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        if point > self.at {
            self.timeline.inc(point - self.at)?;
            self.at = point;
        }
        Ok(())
    }

    fn signal_all(&mut self) -> io::Result<()> {
        self.signal_to(self.created)
    }
}

/// The run's fence source. Hands out fences at increasing points, and
/// signals every fence it created when [`FenceGuard::finish`] is called and
/// again when it is dropped (also on unwinding).
pub struct FenceGuard {
    source: Box<dyn FenceSource>,
    next: u32,
}

impl FenceGuard {
    /// Takes the source.
    pub fn new(source: Box<dyn FenceSource>) -> Self {
        Self { source, next: 0 }
    }

    /// A new unsignalled fence and the point that signals it. The point is
    /// used up also when the source fails to make the fence, so that a
    /// source that had to release it (`panthor`) is not asked for it again.
    pub fn fence(&mut self) -> io::Result<(u32, OwnedFd)> {
        let point = self
            .next
            .checked_add(1)
            .ok_or_else(|| io::Error::other("timeline points exhausted"))?;
        self.next = point;
        let fd = self.source.create(point)?;
        Ok((point, fd))
    }

    /// Ends the fence of `point` with an error, if the source can (see
    /// [`FenceSource::fail`]).
    pub fn fail(&mut self, point: u32) -> io::Result<Option<i32>> {
        self.source.fail(point)
    }

    /// Signals the fence of `point` (and every earlier one).
    pub fn signal(&mut self, point: u32) -> io::Result<()> {
        self.source.signal_to(point)
    }

    /// Signals every fence created so far. Repeatable.
    pub fn finish(&mut self) -> io::Result<()> {
        self.source.signal_all()
    }

    /// The highest point handed out.
    pub fn last_point(&self) -> u32 {
        self.next
    }

    /// The source's hold limit (see [`FenceSource::hold_limit_ms`]).
    pub fn hold_limit_ms(&self) -> Option<u64> {
        self.source.hold_limit_ms()
    }
}

impl Drop for FenceGuard {
    fn drop(&mut self) {
        let _ = self.source.signal_all();
    }
}

/// Applies the decision rule: tries `open` only if a source was asked for
/// and debugfs is already mounted (`proc_mounts` is the text of
/// `/proc/mounts`). Returns the choice and, for `sw_sync`, the source.
pub fn pick<S>(
    requested: Requested,
    proc_mounts: &str,
    open: impl FnOnce() -> io::Result<S>,
) -> (Choice, Option<S>) {
    let mounted = fence_source::debugfs_mounted(proc_mounts);
    // Only `auto` and `sw_sync` open the sw_sync node.
    if !matches!(requested, Requested::Auto | Requested::SwSync) || !mounted {
        return (
            fence_source::choose(requested, mounted, NodeState::Missing),
            None,
        );
    }
    match open() {
        Ok(source) => (
            fence_source::choose(requested, mounted, NodeState::Opened),
            Some(source),
        ),
        Err(error) => {
            let node = if error.kind() == io::ErrorKind::NotFound {
                NodeState::Missing
            } else {
                NodeState::OpenError(error.kind())
            };
            (fence_source::choose(requested, mounted, node), None)
        }
    }
}

/// Opens the `panthor` source: `find` looks for the panthor render node and
/// `open` opens and sets it up (on the board
/// [`fence_source::open_panthor_device`]), each failure as the
/// [`fence_source::PanthorState`] it stopped at, which becomes the
/// `panthor-*` reason. The device is wrapped in a [`PanthorSource`];
/// dropping that (after [`FenceGuard`]'s `signal_all`) destroys the group
/// and the VM and closes the node.
pub fn open_panthor_source<D: PanthorDevice + 'static>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&Path) -> Result<D, fence_source::PanthorState>,
) -> (Choice, Option<Box<dyn FenceSource>>) {
    let (choice, device) = fence_source::open_panthor(find, open);
    (
        choice,
        device.map(|d| Box::new(PanthorSource::new(d)) as Box<dyn FenceSource>),
    )
}

/// Opens the `v3d` source: `find` looks for the v3d render node and `open`
/// opens it (on the board [`fence_source::open_v3d_producer`]), then the
/// chain is calibrated and one job self-tested
/// ([`V3dSource::calibrated`]); each failure is the
/// [`fence_source::V3dState`] it stopped at, which becomes the `v3d-*`
/// reason. Dropping the source (after [`FenceGuard`]'s `signal_all`)
/// releases what still holds and closes the node.
pub fn open_v3d_source<D: V3dDevice + 'static>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&Path) -> Result<D, fence_source::V3dState>,
) -> (Choice, Option<Box<dyn FenceSource>>) {
    let (choice, source) =
        fence_source::open_v3d(find, |path| open(path).and_then(V3dSource::calibrated));
    (choice, source.map(|s| Box::new(s) as Box<dyn FenceSource>))
}

/// Opens the `kbase-kcpu` source: `find` looks for the kbase device and
/// `open` opens it with its gate (on the board
/// [`fence_source::open_kbase_device`]), then one fence is self-tested
/// ([`KbaseKcpuSource::self_tested`]); each failure is the
/// [`fence_source::KbaseState`] it stopped at, which becomes the `kbase-*`
/// reason. Dropping the source (after [`FenceGuard`]'s `signal_all`)
/// advances the gate, deletes every queue and closes the device.
pub fn open_kbase_source<D: KcpuDevice + 'static>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl FnOnce(&Path) -> Result<D, fence_source::KbaseState>,
) -> (Choice, Option<Box<dyn FenceSource>>) {
    let (choice, source) = fence_source::open_kbase(find, |path| {
        open(path).and_then(KbaseKcpuSource::self_tested)
    });
    (choice, source.map(|s| Box::new(s) as Box<dyn FenceSource>))
}

/// Opens the `pvr-sw` source: `find` looks for the `pvrsrvkm` render node
/// and `open` opens one software timeline on it (on the board
/// [`fence_source::open_pvr_sw_device`]); it is called twice, for the
/// source and for the self-test's own timeline
/// ([`PvrSwSource::self_tested`]), which is closed before this returns.
/// Each failure is the [`fence_source::PvrSwState`] it stopped at, which
/// becomes the `pvr-sw-*` reason. Dropping the source (after
/// [`FenceGuard`]'s `signal_all`) closes the timeline, which signals any
/// fence still pending.
pub fn open_pvr_sw_source<D: PvrSwDevice + 'static>(
    find: impl FnOnce() -> io::Result<Option<std::path::PathBuf>>,
    open: impl Fn(&Path) -> Result<D, fence_source::PvrSwState>,
) -> (Choice, Option<Box<dyn FenceSource>>) {
    let (choice, source) =
        fence_source::open_pvr_sw(find, |path| PvrSwSource::self_tested(|| open(path)));
    (choice, source.map(|s| Box::new(s) as Box<dyn FenceSource>))
}

/// Opens the `galcore` source: `open` opens and probes `/dev/galcore` (on
/// the board [`fence_source::open_galcore_device`]), then the self-test
/// runs on a signal of its own ([`GalcoreSource::self_tested`]). Each
/// failure is the [`fence_source::GalcoreState`] it stopped at, which
/// becomes the `galcore-*` reason. Every fence the source makes is logged
/// with `log` as a `galcore_fence point=<p> signal_id=<id>` record before
/// it is used. Dropping the source (after [`FenceGuard`]'s `signal_all`)
/// sets every signal still pending before the device closes; a killed
/// harness cannot, and leaves its fences for `drm-harness galcore-release`.
pub fn open_galcore_source<D: GalcoreDevice + 'static>(
    open: impl FnOnce() -> Result<D, fence_source::GalcoreState>,
    log: fence_source::GalcoreLog,
) -> (Choice, Option<Box<dyn FenceSource>>) {
    let (choice, source) = fence_source::open_galcore(|| GalcoreSource::self_tested(open()?, log));
    (choice, source.map(|s| Box::new(s) as Box<dyn FenceSource>))
}

/// Opens the source `requested` names: `vgem` through
/// [`fence_source::open_vgem`] and `panthor` through
/// [`open_panthor_source`] and `v3d` through [`open_v3d_source`] on the
/// board's sysfs and `/dev/dri` (their render node only, never a card
/// node), `kbase-kcpu` through [`open_kbase_source`] on `/sys/class/misc`
/// and `/dev/mali0`, `pvr-sw` through [`open_pvr_sw_source`] on the
/// `pvrsrvkm` render node, `galcore` through [`open_galcore_source`] on
/// `/dev/galcore`, the others through [`pick`] on
/// `proc_mounts`. Prints nothing.
pub fn open_source(
    requested: Requested,
    proc_mounts: &str,
) -> (Choice, Option<Box<dyn FenceSource>>) {
    use composition_fd::{galcore, kbase, panthor, pvr, v3d, vgem};
    if requested == Requested::Galcore {
        return open_galcore_source(
            || fence_source::open_galcore_device(Path::new(galcore::DEV_GALCORE)),
            // Standard output is line-buffered: each record is out before
            // the fence is handed to the scenario.
            Box::new(|line: &str| println!("{line}")),
        );
    }
    if requested == Requested::PvrSw {
        return open_pvr_sw_source(
            || pvr::find_render_node(Path::new(vgem::SYS_CLASS_DRM)),
            fence_source::open_pvr_sw_device,
        );
    }
    if requested == Requested::KbaseKcpu {
        return open_kbase_source(
            || kbase::find_node(Path::new(kbase::SYS_CLASS_MISC), Path::new(kbase::DEV)),
            fence_source::open_kbase_device,
        );
    }
    if requested == Requested::V3d {
        return open_v3d_source(
            || v3d::find_render_node(Path::new(vgem::SYS_CLASS_DRM), Path::new(vgem::DEV_DRI)),
            fence_source::open_v3d_producer,
        );
    }
    if requested == Requested::Panthor {
        return open_panthor_source(
            || {
                panthor::find_render_node(
                    Path::new(vgem::SYS_CLASS_DRM),
                    Path::new(vgem::DEV_DRI),
                    panthor::PANTHOR_DRIVER_NAME,
                )
            },
            fence_source::open_panthor_device,
        );
    }
    if requested == Requested::Vgem {
        let (choice, device) = fence_source::open_vgem(
            || vgem::find_card_node(Path::new(vgem::SYS_CLASS_DRM), Path::new(vgem::DEV_DRI)),
            vgem::Vgem::open,
        );
        return (
            choice,
            device.map(|d| Box::new(VgemSource::new(d)) as Box<dyn FenceSource>),
        );
    }
    let (choice, source) = pick(requested, proc_mounts, SwSync::open);
    (choice, source.map(|s| Box::new(s) as Box<dyn FenceSource>))
}

/// The name of a chosen source, as on the `FENCE-SOURCE` line.
pub fn source_name(choice: &Choice) -> &'static str {
    match choice {
        Choice::SwSync => "sw_sync",
        Choice::Vgem => "vgem",
        Choice::Panthor => "panthor",
        Choice::V3d => "v3d",
        Choice::KbaseKcpu => "kbase-kcpu",
        Choice::PvrSw => "pvr-sw",
        Choice::Galcore => "galcore",
        Choice::None { .. } => "none",
    }
}

/// The scenarios that keep a fence unsignalled for `--hold-ms`.
const HOLDING: [&str; 4] = [
    "fence-hold",
    "fence-timeout",
    "implicit-hold",
    "implicit-override",
];

/// The verdict of a scenario whose hold the source cannot make: BLOCKED with
/// the source's limit, never a pass.
pub fn blocked_by_hold_limit(
    scenario: &str,
    source: &str,
    hold_ms: u64,
    limit_ms: Option<u64>,
) -> Option<Verdict> {
    if !HOLDING.contains(&scenario) {
        return None;
    }
    fence_source::hold_over_limit(source, hold_ms, limit_ms).map(Verdict::Blocked)
}

/// The verdict of a scenario that cannot run with this source, if any:
/// every scenario but `fence-badfd` needs a source, and `fence-error` one
/// that can signal an error, which `sw_sync` cannot.
pub fn blocked_by_source(scenario: &str, have_source: bool) -> Option<Verdict> {
    match scenario {
        "fence-badfd" => None,
        "fence-error" if have_source => Some(fence_judge::blocked_no_error_source()),
        _ if !have_source => Some(fence_judge::blocked_no_source()),
        _ => None,
    }
}

/// A fence the source has already ended with an error, for F3a.
pub struct ErroredFence {
    /// Its point.
    pub point: u32,
    /// The `sync_file`.
    pub fd: OwnedFd,
    /// The error it ended with, positive (`ECANCELED` is 125).
    pub errno: i32,
}

/// F3a's first step, before a session is opened or anything committed: a
/// new fence, ended with an error through [`FenceSource::fail`]. A source
/// that cannot do that (`sw_sync`, `vgem`) gives `BLOCKED no fence source
/// that can signal an error`, its fence signalled at once; a source that
/// fails gives a FAIL.
pub fn prepare_error(g: &mut FenceGuard) -> Result<ErroredFence, Verdict> {
    let (point, fd) = g
        .fence()
        .map_err(|e| Verdict::Fail(format!("create a fence: {e}")))?;
    match g.fail(point) {
        Ok(Some(errno)) => Ok(ErroredFence { point, fd, errno }),
        Ok(None) => {
            drop(fd);
            match g.signal(point) {
                Ok(()) => Err(fence_judge::blocked_no_error_source()),
                Err(e) => Err(Verdict::Fail(format!("signal the timeline: {e}"))),
            }
        }
        Err(e) => {
            let _ = g.signal(point);
            Err(Verdict::Fail(format!("end a fence with an error: {e}")))
        }
    }
}

/// The verdict a scenario gets before it runs, if any, and for F3a the
/// errored fence it then runs with: BLOCKED without a source, F3a as
/// [`prepare_error`] says, BLOCKED over the source's hold limit.
pub fn pre_verdict(
    name: &str,
    guard: Option<&mut FenceGuard>,
    source: &str,
    hold_ms: u64,
    limit_ms: Option<u64>,
) -> (Option<Verdict>, Option<ErroredFence>) {
    match (name, guard) {
        ("fence-error", Some(g)) => match prepare_error(g) {
            Ok(errored) => (None, Some(errored)),
            Err(verdict) => (Some(verdict), None),
        },
        (_, guard) => (
            blocked_by_source(name, guard.is_some())
                .or_else(|| blocked_by_hold_limit(name, source, hold_ms, limit_ms)),
            None,
        ),
    }
}

/// What F3a saw after frame B was handed with an errored fence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ErrorObservation {
    /// Validation or the commit refused frame B.
    pub refused: bool,
    /// Frame B was presented.
    pub b_presented: bool,
    /// Frame B's submission was dropped.
    pub b_dropped: bool,
    /// Frame A's buffers were released.
    pub a_released: bool,
}

/// F3a (`docs/fences/imx95-board-check-design.md` §4): frame B must not be
/// shown after an errored fence, and frame A must stay.
pub fn judge_error(errno: i32, obs: ErrorObservation) -> Verdict {
    if obs.b_presented {
        Verdict::Fail("frame B shown after an errored fence".into())
    } else if obs.a_released {
        Verdict::Fail("frame A's buffers released after an errored fence".into())
    } else if obs.refused {
        Verdict::Pass(format!(
            "errored fence (errno {errno}): frame B refused, frame A kept on its planes"
        ))
    } else if obs.b_dropped {
        Verdict::Pass(format!(
            "errored fence (errno {errno}): frame B dropped, frame A kept on its planes"
        ))
    } else {
        Verdict::Pass(format!(
            "errored fence (errno {errno}): frame B not shown within {} ms, frame A kept on \
             its planes",
            LATCH_TIMEOUT.as_millis()
        ))
    }
}

/// The `FENCE-SIGNAL` line printed just before each timeline signal
/// (`scripts/check-fence-order-README.md`).
pub fn signal_line(scenario: &str, rep: u32, submission: SubmissionId, t_ns: u64) -> String {
    Record::new("FENCE-SIGNAL")
        .field("scenario", scenario)
        .field("rep", rep)
        .field("submission", submission.0)
        .field("t_ns", t_ns)
        .to_string()
}

/// Whether the device lists a writeback connector (asked for with the
/// per-descriptor client capability; nothing is changed).
fn writeback_present(device: &Path) -> io::Result<bool> {
    let file = OpenOptions::new().read(true).write(true).open(device)?;
    let card = Card::from_fd(OwnedFd::from(file));
    card.set_client_capability(ClientCapability::Atomic, true)?;
    if card
        .set_client_capability(ClientCapability::WritebackConnectors, true)
        .is_err()
    {
        return Ok(false);
    }
    for handle in card.resource_handles()?.connectors() {
        if card.get_connector(*handle, false)?.interface() == connector::Interface::Writeback {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The source's own line after the `FENCE-SOURCE` line, if it has one
/// ([`FenceSource::info_line`]: `V3D-SOURCE ...` for `v3d`, `KBASE-SOURCE
/// ...` for `kbase-kcpu`, `PVR-SW-SOURCE ...` for `pvr-sw`, `GALCORE-SOURCE
/// ...` for `galcore`).
pub(crate) fn source_info(source: Option<&dyn FenceSource>) {
    if let Some(line) = source.and_then(|s| s.info_line()) {
        println!("{line}");
    }
}

/// The `fence_source` record after the `FENCE-SOURCE` line: the source's
/// hold limit, when it has one.
pub(crate) fn source_record(choice: &Choice, source: Option<&dyn FenceSource>) {
    if let Some(line) = source_record_line(choice, source) {
        println!("{line}");
    }
}

// --- fence-source-check: open a vendor source, self-test and hold, no display ---

/// The most fences `fence-source-check --hold` makes (a harness choice:
/// enough for an orphan-release test, few enough to read in one log).
pub const CHECK_MAX_HOLD: u32 = 64;

/// How often a hold of `fence-source-check` looks for a stop.
pub const CHECK_WAIT_SLICE: Duration = Duration::from_millis(50);

/// What `drm-harness fence-source-check` was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckOptions {
    /// `pvr-sw` or `galcore`; no other source is accepted.
    pub requested: Requested,
    /// `--hold <n>`: fences to make and hold; `None` exits after the
    /// self-test.
    pub hold: Option<u32>,
    /// `--hold-ms <ms>`: how long to hold; `None` with `--hold` holds
    /// until SIGTERM or SIGINT (or a kill).
    pub hold_ms: Option<u64>,
}

/// Parses the arguments after `fence-source-check`: `--fence-source
/// <pvr-sw|galcore> [--hold <n>] [--hold-ms <ms>]`. `Ok(None)` for
/// `--help`. The other sources are refused: only the vendor sources have a
/// self-test at open and nothing else to check without a display.
pub fn parse_check(args: &[String]) -> Result<Option<CheckOptions>, String> {
    let mut requested = None;
    let mut hold = None;
    let mut hold_ms = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = |key: &str| {
            iter.next()
                .ok_or_else(|| format!("fence-source-check: {key} needs a value"))
        };
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--fence-source" => {
                let v = value("--fence-source")?;
                requested = Some(match v.as_str() {
                    "pvr-sw" => Requested::PvrSw,
                    "galcore" => Requested::Galcore,
                    other => {
                        return Err(format!(
                            "fence-source-check: --fence-source: expected pvr-sw or galcore, got '{other}'"
                        ))
                    }
                });
            }
            "--hold" => {
                let v = value("--hold")?;
                let n = v
                    .parse::<u32>()
                    .ok()
                    .filter(|n| (1..=CHECK_MAX_HOLD).contains(n))
                    .ok_or_else(|| {
                        format!(
                            "fence-source-check: --hold: expected 1 to {CHECK_MAX_HOLD} fences, got '{v}'"
                        )
                    })?;
                hold = Some(n);
            }
            "--hold-ms" => {
                let v = value("--hold-ms")?;
                let max = crate::stop::MAX_SECONDS * 1000;
                let ms = v
                    .parse::<u64>()
                    .ok()
                    .filter(|ms| *ms <= max)
                    .ok_or_else(|| {
                        format!("fence-source-check: --hold-ms: expected 0 to {max}, got '{v}'")
                    })?;
                hold_ms = Some(ms);
            }
            other => return Err(format!("fence-source-check: unknown argument '{other}'")),
        }
    }
    let requested =
        requested.ok_or("fence-source-check: --fence-source <pvr-sw|galcore> is required")?;
    if hold_ms.is_some() && hold.is_none() {
        return Err("fence-source-check: --hold-ms needs --hold <n>".to_string());
    }
    Ok(Some(CheckOptions {
        requested,
        hold,
        hold_ms,
    }))
}

/// The `fence_source` record of [`source_record`], as text.
fn source_record_line(choice: &Choice, source: Option<&dyn FenceSource>) -> Option<String> {
    source.and_then(|s| s.hold_limit_ms()).map(|limit| {
        Record::new("fence_source")
            .field("source", source_name(choice))
            .field("hold_limit_ms", limit)
            .to_string()
    })
}

/// `drm-harness fence-source-check`: opens the source with `open` (on the
/// board [`open_source`], the opener of the fence scenarios, which runs
/// the source's self-test), and prints with `out` the `FENCE-SOURCE` line,
/// the source's info line (`PVR-SW-SOURCE ...` or `GALCORE-SOURCE ...`,
/// with the self-test's `release_ms`) and its `fence_source` record. With
/// `--hold n` it then makes n fences through a [`FenceGuard`] (`galcore`
/// logs one `galcore_fence point= signal_id=` record each as it makes
/// them), prints a `fence_hold` record, calls `wait` with `--hold-ms` (the
/// caller flushes its output before it waits) and releases every fence
/// with [`FenceGuard::finish`], printing a `fence_cleanup` record. Every
/// run ends with a `fence_source_check` record. Opens no DRM card, takes
/// no DRM master and commits nothing: nothing here has a display device.
/// Returns whether the source opened and every held fence was made and
/// released.
pub fn run_check(
    options: &CheckOptions,
    open: impl FnOnce(Requested) -> (Choice, Option<Box<dyn FenceSource>>),
    wait: impl FnOnce(Option<u64>),
    out: &mut dyn FnMut(&str),
) -> bool {
    let (choice, source) = open(options.requested);
    out(&fence_source::source_line(&choice));
    if let Some(line) = source.as_deref().and_then(|s| s.info_line()) {
        out(&line);
    }
    if let Some(line) = source_record_line(&choice, source.as_deref()) {
        out(&line);
    }
    let name = source_name(&choice);
    let end = |result: &str, held: u32| {
        Record::new("fence_source_check")
            .field("source", name)
            .field("held", held)
            .field("result", result)
            .to_string()
    };
    let Some(source) = source else {
        out(&end("not-opened", 0));
        return false;
    };
    let Some(count) = options.hold else {
        out(&end("opened", 0));
        return true;
    };
    let mut guard = FenceGuard::new(source);
    let mut fences = Vec::new();
    let mut made = true;
    for _ in 0..count {
        match guard.fence() {
            Ok((_, fd)) => fences.push(fd),
            Err(error) => {
                out(&Record::new("fence_hold")
                    .field("point", guard.last_point())
                    .field("result", "create-failed")
                    .field("error", error)
                    .to_string());
                made = false;
                break;
            }
        }
    }
    let held = u32::try_from(fences.len()).unwrap_or(u32::MAX);
    if made {
        out(&Record::new("fence_hold")
            .field("held", held)
            .field(
                "hold_ms",
                options
                    .hold_ms
                    .map_or("until-stopped".to_string(), |ms| ms.to_string()),
            )
            .field("pid", std::process::id())
            .to_string());
        wait(options.hold_ms);
    }
    let result = guard.finish();
    out(&Record::new("fence_cleanup")
        .field("signalled_to", guard.last_point())
        .field(
            "result",
            result
                .as_ref()
                .map_or_else(|e| e.to_string(), |()| "ok".to_string()),
        )
        .to_string());
    drop(fences);
    // Dropping the guard signals again and closes the source.
    drop(guard);
    let ok = made && result.is_ok();
    let word = match (made, result.is_ok()) {
        (true, true) => "released",
        (false, _) => "create-failed",
        (true, false) => "release-failed",
    };
    out(&end(word, held));
    ok
}

/// The hold of `fence-source-check`: returns after `hold_ms` or as soon as
/// `stopped` says so, looking every [`CHECK_WAIT_SLICE`]; without
/// `hold_ms` only on a stop. Returns whether the whole time was held.
pub fn check_wait(hold_ms: Option<u64>, stopped: &dyn Fn() -> bool) -> bool {
    let deadline = hold_ms.map(|ms| Instant::now() + Duration::from_millis(ms));
    loop {
        if stopped() {
            return false;
        }
        let slice = match deadline {
            Some(deadline) => {
                let now = Instant::now();
                if now >= deadline {
                    return true;
                }
                (deadline - now).min(CHECK_WAIT_SLICE)
            }
            None => CHECK_WAIT_SLICE,
        };
        std::thread::sleep(slice);
    }
}

/// What one fence scenario ended with.
pub struct FenceEnd {
    /// The verdict.
    pub verdict: Verdict,
    /// A stop cut the scenario off before its checks were made.
    pub cut_off: bool,
}

/// Runs the fence scenarios `scenario` selects and prints their verdicts.
/// Returns `(passed, failed, blocked)`.
pub fn run(options: &Options, fo: &FenceOptions, device: &Path, scenario: &str) -> (u32, u32, u32) {
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let (choice, source) = open_source(fo.requested, &mounts);
    println!("{}", fence_source::source_line(&choice));
    source_info(source.as_deref());
    source_record(&choice, source.as_deref());
    match fence_caps::probe(device) {
        Ok(topology) => {
            match writeback_present(device) {
                Ok(present) => println!("{}", fence_source::writeback_line(present)),
                Err(error) => Record::new("fence_probe")
                    .field("writeback", "unknown")
                    .field("error", error)
                    .emit(),
            }
            for line in fence_caps::lines(&fence_caps::caps(&topology)) {
                println!("{line}");
            }
        }
        Err(error) => Record::new("fence_probe")
            .field("device", device.display())
            .field("error", error)
            .emit(),
    }
    let mut guard = source.map(FenceGuard::new);
    let limit = guard.as_ref().and_then(FenceGuard::hold_limit_ms);
    // One engine session for the whole run, opened by the first scenario
    // that needs the device: submission ids then never repeat within one
    // log, as `scripts/check-fence-order.sh` requires.
    let mut session = None;
    let (mut passed, mut failed, mut blocked) = (0, 0, 0);
    for name in selected(scenario) {
        if fo.frame_layers != FrameLayers::Two {
            Record::new("fence_frame_layers")
                .field("scenario", name)
                .field("layers", fo.frame_layers.for_scenario(name).count())
                .emit();
        }
        let (verdict, errored) = pre_verdict(
            name,
            guard.as_mut(),
            source_name(&choice),
            fo.hold_ms,
            limit,
        );
        let end = match verdict {
            Some(verdict) => FenceEnd {
                verdict,
                cut_off: false,
            },
            None => end_of(
                name,
                run_one(
                    name,
                    options,
                    fo,
                    &mut session,
                    scenario,
                    guard.as_mut(),
                    errored,
                ),
            ),
        };
        println!("{}", fence_judge::verdict_line(name, &end.verdict));
        match end.verdict {
            Verdict::Pass(_) => passed += 1,
            Verdict::Fail(_) => failed += 1,
            Verdict::Blocked(_) => blocked += 1,
        }
        if end.cut_off || crate::stop::requested() {
            break;
        }
    }
    if let Some(guard) = guard.as_mut() {
        let result = guard.finish();
        if let Some(s) = session.as_mut() {
            settle(s);
        }
        Record::new("fence_cleanup")
            .field("signalled_to", guard.last_point())
            .field(
                "result",
                result.map_or_else(|e| e.to_string(), |()| "ok".to_string()),
            )
            .emit();
    }
    // The session closes here, before the guard: every fence is signalled.
    drop(session);
    (passed, failed, blocked)
}

/// Runs one scenario on the run's session (opened here if it is not yet),
/// then signals every fence created so far and lets a commit still waiting
/// on one latch. This runs after an error and a stop as well. `errored` is
/// F3a's fence ([`pre_verdict`]).
fn run_one(
    name: &str,
    options: &Options,
    fo: &FenceOptions,
    session: &mut Option<Session>,
    label: &str,
    mut guard: Option<&mut FenceGuard>,
    errored: Option<ErroredFence>,
) -> Result<Verdict, String> {
    if session.is_none() {
        *session = Some(Session::open(options, label)?);
    }
    let Some(s) = session.as_mut() else {
        return Err("no session".into());
    };
    let g = guard.as_deref_mut();
    let result = match (name, g) {
        ("fence-badfd", _) => badfd(s),
        ("fence-hold", Some(g)) => hold(s, g, fo),
        ("fence-signal", Some(g)) => signal(s, g, fo),
        ("fence-timeout", Some(g)) => timeout(s, g, fo),
        ("fence-error", Some(_)) => match errored {
            Some(errored) => error(s, errored),
            None => Ok(fence_judge::blocked_no_error_source()),
        },
        _ => Ok(fence_judge::blocked_no_source()),
    };
    let cleanup = guard.map(|g| g.finish());
    settle(s);
    match (result, cleanup) {
        (Ok(_), Some(Err(error))) => Err(format!("signal the timeline at the end: {error}")),
        (result, _) => result,
    }
}

/// The verdict of a scenario's result; a stop before the checks is a cut-off.
pub(crate) fn end_of(name: &str, result: Result<Verdict, String>) -> FenceEnd {
    match result {
        Ok(verdict) => FenceEnd {
            verdict,
            cut_off: false,
        },
        Err(error) if error == crate::stop::STOPPED => FenceEnd {
            verdict: Verdict::Fail(
                "stopped by SIGTERM or SIGINT before the checks were made; every fence signalled"
                    .into(),
            ),
            cut_off: true,
        },
        Err(error) => {
            Record::new("error")
                .field("scenario", name)
                .field("message", &error)
                .emit();
            FenceEnd {
                verdict: Verdict::Fail(error),
                cut_off: false,
            }
        }
    }
}

/// Waits up to [`LATCH_TIMEOUT`] for the output to have no commit pending,
/// taking the events. Errors are ignored: this is cleanup.
pub(crate) fn settle(s: &mut Session) {
    let deadline = Instant::now() + LATCH_TIMEOUT;
    while s.engine.backend().pending_latch(s.output).is_some() && Instant::now() < deadline {
        let _ = s
            .engine
            .backend()
            .wait_for_events(Some(Duration::from_millis(20)));
        let _ = s.drain();
    }
    let _ = s.drain();
}

/// Frames A (unfenced, red over green) and B (blue over yellow), A
/// presented: on the `two-planes` geometry, or with `--frame-layers 1` the
/// same picture in one full-screen buffer per frame.
pub(crate) struct Pictures {
    pub(crate) a_layers: Vec<Layer>,
    pub(crate) b_layers: Vec<Layer>,
    pub(crate) a_buffers: Vec<BufferId>,
    pub(crate) b_buffers: Vec<BufferId>,
    pub(crate) a_plan: Plan,
    pub(crate) submitted: u64,
}

/// One layer of a frame before its buffer exists: the buffer's size and
/// drawing, and where the layer shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LayerSpec {
    pub(crate) size: Size,
    pub(crate) ops: Vec<Op>,
    pub(crate) source: Rect,
    pub(crate) destination: Rect,
}

/// The layers of one frame on an output of `size`: `bottom` full screen
/// with a `top` rectangle of half the size in the middle. Two layers (the
/// `two-planes` geometry, bottom first) or one buffer with both drawn.
pub(crate) fn frame_specs(
    layers: FrameLayers,
    size: Size,
    bottom: u32,
    top: u32,
) -> Vec<LayerSpec> {
    let (w, h) = (size.width, size.height);
    let half = Size::new(w / 2, h / 2);
    let whole = Rect::new(0, 0, w, h);
    let middle = Rect::new((w / 4) as i32, (h / 4) as i32, half.width, half.height);
    let fill = |rect: Rect, colour: u32| Op::Fill { rect, colour };
    match layers {
        FrameLayers::Two => vec![
            LayerSpec {
                size,
                ops: vec![fill(whole, bottom)],
                source: whole,
                destination: whole,
            },
            LayerSpec {
                size: half,
                ops: vec![fill(Rect::new(0, 0, half.width, half.height), top)],
                source: Rect::new(0, 0, half.width, half.height),
                destination: middle,
            },
        ],
        FrameLayers::One => vec![LayerSpec {
            size,
            ops: vec![fill(whole, bottom), fill(middle, top)],
            source: whole,
            destination: whole,
        }],
    }
}

/// The verdict of a one-layer scenario whose frame A was not planned as one
/// layer on the primary plane: BLOCKED, as that is what the mode measures.
/// `assigned` is each assigned plane with its kind. Two layers: never.
pub(crate) fn blocked_by_frame_layers(
    layers: FrameLayers,
    assigned: &[(u32, PlaneKind)],
) -> Option<Verdict> {
    if layers != FrameLayers::One {
        return None;
    }
    match assigned {
        [(_, PlaneKind::Primary)] => None,
        [(id, kind)] => Some(Verdict::Blocked(format!(
            "one-layer frame not on the primary plane (plane {id} is {kind:?})"
        ))),
        other => Some(Verdict::Blocked(format!(
            "one-layer frame planned on {} planes, not the primary plane alone",
            other.len()
        ))),
    }
}

/// Each plane of `plan` with its kind, in layer order.
fn plan_kinds(s: &Session, plan: &Plan) -> Vec<(u32, PlaneKind)> {
    let caps = s.engine.capabilities();
    planes_of(plan)
        .into_iter()
        .map(|id| {
            let kind = caps
                .planes
                .iter()
                .find(|p| p.id == PlaneId(id))
                .map_or(PlaneKind::Overlay, |p| p.kind);
            (id, kind)
        })
        .collect()
}

/// [`blocked_by_frame_layers`] for frame A of `p`, then the missing
/// `IN_FENCE_FD` check every scenario makes on it.
pub(crate) fn blocked_frame_a(s: &Session, p: &Pictures, layers: FrameLayers) -> Option<Verdict> {
    blocked_by_frame_layers(layers, &plan_kinds(s, &p.a_plan))
        .or_else(|| missing_in_fence(s, &p.a_plan).map(fence_judge::blocked_missing_plane))
}

pub(crate) const A_EXPECT: &str = "frame A: red rectangle over green full screen";
pub(crate) const B_EXPECT: &str = "frame B: blue rectangle over yellow full screen";

/// Allocates and draws the buffers of `specs`, one per layer, and returns
/// the frame's layers and buffers.
fn draw_frame(s: &mut Session, specs: &[LayerSpec]) -> Result<(Vec<Layer>, Vec<BufferId>), String> {
    let mut layers = Vec::with_capacity(specs.len());
    for (i, spec) in specs.iter().enumerate() {
        let buffer = s.dumb(
            i,
            spec.size,
            composition_core::PixelFormat::XRGB8888,
            &spec.ops,
        )?;
        layers.push(Layer::new(buffer, spec.source, spec.destination, i as i32));
    }
    let buffers = layers.iter().map(|l| l.buffer).collect();
    Ok((layers, buffers))
}

/// [`setup_layers`] with two layers, the geometry every scenario but F1, F2
/// and F4 under `--frame-layers 1` uses.
pub(crate) fn setup(s: &mut Session, name: &str) -> Result<Pictures, String> {
    setup_layers(s, name, FrameLayers::Two)
}

/// Frames A and B with `layers` layers each, frame A presented.
pub(crate) fn setup_layers(
    s: &mut Session,
    name: &str,
    layers: FrameLayers,
) -> Result<Pictures, String> {
    let p = s.palette;
    let size = s.size;
    let (a_layers, a_buffers) = draw_frame(s, &frame_specs(layers, size, p.green, p.red))?;
    let (b_layers, b_buffers) = draw_frame(s, &frame_specs(layers, size, p.yellow, p.blue))?;
    Record::new("step")
        .field("label", format!("{name}-a"))
        .field("expect", A_EXPECT)
        .field("t_ns", now_ns())
        .emit();
    let shown = s.present(&a_layers)?;
    s.print_plan(&format!("{name}-a"), &a_layers, &shown.plan);
    Ok(Pictures {
        a_layers,
        b_layers,
        a_buffers,
        b_buffers,
        a_plan: shown.plan,
        submitted: 1,
    })
}

/// The first plane of `plan` without `IN_FENCE_FD`.
pub(crate) fn missing_in_fence(s: &Session, plan: &Plan) -> Option<u32> {
    planes_of(plan)
        .into_iter()
        .find(|id| !s.engine.backend().plane_in_fence_supported(PlaneId(*id)))
}

/// Frame B, committed with `fence` through the readiness API.
pub(crate) enum Fenced {
    Committed {
        submission: SubmissionId,
        token: ReadyToken,
    },
    MissingPlane(u32),
}

pub(crate) fn commit_fenced(
    s: &mut Session,
    p: &mut Pictures,
    name: &str,
    fence: OwnedFd,
) -> Result<Fenced, String> {
    let token = s.engine.backend_mut().import_fence(fence);
    let result = commit_with_token(s, p, name, token);
    if !matches!(result, Ok(Fenced::Committed { .. })) {
        // Nothing waits on the token: let the backend close its descriptors.
        let _ = s.engine.readiness_failed(token);
    }
    result
}

fn commit_with_token(
    s: &mut Session,
    p: &mut Pictures,
    name: &str,
    token: ReadyToken,
) -> Result<Fenced, String> {
    for &b in &p.b_buffers {
        s.engine
            .begin_write(b)
            .map_err(|e| format!("begin_write B: {}", describe(&e)))?;
        s.engine
            .finish_write_pending(b, token)
            .map_err(|e| format!("finish_write_pending B: {}", describe(&e)))?;
    }
    s.tick();
    let frame = s.frame(&p.b_layers);
    let plan = s
        .engine
        .validate(&frame)
        .map_err(|e| format!("validate B: {}", describe(&e)))?;
    s.print_plan(&format!("{name}-b"), &p.b_layers, &plan);
    if let Some(id) = missing_in_fence(s, &plan) {
        return Ok(Fenced::MissingPlane(id));
    }
    let submission = s
        .engine
        .commit(&frame, &plan)
        .map_err(|e| format!("commit B: {}", describe(&e)))?;
    p.submitted += 1;
    Record::new("commit")
        .field("step", format!("{name}-b"))
        .field("submission", submission.0)
        .field("fenced", "yes")
        .field("planes", list(planes_of(&plan)))
        .emit();
    Ok(Fenced::Committed { submission, token })
}

/// Events with the monotonic time they were taken, in nanoseconds.
pub(crate) type Timed = Vec<(u64, DisplayEvent)>;

/// Collects events for `ms` or until `done` says so. A stop ends it with
/// [`crate::stop::STOPPED`].
pub(crate) fn collect(
    s: &mut Session,
    ms: u64,
    mut done: impl FnMut(&Timed) -> bool,
) -> Result<Timed, String> {
    let deadline = Instant::now() + Duration::from_millis(ms);
    let mut events = Timed::new();
    loop {
        crate::stop::check()?;
        let batch = s.drain()?;
        let t = now_ns();
        events.extend(batch.into_iter().map(|e| (t, e)));
        if done(&events) {
            return Ok(events);
        }
        let now = Instant::now();
        if now >= deadline {
            return Ok(events);
        }
        s.wait((deadline - now).min(Duration::from_millis(20)))?;
    }
}

pub(crate) fn presented(events: &Timed, submission: SubmissionId) -> Option<u64> {
    events.iter().find_map(|(t, e)| match e {
        DisplayEvent::Presented { submission: s, .. } if *s == submission => Some(*t),
        _ => None,
    })
}

pub(crate) fn dropped(events: &Timed, submission: SubmissionId) -> bool {
    events
        .iter()
        .any(|(_, e)| matches!(e, DisplayEvent::Dropped { submission: s, .. } if *s == submission))
}

fn timed_out(events: &Timed, submission: SubmissionId) -> bool {
    events.iter().any(
        |(_, e)| matches!(e, DisplayEvent::LatchTimeout { submission: s, .. } if *s == submission),
    )
}

/// When the last of `buffers` was released, if all were.
fn released(events: &Timed, buffers: &[BufferId]) -> Option<u64> {
    buffers
        .iter()
        .map(|b| {
            events.iter().find_map(|(t, e)| match e {
                DisplayEvent::Released { buffer } if buffer == b => Some(*t),
                _ => None,
            })
        })
        .try_fold(0u64, |latest, t| t.map(|t| latest.max(t)))
}

pub(crate) fn any_released(events: &Timed, buffers: &[BufferId]) -> bool {
    events
        .iter()
        .any(|(_, e)| matches!(e, DisplayEvent::Released { buffer } if buffers.contains(buffer)))
}

/// The page-flip time of `submission` on the kernel's monotonic clock, if
/// the backend logged it as the output's last latch.
pub(crate) fn flip_ns(s: &Session, submission: SubmissionId) -> Option<u64> {
    let latch = s.engine.backend().last_latch(s.output)?;
    (latch.submission == submission)
        .then(|| u64::try_from(latch.timestamp.as_nanos()).unwrap_or(u64::MAX))
}

pub(crate) fn step(label: &str, expect: &str) {
    Record::new("step")
        .field("label", label)
        .field("expect", expect)
        .field("t_ns", now_ns())
        .emit();
}

/// Prints the `FENCE-SIGNAL` line, then signals.
pub(crate) fn signal_now(
    g: &mut FenceGuard,
    name: &str,
    rep: u32,
    submission: SubmissionId,
    point: u32,
) -> Result<u64, String> {
    let t = now_ns();
    println!("{}", signal_line(name, rep, submission, t));
    g.signal(point)
        .map_err(|e| format!("signal the timeline: {e}"))?;
    Ok(t)
}

pub(crate) fn new_fence(g: &mut FenceGuard) -> Result<(u32, OwnedFd), String> {
    g.fence().map_err(|e| format!("create a fence: {e}"))
}

/// The opt-in hold after the signal: nothing when `ms` is 0, else the
/// `frame-b-shown` step, `wait`, then the `hold-end` step.
fn after_signal_hold(
    ms: u64,
    mut emit: impl FnMut(&str, &str),
    wait: impl FnOnce(u64) -> Result<(), String>,
) -> Result<(), String> {
    if ms == 0 {
        return Ok(());
    }
    emit(FRAME_B_SHOWN, B_EXPECT);
    wait(ms)?;
    emit(FRAME_B_HOLD_END, B_EXPECT);
    Ok(())
}

/// F1: an unsignalled fence holds the previous frame.
fn hold(s: &mut Session, g: &mut FenceGuard, fo: &FenceOptions) -> Result<Verdict, String> {
    const NAME: &str = "fence-hold";
    let mut p = setup_layers(s, NAME, fo.frame_layers)?;
    if let Some(verdict) = blocked_frame_a(s, &p, fo.frame_layers) {
        return Ok(verdict);
    }
    let (point, fence) = new_fence(g)?;
    let (submission, token) = match commit_fenced(s, &mut p, NAME, fence)? {
        Fenced::Committed { submission, token } => (submission, token),
        Fenced::MissingPlane(id) => return Ok(fence_judge::blocked_missing_plane(id)),
    };
    step(&format!("{NAME}-start"), A_EXPECT);
    let held = collect(s, fo.hold_ms, |_| false)?;
    step(&format!("{NAME}-end"), A_EXPECT);
    let b = presented(&held, submission).is_some();
    let obs = HoldObservation {
        b_latched: b,
        b_presented: b,
        a_released: any_released(&held, &p.a_buffers),
    };
    let was_dropped = dropped(&held, submission);
    signal_now(g, NAME, 1, submission, point)?;
    step(&format!("{NAME}-signalled"), B_EXPECT);
    let after = collect(s, LATCH_TIMEOUT.as_millis() as u64, |e| {
        presented(e, submission).is_some() || dropped(e, submission)
    })?;
    s.engine.readiness_signalled(token);
    Record::new("fence_hold")
        .field("hold_ms", fo.hold_ms)
        .field("b_latched_in_hold", b)
        .field("a_released_in_hold", obs.a_released)
        .field("b_dropped", was_dropped || dropped(&after, submission))
        .field(
            "b_presented_after_signal",
            presented(&after, submission).is_some(),
        )
        .emit();
    after_signal_hold(fo.hold_after_signal_ms, step, |ms| {
        collect(s, ms, |_| false).map(|_| ())
    })?;
    let verdict = fence_judge::judge_hold(fo.hold_ms, obs);
    Ok(match verdict {
        Verdict::Pass(_) if was_dropped => {
            Verdict::Fail("frame B dropped while the fence was unsignalled".into())
        }
        v => v,
    })
}

/// F2: the signal releases the flip; latency from the signal to the flip.
fn signal(s: &mut Session, g: &mut FenceGuard, fo: &FenceOptions) -> Result<Verdict, String> {
    const NAME: &str = "fence-signal";
    let mut p = setup_layers(s, NAME, fo.frame_layers)?;
    if let Some(verdict) = blocked_frame_a(s, &p, fo.frame_layers) {
        return Ok(verdict);
    }
    let mut samples = Vec::new();
    let (mut latched, mut dropped_n, mut violations) = (1u64, 0u64, 0u64);
    let mut problem = None;
    for rep in 1..=fo.repeats {
        if rep > 1 {
            s.present(&p.a_layers)?;
            p.submitted += 1;
            latched += 1;
        }
        let (point, fence) = new_fence(g)?;
        let (submission, token) = match commit_fenced(s, &mut p, NAME, fence)? {
            Fenced::Committed { submission, token } => (submission, token),
            Fenced::MissingPlane(id) => return Ok(fence_judge::blocked_missing_plane(id)),
        };
        let before = collect(s, PRE_SIGNAL_MS, |_| false)?;
        let early = presented(&before, submission).is_some();
        if early {
            violations += 1;
        }
        let t_signal = signal_now(g, NAME, rep, submission, point)?;
        let mut after = before;
        after.extend(collect(s, LATCH_TIMEOUT.as_millis() as u64, |e| {
            dropped(e, submission)
                || (presented(e, submission).is_some() && released(e, &p.a_buffers).is_some())
        })?);
        s.engine.readiness_signalled(token);
        if dropped(&after, submission) {
            dropped_n += 1;
            problem = Some(format!("rep {rep}: submission {} dropped", submission.0));
            break;
        }
        let Some(seen) = presented(&after, submission) else {
            problem = Some(format!(
                "rep {rep}: submission {} not presented within {} ms of the signal",
                submission.0,
                LATCH_TIMEOUT.as_millis()
            ));
            break;
        };
        latched += 1;
        let flip = flip_ns(s, submission).unwrap_or(seen);
        let a_released = released(&after, &p.a_buffers).unwrap_or(u64::MAX);
        // `flip` is the kernel's page-flip timestamp; `seen` and `a_released`
        // are host times. They are only compared as `order_break` says.
        let sample = SignalSample {
            t_signal_ns: t_signal,
            flip_ns: flip,
            presented_ns: seen,
            a_released_ns: a_released,
        };
        let mut record = Record::new("fence_signal")
            .field("rep", rep)
            .field("submission", submission.0)
            .field("early", early)
            .field(
                "signal_to_presented_ms",
                format!("{:.3}", flip.saturating_sub(t_signal) as f64 / 1e6),
            )
            .field("flip_from", if flip == seen { "event" } else { "vblank" });
        record = match fence_judge::order_break(&sample) {
            None => record.field("order", "ok"),
            Some(b) => record
                .field("order", format!("{}>{}", b.first, b.second))
                .field(&format!("{}_ns", b.first), b.first_ns)
                .field(&format!("{}_ns", b.second), b.second_ns),
        };
        record.emit();
        samples.push(sample);
    }
    let report = fence_judge::judge_signal(&samples, p.submitted, latched, dropped_n, violations);
    if let Some(latency) = &report.latency {
        println!("{}", fence_judge::summary_line(latency));
    }
    Ok(match (problem, report.verdict) {
        (Some(problem), Verdict::Fail(reason)) => Verdict::Fail(format!("{problem}; {reason}")),
        (Some(problem), _) => Verdict::Fail(problem),
        (None, verdict) => verdict,
    })
}

/// One run of F4 with the engine's latch timeout at `latch_ms`.
fn timeout_run(
    s: &mut Session,
    g: &mut FenceGuard,
    p: &mut Pictures,
    fo: &FenceOptions,
    rep: u32,
    latch_ms: u64,
) -> Result<Verdict, String> {
    const NAME: &str = "fence-timeout";
    if rep > 1 {
        s.present(&p.a_layers)?;
        p.submitted += 1;
    }
    s.engine.set_latch_timeout(Some(latch_ms));
    let (point, fence) = new_fence(g)?;
    let committed = commit_fenced(s, p, NAME, fence);
    let (submission, token) = match committed {
        Ok(Fenced::Committed { submission, token }) => (submission, token),
        Ok(Fenced::MissingPlane(id)) => {
            s.engine.set_latch_timeout(None);
            return Ok(fence_judge::blocked_missing_plane(id));
        }
        Err(e) => {
            s.engine.set_latch_timeout(None);
            return Err(e);
        }
    };
    step(&format!("{NAME}-{rep}-start"), A_EXPECT);
    let held = collect(s, fo.hold_ms, |_| false);
    step(&format!("{NAME}-{rep}-end"), A_EXPECT);
    let held = held.inspect_err(|_| s.engine.set_latch_timeout(None))?;
    signal_now(g, NAME, rep, submission, point)?;
    let after = collect(s, LATCH_TIMEOUT.as_millis() as u64, |e| {
        presented(e, submission).is_some() || dropped(e, submission)
    });
    s.engine.set_latch_timeout(None);
    let after = after?;
    s.engine.readiness_signalled(token);
    let early = presented(&held, submission).is_some();
    let obs = TimeoutObservation {
        timeout_reported: timed_out(&held, submission),
        stayed_pending: !dropped(&held, submission),
        latched_after_signal: presented(&after, submission).is_some(),
        second_timeout: timed_out(&after, submission),
    };
    Record::new("fence_timeout")
        .field("rep", rep)
        .field("latch_timeout_ms", latch_ms)
        .field("hold_ms", fo.hold_ms)
        .field("timeout_reported", obs.timeout_reported)
        .field("stayed_pending", obs.stayed_pending)
        .field("b_latched_in_hold", early)
        .field("latched_after_signal", obs.latched_after_signal)
        .field("second_timeout", obs.second_timeout)
        .emit();
    if early {
        return Ok(Verdict::Fail(
            "frame B latched while the fence was unsignalled".into(),
        ));
    }
    Ok(fence_judge::judge_timeout(obs))
}

/// F4: waiting on a fence versus the engine's latch timeout, below and then
/// above the hold.
fn timeout(s: &mut Session, g: &mut FenceGuard, fo: &FenceOptions) -> Result<Verdict, String> {
    let mut p = setup_layers(s, "fence-timeout", fo.frame_layers)?;
    if let Some(verdict) = blocked_frame_a(s, &p, fo.frame_layers) {
        return Ok(verdict);
    }
    let mut parts = Vec::new();
    let mut failed = false;
    for (rep, (label, latch_ms)) in [("below", fo.latch_below_ms), ("above", fo.latch_above_ms)]
        .into_iter()
        .enumerate()
    {
        let verdict = timeout_run(s, g, &mut p, fo, rep as u32 + 1, latch_ms)?;
        match verdict {
            Verdict::Pass(reason) => parts.push(format!("{label} L={latch_ms}ms: {reason}")),
            Verdict::Fail(reason) => {
                failed = true;
                parts.push(format!("{label} L={latch_ms}ms: {reason}"));
            }
            blocked @ Verdict::Blocked(_) => return Ok(blocked),
        }
    }
    let reason = parts.join("; ");
    Ok(if failed {
        Verdict::Fail(reason)
    } else {
        Verdict::Pass(reason)
    })
}

/// F3a: frame A, then frame B handed with a fence the source has already
/// ended with an error. The harness, as the producer, then reports the
/// error to the engine (`readiness_failed`) and records what the engine and
/// the kernel did with frame B.
fn error(s: &mut Session, errored: ErroredFence) -> Result<Verdict, String> {
    const NAME: &str = "fence-error";
    let ErroredFence { point, fd, errno } = errored;
    let status = composition_fd::sync_file::file_info(std::os::fd::AsFd::as_fd(&fd))
        .map_or_else(|e| format!("unknown ({e})"), |i| i.status.to_string());
    let mut p = setup(s, NAME)?;
    if let Some(id) = missing_in_fence(s, &p.a_plan) {
        return Ok(fence_judge::blocked_missing_plane(id));
    }
    Record::new("fence_error_fence")
        .field("point", point)
        .field("errno", errno)
        .field("sync_file_status", status)
        .emit();
    let mut obs = ErrorObservation::default();
    let events = match commit_fenced(s, &mut p, NAME, fd) {
        Ok(Fenced::Committed { submission, token }) => {
            let failed = s.engine.readiness_failed(token);
            Record::new("fence_error_readiness_failed")
                .field("submission", submission.0)
                .field(
                    "result",
                    failed.map_or_else(|e| describe(&e), |n| format!("{n} buffers")),
                )
                .emit();
            step(&format!("{NAME}-after"), A_EXPECT);
            let events = collect(s, LATCH_TIMEOUT.as_millis() as u64, |e| {
                presented(e, submission).is_some() || dropped(e, submission)
            })?;
            obs.b_presented = presented(&events, submission).is_some();
            obs.b_dropped = dropped(&events, submission);
            events
        }
        Ok(Fenced::MissingPlane(id)) => return Ok(fence_judge::blocked_missing_plane(id)),
        Err(e) if e.starts_with("validate B") || e.starts_with("commit B") => {
            obs.refused = true;
            Record::new("fence_error_refused").field("error", &e).emit();
            step(&format!("{NAME}-after"), A_EXPECT);
            collect(s, 50, |_| false)?
        }
        Err(e) => return Err(e),
    };
    obs.a_released = any_released(&events, &p.a_buffers);
    Record::new("fence_error")
        .field("errno", errno)
        .field("refused", obs.refused)
        .field("b_presented", obs.b_presented)
        .field("b_dropped", obs.b_dropped)
        .field("a_released", obs.a_released)
        .emit();
    Ok(judge_error(errno, obs))
}

/// The errno of a refused engine validation: the kernel's, as the backend
/// logged it, else the backend error's own.
fn refusal_errno(s: &Session, error: &Error) -> i32 {
    match error {
        Error::Backend(BackendError::Platform(errno)) => *errno,
        _ => match s.engine.backend().last_failure() {
            Some(DrmFailure::Refused { errno, .. }) => errno,
            _ => 0,
        },
    }
}

fn judge_outcome(outcome: fence_badfd::Outcome) -> fence_judge::Outcome {
    match outcome {
        fence_badfd::Outcome::Refused(errno) => fence_judge::Outcome::Refused(errno),
        fence_badfd::Outcome::Accepted => fence_judge::Outcome::Accepted,
    }
}

fn badfd_record(case: &fence_badfd::BadFdCase, path: &str, outcome: fence_badfd::Outcome) {
    Record::new("fence_badfd")
        .field("case", case.label)
        .field("value", case.raw_value)
        .field("path", path)
        .field("refused", outcome.is_refused())
        .field("result", outcome.name())
        .emit();
}

/// F3b: bad descriptors. `not-sync-file` goes through the engine (readiness
/// token, validation); `negative` and `closed` through an atomic
/// `TEST_ONLY` request that sets only `IN_FENCE_FD` on a plane frame A
/// shows. Nothing is committed with a bad descriptor.
fn badfd(s: &mut Session) -> Result<Verdict, String> {
    const NAME: &str = "fence-badfd";
    let p = setup(s, NAME)?;
    if let Some(id) = missing_in_fence(s, &p.a_plan) {
        return Ok(fence_judge::blocked_missing_plane(id));
    }
    let mut outcomes: Vec<(&'static str, fence_judge::Outcome)> = Vec::new();
    let not_fence = fence_badfd::not_sync_file_fd().map_err(|e| format!("memfd: {e}"))?;
    // A descriptor number that is closed: a memfd opened and closed again
    // (after `not_fence`, so that one does not take the number back).
    let closed_fd = {
        let fd = fence_badfd::not_sync_file_fd().map_err(|e| format!("memfd: {e}"))?;
        fd.as_raw_fd()
    };
    for case in fence_badfd::cases(closed_fd) {
        if case.label == "not-sync-file" {
            // The engine path: frame B's buffers with a token whose
            // descriptor is a memfd.
            let dup = not_fence
                .try_clone()
                .map_err(|e| format!("duplicate the memfd: {e}"))?;
            let case = case.with_value(i64::from(dup.as_raw_fd()));
            let token = s.engine.backend_mut().import_fence(dup);
            let outcome = match badfd_validate(s, &p, token) {
                Ok(()) => fence_badfd::Outcome::Accepted,
                Err(Ok(errno)) => fence_badfd::Outcome::Refused(errno),
                Err(Err(message)) => {
                    let _ = s.engine.readiness_failed(token);
                    return Err(message);
                }
            };
            let _ = s.engine.readiness_failed(token);
            badfd_record(&case, "engine", outcome);
            outcomes.push((case.label, judge_outcome(outcome)));
            continue;
        }
        let Some(plane) = p.a_plan.assignments().first().map(|a| a.plane) else {
            return Err("frame A has no plane".into());
        };
        let Some(prop) = s.engine.backend().fence_table().plane_in_fence(plane) else {
            return Ok(fence_judge::blocked_missing_plane(plane.0));
        };
        let request = fence_badfd::test_only_request(plane.0, prop, case.raw_value, &[]);
        let outcome = fence_badfd::classify(fence_badfd::test_only_check(
            s.engine.backend().card(),
            request,
            false,
        ));
        badfd_record(&case, "test-only", outcome);
        outcomes.push((case.label, judge_outcome(outcome)));
    }
    drop(not_fence);
    // Frame A must still be what is shown.
    let events = collect(s, 50, |_| false)?;
    let a_stayed = !any_released(&events, &p.a_buffers)
        && p.a_buffers
            .iter()
            .all(|b| s.engine.buffer_state(*b) == Some(BufferState::Scanning));
    // Frame B's buffers stay usable: written again, shown unfenced.
    let mut b_usable = Ok(());
    for &b in &p.b_buffers {
        if b_usable.is_ok() {
            b_usable = s
                .engine
                .begin_write(b)
                .and_then(|()| s.engine.finish_write(b))
                .map_err(|e| describe(&e));
        }
    }
    let b_usable = b_usable.and_then(|()| {
        step(&format!("{NAME}-b-unfenced"), B_EXPECT);
        s.present(&p.b_layers).map(|_| ())
    });
    Record::new("fence_badfd_result")
        .field("a_stayed", a_stayed)
        .field(
            "b_usable",
            b_usable
                .as_ref()
                .map_or_else(|e| e.clone(), |()| "yes".to_string()),
        )
        .emit();
    let labelled: Vec<(&str, fence_judge::Outcome)> = outcomes.to_vec();
    Ok(
        match (fence_judge::judge_badfd(&labelled, a_stayed), b_usable) {
            (Verdict::Pass(_), Err(e)) => {
                Verdict::Fail(format!("frame B unusable after the refusal: {e}"))
            }
            (verdict, _) => verdict,
        },
    )
}

/// Validates frame B with its buffers pending on `token`. `Ok` if the
/// engine accepted it, `Err(Ok(errno))` if it was refused, `Err(Err(..))`
/// if the buffers could not be prepared.
fn badfd_validate(
    s: &mut Session,
    p: &Pictures,
    token: ReadyToken,
) -> Result<(), Result<i32, String>> {
    for &b in &p.b_buffers {
        s.engine
            .begin_write(b)
            .and_then(|()| s.engine.finish_write_pending(b, token))
            .map_err(|e| Err(format!("prepare B: {}", describe(&e))))?;
    }
    s.tick();
    let frame = s.frame(&p.b_layers);
    match s.engine.validate(&frame) {
        Ok(_) => Ok(()),
        Err(error) => {
            Record::new("fence_badfd_engine")
                .field("error", describe(&error))
                .emit();
            Err(Ok(refusal_errno(s, &error)))
        }
    }
}

/// Host tests of `fence-source-check` ([`parse_check`], [`run_check`],
/// [`check_wait`]) on the `pvr-sw` and `galcore` fakes.
#[cfg(test)]
mod fence_source_check_tests {
    use super::*;
    use crate::fence_source::fake_galcore::{self, Fail, Sim as GcSim};
    use crate::fence_source::fake_pvr::{self, Sim as PvrSim};
    use crate::fence_source::{GalcoreLog, GalcoreState};
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;
    use std::rc::Rc;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    fn parsed(text: &str) -> CheckOptions {
        parse_check(&args(text))
            .expect("parses")
            .expect("not --help")
    }

    type Lines = Rc<RefCell<Vec<String>>>;

    fn sink(lines: &Lines) -> impl FnMut(&str) + '_ {
        move |line: &str| lines.borrow_mut().push(line.to_string())
    }

    fn galcore_log(lines: &Lines) -> GalcoreLog {
        let lines = Rc::clone(lines);
        Box::new(move |line: &str| lines.borrow_mut().push(line.to_string()))
    }

    /// The `pvr-sw` opener of the scenarios on the fake; `paths` gets every
    /// path the opener was given.
    fn open_pvr(
        sim: &Rc<RefCell<PvrSim>>,
        paths: &Rc<RefCell<Vec<PathBuf>>>,
        node: Option<&str>,
    ) -> (Choice, Option<Box<dyn FenceSource>>) {
        let node = node.map(PathBuf::from);
        open_pvr_sw_source(
            move || Ok(node),
            |path: &Path| {
                paths.borrow_mut().push(path.to_path_buf());
                Ok(fake_pvr::open(sim))
            },
        )
    }

    #[test]
    fn fence_source_check_parses_the_vendor_sources_and_their_holds() {
        assert_eq!(
            parsed("--fence-source pvr-sw"),
            CheckOptions {
                requested: Requested::PvrSw,
                hold: None,
                hold_ms: None,
            }
        );
        assert_eq!(
            parsed("--fence-source galcore --hold 3 --hold-ms 60000"),
            CheckOptions {
                requested: Requested::Galcore,
                hold: Some(3),
                hold_ms: Some(60000),
            }
        );
        assert_eq!(
            parsed("--hold 64 --fence-source galcore"),
            CheckOptions {
                requested: Requested::Galcore,
                hold: Some(64),
                hold_ms: None,
            }
        );
        assert_eq!(parse_check(&args("--help")), Ok(None));
        assert_eq!(parse_check(&args("--fence-source galcore -h")), Ok(None));
    }

    #[test]
    fn fence_source_check_refuses_the_other_sources_and_bad_values() {
        for other in [
            "auto",
            "sw_sync",
            "vgem",
            "panthor",
            "v3d",
            "kbase-kcpu",
            "none",
        ] {
            let e = parse_check(&args(&format!("--fence-source {other}"))).unwrap_err();
            assert!(e.contains("expected pvr-sw or galcore"), "{other}: {e}");
        }
        for (bad, want) in [
            ("", "--fence-source <pvr-sw|galcore> is required"),
            ("--hold 2", "--fence-source <pvr-sw|galcore> is required"),
            ("--fence-source", "--fence-source needs a value"),
            ("--fence-source pvr-sw --hold 0", "expected 1 to 64"),
            ("--fence-source pvr-sw --hold 65", "expected 1 to 64"),
            ("--fence-source pvr-sw --hold x", "expected 1 to 64"),
            ("--fence-source pvr-sw --hold", "--hold needs a value"),
            (
                "--fence-source pvr-sw --hold-ms 10",
                "--hold-ms needs --hold",
            ),
            ("--fence-source pvr-sw --hold 1 --hold-ms -1", "--hold-ms"),
            (
                "--fence-source pvr-sw --hold 1 --hold-ms 86400001",
                "expected 0 to 86400000",
            ),
            (
                "--fence-source pvr-sw --device /dev/dri/card0",
                "unknown argument",
            ),
            ("--fence-source pvr-sw fence-hold", "unknown argument"),
        ] {
            let e = parse_check(&args(bad)).unwrap_err();
            assert!(e.contains(want), "{bad}: {e}");
        }
    }

    #[test]
    fn fence_source_check_pvr_sw_prints_its_lines_and_exits_after_the_self_test() {
        let sim = fake_pvr::new(PvrSim::default());
        let paths = Rc::default();
        let lines: Lines = Rc::default();
        let asked = Cell::new(None);
        let waited = Cell::new(false);
        let ok = run_check(
            &parsed("--fence-source pvr-sw"),
            |requested| {
                asked.set(Some(requested));
                open_pvr(&sim, &paths, Some("/dev/dri/renderD129"))
            },
            |_| waited.set(true),
            &mut sink(&lines),
        );
        assert!(ok);
        assert_eq!(asked.get(), Some(Requested::PvrSw));
        assert!(!waited.get(), "no hold without --hold");
        let lines = lines.borrow();
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_eq!(lines[0], "FENCE-SOURCE pvr-sw reason=opened");
        assert!(
            lines[1].starts_with("PVR-SW-SOURCE first_point=1 release_ms="),
            "{}",
            lines[1]
        );
        assert_eq!(
            lines[2],
            "fence_source_check source=pvr-sw held=0 result=opened"
        );
        // The self-test's timeline and the source's are both closed.
        assert!(sim.borrow().open_timelines().is_empty());
    }

    #[test]
    fn fence_source_check_opens_only_the_render_node_never_a_card() {
        let sim = fake_pvr::new(PvrSim::default());
        let paths: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
        let lines: Lines = Rc::default();
        assert!(run_check(
            &parsed("--fence-source pvr-sw --hold 2 --hold-ms 0"),
            |_| open_pvr(&sim, &paths, Some("/dev/dri/renderD129")),
            |_| {},
            &mut sink(&lines),
        ));
        // Two timelines (the source's and the self-test's), both on the
        // render node `find` gave; run_check has no device of its own.
        let paths = paths.borrow();
        assert_eq!(paths.len(), 2);
        for path in paths.iter() {
            assert_eq!(path, Path::new("/dev/dri/renderD129"));
        }
        // galcore's opener takes no path at all.
        let gsim = fake_galcore::new(GcSim::default());
        let log: Lines = Rc::default();
        let opened = Cell::new(0);
        assert!(run_check(
            &parsed("--fence-source galcore"),
            |_| open_galcore_source(
                || {
                    opened.set(opened.get() + 1);
                    Ok(fake_galcore::open(&gsim))
                },
                galcore_log(&log),
            ),
            |_| {},
            &mut sink(&log),
        ));
        assert_eq!(opened.get(), 1);
        assert_eq!(gsim.borrow().clients, 1, "one galcore client, nothing else");
    }

    #[test]
    fn fence_source_check_not_opened_gives_the_reason_and_fails() {
        let sim = fake_pvr::new(PvrSim::default());
        let paths: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
        let lines: Lines = Rc::default();
        let waited = Cell::new(false);
        let ok = run_check(
            &parsed("--fence-source pvr-sw --hold 2"),
            |_| open_pvr(&sim, &paths, None),
            |_| waited.set(true),
            &mut sink(&lines),
        );
        assert!(!ok);
        assert!(!waited.get());
        assert!(paths.borrow().is_empty(), "nothing opened without a node");
        assert_eq!(
            *lines.borrow(),
            [
                "FENCE-SOURCE none reason=pvr-sw-not-present",
                "fence_source_check source=none held=0 result=not-opened",
            ]
        );

        let lines: Lines = Rc::default();
        let ok = run_check(
            &parsed("--fence-source galcore"),
            |_| {
                open_galcore_source::<fake_galcore::FakeGalcore>(
                    || Err(GalcoreState::OpenError(io::ErrorKind::PermissionDenied)),
                    galcore_log(&lines),
                )
            },
            |_| {},
            &mut sink(&lines),
        );
        assert!(!ok);
        assert_eq!(
            *lines.borrow(),
            [
                "FENCE-SOURCE none reason=galcore-permission-denied",
                "fence_source_check source=none held=0 result=not-opened",
            ]
        );
    }

    #[test]
    fn fence_source_check_galcore_logs_each_fence_before_the_hold_and_releases_after() {
        let sim = fake_galcore::new(GcSim::default());
        let lines: Lines = Rc::default();
        let during = RefCell::new((Vec::new(), 0));
        let ok = run_check(
            &parsed("--fence-source galcore --hold 3 --hold-ms 1500"),
            |_| open_galcore_source(|| Ok(fake_galcore::open(&sim)), galcore_log(&lines)),
            |hold_ms| {
                assert_eq!(hold_ms, Some(1500));
                *during.borrow_mut() = (sim.borrow().orphans(), lines.borrow().len());
            },
            &mut sink(&lines),
        );
        assert!(ok);
        let lines = lines.borrow();
        let (pending, printed) = during.into_inner();
        assert_eq!(pending.len(), 3, "three fences held during the wait");
        assert_eq!(lines[0], "FENCE-SOURCE galcore reason=opened");
        assert!(
            lines[1].starts_with(
                "GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms="
            ),
            "{}",
            lines[1]
        );
        // Everything up to the fence_hold record is out before the wait.
        assert_eq!(printed, 6, "{lines:?}");
        for (i, id) in pending.iter().enumerate() {
            assert_eq!(
                lines[2 + i],
                format!("galcore_fence point={} signal_id={id}", i + 1)
            );
        }
        assert!(
            lines[5].starts_with("fence_hold held=3 hold_ms=1500 pid="),
            "{}",
            lines[5]
        );
        assert_eq!(
            &lines[6..],
            [
                "fence_cleanup signalled_to=3 result=ok",
                "fence_source_check source=galcore held=3 result=released",
            ]
        );
        // Released through the guard: no orphan is left once it returns.
        assert!(sim.borrow().orphans().is_empty());
        // The self-test ran on a signal of the same client, which is closed.
        assert_eq!(sim.borrow().closed, [0]);
    }

    #[test]
    fn fence_source_check_pvr_sw_holds_then_releases_on_a_normal_exit() {
        let sim = fake_pvr::new(PvrSim::default());
        let paths = Rc::default();
        let lines: Lines = Rc::default();
        let during = RefCell::new(None);
        let ok = run_check(
            &parsed("--fence-source pvr-sw --hold 2"),
            |_| open_pvr(&sim, &paths, Some("/dev/dri/renderD129")),
            |hold_ms| {
                assert_eq!(hold_ms, None, "no --hold-ms: until stopped");
                let s = sim.borrow();
                let open = s.open_timelines();
                assert_eq!(open.len(), 1, "only the source's timeline is open");
                let t = &s.timelines[open[0]];
                *during.borrow_mut() = Some((t.fences.len(), t.current));
            },
            &mut sink(&lines),
        );
        assert!(ok);
        // Two fences made and none signalled during the wait.
        assert_eq!(during.into_inner(), Some((2, 0)));
        let lines = lines.borrow();
        assert!(
            lines[2].starts_with("fence_hold held=2 hold_ms=until-stopped pid="),
            "{}",
            lines[2]
        );
        assert_eq!(
            &lines[3..],
            [
                "fence_cleanup signalled_to=2 result=ok",
                "fence_source_check source=pvr-sw held=2 result=released",
            ]
        );
        // The guard advanced the timeline over both points before closing.
        let s = sim.borrow();
        assert!(s.open_timelines().is_empty());
        assert!(s
            .calls
            .iter()
            .any(|c| matches!(c, fake_pvr::Call::Inc(_, 2))));
    }

    #[test]
    fn fence_source_check_a_failed_create_releases_what_was_made_and_fails() {
        let sim = fake_galcore::new(GcSim::default());
        let lines: Lines = Rc::default();
        let waited = Cell::new(false);
        let ok = run_check(
            &parsed("--fence-source galcore --hold 3 --hold-ms 10"),
            |_| {
                let (log_sim, log_lines) = (Rc::clone(&sim), Rc::clone(&lines));
                open_galcore_source(
                    || Ok(fake_galcore::open(&sim)),
                    Box::new(move |line: &str| {
                        log_lines.borrow_mut().push(line.to_string());
                        // After the first fence, the next one fails.
                        if line.starts_with("galcore_fence point=1 ") {
                            log_sim.borrow_mut().fail_fence = Some(Fail::Os(12));
                        }
                    }),
                )
            },
            |_| waited.set(true),
            &mut sink(&lines),
        );
        assert!(!ok);
        assert!(!waited.get(), "no hold when a fence could not be made");
        let lines = lines.borrow();
        let n = lines.len();
        assert!(
            lines[n - 3].starts_with("fence_hold point=2 result=create-failed error="),
            "{lines:?}"
        );
        assert_eq!(
            &lines[n - 2..],
            [
                "fence_cleanup signalled_to=2 result=ok",
                "fence_source_check source=galcore held=1 result=create-failed",
            ]
        );
        assert!(sim.borrow().orphans().is_empty());
    }

    #[test]
    fn fence_source_check_wait_ends_at_the_time_or_on_a_stop() {
        assert!(check_wait(Some(0), &|| false));
        let start = Instant::now();
        assert!(check_wait(Some(30), &|| false));
        assert!(start.elapsed() >= Duration::from_millis(30));
        assert!(!check_wait(Some(60_000), &|| true));
        let polls = Cell::new(0);
        assert!(!check_wait(None, &|| {
            polls.set(polls.get() + 1);
            polls.get() > 2
        }));
        assert_eq!(polls.get(), 3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// What a fake source was asked to do.
    #[derive(Default, Debug)]
    struct Log {
        created: Vec<u32>,
        signalled_to: u32,
        signal_all: u32,
        /// What `fail` answers; `None` is the default of the trait.
        fail_with: Option<i32>,
        failed: Vec<u32>,
    }

    struct Fake(Rc<RefCell<Log>>);

    impl FenceSource for Fake {
        fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
            self.0.borrow_mut().created.push(point);
            fence_badfd::not_sync_file_fd()
        }
        fn signal_to(&mut self, point: u32) -> io::Result<()> {
            let mut log = self.0.borrow_mut();
            log.signalled_to = log.signalled_to.max(point);
            Ok(())
        }
        fn signal_all(&mut self) -> io::Result<()> {
            let mut log = self.0.borrow_mut();
            log.signal_all += 1;
            log.signalled_to = log
                .created
                .iter()
                .copied()
                .max()
                .unwrap_or(0)
                .max(log.signalled_to);
            Ok(())
        }
        fn fail(&mut self, point: u32) -> io::Result<Option<i32>> {
            let mut log = self.0.borrow_mut();
            match log.fail_with {
                Some(errno) => {
                    log.failed.push(point);
                    Ok(Some(errno))
                }
                None => Ok(None),
            }
        }
    }

    const MOUNTED: &str = "debugfs /sys/kernel/debug debugfs rw 0 0\n";

    #[test]
    fn the_group_runs_the_five_in_order() {
        assert_eq!(
            selected(GROUP),
            [
                "fence-hold",
                "fence-signal",
                "fence-error",
                "fence-badfd",
                "fence-timeout"
            ]
        );
        assert_eq!(selected("fence-badfd"), ["fence-badfd"]);
        assert!(is_fence_scenario("fences") && is_fence_scenario("fence-timeout"));
        assert!(!is_fence_scenario("all") && !is_fence_scenario("two-planes"));
    }

    #[test]
    fn the_source_is_opened_only_when_asked_and_mounted() {
        let opened = RefCell::new(0);
        let open = || {
            *opened.borrow_mut() += 1;
            Ok(())
        };
        let (choice, source) = pick(Requested::None, MOUNTED, open);
        assert!(matches!(choice, Choice::None { .. }) && source.is_none());
        let (choice, source) = pick(Requested::Auto, "proc /proc proc rw 0 0\n", || {
            *opened.borrow_mut() += 1;
            Ok(())
        });
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=debugfs-not-mounted"
        );
        assert!(source.is_none());
        assert_eq!(*opened.borrow(), 0, "nothing opened without a mount");
        let (choice, source) = pick(Requested::SwSync, MOUNTED, || Ok(()));
        assert_eq!(choice, Choice::SwSync);
        assert!(source.is_some());
    }

    #[test]
    fn an_open_error_is_no_source_with_its_reason() {
        for (kind, reason) in [
            (io::ErrorKind::NotFound, "node-missing"),
            (io::ErrorKind::PermissionDenied, "permission-denied"),
        ] {
            let (choice, source) =
                pick::<()>(Requested::Auto, MOUNTED, || Err(io::Error::from(kind)));
            assert!(source.is_none());
            assert_eq!(
                fence_source::source_line(&choice),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
    }

    #[test]
    fn scenarios_without_a_source_are_blocked_but_badfd_runs() {
        for name in ["fence-hold", "fence-signal", "fence-error", "fence-timeout"] {
            assert_eq!(
                blocked_by_source(name, false),
                Some(Verdict::Blocked("no fence source".into())),
                "{name}"
            );
        }
        assert_eq!(blocked_by_source("fence-badfd", false), None);
        assert_eq!(blocked_by_source("fence-badfd", true), None);
        assert_eq!(
            blocked_by_source("fence-error", true),
            Some(Verdict::Blocked(
                "no fence source that can signal an error".into()
            ))
        );
        for name in ["fence-hold", "fence-signal", "fence-timeout"] {
            assert_eq!(blocked_by_source(name, true), None, "{name}");
        }
        assert_eq!(
            fence_judge::verdict_line(
                "fence-hold",
                &blocked_by_source("fence-hold", false).unwrap()
            ),
            "VERDICT fence-hold BLOCKED no fence source"
        );
    }

    #[test]
    fn the_guard_signals_every_fence_also_when_dropped() {
        let log = Rc::new(RefCell::new(Log::default()));
        {
            let mut guard = FenceGuard::new(Box::new(Fake(Rc::clone(&log))));
            let (p1, _f1) = guard.fence().unwrap();
            let (p2, _f2) = guard.fence().unwrap();
            assert_eq!((p1, p2), (1, 2));
            guard.signal(p1).unwrap();
            assert_eq!(log.borrow().signalled_to, 1);
            // Dropped with fence 2 unsignalled, as after an error.
        }
        let log = log.borrow();
        assert_eq!(log.created, [1, 2]);
        assert_eq!(log.signalled_to, 2);
        assert_eq!(log.signal_all, 1);
    }

    #[test]
    fn finish_is_repeatable_and_points_keep_rising() {
        let log = Rc::new(RefCell::new(Log::default()));
        let mut guard = FenceGuard::new(Box::new(Fake(Rc::clone(&log))));
        guard.fence().unwrap();
        guard.finish().unwrap();
        let (p, _) = guard.fence().unwrap();
        assert_eq!(p, 2);
        guard.finish().unwrap();
        assert_eq!(guard.last_point(), 2);
        assert_eq!(log.borrow().signalled_to, 2);
    }

    #[test]
    fn hold_limits_block_only_the_holding_scenarios() {
        let limit = Some(fence_source::VGEM_HOLD_LIMIT_MS);
        for name in HOLDING {
            assert_eq!(blocked_by_hold_limit(name, "vgem", 9000, limit), None);
            let Some(Verdict::Blocked(why)) = blocked_by_hold_limit(name, "vgem", 12_000, limit)
            else {
                panic!("{name}: a hold over the limit must be BLOCKED");
            };
            assert!(
                why.starts_with("fence source vgem cannot hold 12000 ms"),
                "{why}"
            );
            assert_eq!(blocked_by_hold_limit(name, "sw_sync", 60_000, None), None);
        }
        for name in ["fence-signal", "fence-badfd", "fence-error"] {
            assert_eq!(blocked_by_hold_limit(name, "vgem", 60_000, limit), None);
        }
        // The default hold fits.
        assert_eq!(
            blocked_by_hold_limit("fence-timeout", "vgem", HOLD_MS, limit),
            None
        );
    }

    #[test]
    fn the_guard_passes_on_the_vgem_limit() {
        let log = Rc::new(RefCell::new(Log::default()));
        assert_eq!(
            FenceGuard::new(Box::new(Fake(Rc::clone(&log)))).hold_limit_ms(),
            None
        );
        assert_eq!(source_name(&Choice::Vgem), "vgem");
        assert_eq!(source_name(&Choice::SwSync), "sw_sync");
        assert_eq!(source_name(&Choice::None { reason: "x".into() }), "none");
    }

    #[test]
    fn none_requested_opens_nothing() {
        let (choice, source) = open_source(Requested::None, MOUNTED);
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=not-requested"
        );
        assert!(source.is_none());
    }

    #[test]
    fn the_signal_line_has_the_checker_format() {
        assert_eq!(
            signal_line("fence-signal", 3, SubmissionId(17), 123_456_789),
            "FENCE-SIGNAL scenario=fence-signal rep=3 submission=17 t_ns=123456789"
        );
    }

    #[test]
    fn fence_options_default_and_bounds() {
        let o = FenceOptions::default();
        assert_eq!((o.hold_ms, o.repeats), (5000, 20));
        assert_eq!((o.latch_below_ms, o.latch_above_ms), (2500, 10000));
        let o = FenceOptions::new(Requested::None, 800, 3, (None, Some(900))).unwrap();
        assert_eq!((o.latch_below_ms, o.latch_above_ms), (400, 900));
        for (hold, repeats, latch) in [
            (0, 1, (None, None)),
            (1000, 0, (None, None)),
            (1000, MAX_REPEATS + 1, (None, None)),
            (1000, 1, (Some(1000), None)),
            (1000, 1, (Some(0), None)),
            (1000, 1, (None, Some(1000))),
            (1, 1, (None, None)),
        ] {
            assert!(
                FenceOptions::new(Requested::Auto, hold, repeats, latch).is_err(),
                "{hold} {repeats} {latch:?}"
            );
        }
    }

    #[test]
    fn after_signal_hold_steps_in_order_and_off_by_default() {
        let mut log = Vec::new();
        let mut waited = None;
        after_signal_hold(
            250,
            |l, e| log.push((l.to_string(), e.to_string())),
            |ms| {
                waited = Some(ms);
                Ok(())
            },
        )
        .unwrap();
        let labels: Vec<_> = log.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, [FRAME_B_SHOWN, FRAME_B_HOLD_END]);
        assert!(log.iter().all(|(_, e)| e == B_EXPECT));
        assert_eq!(waited, Some(250));
        let mut any = false;
        after_signal_hold(0, |_, _| any = true, |_| panic!("no wait")).unwrap();
        assert!(!any);
        assert_eq!(FenceOptions::default().hold_after_signal_ms, 0);
        assert!(FenceOptions::default()
            .with_hold_after_signal_ms(86_400_001)
            .is_err());
    }

    #[test]
    fn latch_values_parse() {
        assert_eq!(parse_latch("100"), Ok((Some(100), None)));
        assert_eq!(parse_latch("100,9000"), Ok((Some(100), Some(9000))));
        assert_eq!(parse_latch(",9000"), Ok((None, Some(9000))));
        assert!(parse_latch("1,2,3").is_err());
        assert!(parse_latch("x").is_err());
    }

    #[test]
    fn released_needs_every_buffer() {
        let r = |n, t| {
            (
                t,
                DisplayEvent::Released {
                    buffer: BufferId(n),
                },
            )
        };
        let events = vec![r(1, 10), r(2, 30)];
        assert_eq!(released(&events, &[BufferId(1), BufferId(2)]), Some(30));
        assert_eq!(released(&events, &[BufferId(1), BufferId(3)]), None);
        assert!(any_released(&events, &[BufferId(3), BufferId(2)]));
        assert!(!any_released(&events, &[BufferId(3)]));
    }

    /// A vgem device whose fences only count signals.
    struct FakeVgem(Rc<RefCell<u32>>);
    struct FakeVgemFence(Rc<RefCell<u32>>);
    impl fence_source::VgemFence for FakeVgemFence {
        fn sync_file(&self) -> io::Result<OwnedFd> {
            fence_badfd::not_sync_file_fd()
        }
        fn signal(&self) -> io::Result<()> {
            *self.0.borrow_mut() += 1;
            Ok(())
        }
    }
    impl fence_source::VgemDevice for FakeVgem {
        type Fence = FakeVgemFence;
        fn fenced_buffer(&self) -> io::Result<FakeVgemFence> {
            Ok(FakeVgemFence(Rc::clone(&self.0)))
        }
    }

    #[test]
    fn f3a_runs_with_a_source_that_can_fail_a_fence() {
        let log = Rc::new(RefCell::new(Log {
            fail_with: Some(125),
            ..Log::default()
        }));
        let mut guard = FenceGuard::new(Box::new(Fake(Rc::clone(&log))));
        let (verdict, errored) = pre_verdict(
            "fence-error",
            Some(&mut guard),
            "panthor",
            HOLD_MS,
            Some(4000),
        );
        assert_eq!(verdict, None, "F3a runs");
        let errored = errored.expect("an errored fence to hand to frame B");
        assert_eq!((errored.point, errored.errno), (1, 125));
        assert_eq!(log.borrow().failed, [1]);
        assert_eq!(
            log.borrow().signalled_to,
            0,
            "an errored fence is not signalled"
        );
        // The other scenarios get no errored fence.
        let (verdict, errored) =
            pre_verdict("fence-hold", Some(&mut guard), "panthor", 4000, Some(4000));
        assert!(verdict.is_none() && errored.is_none());
    }

    #[test]
    fn f3a_stays_blocked_with_sw_sync_and_vgem() {
        // sw_sync: the trait's default fail().
        let log = Rc::new(RefCell::new(Log::default()));
        let mut guard = FenceGuard::new(Box::new(Fake(Rc::clone(&log))));
        let (verdict, errored) =
            pre_verdict("fence-error", Some(&mut guard), "sw_sync", HOLD_MS, None);
        assert_eq!(
            fence_judge::verdict_line("fence-error", &verdict.unwrap()),
            "VERDICT fence-error BLOCKED no fence source that can signal an error"
        );
        assert!(errored.is_none());
        assert_eq!(
            log.borrow().signalled_to,
            1,
            "the probe fence is signalled at once"
        );
        // vgem.
        let signals = Rc::new(RefCell::new(0));
        let mut guard = FenceGuard::new(Box::new(VgemSource::new(FakeVgem(Rc::clone(&signals)))));
        let (verdict, errored) = pre_verdict(
            "fence-error",
            Some(&mut guard),
            "vgem",
            HOLD_MS,
            Some(fence_source::VGEM_HOLD_LIMIT_MS),
        );
        assert_eq!(verdict, Some(fence_judge::blocked_no_error_source()));
        assert!(errored.is_none());
        assert_eq!(*signals.borrow(), 1, "the probe fence is signalled at once");
        // No source at all.
        let (verdict, errored) = pre_verdict("fence-error", None, "none", HOLD_MS, None);
        assert_eq!(verdict, Some(fence_judge::blocked_no_source()));
        assert!(errored.is_none());
    }

    #[test]
    fn panthor_holds_over_4000_ms_are_blocked_with_the_limit() {
        let limit = Some(fence_source::PANTHOR_HOLD_LIMIT_MS);
        for name in HOLDING {
            assert_eq!(blocked_by_hold_limit(name, "panthor", 4000, limit), None);
            let Some(Verdict::Blocked(why)) = blocked_by_hold_limit(name, "panthor", 5000, limit)
            else {
                panic!("{name}: --hold-ms 5000 must be BLOCKED with panthor");
            };
            assert!(
                why.starts_with("fence source panthor cannot hold 5000 ms")
                    && why.contains("holds up to 4000 ms"),
                "{why}"
            );
        }
        // Through pre_verdict too, with the default --hold-ms.
        let log = Rc::new(RefCell::new(Log::default()));
        let mut guard = FenceGuard::new(Box::new(Fake(Rc::clone(&log))));
        let (verdict, _) = pre_verdict("fence-hold", Some(&mut guard), "panthor", HOLD_MS, limit);
        assert!(matches!(verdict, Some(Verdict::Blocked(_))));
        assert_eq!(source_name(&Choice::Panthor), "panthor");
    }

    #[test]
    fn f3a_verdicts() {
        let pass = |o| matches!(judge_error(125, o), Verdict::Pass(r) if r.contains("errno 125"));
        assert!(pass(ErrorObservation {
            refused: true,
            ..Default::default()
        }));
        assert!(pass(ErrorObservation {
            b_dropped: true,
            ..Default::default()
        }));
        assert!(pass(ErrorObservation::default()));
        assert_eq!(
            fence_judge::verdict_line(
                "fence-error",
                &judge_error(
                    125,
                    ErrorObservation {
                        b_presented: true,
                        a_released: true,
                        ..Default::default()
                    }
                )
            ),
            "VERDICT fence-error FAIL frame B shown after an errored fence"
        );
        assert!(matches!(
            judge_error(
                125,
                ErrorObservation {
                    b_dropped: true,
                    a_released: true,
                    ..Default::default()
                }
            ),
            Verdict::Fail(_)
        ));
    }

    #[test]
    fn panthor_requested_opens_no_sw_sync_node() {
        let mut opened = 0;
        let (choice, source) = pick(Requested::Panthor, MOUNTED, || {
            opened += 1;
            Ok(())
        });
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=panthor-not-tried"
        );
        assert!(source.is_none());
        assert_eq!(opened, 0);
    }

    // --- the panthor open path, with injected find/open (no GPU here) ---

    /// A panthor device that logs its calls and its drop (the destroy of
    /// the group and the VM).
    struct LoggedPanthor(Rc<RefCell<Vec<String>>>);

    impl PanthorDevice for LoggedPanthor {
        fn wait_job(&mut self, value: u64) -> io::Result<OwnedFd> {
            self.0.borrow_mut().push(format!("wait {value}"));
            Ok(OwnedFd::from(std::fs::File::open("/dev/null")?))
        }
        fn release(&mut self, value: u64) -> io::Result<()> {
            self.0.borrow_mut().push(format!("release {value}"));
            Ok(())
        }
        fn cancel(&mut self) -> io::Result<()> {
            self.0.borrow_mut().push("cancel".into());
            Ok(())
        }
        fn recreate(&mut self) -> io::Result<()> {
            self.0.borrow_mut().push("recreate".into());
            Ok(())
        }
    }

    impl Drop for LoggedPanthor {
        fn drop(&mut self) {
            self.0.borrow_mut().push("destroy".into());
        }
    }

    fn node() -> io::Result<Option<std::path::PathBuf>> {
        Ok(Some("/dev/dri/renderD129".into()))
    }

    #[test]
    fn panthor_open_path_reasons() {
        use fence_source::{PanthorState, PanthorStep};
        let line = |r: (Choice, Option<Box<dyn FenceSource>>)| {
            assert!(r.1.is_none());
            fence_source::source_line(&r.0)
        };
        let mut opened = 0;
        assert_eq!(
            line(open_panthor_source(
                || Ok(None),
                |_| -> Result<LoggedPanthor, _> {
                    opened += 1;
                    Err(PanthorState::NotPresent)
                }
            )),
            "FENCE-SOURCE none reason=panthor-not-present"
        );
        assert_eq!(opened, 0, "no node: nothing is opened");
        assert_eq!(
            line(open_panthor_source(
                || Err(io::Error::from(io::ErrorKind::PermissionDenied)),
                |_| -> Result<LoggedPanthor, _> { unreachable!() }
            )),
            "FENCE-SOURCE none reason=panthor-lookup-failed-permissiondenied"
        );
        for (state, reason) in [
            (
                PanthorState::from_open_error(&io::Error::from(io::ErrorKind::PermissionDenied)),
                "panthor-permission-denied",
            ),
            (PanthorState::NoSyncobj, "panthor-no-syncobj"),
            (
                PanthorState::SetupFailed(PanthorStep::GroupCreate),
                "panthor-setup-failed-group-create",
            ),
            (PanthorState::GroupUnusable, "panthor-group-unusable"),
        ] {
            let mut seen = None;
            assert_eq!(
                line(open_panthor_source(
                    node,
                    |path| -> Result<LoggedPanthor, _> {
                        seen = Some(path.to_path_buf());
                        Err(state)
                    }
                )),
                format!("FENCE-SOURCE none reason={reason}")
            );
            assert_eq!(seen.as_deref(), Some(Path::new("/dev/dri/renderD129")));
        }
    }

    #[test]
    fn an_opened_panthor_source_cleans_up_signal_all_then_destroy() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let dev = LoggedPanthor(Rc::clone(&log));
        let (choice, source) = open_panthor_source(node, |_| Ok(dev));
        assert_eq!(choice, Choice::Panthor);
        assert_eq!(source_name(&choice), "panthor");
        let source = source.expect("a source");
        assert_eq!(
            source.hold_limit_ms(),
            Some(fence_source::PANTHOR_HOLD_LIMIT_MS)
        );
        let mut guard = FenceGuard::new(source);
        let (point, _fd) = guard.fence().unwrap();
        assert_eq!(point, 1);
        // Dropped without `finish` (an error path): the guard still
        // releases every wait job before the device is destroyed.
        drop(guard);
        assert_eq!(
            *log.borrow(),
            ["wait 1", &format!("release {}", u32::MAX), "destroy"]
        );
    }

    #[test]
    fn panthor_requested_on_this_host_is_panthor_or_a_panthor_reason() {
        // The host has no Mali GPU as a rule; whatever it has, the reason is
        // a panthor one and no other source is opened.
        let (choice, source) = open_source(Requested::Panthor, MOUNTED);
        match &choice {
            Choice::Panthor => assert!(source.is_some()),
            Choice::None { reason } => {
                assert!(reason.starts_with("panthor-"), "{reason}");
                assert!(source.is_none());
            }
            other => panic!("{other:?}"),
        }
    }

    // --- the v3d source, with the simulated device (no GPU here) ---

    use crate::fence_source::fake_v3d::{self, Call as V3dCall, Sim};

    #[test]
    fn v3d_holds_over_10000_ms_are_blocked_with_the_limit() {
        let limit = Some(fence_source::V3D_HOLD_LIMIT_MS);
        for name in HOLDING {
            assert_eq!(blocked_by_hold_limit(name, "v3d", 10_000, limit), None);
            let Some(Verdict::Blocked(why)) = blocked_by_hold_limit(name, "v3d", 12_000, limit)
            else {
                panic!("{name}: --hold-ms 12000 must be BLOCKED with v3d");
            };
            assert_eq!(
                why,
                "fence source v3d cannot hold 12000 ms (the hold chain of a v3d job runs out \
                 and the job ends by itself (a signal, not an error) after 12000 ms; holds up \
                 to 10000 ms)"
            );
        }
        assert_eq!(source_name(&Choice::V3d), "v3d");
    }

    #[test]
    fn v3d_requested_opens_no_sw_sync_node() {
        let mut opened = false;
        let (choice, source) = pick(Requested::V3d, MOUNTED, || {
            opened = true;
            Ok(())
        });
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=v3d-not-tried"
        );
        assert!(source.is_none() && !opened);
    }

    #[test]
    fn v3d_open_path_reasons() {
        use fence_source::{V3dState, V3dStep};
        let line = |r: (Choice, Option<Box<dyn FenceSource>>)| {
            assert!(r.1.is_none());
            fence_source::source_line(&r.0)
        };
        let mut opened = 0;
        assert_eq!(
            line(open_v3d_source(
                || Ok(None),
                |_| {
                    opened += 1;
                    Ok(fake_v3d::new(Sim::default()).0)
                }
            )),
            "FENCE-SOURCE none reason=v3d-not-present"
        );
        assert_eq!(opened, 0, "no node: nothing is opened");
        for (state, reason) in [
            (
                V3dState::OpenError(io::ErrorKind::PermissionDenied),
                "v3d-permission-denied",
            ),
            (V3dState::NoSyncobj, "v3d-no-syncobj"),
            (V3dState::UnknownGen(33), "v3d-unknown-gen-33"),
            (
                V3dState::SetupFailed(V3dStep::GetParam),
                "v3d-setup-failed-get-param",
            ),
        ] {
            assert_eq!(
                line(open_v3d_source(node, |_| -> Result<fake_v3d::FakeV3d, _> {
                    Err(state)
                })),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
        // The node opens but the calibration or the self-test fails.
        let too_fast = Sim {
            segment_4096: Duration::from_nanos(100),
            ..Sim::default()
        };
        assert_eq!(
            line(open_v3d_source(node, |_| Ok(fake_v3d::new(too_fast).0))),
            "FENCE-SOURCE none reason=v3d-calibration-failed-too-fast"
        );
        let unseen = Sim {
            release_latency: None,
            ..Sim::default()
        };
        assert_eq!(
            line(open_v3d_source(node, |_| Ok(fake_v3d::new(unseen).0))),
            "FENCE-SOURCE none reason=v3d-self-test-failed-release"
        );
    }

    #[test]
    fn an_opened_v3d_source_runs_f3a_and_releases_everything() {
        let (dev, sim) = fake_v3d::new(Sim::default());
        let (choice, source) = open_v3d_source(node, |_| Ok(dev));
        assert_eq!(choice, Choice::V3d);
        let source = source.expect("a source");
        assert_eq!(
            source.hold_limit_ms(),
            Some(fence_source::V3D_HOLD_LIMIT_MS)
        );
        assert!(source
            .info_line()
            .unwrap()
            .starts_with("V3D-SOURCE gen=71 block_bytes=4096 segments=150000 "));
        sim.borrow_mut().calls.clear();
        let mut guard = FenceGuard::new(source);
        // F3a: the fence ends with ECANCELED through the stall.
        let (verdict, errored) = pre_verdict(
            "fence-error",
            Some(&mut guard),
            "v3d",
            HOLD_MS,
            Some(10_000),
        );
        assert!(verdict.is_none(), "{verdict:?}");
        let errored = errored.expect("an errored fence");
        assert_eq!(errored.errno, rustix::io::Errno::CANCELED.raw_os_error());
        assert_eq!(errored.point, 1);
        // F1 within the limit is not blocked; then a fence that is dropped
        // without a signal is released by the guard.
        let (verdict, _) =
            pre_verdict("fence-hold", Some(&mut guard), "v3d", HOLD_MS, Some(10_000));
        assert!(verdict.is_none());
        let (point, _fd) = guard.fence().unwrap();
        assert_eq!(point, 2);
        drop(guard);
        assert_eq!(
            sim.borrow().actions(),
            [
                V3dCall::HoldJob(4096, 150_000),
                V3dCall::Stall(4),
                V3dCall::Retire(4),
                V3dCall::HoldJob(4096, 150_000),
                V3dCall::Release(5),
                V3dCall::Retire(5),
            ]
        );
    }

    #[test]
    fn v3d_requested_on_a_host_without_v3d_is_v3d_not_present() {
        use composition_fd::{v3d, vgem};
        // Never submits to a real GPU from a unit test: only checked when
        // this host has no v3d render node.
        let found = v3d::find_render_node(Path::new(vgem::SYS_CLASS_DRM), Path::new(vgem::DEV_DRI));
        if !matches!(found, Ok(None)) {
            return;
        }
        let (choice, source) = open_source(Requested::V3d, MOUNTED);
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=v3d-not-present"
        );
        assert!(source.is_none());
    }

    // --- the kbase-kcpu source, with the simulated device (no GPU here) ---

    use crate::fence_source::fake_kbase::{self, Call as KbaseCall, Sim as KbaseSim};

    fn mali0() -> io::Result<Option<std::path::PathBuf>> {
        Ok(Some(std::path::PathBuf::from("/dev/mali0")))
    }

    #[test]
    fn kbase_holds_over_the_limit_are_blocked_as_an_error_end() {
        let limit = Some(fence_source::KBASE_KCPU_HOLD_LIMIT_MS);
        for name in HOLDING {
            assert_eq!(blocked_by_hold_limit(name, "kbase-kcpu", 9000, limit), None);
            let Some(Verdict::Blocked(why)) =
                blocked_by_hold_limit(name, "kbase-kcpu", 9001, limit)
            else {
                panic!("{name}: --hold-ms 9001 must be BLOCKED with kbase-kcpu");
            };
            assert_eq!(
                why,
                "fence source kbase-kcpu cannot hold 9001 ms (the kernel force-signals a pending \
                 KCPU fence with an error (ETIMEDOUT), not a plain signal, after 10000 ms; holds \
                 up to 9000 ms)"
            );
        }
        // Not a holding scenario: never blocked by the limit.
        assert_eq!(
            blocked_by_hold_limit("fence-signal", "kbase-kcpu", 20_000, limit),
            None
        );
        assert_eq!(source_name(&Choice::KbaseKcpu), "kbase-kcpu");
    }

    #[test]
    fn kbase_requested_opens_no_sw_sync_node() {
        let mut opened = false;
        let (choice, source) = pick(Requested::KbaseKcpu, MOUNTED, || {
            opened = true;
            Ok(())
        });
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=kbase-kcpu-not-tried"
        );
        assert!(source.is_none() && !opened);
    }

    #[test]
    fn kbase_open_path_reasons() {
        use fence_source::{KbaseState, KbaseStep};
        let line = |r: (Choice, Option<Box<dyn FenceSource>>)| {
            assert!(r.1.is_none());
            fence_source::source_line(&r.0)
        };
        let mut opened = 0;
        assert_eq!(
            line(open_kbase_source(
                || Ok(None),
                |_| {
                    opened += 1;
                    Ok(fake_kbase::new(KbaseSim::default()).0)
                }
            )),
            "FENCE-SOURCE none reason=kbase-not-present"
        );
        assert_eq!(opened, 0, "no device: nothing is opened");
        for (state, reason) in [
            (
                KbaseState::OpenError(io::ErrorKind::PermissionDenied),
                "kbase-permission-denied",
            ),
            (KbaseState::NoGate, "kbase-no-gate"),
            (
                KbaseState::SetupFailed(KbaseStep::Handshake),
                "kbase-setup-failed-handshake",
            ),
        ] {
            assert_eq!(
                line(open_kbase_source(
                    mali0,
                    |_| -> Result<fake_kbase::FakeKbase, _> { Err(state) }
                )),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
        // The device opens but the self-test fails.
        let unseen = KbaseSim {
            release_latency: None,
            ..KbaseSim::default()
        };
        assert_eq!(
            line(open_kbase_source(mali0, |_| Ok(fake_kbase::new(unseen).0))),
            "FENCE-SOURCE none reason=kbase-self-test-failed-release"
        );
        let no_sync_file = KbaseSim {
            fail_step: Some((composition_fd::kbase::SetupStep::Enqueue, 22)),
            ..KbaseSim::default()
        };
        assert_eq!(
            line(open_kbase_source(mali0, |_| Ok(fake_kbase::new(
                no_sync_file
            )
            .0))),
            "FENCE-SOURCE none reason=kbase-no-sync-file"
        );
    }

    #[test]
    fn an_opened_kbase_source_blocks_f3a_and_signals_everything() {
        let (dev, sim) = fake_kbase::new(KbaseSim {
            signal_timeout_ms: Some(10_000),
            ..KbaseSim::default()
        });
        let (choice, source) = open_kbase_source(mali0, |_| Ok(dev));
        assert_eq!(choice, Choice::KbaseKcpu);
        let source = source.expect("a source");
        assert_eq!(source.hold_limit_ms(), Some(9000));
        assert!(source
            .info_line()
            .unwrap()
            .starts_with("KBASE-SOURCE api=1.38 ddk=K:g29p1-11eac0(GPL) signal_timeout_ms=10000 "));
        sim.borrow_mut().calls.clear();
        let mut guard = FenceGuard::new(source);
        // F3a: no error source; its fence is signalled at once.
        let (verdict, errored) = pre_verdict(
            "fence-error",
            Some(&mut guard),
            "kbase-kcpu",
            HOLD_MS,
            Some(9000),
        );
        assert_eq!(verdict, Some(fence_judge::blocked_no_error_source()));
        assert!(errored.is_none());
        // F1 within the limit is not blocked, above it it is.
        let (verdict, _) = pre_verdict(
            "fence-hold",
            Some(&mut guard),
            "kbase-kcpu",
            HOLD_MS,
            Some(9000),
        );
        assert!(verdict.is_none());
        let (verdict, _) = pre_verdict(
            "fence-hold",
            Some(&mut guard),
            "kbase-kcpu",
            9500,
            Some(9000),
        );
        assert!(matches!(verdict, Some(Verdict::Blocked(_))), "{verdict:?}");
        // A fence dropped without a signal is released by the guard.
        let (point, _fd) = guard.fence().unwrap();
        assert_eq!(point, 2);
        drop(guard);
        assert_eq!(
            sim.borrow().actions(),
            [
                // F3a's fence (point 1, gate value 2), signalled at once.
                KbaseCall::GateFence(2),
                KbaseCall::QueueCreate(0),
                KbaseCall::FenceWait(0, 2),
                KbaseCall::FenceSignal(0),
                KbaseCall::GateTo(2),
                // Point 2: its queue is made after the first is deleted.
                KbaseCall::Delete(0),
                KbaseCall::GateFence(3),
                KbaseCall::QueueCreate(0),
                KbaseCall::FenceWait(0, 3),
                KbaseCall::FenceSignal(0),
                // The guard's signal_all: gate, then every queue.
                KbaseCall::GateTo(3),
                KbaseCall::Delete(0),
            ]
        );
        assert!(sim.borrow().live().is_empty());
    }

    #[test]
    fn kbase_requested_on_a_host_without_mali0_is_kbase_not_present() {
        use composition_fd::kbase;
        // Never opens a real GPU from a unit test: only checked when this
        // host has no mali0 misc device.
        let found = kbase::find_node(Path::new(kbase::SYS_CLASS_MISC), Path::new(kbase::DEV));
        let (choice, source) = match found {
            Ok(None) => open_source(Requested::KbaseKcpu, MOUNTED),
            _ => return,
        };
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=kbase-not-present"
        );
        assert!(source.is_none());
    }

    // --- the pvr-sw source, with the simulated driver (no pvrsrvkm here) ---

    use crate::fence_source::fake_pvr::{self, Call as PvrCall, Sim as PvrSim};

    fn render_d128() -> io::Result<Option<std::path::PathBuf>> {
        Ok(Some(std::path::PathBuf::from("/dev/dri/renderD128")))
    }

    #[test]
    fn pvr_sw_has_no_hold_limit_so_no_hold_is_blocked() {
        for name in HOLDING {
            assert_eq!(
                blocked_by_hold_limit(name, "pvr-sw", 86_400_000, None),
                None
            );
        }
        assert_eq!(source_name(&Choice::PvrSw), "pvr-sw");
    }

    #[test]
    fn pvr_sw_requested_opens_no_sw_sync_node() {
        let mut opened = false;
        let (choice, source) = pick(Requested::PvrSw, MOUNTED, || {
            opened = true;
            Ok(())
        });
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=pvr-sw-not-tried"
        );
        assert!(source.is_none() && !opened);
    }

    #[test]
    fn pvr_sw_open_path_reasons() {
        use composition_fd::pvr::SetupStep;
        use fence_source::PvrSwState;
        let line = |r: (Choice, Option<Box<dyn FenceSource>>)| {
            assert!(r.1.is_none());
            fence_source::source_line(&r.0)
        };
        let sim = fake_pvr::new(PvrSim::default());
        assert_eq!(
            line(open_pvr_sw_source(
                || Ok(None),
                |_| Ok(fake_pvr::open(&sim))
            )),
            "FENCE-SOURCE none reason=pvr-sw-not-present"
        );
        assert!(sim.borrow().calls.is_empty(), "no node: nothing is opened");
        assert_eq!(
            line(open_pvr_sw_source(
                || Err(io::Error::from(io::ErrorKind::NotFound)),
                |_| Ok(fake_pvr::open(&sim))
            )),
            "FENCE-SOURCE none reason=pvr-sw-lookup-failed-notfound"
        );
        for (state, reason) in [
            (
                PvrSwState::OpenError(io::ErrorKind::PermissionDenied),
                "pvr-sw-permission-denied",
            ),
            (
                PvrSwState::OpenError(io::ErrorKind::Other),
                "pvr-sw-open-failed-other",
            ),
            (PvrSwState::NoNativeSync, "pvr-sw-no-native-sync"),
            (
                PvrSwState::SetupFailed(SetupStep::ForceSwOnly),
                "pvr-sw-setup-failed-force-sw-only",
            ),
        ] {
            assert_eq!(
                line(open_pvr_sw_source(
                    render_d128,
                    |_| -> Result<fake_pvr::FakePvr, _> { Err(state) }
                )),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
        // The node opens but the self-test fails.
        for (sim, reason) in [
            (
                PvrSim {
                    signals_at_once: true,
                    ..PvrSim::default()
                },
                "pvr-sw-self-test-failed-hold",
            ),
            (
                PvrSim {
                    inc_unseen: true,
                    ..PvrSim::default()
                },
                "pvr-sw-self-test-failed-release",
            ),
            (
                PvrSim {
                    end_status: -22,
                    ..PvrSim::default()
                },
                "pvr-sw-self-test-failed-status",
            ),
            (
                PvrSim {
                    fail_create: Some(22),
                    ..PvrSim::default()
                },
                "pvr-sw-setup-failed-create",
            ),
        ] {
            let sim = fake_pvr::new(sim);
            assert_eq!(
                line(open_pvr_sw_source(render_d128, |_| Ok(fake_pvr::open(
                    &sim
                )))),
                format!("FENCE-SOURCE none reason={reason}")
            );
            assert!(sim.borrow().open_timelines().is_empty(), "{reason}");
        }
    }

    #[test]
    fn an_opened_pvr_sw_source_blocks_f3a_and_signals_everything() {
        let sim = fake_pvr::new(PvrSim::default());
        let (choice, source) = open_pvr_sw_source(render_d128, |p| {
            assert_eq!(p, Path::new("/dev/dri/renderD128"));
            Ok(fake_pvr::open(&sim))
        });
        assert_eq!(choice, Choice::PvrSw);
        let source = source.expect("a source");
        assert_eq!(source.hold_limit_ms(), None);
        assert!(source
            .info_line()
            .unwrap()
            .starts_with("PVR-SW-SOURCE first_point=1 release_ms="));
        // The self-test's timeline (1) is closed; the source's (0) is not.
        assert_eq!(sim.borrow().open_timelines(), [0]);
        sim.borrow_mut().calls.clear();
        let mut guard = FenceGuard::new(source);
        // F3a: no error source; its fence is signalled at once.
        let (verdict, errored) =
            pre_verdict("fence-error", Some(&mut guard), "pvr-sw", HOLD_MS, None);
        assert_eq!(verdict, Some(fence_judge::blocked_no_error_source()));
        assert!(errored.is_none());
        // F1 and F4 hold as long as asked: never blocked by a limit.
        for name in ["fence-hold", "fence-timeout"] {
            let (verdict, _) = pre_verdict(name, Some(&mut guard), "pvr-sw", 86_400_000, None);
            assert!(verdict.is_none(), "{name}: {verdict:?}");
        }
        // F2-like: one fence, signalled by its point.
        let (point, _fd) = guard.fence().unwrap();
        assert_eq!(point, 2);
        guard.signal(point).unwrap();
        // A fence dropped without a signal is released by the guard.
        let (point, _fd) = guard.fence().unwrap();
        assert_eq!(point, 3);
        drop(guard);
        assert_eq!(
            sim.borrow().calls,
            [
                // F3a's fence (point 1), signalled at once.
                PvrCall::Create(0, 1),
                PvrCall::Inc(0, 1),
                PvrCall::Create(0, 2),
                PvrCall::Inc(0, 2),
                PvrCall::Create(0, 3),
                // The guard's signal_all, then the source closes.
                PvrCall::Inc(0, 3),
                PvrCall::Close(0),
            ]
        );
        assert!(sim.borrow().open_timelines().is_empty());
    }

    #[test]
    fn pvr_sw_requested_on_a_host_without_pvrsrvkm_is_pvr_sw_not_present() {
        use composition_fd::{pvr, vgem};
        // Never opens a real GPU node from a unit test: only checked when
        // this host has no pvrsrvkm render node.
        let found = pvr::find_render_node(Path::new(vgem::SYS_CLASS_DRM));
        let (choice, source) = match found {
            Ok(None) => open_source(Requested::PvrSw, MOUNTED),
            _ => return,
        };
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=pvr-sw-not-present"
        );
        assert!(source.is_none());
    }

    // --- the galcore source, with the simulated driver (no galcore here) ---

    use crate::fence_source::fake_galcore::{self, Call as GcCall, Fail as GcFail, Sim as GcSim};

    fn gc_log() -> (Rc<RefCell<Vec<String>>>, fence_source::GalcoreLog) {
        let log: Rc<RefCell<Vec<String>>> = Rc::default();
        let sink = Rc::clone(&log);
        (log, Box::new(move |l| sink.borrow_mut().push(l.into())))
    }

    #[test]
    fn galcore_has_no_hold_limit_so_no_hold_is_blocked() {
        for name in HOLDING {
            assert_eq!(
                blocked_by_hold_limit(name, "galcore", 86_400_000, None),
                None
            );
        }
        assert_eq!(source_name(&Choice::Galcore), "galcore");
    }

    #[test]
    fn galcore_requested_opens_no_sw_sync_node() {
        let mut opened = false;
        let (choice, source) = pick(Requested::Galcore, MOUNTED, || {
            opened = true;
            Ok(())
        });
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=galcore-not-tried"
        );
        assert!(source.is_none() && !opened);
    }

    #[test]
    fn galcore_open_path_reasons() {
        use composition_fd::galcore::Step;
        use fence_source::GalcoreState;
        let line = |r: (Choice, Option<Box<dyn FenceSource>>)| {
            assert!(r.1.is_none());
            fence_source::source_line(&r.0)
        };
        for (state, reason) in [
            (GalcoreState::NotPresent, "galcore-not-present"),
            (
                GalcoreState::OpenError(io::ErrorKind::PermissionDenied),
                "galcore-permission-denied",
            ),
            (
                GalcoreState::OpenError(io::ErrorKind::Other),
                "galcore-open-failed-other",
            ),
            (GalcoreState::AbiUnknown, "galcore-abi-unknown"),
            (
                GalcoreState::SetupFailed(Step::HwType),
                "galcore-setup-failed-hw-type",
            ),
        ] {
            let (_log, sink) = gc_log();
            assert_eq!(
                line(open_galcore_source(
                    || -> Result<fake_galcore::FakeGalcore, _> { Err(state) },
                    sink
                )),
                format!("FENCE-SOURCE none reason={reason}")
            );
        }
        // The device opens but the self-test fails: closed, nothing left.
        for (sim, reason) in [
            (
                GcSim {
                    signals_at_once: true,
                    ..GcSim::default()
                },
                "galcore-self-test-failed-hold",
            ),
            (
                GcSim {
                    set_unseen: true,
                    ..GcSim::default()
                },
                "galcore-self-test-failed-release",
            ),
            (
                GcSim {
                    end_status: -22,
                    ..GcSim::default()
                },
                "galcore-self-test-failed-status",
            ),
            (
                GcSim {
                    fail_fence: Some(GcFail::Status(-13)),
                    ..GcSim::default()
                },
                "galcore-no-native-fence",
            ),
            (
                GcSim {
                    fail_create: Some(GcFail::Status(-1)),
                    ..GcSim::default()
                },
                "galcore-setup-failed-create",
            ),
        ] {
            let sim = fake_galcore::new(sim);
            let (log, sink) = gc_log();
            assert_eq!(
                line(open_galcore_source(|| Ok(fake_galcore::open(&sim)), sink)),
                format!("FENCE-SOURCE none reason={reason}")
            );
            assert_eq!(sim.borrow().closed, [0], "{reason}");
            assert!(sim.borrow().orphans().is_empty(), "{reason}");
            assert!(log.borrow().is_empty(), "{reason}");
        }
    }

    #[test]
    fn an_opened_galcore_source_blocks_f3a_logs_each_fence_and_signals_everything() {
        let sim = fake_galcore::new(GcSim::default());
        let (log, sink) = gc_log();
        let (choice, source) = open_galcore_source(|| Ok(fake_galcore::open(&sim)), sink);
        assert_eq!(choice, Choice::Galcore);
        let source = source.expect("a source");
        assert_eq!(source.hold_limit_ms(), None);
        assert!(source.info_line().unwrap().starts_with(
            "GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms="
        ));
        // The self-test's signal (1) is set and destroyed, and not logged.
        assert!(log.borrow().is_empty());
        sim.borrow_mut().calls.clear();
        let mut guard = FenceGuard::new(source);
        // F3a: no error source; its fence is signalled at once.
        let (verdict, errored) =
            pre_verdict("fence-error", Some(&mut guard), "galcore", HOLD_MS, None);
        assert_eq!(verdict, Some(fence_judge::blocked_no_error_source()));
        assert!(errored.is_none());
        // F1 and F4 hold as long as asked: never blocked by a limit.
        for name in ["fence-hold", "fence-timeout"] {
            let (verdict, _) = pre_verdict(name, Some(&mut guard), "galcore", 86_400_000, None);
            assert!(verdict.is_none(), "{name}: {verdict:?}");
        }
        // F2-like: one fence, signalled by its point.
        let (point, _fd) = guard.fence().unwrap();
        assert_eq!(point, 2);
        guard.signal(point).unwrap();
        // A fence dropped without a signal is released by the guard.
        let (point, _fd) = guard.fence().unwrap();
        assert_eq!(point, 3);
        drop(guard);
        assert_eq!(
            sim.borrow().calls,
            [
                // F3a's fence (point 1), signalled at once.
                GcCall::Create(0, 2),
                GcCall::Fence(0, 2),
                GcCall::Set(0, 2),
                GcCall::Destroy(0, 2),
                GcCall::Create(0, 3),
                GcCall::Fence(0, 3),
                GcCall::Set(0, 3),
                GcCall::Destroy(0, 3),
                GcCall::Create(0, 4),
                GcCall::Fence(0, 4),
                // The guard's signal_all, then the device closes.
                GcCall::Set(0, 4),
                GcCall::Destroy(0, 4),
                GcCall::Close(0),
            ]
        );
        assert_eq!(
            *log.borrow(),
            [
                "galcore_fence point=1 signal_id=2",
                "galcore_fence point=2 signal_id=3",
                "galcore_fence point=3 signal_id=4",
            ]
        );
        assert!(sim.borrow().orphans().is_empty());
    }

    #[test]
    fn galcore_requested_on_a_host_without_galcore_is_galcore_not_present() {
        use composition_fd::galcore;
        // Never opens a real GPU node from a unit test: only checked when
        // this host has no galcore node.
        if Path::new(galcore::DEV_GALCORE).exists() {
            return;
        }
        let (choice, source) = open_source(Requested::Galcore, MOUNTED);
        assert_eq!(
            fence_source::source_line(&choice),
            "FENCE-SOURCE none reason=galcore-not-present"
        );
        assert!(source.is_none());
    }
}

/// Host tests of the non-kill release paths of [`FenceGuard`]: on each path
/// that lets the guard run, every fence it created is signalled before the
/// source is dropped. The fake source here models `galcore`: a fence nobody
/// signals stays pending forever, and dropping the source releases nothing,
/// so only the guard's own calls can release. The `pvr-sw` and `galcore`
/// fake devices are run through the same paths; the state is read just
/// before the source drops, so the source's own cleanup does not count.
///
/// Not covered, and not coverable on a host: SIGKILL, abort and an OOM
/// kill. The guard does not run on those paths, so no host test says
/// anything about them.
#[cfg(test)]
mod release_path {
    use super::*;
    use crate::fence_source::fake_galcore::{self, Sim as GcSim};
    use crate::fence_source::fake_pvr::{self, Sim as PvrSim};
    use std::cell::{Cell, RefCell};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::rc::Rc;

    #[derive(Default)]
    struct Model {
        created: Vec<u32>,
        set_to: u32,
        dropped: bool,
    }

    /// Releases nothing when dropped.
    struct NoReleaseOnDrop(Rc<RefCell<Model>>);

    impl FenceSource for NoReleaseOnDrop {
        fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
            self.0.borrow_mut().created.push(point);
            fence_badfd::not_sync_file_fd()
        }
        fn signal_to(&mut self, point: u32) -> io::Result<()> {
            let mut m = self.0.borrow_mut();
            m.set_to = m.set_to.max(point);
            Ok(())
        }
        fn signal_all(&mut self) -> io::Result<()> {
            let mut m = self.0.borrow_mut();
            m.set_to = m.created.iter().copied().max().unwrap_or(0).max(m.set_to);
            Ok(())
        }
    }

    impl Drop for NoReleaseOnDrop {
        fn drop(&mut self) {
            self.0.borrow_mut().dropped = true;
        }
    }

    /// Forwards to `inner`; when dropped, before `inner` is, it records
    /// what `released` says about the state at that moment.
    struct Watch {
        inner: Box<dyn FenceSource>,
        released: Box<dyn Fn() -> bool>,
        seen: Rc<Cell<Option<bool>>>,
    }

    impl FenceSource for Watch {
        fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
            self.inner.create(point)
        }
        fn signal_to(&mut self, point: u32) -> io::Result<()> {
            self.inner.signal_to(point)
        }
        fn signal_all(&mut self) -> io::Result<()> {
            self.inner.signal_all()
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            self.seen.set(Some((self.released)()));
        }
    }

    type Make = fn() -> (Box<dyn FenceSource>, Box<dyn Fn() -> bool>);

    fn fake_make() -> (Box<dyn FenceSource>, Box<dyn Fn() -> bool>) {
        let m = Rc::new(RefCell::new(Model::default()));
        let probe = Rc::clone(&m);
        (
            Box::new(NoReleaseOnDrop(m)),
            Box::new(move || {
                let m = probe.borrow();
                !m.created.is_empty()
                    && m.set_to >= m.created.iter().copied().max().unwrap_or(0)
                    && !m.dropped
            }),
        )
    }

    fn galcore_make() -> (Box<dyn FenceSource>, Box<dyn Fn() -> bool>) {
        let sim = fake_galcore::new(GcSim::default());
        let (_, source) = open_galcore_source(|| Ok(fake_galcore::open(&sim)), Box::new(|_| {}));
        // Unset signals, with the client still open (nothing has closed).
        (
            source.expect("a galcore source"),
            Box::new(move || {
                let s = sim.borrow();
                s.orphans().is_empty() && s.closed.is_empty() && !s.signals.is_empty()
            }),
        )
    }

    fn pvr_make() -> (Box<dyn FenceSource>, Box<dyn Fn() -> bool>) {
        let sim = fake_pvr::new(PvrSim::default());
        let (_, source) = open_pvr_sw_source(
            || Ok(Some(std::path::PathBuf::from("/dev/dri/renderD128"))),
            |_| Ok(fake_pvr::open(&sim)),
        );
        // Advanced to the last point, with the timeline still open: a
        // close would force-complete, which must not be what releases.
        (
            source.expect("a pvr-sw source"),
            Box::new(move || {
                let s = sim.borrow();
                let t = &s.timelines[0];
                !t.closed && !t.fences.is_empty() && t.current + 1 == t.next
            }),
        )
    }

    /// Runs `scenario` on a guard over the source, drops the guard, and
    /// says whether everything was released before the source dropped. A
    /// panic of the scenario is caught after the guard has unwound.
    fn run(
        make: Make,
        scenario: impl FnOnce(&mut FenceGuard) -> Result<(), Box<dyn std::error::Error>>,
    ) -> bool {
        let (inner, released) = make();
        let seen = Rc::new(Cell::new(None));
        let source = Watch {
            inner,
            released,
            seen: Rc::clone(&seen),
        };
        let mut guard = FenceGuard::new(Box::new(source));
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _ = scenario(&mut guard);
        }));
        drop(guard);
        seen.get().expect("the source was dropped")
    }

    fn three(g: &mut FenceGuard) -> Vec<OwnedFd> {
        (0..3).map(|_| g.fence().unwrap().1).collect()
    }

    fn each(check: fn(Make, &str)) {
        check(fake_make, "no-release fake");
        check(galcore_make, "galcore fake device");
        check(pvr_make, "pvr-sw fake device");
    }

    #[test]
    fn release_path_normal_scenario_end() {
        each(|make, what| {
            // `run_one`: signal up to the last point after the scenario.
            let ok = run(make, |g| {
                let _fds = three(g);
                g.signal(1)?;
                g.signal(g.last_point())?;
                Ok(())
            });
            assert!(ok, "{what}");
        });
    }

    #[test]
    fn release_path_session_end() {
        each(|make, what| {
            // `run`: finish at the end, repeatable, nothing signalled before.
            let ok = run(make, |g| {
                let _fds = three(g);
                g.finish()?;
                g.finish()?;
                Ok(())
            });
            assert!(ok, "{what}");
        });
    }

    #[test]
    fn release_path_error_mid_scenario() {
        each(|make, what| {
            let ok = run(make, |g| {
                let _fds = three(g);
                Err("commit: EINVAL".into())
            });
            assert!(ok, "{what}");
        });
    }

    #[test]
    fn release_path_panic_unwinding_through_the_guard() {
        each(|make, what| {
            let ok = run(make, |g| {
                let _fds = three(g);
                panic!("scenario bug");
            });
            assert!(ok, "{what}");
        });
    }

    #[test]
    fn release_path_guard_drop_with_fences_unsignalled() {
        each(|make, what| {
            // Partly signalled, then dropped: the last fence is pending.
            let ok = run(make, |g| {
                let _fds = three(g);
                g.signal(1)?;
                Ok(())
            });
            assert!(ok, "{what}");
        });
    }

    #[test]
    fn release_path_stop_by_sigterm_or_sigint() {
        each(|make, what| {
            // A scenario told to stop ends with `stop::STOPPED`. The
            // global stop flag is not set (it cannot be cleared again and
            // would stop the other tests): `hold_for` takes the stop as a
            // closure, which is how a scenario sees the flag.
            let ok = run(make, |g| {
                let _fds = three(g);
                let held = crate::stop::hold_for(60, Duration::from_millis(10), &|| true, |_| {
                    Ok::<(), String>(())
                })?;
                assert!(!held);
                Err(crate::stop::STOPPED.into())
            });
            assert!(ok, "{what}");
        });
    }

    #[test]
    fn release_path_a_failed_create_leaves_nothing_pending() {
        each(|make, what| {
            // The point of the failed fence is used up; the earlier ones
            // are released all the same.
            let ok = run(make, |g| {
                let _fds = three(g);
                let _ = g.fence();
                Err("create a fence".into())
            });
            assert!(ok, "{what}");
        });
    }

    /// Control: without the guard's drop the fake would leave fences
    /// pending, so the tests above can fail.
    #[test]
    fn release_path_control_the_fake_does_not_release_on_drop() {
        let m = Rc::new(RefCell::new(Model::default()));
        {
            let mut s = NoReleaseOnDrop(Rc::clone(&m));
            let _fd = s.create(1).unwrap();
        }
        let m = m.borrow();
        assert!(m.dropped);
        assert_eq!(m.set_to, 0);
    }
}

/// `--frame-layers` on the engine with the fake backend: an output with one
/// plane per CRTC (the primary only, as `imx-drm` on the Armadillo-X2),
/// whose "kernel" holds a commit until its readiness token signals, as it
/// waits on an `IN_FENCE_FD`. F1, F2 and F4 are walked with the layers
/// [`frame_specs`] gives and judged with the scenarios' own judges.
#[cfg(test)]
mod frame_layers_tests {
    use super::*;
    use composition_core::{
        BufferInfo, Capabilities, Engine, FormatModifier, Frame, Modifier, OutputCaps, OutputId,
        PixelFormat, PlaneCaps, Zpos,
    };
    use composition_fake::FakeBackend;

    const OUT: OutputId = OutputId(0);
    const SIZE: Size = Size::new(640, 480);
    const STEP_MS: u64 = 20;
    const HOLD_MS: u64 = 500;

    fn plane(id: u32, kind: PlaneKind, zpos: i32) -> PlaneCaps {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            zpos: Zpos::Fixed(zpos),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        plane
    }

    /// One output with `planes`.
    fn caps(planes: &[PlaneCaps]) -> Capabilities {
        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: SIZE,
                refresh_mhz: 60_000,
            })
            .unwrap();
        for p in planes {
            caps.planes.push(*p).unwrap();
        }
        caps
    }

    fn primary_only() -> Capabilities {
        caps(&[plane(31, PlaneKind::Primary, 0)])
    }

    /// The engine, the fake and frames A and B of `layers`, A not shown yet.
    struct Rig {
        e: Engine<FakeBackend>,
        a: Vec<Layer>,
        b: Vec<Layer>,
        now: u64,
        next_token: u64,
    }

    impl Rig {
        fn new(layers: FrameLayers, caps: Capabilities) -> Self {
            let mut fake = FakeBackend::new(caps);
            fake.set_waits_for_readiness(true);
            let mut e = Engine::new(fake);
            let mut next = 1;
            let mut frame = |e: &mut Engine<FakeBackend>, bottom, top| {
                frame_specs(layers, SIZE, bottom, top)
                    .iter()
                    .enumerate()
                    .map(|(i, spec)| {
                        let buffer = BufferId(next);
                        next += 1;
                        let info = BufferInfo {
                            size: spec.size,
                            format: PixelFormat::XRGB8888,
                            modifier: Modifier::LINEAR,
                        };
                        e.register_buffer(buffer, info).unwrap();
                        e.finish_write(buffer).unwrap();
                        Layer::new(buffer, spec.source, spec.destination, i as i32)
                    })
                    .collect::<Vec<_>>()
            };
            let a = frame(&mut e, 0x00ff00, 0xff0000);
            let b = frame(&mut e, 0xffff00, 0x0000ff);
            e.advance_time(0);
            Self {
                e,
                a,
                b,
                now: 0,
                next_token: 100,
            }
        }

        fn buffers(layers: &[Layer]) -> Vec<BufferId> {
            layers.iter().map(|l| l.buffer).collect()
        }

        /// One poll period: time passes, a vertical blank, the events.
        fn period(&mut self, events: &mut Timed) {
            self.now += STEP_MS;
            self.e.advance_time(self.now);
            self.e.backend_mut().vsync();
            while let Some(event) = self.e.poll_event().unwrap() {
                events.push((self.now * 1_000_000, event));
            }
        }

        fn run_for(&mut self, ms: u64) -> Timed {
            let mut events = Timed::new();
            let end = self.now + ms;
            while self.now < end {
                self.period(&mut events);
            }
            events
        }

        /// Frame A, unfenced, presented and latched; returns its plan.
        fn show_a(&mut self) -> Plan {
            for l in self.a.clone() {
                let _ = self.e.begin_write(l.buffer);
                let _ = self.e.finish_write(l.buffer);
            }
            let frame = Frame {
                output: OUT,
                layers: &self.a,
            };
            let plan = self.e.validate(&frame).unwrap();
            let a = self.e.commit(&frame, &plan).unwrap();
            let events = self.run_for(STEP_MS);
            assert!(presented(&events, a).is_some(), "frame A shown");
            plan
        }

        /// Frame B with every buffer pending on a new token, committed as
        /// `commit_with_token` does.
        fn commit_b(&mut self) -> (SubmissionId, ReadyToken) {
            let token = ReadyToken(self.next_token);
            self.next_token += 1;
            for l in self.b.clone() {
                self.e.begin_write(l.buffer).unwrap();
                self.e.finish_write_pending(l.buffer, token).unwrap();
            }
            let frame = Frame {
                output: OUT,
                layers: &self.b,
            };
            let plan = self.e.validate(&frame).unwrap();
            let submission = self.e.commit(&frame, &plan).unwrap();
            (submission, token)
        }

        fn signal(&mut self, token: ReadyToken) -> Timed {
            self.e.backend_mut().signal_token(token);
            let events = self.run_for(STEP_MS);
            self.e.readiness_signalled(token);
            events
        }

        fn kinds(&self, plan: &Plan) -> Vec<(u32, PlaneKind)> {
            let caps = self.e.capabilities();
            planes_of(plan)
                .into_iter()
                .map(|id| {
                    let kind = caps
                        .planes
                        .iter()
                        .find(|p| p.id == PlaneId(id))
                        .unwrap()
                        .kind;
                    (id, kind)
                })
                .collect()
        }

        /// What the fake scans out now.
        fn scanout(&self) -> Vec<BufferId> {
            self.e
                .backend()
                .scanout(OUT)
                .unwrap_or(&[])
                .iter()
                .map(|p| p.buffer)
                .collect()
        }
    }

    #[test]
    fn the_default_stays_two_layers_on_the_two_planes_geometry() {
        let fo = FenceOptions::default();
        assert_eq!(fo.frame_layers, FrameLayers::Two);
        assert_eq!(FrameLayers::default(), FrameLayers::Two);
        let specs = frame_specs(fo.frame_layers, SIZE, 1, 2);
        // The geometry `setup` drew before the option existed.
        let whole = Rect::new(0, 0, 640, 480);
        let top = Rect::new(0, 0, 320, 240);
        assert_eq!(
            specs,
            vec![
                LayerSpec {
                    size: SIZE,
                    ops: vec![Op::Fill {
                        rect: whole,
                        colour: 1
                    }],
                    source: whole,
                    destination: whole,
                },
                LayerSpec {
                    size: Size::new(320, 240),
                    ops: vec![Op::Fill {
                        rect: top,
                        colour: 2
                    }],
                    source: top,
                    destination: Rect::new(160, 120, 320, 240),
                },
            ]
        );
        // Two layers never block, and every scenario keeps two.
        assert_eq!(
            blocked_by_frame_layers(FrameLayers::Two, &[(1, PlaneKind::Overlay)]),
            None
        );
        for (name, _) in SCENARIOS {
            assert_eq!(FrameLayers::Two.for_scenario(name), FrameLayers::Two);
        }
    }

    #[test]
    fn one_layer_draws_the_same_picture_in_one_full_screen_buffer() {
        let specs = frame_specs(FrameLayers::One, SIZE, 1, 2);
        let whole = Rect::new(0, 0, 640, 480);
        assert_eq!(
            specs,
            vec![LayerSpec {
                size: SIZE,
                ops: vec![
                    Op::Fill {
                        rect: whole,
                        colour: 1
                    },
                    Op::Fill {
                        rect: Rect::new(160, 120, 320, 240),
                        colour: 2
                    },
                ],
                source: whole,
                destination: whole,
            }]
        );
        assert_eq!(FrameLayers::One.count(), 1);
        assert_eq!(FrameLayers::Two.count(), 2);
        assert_eq!(FrameLayers::parse("1"), Ok(FrameLayers::One));
        assert_eq!(FrameLayers::parse("2"), Ok(FrameLayers::Two));
        assert!(FrameLayers::parse("3")
            .unwrap_err()
            .contains("expected 1 or 2"));
    }

    #[test]
    fn only_f1_f2_and_f4_take_one_layer_f3a_and_f3b_keep_two() {
        for name in ["fence-hold", "fence-signal", "fence-timeout"] {
            assert_eq!(FrameLayers::One.for_scenario(name), FrameLayers::One);
        }
        for name in ["fence-error", "fence-badfd"] {
            assert_eq!(FrameLayers::One.for_scenario(name), FrameLayers::Two);
        }
    }

    #[test]
    fn two_layers_find_no_plan_with_one_plane_and_one_layer_does() {
        // What the X2 showed (NoPlane for layer 1), on the fake.
        let mut two = Rig::new(FrameLayers::Two, primary_only());
        let frame = Frame {
            output: OUT,
            layers: &two.a,
        };
        let error = two.e.validate(&frame).unwrap_err();
        assert!(describe(&error).contains("NoPlane"), "{error:?}");
        let mut one = Rig::new(FrameLayers::One, primary_only());
        let plan = one.show_a();
        let kinds = one.kinds(&plan);
        assert_eq!(kinds, vec![(31, PlaneKind::Primary)]);
        assert_eq!(blocked_by_frame_layers(FrameLayers::One, &kinds), None);
    }

    #[test]
    fn one_layer_is_blocked_off_the_primary_plane() {
        let blocked = |assigned: &[(u32, PlaneKind)]| match blocked_by_frame_layers(
            FrameLayers::One,
            assigned,
        ) {
            Some(Verdict::Blocked(reason)) => reason,
            other => panic!("not blocked: {other:?}"),
        };
        let reason = blocked(&[(40, PlaneKind::Overlay)]);
        assert!(
            reason.contains("not on the primary plane (plane 40 is Overlay)"),
            "{reason}"
        );
        assert!(blocked(&[]).contains("on 0 planes"));
        assert!(
            blocked(&[(31, PlaneKind::Primary), (40, PlaneKind::Overlay)]).contains("on 2 planes")
        );
        // The planner of a fake whose only plane for a full-screen layer is
        // an overlay puts it there: the scenario is BLOCKED, not run.
        let mut rig = Rig::new(FrameLayers::One, caps(&[plane(40, PlaneKind::Overlay, 1)]));
        let plan = rig.show_a();
        let kinds = rig.kinds(&plan);
        assert!(matches!(
            blocked_by_frame_layers(FrameLayers::One, &kinds),
            Some(Verdict::Blocked(_))
        ));
    }

    #[test]
    fn one_layer_f1_b_is_not_latched_in_the_hold_and_is_after_the_signal() {
        let mut rig = Rig::new(FrameLayers::One, primary_only());
        rig.show_a();
        let a_buffers = Rig::buffers(&rig.a);
        let b_buffers = Rig::buffers(&rig.b);
        let (b, token) = rig.commit_b();
        let held = rig.run_for(HOLD_MS);
        let obs = HoldObservation {
            b_latched: presented(&held, b).is_some(),
            b_presented: presented(&held, b).is_some(),
            a_released: any_released(&held, &a_buffers),
        };
        assert!(!dropped(&held, b));
        assert_eq!(
            rig.scanout(),
            a_buffers,
            "A on the primary plane in the hold"
        );
        let verdict = fence_judge::judge_hold(HOLD_MS, obs);
        assert!(matches!(verdict, Verdict::Pass(_)), "{verdict:?}");
        let after = rig.signal(token);
        assert!(presented(&after, b).is_some(), "B latched after the signal");
        assert!(released(&after, &a_buffers).is_some());
        assert_eq!(
            rig.scanout(),
            b_buffers,
            "the fenced buffer on the primary plane"
        );
    }

    #[test]
    fn one_layer_f1_fails_when_the_fence_is_not_waited_for() {
        // A "kernel" that ignores the fence: B latches in the hold, F1 FAILs.
        let mut rig = Rig::new(FrameLayers::One, primary_only());
        rig.show_a();
        let a_buffers = Rig::buffers(&rig.a);
        let (b, token) = rig.commit_b();
        rig.e.backend_mut().signal_token(token);
        let held = rig.run_for(HOLD_MS);
        let obs = HoldObservation {
            b_latched: presented(&held, b).is_some(),
            b_presented: presented(&held, b).is_some(),
            a_released: any_released(&held, &a_buffers),
        };
        assert!(matches!(
            fence_judge::judge_hold(HOLD_MS, obs),
            Verdict::Fail(_)
        ));
    }

    #[test]
    fn one_layer_f2_every_repetition_latches_after_its_signal_in_order() {
        let mut rig = Rig::new(FrameLayers::One, primary_only());
        rig.show_a();
        let a_buffers = Rig::buffers(&rig.a);
        let (mut submitted, mut latched, mut violations) = (1u64, 1u64, 0u64);
        let mut samples = Vec::new();
        for rep in 1..=5 {
            if rep > 1 {
                rig.show_a();
                submitted += 1;
                latched += 1;
            }
            let (b, token) = rig.commit_b();
            submitted += 1;
            let before = rig.run_for(PRE_SIGNAL_MS);
            if presented(&before, b).is_some() {
                violations += 1;
            }
            let t_signal = rig.now * 1_000_000;
            let after = rig.signal(token);
            let seen = presented(&after, b).expect("B presented after the signal");
            latched += 1;
            samples.push(SignalSample {
                t_signal_ns: t_signal,
                flip_ns: seen,
                presented_ns: seen,
                a_released_ns: released(&after, &a_buffers).expect("A released"),
            });
        }
        let report = fence_judge::judge_signal(&samples, submitted, latched, 0, violations);
        assert!(matches!(report.verdict, Verdict::Pass(_)), "{report:?}");
        assert_eq!(report.latency.map(|l| l.n), Some(5));
    }

    /// One F4 run as `timeout_run` makes it, with the latch timeout at
    /// `latch_ms`.
    fn f4_run(rig: &mut Rig, rep: u32, latch_ms: u64) -> Verdict {
        if rep > 1 {
            rig.show_a();
        }
        rig.e.set_latch_timeout(Some(latch_ms));
        let (b, token) = rig.commit_b();
        let held = rig.run_for(HOLD_MS);
        let after = rig.signal(token);
        rig.e.set_latch_timeout(None);
        assert!(presented(&held, b).is_none(), "B latched in the hold");
        fence_judge::judge_timeout(TimeoutObservation {
            timeout_reported: timed_out(&held, b),
            stayed_pending: !dropped(&held, b),
            latched_after_signal: presented(&after, b).is_some(),
            second_timeout: timed_out(&after, b),
        })
    }

    #[test]
    fn one_layer_f4_waits_on_the_fence_below_and_above_the_latch_timeout() {
        let mut rig = Rig::new(FrameLayers::One, primary_only());
        rig.show_a();
        let below = f4_run(&mut rig, 1, HOLD_MS / 2);
        let Verdict::Pass(reason) = below else {
            panic!("below: {below:?}");
        };
        assert!(reason.contains("timeout_reported=yes"), "{reason}");
        let above = f4_run(&mut rig, 2, HOLD_MS * 2);
        let Verdict::Pass(reason) = above else {
            panic!("above: {above:?}");
        };
        assert!(reason.contains("timeout_reported=no"), "{reason}");
    }
}
