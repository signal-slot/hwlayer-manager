//! Real-device mode: `advise` and the engine against a DRM device, joined
//! with the output of the C driver that runs libliftoff on the same device.
//!
//! The device sits behind [`Device`], so that everything here except
//! [`open_drm`] runs on a fake backend in the host tests. Nothing in this
//! module commits a frame: the only requests are `TEST_ONLY` checks through
//! [`DisplayBackend::check`].
//!
//! Per frame of an `xcheck` file, with the capabilities the device reports:
//!
//! - `advise`: `composition_core::advise` with the device's check as the
//!   callback, and a composition target (XRGB8888, linear, opaque, the size
//!   of the output) so that a frame that does not fit splits into layers on
//!   planes and composed layers, as libliftoff's does.
//! - `engine`: `composition_core::planner::plan` (the static answer, no
//!   check) followed by `Engine::validate` (the planner with the device's
//!   check).
//!
//! Layers with alpha 0 are left out on this side, as libliftoff drops them
//! (`compare.rs` does the same); layer numbers are always those of the file.
//!
//! A result says how the planners and one kernel treated a frame list on one
//! device, kernel and boot. No hardware milestone is claimed by it.

use std::fmt::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use composition_core::planner::{plan as static_plan, plan_with};
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, Assignment, BackendError, BackendEvent, BlendMode,
    Blocker, BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget, DisplayBackend,
    Engine, Error, Frame, Layer, Modifier, OutputId, PixelFormat, Placement, Plan, PlanError,
    ReadyToken, ScaleLimits, SearchLimits, Size, SubmissionId, Transform, Verdict as CoreVerdict,
    ALPHA_OPAQUE,
};
use composition_drm::{DmabufPlane, DriverProfile, DrmBackend, DrmFailure, DrmOptions};
use drm::control::Device as _;

use crate::core_side::CoreSide;
use crate::xcheck::{self, Profile, XCheck};

/// The libliftoff commit the C driver is built against
/// (`build-liftoff.sh`, `docs/libliftoff-tests-source.md`).
pub const LIFTOFF_PIN: &str = "c4226a7 (v0.5.0)";

/// Iterations per frame and planner when `--iterations` is not given.
pub const DEFAULT_ITERATIONS: u32 = 100;

/// First buffer id of the composition targets (one per output, counted
/// down). A file that uses such an id is refused.
const TARGET_ID_BASE: u32 = 0xFFFF_FF00;

// ------------------------------------------------------------------ device

/// What the real-device mode needs from a device beyond the backend
/// contract. Implemented by [`DrmBackend`] here and by stubs in the tests.
pub trait Device: DisplayBackend {
    /// Name of the kernel driver, such as `vc4`.
    fn driver_name(&self) -> String;

    /// Makes a framebuffer for `buffer` with the given metadata, so that a
    /// check can name it. The content is never shown.
    fn add_buffer(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), String>;

    /// The refusals since the last call, oldest first, as words such as
    /// `EINVAL` or `needs-modeset:EINVAL`.
    fn take_refusals(&mut self) -> Vec<String>;
}

/// Name of an errno value on Linux, or `E<n>`.
pub fn errno_name(errno: i32) -> String {
    let name = match errno {
        1 => "EPERM",
        2 => "ENOENT",
        9 => "EBADF",
        11 => "EAGAIN",
        12 => "ENOMEM",
        13 => "EACCES",
        16 => "EBUSY",
        19 => "ENODEV",
        22 => "EINVAL",
        28 => "ENOSPC",
        34 => "ERANGE",
        75 => "EOVERFLOW",
        95 => "EOPNOTSUPP",
        _ => return format!("E{errno}"),
    };
    name.to_string()
}

/// One word without spaces or commas from a `Debug` rendering.
fn word(value: &dyn std::fmt::Debug) -> String {
    format!("{value:?}")
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == ',' { ';' } else { c })
        .collect()
}

/// `DRM_CLOEXEC`, the flag of the PRIME export.
const DRM_CLOEXEC: u32 = 0o2_000_000;

/// Lines of the luma plane plus the chroma plane of a two-plane 8-bit YUV
/// format, or `None` for any other format.
fn two_plane_rows(format: PixelFormat, height: u32) -> Option<u32> {
    let nv = |code: &[u8; 4]| PixelFormat::fourcc(code) == format;
    if nv(b"NV12") || nv(b"NV21") {
        Some(height + height.div_ceil(2))
    } else if nv(b"NV16") || nv(b"NV61") {
        Some(height * 2)
    } else {
        None
    }
}

impl Device for DrmBackend {
    fn driver_name(&self) -> String {
        DrmBackend::driver_name(self).unwrap_or_else(|_| "unknown".into())
    }

    /// RGB buffers are the backend's dumb buffers. NV12, NV21, NV16 and NV61
    /// are one 8-bit dumb buffer holding both planes, exported and imported
    /// again as a DMA-BUF, because a dumb buffer has one plane.
    fn add_buffer(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), String> {
        let Some(rows) = two_plane_rows(info.format, info.size.height) else {
            return self
                .create_dumb_buffer(buffer, info)
                .map_err(|e| e.to_string());
        };
        if info.modifier != Modifier::LINEAR {
            return Err("only linear YUV buffers can be made".into());
        }
        let step = |what: &str, e: std::io::Error| format!("{what}: {e}");
        let dumb = self
            .card()
            .create_dumb_buffer((info.size.width, rows), drm::buffer::DrmFourcc::R8, 8)
            .map_err(|e| step("dumb buffer", e))?;
        let pitch = drm::buffer::Buffer::pitch(&dumb);
        let handle = drm::buffer::Buffer::handle(&dumb);
        let fd = match self.card().buffer_to_prime_fd(handle, DRM_CLOEXEC) {
            Ok(fd) => fd,
            Err(e) => {
                let _ = self.card().destroy_dumb_buffer(dumb);
                return Err(step("prime export", e));
            }
        };
        let planes = [
            DmabufPlane {
                fd: std::os::fd::AsFd::as_fd(&fd),
                offset: 0,
                pitch,
            },
            DmabufPlane {
                fd: std::os::fd::AsFd::as_fd(&fd),
                offset: pitch * info.size.height,
                pitch,
            },
        ];
        // The import closes the GEM handle it gets, which is the dumb
        // buffer's own: the framebuffer keeps the memory, and the dumb
        // buffer is not destroyed a second time.
        self.import_dmabuf(buffer, info, &planes)
            .map_err(|e| step("framebuffer", e))
    }

    fn take_refusals(&mut self) -> Vec<String> {
        self.take_failures()
            .map(|failure| match failure {
                DrmFailure::Refused { errno, .. } => errno_name(errno),
                DrmFailure::NotMaster { errno, .. } => format!("not-master:{}", errno_name(errno)),
                DrmFailure::NeedsModeset { errno } => {
                    format!("needs-modeset:{}", errno_name(errno))
                }
                other => word(&other),
            })
            .collect()
    }
}

/// The backend options a frame file implies: its `profile`. The scaling
/// limits are not here: `composition-drm` takes one limit for all planes,
/// so `real` applies the file's per-plane `scaling=` itself ([`PerPlane`]).
/// The kernel's `TEST_ONLY` answer stays the final word.
pub fn drm_options(x: &XCheck) -> DrmOptions {
    DrmOptions {
        scaling: None,
        profile: match x.profile {
            Profile::Generic => DriverProfile::Generic,
            Profile::Imx95Dpu => DriverProfile::Imx95Dpu,
        },
    }
}

/// The scaling limits of one plane line: its own `scaling=`, or none (KMS
/// reports no limits, and without them a plane is offered no scaled layer).
fn plane_limits(plane: &xcheck::Plane) -> Option<ScaleLimits> {
    plane.scaling.map(|s| ScaleLimits {
        max_upscale: s.up,
        max_downscale: s.down,
    })
}

/// A device whose capabilities carry the scaling limits of the frame file's
/// plane lines, matched by plane id, whatever the inner device reports.
/// A plane that is not in the file keeps what the device says. Under the
/// `imx95dpu` profile (no explicit scaling in the file) nothing is changed.
/// Checks, commits and events are the inner device's.
pub struct PerPlane<D> {
    inner: D,
    limits: Vec<(u32, Option<ScaleLimits>)>,
}

impl<D> PerPlane<D> {
    /// Wraps `inner` with the plane lines of `x`.
    pub fn new(inner: D, x: &XCheck) -> Self {
        let limits = match x.profile {
            Profile::Generic => x.planes.iter().map(|p| (p.id, plane_limits(p))).collect(),
            Profile::Imx95Dpu => Vec::new(),
        };
        Self { inner, limits }
    }
}

impl<D: DisplayBackend> DisplayBackend for PerPlane<D> {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.inner.capabilities(caps);
        for plane in caps.planes.as_mut_slice() {
            if let Some((_, scaling)) = self.limits.iter().find(|(id, _)| *id == plane.id.0) {
                plane.scaling = *scaling;
            }
        }
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.inner.check(frame, plan)
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        self.inner.commit(submission, frame, plan)
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.inner.poll_event()
    }

    fn waits_for_readiness(&self) -> bool {
        self.inner.waits_for_readiness()
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.inner.set_readiness(buffer, token)
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        self.inner.clear_readiness(buffer);
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.inner.readiness_failed(token);
    }
}

impl<D: Device> Device for PerPlane<D> {
    fn driver_name(&self) -> String {
        self.inner.driver_name()
    }

    fn add_buffer(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), String> {
        self.inner.add_buffer(buffer, info)
    }

    fn take_refusals(&mut self) -> Vec<String> {
        self.inner.take_refusals()
    }
}

/// The options of [`drm_options`] as printed in the header, with the scaling
/// limits per plane (`plane<id>=up:<hex>/down:<hex>` or `none`).
pub fn options_word(options: &DrmOptions, x: &XCheck) -> String {
    let scaling = match x.profile {
        Profile::Imx95Dpu => "profile".to_string(),
        Profile::Generic if x.planes.is_empty() => "none".to_string(),
        Profile::Generic => x
            .planes
            .iter()
            .map(|p| {
                let s = plane_limits(p).map_or_else(
                    || "none".to_string(),
                    |s| format!("up:{:#x}/down:{:#x}", s.max_upscale, s.max_downscale),
                );
                format!("{}={s}", p.id)
            })
            .collect::<Vec<_>>()
            .join(","),
    };
    format!("profile={} scaling={scaling}", word(&options.profile))
}

/// Opens a DRM device node with `composition-drm`'s backend, as it is.
/// Never called by a test.
pub fn open_drm(path: &std::path::Path, options: DrmOptions) -> Result<DrmBackend, String> {
    DrmBackend::open(path, options).map_err(|e| format!("{}: {e}", path.display()))
}

// ---------------------------------------------------------------- protocol

/// A malformed line of the C driver's output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolError {
    /// Line number, from 1; 0 for the file as a whole.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// An accept or a refusal with its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Accepted.
    Accept,
    /// Refused, with the error (an errno name, a planner error).
    Reject(String),
    /// Not run, with the reason.
    Skipped(String),
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Verdict::Accept => f.write_str("accept"),
            Verdict::Reject(e) => write!(f, "reject:{e}"),
            Verdict::Skipped(r) => write!(f, "skipped:{r}"),
        }
    }
}

/// One frame of the C driver's output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftoffFrame {
    /// The index the driver printed.
    pub index: usize,
    /// The frame's name.
    pub name: String,
    /// `accept`, `reject:<errno-name>`, or `skipped:<reason>` (then the
    /// other fields are empty).
    pub verdict: Verdict,
    /// `placed=<m>/<n>`.
    pub placed: (usize, usize),
    /// Per layer: the plane id, or `None` for `-`.
    pub planes: Vec<(usize, Option<u32>)>,
    /// The layers left to composition.
    pub composed: Vec<usize>,
    /// Wall time of `liftoff_output_apply`, as the driver measured it.
    pub apply_ns: u64,
    /// Time inside the `TEST_ONLY` commits of that call.
    pub test_ns: u64,
}

fn field<'a>(part: Option<&'a str>, key: &str) -> Result<&'a str, String> {
    part.and_then(|p| p.strip_prefix(key))
        .and_then(|p| p.strip_prefix('='))
        .ok_or_else(|| format!("expected {key}=<value>"))
}

fn number<T: std::str::FromStr>(text: &str, what: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("bad {what} {text:?}"))
}

fn plane_list(text: &str) -> Result<Vec<(usize, Option<u32>)>, String> {
    if text == "-" {
        return Ok(Vec::new());
    }
    text.split(',')
        .map(|entry| {
            let (layer, plane) = entry
                .split_once(':')
                .ok_or_else(|| format!("bad planes entry {entry:?}"))?;
            let plane = match plane {
                "-" => None,
                id => Some(number(id, "plane id")?),
            };
            Ok((number(layer, "layer")?, plane))
        })
        .collect()
}

fn layer_list(text: &str) -> Result<Vec<usize>, String> {
    if text == "-" {
        return Ok(Vec::new());
    }
    text.split(',').map(|l| number(l, "layer")).collect()
}

fn liftoff_frame(rest: &str) -> Result<LiftoffFrame, String> {
    let mut parts = rest.split(' ');
    let index = number(parts.next().unwrap_or(""), "frame index")?;
    let name = parts.next().filter(|n| !n.is_empty()).ok_or("no name")?;
    let mut frame = LiftoffFrame {
        index,
        name: name.to_string(),
        verdict: Verdict::Accept,
        placed: (0, 0),
        planes: Vec::new(),
        composed: Vec::new(),
        apply_ns: 0,
        test_ns: 0,
    };
    let kind = parts.next().ok_or("expected liftoff or skipped:<reason>")?;
    if let Some(reason) = kind.strip_prefix("skipped:") {
        if reason.is_empty() || parts.next().is_some() {
            return Err("expected skipped:<reason> and nothing after it".into());
        }
        frame.verdict = Verdict::Skipped(reason.to_string());
        return Ok(frame);
    }
    if kind != "liftoff" {
        return Err(format!(
            "expected liftoff or skipped:<reason>, got {kind:?}"
        ));
    }
    frame.verdict = match field(parts.next(), "verdict")? {
        "accept" => Verdict::Accept,
        other => match (
            other.strip_prefix("reject:"),
            other.strip_prefix("skipped:"),
        ) {
            (Some(errno), _) if !errno.is_empty() => Verdict::Reject(errno.to_string()),
            // The driver prints a skipped frame in this form, with the
            // remaining fields (placed=0/n, planes=i:-, zero timings).
            (_, Some(reason)) if !reason.is_empty() => Verdict::Skipped(reason.to_string()),
            _ => return Err(format!("bad verdict {other:?}")),
        },
    };
    let placed = field(parts.next(), "placed")?;
    let (m, n) = placed
        .split_once('/')
        .ok_or_else(|| format!("bad placed {placed:?}"))?;
    frame.placed = (number(m, "placed")?, number(n, "placed")?);
    frame.planes = plane_list(field(parts.next(), "planes")?)?;
    frame.composed = layer_list(field(parts.next(), "composed")?)?;
    frame.apply_ns = number(field(parts.next(), "apply_ns")?, "apply_ns")?;
    frame.test_ns = number(field(parts.next(), "test_ns")?, "test_ns")?;
    // With the frame file's `liftoff-composition-layer on`, the driver ends
    // the line with `comp=<plane-id|->` (c/real/PROTOCOL-real.md). It is
    // checked and not kept: the planners here have no composition layer.
    let mut next = parts.next();
    if let Some(comp) = next.and_then(|p| p.strip_prefix("comp=")) {
        if comp != "-" {
            number::<u32>(comp, "comp plane id")?;
        }
        next = parts.next();
    }
    // With `liftoff-apply-repeat <N>`, the apply-repeat fields follow
    // (c/real/PROTOCOL-real.md "Apply-repeat opt-in"). They are checked
    // and not kept.
    if let Some(first) = next {
        apply_repeat_fields(first, &mut parts)
            .map_err(|e| format!("text after test_ns or comp: {e}"))?;
    }
    if parts.next().is_some() {
        return Err("text after the last field".into());
    }
    Ok(frame)
}

/// Checks the apply-repeat fields of a frame line: `apply_n=0`, or
/// `apply_n=<1..1000>` and the median, minimum, maximum, 10th and 90th
/// percentile in that order, with min <= p10 <= median <= p90 <= max.
fn apply_repeat_fields<'a>(
    first: &'a str,
    parts: &mut impl Iterator<Item = &'a str>,
) -> Result<(), String> {
    let count = field(Some(first), "apply_n")?;
    if count.len() > 1 && count.starts_with('0') {
        return Err(format!("bad apply_n {count:?}"));
    }
    let count: u32 = number(count, "apply_n")?;
    if count == 0 {
        return Ok(());
    }
    if count > 1000 {
        return Err(format!("apply_n {count} above 1000"));
    }
    let mut value = |key: &str| -> Result<u64, String> { number(field(parts.next(), key)?, key) };
    let med = value("apply_med_ns")?;
    let min = value("apply_min_ns")?;
    let max = value("apply_max_ns")?;
    let p10 = value("apply_p10_ns")?;
    let p90 = value("apply_p90_ns")?;
    if !(min <= p10 && p10 <= med && med <= p90 && p90 <= max) {
        return Err("apply times out of order (want min <= p10 <= med <= p90 <= max)".into());
    }
    Ok(())
}

/// Parses the C driver's output: one `frame` line per frame and a final
/// `done frames=<n>`. Empty lines and lines starting with `#` are skipped;
/// anything else is an error, as is a missing or wrong `done` line (a
/// truncated run must not look complete).
pub fn parse_liftoff(text: &str) -> Result<Vec<LiftoffFrame>, ProtocolError> {
    let mut frames: Vec<LiftoffFrame> = Vec::new();
    let mut done = false;
    for (i, line) in text.lines().enumerate() {
        let fail = |message: String| ProtocolError {
            line: i + 1,
            message,
        };
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if done {
            return Err(fail("text after the done line".into()));
        }
        if let Some(rest) = line.strip_prefix("frame ") {
            let frame = liftoff_frame(rest).map_err(fail)?;
            if frames.iter().any(|f| f.index == frame.index) {
                return Err(fail(format!("frame index {} twice", frame.index)));
            }
            frames.push(frame);
        } else if let Some(count) = line.strip_prefix("done frames=") {
            let count: usize = number(count, "frame count").map_err(fail)?;
            if count != frames.len() {
                return Err(fail(format!(
                    "done says {count} frames, {} were read",
                    frames.len()
                )));
            }
            done = true;
        } else {
            return Err(fail(format!("unknown line {line:?}")));
        }
    }
    if !done {
        return Err(ProtocolError {
            line: 0,
            message: "no done line: the driver's output is incomplete".into(),
        });
    }
    Ok(frames)
}

// ------------------------------------------------------------------ timing

/// Median and 99th percentile of per-iteration wall times.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timing {
    /// Median; the mean of the two middle samples for an even count.
    pub median_ns: u64,
    /// 99th percentile by nearest rank (the maximum below 100 samples).
    pub p99_ns: u64,
}

/// Statistics of `samples` (nanoseconds); zeros for no samples.
pub fn timing(samples: &[u64]) -> Timing {
    if samples.is_empty() {
        return Timing::default();
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    let median_ns = sorted[(n - 1) / 2] / 2
        + sorted[n / 2] / 2
        + (sorted[(n - 1) / 2] % 2 + sorted[n / 2] % 2) / 2;
    let rank = (n * 99).div_ceil(100).max(1);
    Timing {
        median_ns,
        p99_ns: sorted[rank - 1],
    }
}

// --------------------------------------------------------------------- run

/// What `advise` answered for one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdviseResult {
    /// `accept`: a configuration passed the device's check (all layers on
    /// planes, or some on planes and the rest in the composition target).
    /// `reject`: the `AdviceError`, or `no-direct-assignment` when the
    /// frame does not fit and no composition target could be used.
    pub verdict: Verdict,
    /// Layers on planes, and layers on the output.
    pub placed: (usize, usize),
    /// Per layer on the output: its plane, or `None` when composed.
    pub planes: Vec<(usize, Option<u32>)>,
    /// The composed layers.
    pub composed: Vec<usize>,
    /// The blocker of each composed layer, with the static reasons.
    pub blockers: Vec<(usize, String)>,
    /// The plane of the composition target.
    pub target: Option<u32>,
    /// `Advice::candidates`.
    pub candidates: u32,
    /// `Advice::backend_checks`.
    pub checks: u32,
    /// Composed candidates that could not be rebuilt as a frame for the
    /// device's check and were passed over (see [`run`]).
    pub unmatched: u32,
    /// What the device refused during the call.
    pub refusals: Vec<String>,
}

/// What the static planner and `Engine::validate` answered for one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineResult {
    /// `planner::plan`: no check, the capability data alone.
    pub plan: Verdict,
    /// `Engine::validate`: the planner with the device's check.
    pub verdict: Verdict,
    /// The validated assignment.
    pub planes: Vec<(usize, Option<u32>)>,
    /// What the device refused during the call.
    pub refusals: Vec<String>,
}

/// One frame on the Rust side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameResult {
    /// Position in the file, from 0.
    pub position: usize,
    /// The frame's name.
    pub name: String,
    /// Layers in the file's frame.
    pub layers: usize,
    /// Layers with alpha 0, left out.
    pub alpha0: Vec<usize>,
    /// Why the frame was not run, if it was not.
    pub skipped: Option<String>,
    /// `advise`, first iteration.
    pub advise: Option<AdviseResult>,
    /// Whether every iteration of `advise` gave the same result.
    pub advise_stable: bool,
    /// Wall time of the `advise` call with its checks.
    pub advise_time: Timing,
    /// The engine, first iteration.
    pub engine: Option<EngineResult>,
    /// Whether every iteration of the engine gave the same result.
    pub engine_stable: bool,
    /// Wall time of `planner::plan` plus `Engine::validate`.
    pub engine_time: Timing,
}

/// A run over a frame file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The device's driver name.
    pub driver: String,
    /// Output ids (CRTC ids) the device reports.
    pub outputs: Vec<u32>,
    /// Plane ids the device reports.
    pub planes: Vec<u32>,
    /// Iterations per frame and planner.
    pub iterations: u32,
    /// Things the reader of the result must know: buffers that could not
    /// be made, outputs without a composition target.
    pub notes: Vec<String>,
    /// One entry per frame of the file, in file order.
    pub frames: Vec<FrameResult>,
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|e| e.1)
    }
}

/// The composition target of [`run`].
pub const COMPOSE_TARGET: ComposeTarget = ComposeTarget {
    format: PixelFormat::XRGB8888,
    modifier: Modifier::LINEAR,
    blend: BlendMode::Opaque,
};

fn core_verdict(result: Result<(), BackendError>, fatal: &mut Option<BackendError>) -> CoreVerdict {
    match result {
        Ok(()) => CoreVerdict::Accept,
        Err(BackendError::Rejected) => CoreVerdict::TryNext,
        Err(error) => {
            *fatal = Some(error);
            CoreVerdict::GiveUp
        }
    }
}

fn same(a: &Assignment, b: &Assignment) -> bool {
    a.plane_index == b.plane_index
        && a.zpos == b.zpos
        && a.source == b.source
        && a.destination == b.destination
}

/// The device's check of a candidate of `advise` that composes layers.
///
/// The candidate's plan names the composition target as a layer that is not
/// in the frame, which no backend can check. The same configuration is
/// built as a frame of its own (the layers on planes, bottom first, with
/// the target buffer in the target's place), planned again, and the plan
/// that puts every layer on the candidate's plane with its zpos and
/// rectangles is the one given to the device. `None` if the planner does
/// not offer that plan.
fn check_composed<D: Device>(
    device: &mut D,
    frame: &Frame<'_>,
    candidate: &Plan,
    target_at: usize,
    target: BufferId,
    caps: &Capabilities,
    buffers: &Buffers,
) -> Option<Result<(), BackendError>> {
    let wanted = candidate.assignments();
    let mut layers = Vec::with_capacity(wanted.len());
    for (position, assignment) in wanted.iter().enumerate() {
        let z_order = position as i32;
        if position == target_at {
            layers.push(Layer {
                buffer: target,
                source: assignment.source,
                destination: assignment.destination,
                z_order,
                alpha: ALPHA_OPAQUE,
                blend: COMPOSE_TARGET.blend,
                transform: Transform::Normal,
            });
        } else {
            layers.push(Layer {
                z_order,
                ..*frame.layers.get(assignment.layer)?
            });
        }
    }
    let reduced = Frame {
        output: frame.output,
        layers: &layers,
    };
    let limits = SearchLimits {
        backend_checks: 4096,
        ..SearchLimits::default()
    };
    let mut checked = None;
    let _ = plan_with(&reduced, caps, buffers, limits, |plan| {
        let offered = plan.assignments();
        let matches = offered.len() == wanted.len()
            && offered
                .iter()
                .zip(wanted)
                .enumerate()
                .all(|(i, (o, w))| o.layer == i && same(o, w));
        if !matches {
            return CoreVerdict::TryNext;
        }
        let result = device.check(&reduced, plan);
        checked = Some(result);
        match result {
            Ok(()) => CoreVerdict::Accept,
            Err(_) => CoreVerdict::GiveUp,
        }
    });
    checked
}

fn skip_reason(error: &AdviceError) -> bool {
    matches!(
        error,
        AdviceError::UnknownOutput(_)
            | AdviceError::TooManyLayers { .. }
            | AdviceError::UnknownBuffer { .. }
            | AdviceError::InvalidSource { .. }
            | AdviceError::InvalidDestination { .. }
    )
}

fn plan_skip(error: &PlanError) -> bool {
    crate::core_side::is_skip(error)
        || matches!(
            error,
            PlanError::UnknownOutput(_) | PlanError::TooManyLayers { .. }
        )
}

fn blocker_word(blocker: Blocker, reasons: &dyn std::fmt::Debug) -> String {
    match blocker {
        Blocker::Static => format!("Static({})", word(reasons)),
        other => word(&other),
    }
}

/// `kept[k]` is the file's layer number of layer `k` of the frame given to
/// the planners.
fn advise_result(
    result: Result<Advice, AdviceError>,
    kept: &[usize],
    unmatched: u32,
    refusals: Vec<String>,
) -> AdviseResult {
    let mut out = AdviseResult {
        verdict: Verdict::Accept,
        placed: (0, 0),
        planes: Vec::new(),
        composed: Vec::new(),
        blockers: Vec::new(),
        target: None,
        candidates: 0,
        checks: 0,
        unmatched,
        refusals,
    };
    let advice = match result {
        Ok(advice) => advice,
        Err(error) if skip_reason(&error) => {
            out.verdict = Verdict::Skipped(word(&error));
            return out;
        }
        Err(error) => {
            out.verdict = Verdict::Reject(word(&error));
            return out;
        }
    };
    for (k, layer) in advice.layers().iter().enumerate() {
        let number = kept[k];
        match layer.placement {
            Placement::Plane(assignment) => out.planes.push((number, Some(assignment.plane.0))),
            Placement::Compose => {
                out.planes.push((number, None));
                out.composed.push(number);
                out.blockers
                    .push((number, blocker_word(layer.blocker, &layer.reasons)));
            }
            Placement::Hidden => {}
        }
    }
    out.placed = (advice.promoted(), out.planes.len());
    out.target = advice.compose().map(|a| a.plane.0);
    out.candidates = advice.candidates();
    out.checks = advice.backend_checks();
    if !advice.is_direct() && advice.compose().is_none() {
        out.verdict = Verdict::Reject("no-direct-assignment".into());
    }
    out
}

fn plan_planes(plan: &Plan, kept: &[usize]) -> Vec<(usize, Option<u32>)> {
    let mut planes: Vec<(usize, Option<u32>)> = plan
        .assignments()
        .iter()
        .map(|a| (kept[a.layer], Some(a.plane.0)))
        .collect();
    planes.sort_unstable();
    planes
}

fn plan_verdict(error: &PlanError) -> Verdict {
    if plan_skip(error) {
        Verdict::Skipped(word(error))
    } else {
        Verdict::Reject(word(error))
    }
}

fn nanos(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Runs every frame of `x` on `device`, `iterations` times per planner.
///
/// The capabilities are the device's ([`DisplayBackend::capabilities`]), not
/// the file's plane lines; the file gives buffers and frames. A frame's
/// `output=` is the device's output id (the CRTC id on DRM). The device
/// gets one framebuffer per `buffer` line and one composition target per
/// output; nothing is committed.
///
/// Times are wall time around one whole call, the device's checks included:
/// for `advise` also the second planning of composed candidates
/// ([`check_composed`]); for the engine `planner::plan` plus
/// `Engine::validate`.
pub fn run<D: Device>(device: D, x: &XCheck, iterations: u32) -> Result<Run, String> {
    let iterations = iterations.max(1);
    let driver = device.driver_name();
    // Each plane gets its own limits from the file, for `advise`, the static
    // planner and the engine alike (the engine reads them from the device).
    let mut engine = Engine::new(PerPlane::new(device, x));
    let caps = *engine.capabilities();
    let mut notes = Vec::new();

    let mut buffers = Buffers(Vec::new());
    let mut missing: Vec<u32> = Vec::new();
    for b in &x.buffers {
        if b.id >= TARGET_ID_BASE - caps.outputs.len() as u32 {
            return Err(format!(
                "buffer id {} is reserved for composition targets",
                b.id
            ));
        }
        let id = BufferId(b.id);
        let info = BufferInfo {
            size: Size::new(b.width, b.height),
            format: PixelFormat::fourcc(&b.fourcc),
            modifier: Modifier(b.modifier),
        };
        let made = engine
            .backend_mut()
            .add_buffer(id, info)
            .and_then(|()| engine.register_buffer(id, info).map_err(|e| word(&e)));
        match made {
            Ok(()) => buffers.0.push((id, info)),
            Err(e) => {
                notes.push(format!("buffer {} not made: {e}", b.id));
                missing.push(b.id);
            }
        }
    }
    // One composition target per output; `None` where it could not be made.
    let mut targets: Vec<Option<BufferId>> = Vec::new();
    for (i, output) in caps.outputs.iter().enumerate() {
        let id = BufferId(TARGET_ID_BASE - i as u32);
        let info = BufferInfo {
            size: output.size,
            format: COMPOSE_TARGET.format,
            modifier: COMPOSE_TARGET.modifier,
        };
        match engine.backend_mut().add_buffer(id, info) {
            Ok(()) => {
                buffers.0.push((id, info));
                targets.push(Some(id));
            }
            Err(e) => {
                notes.push(format!(
                    "output {}: no composition target ({e}); advise runs without composition",
                    output.id.0
                ));
                targets.push(None);
            }
        }
    }
    let _ = engine.backend_mut().take_refusals();

    let mut frames = Vec::new();
    for (position, f) in x.frames.iter().enumerate() {
        let alpha0: Vec<usize> = (0..f.layers.len())
            .filter(|&i| f.layers[i].alpha == 0)
            .collect();
        let kept: Vec<usize> = (0..f.layers.len())
            .filter(|i| !alpha0.contains(i))
            .collect();
        let all = CoreSide::layers(f);
        let layers: Vec<Layer> = kept.iter().map(|&i| all[i]).collect();
        let frame = Frame {
            output: OutputId(f.output),
            layers: &layers,
        };
        let mut result = FrameResult {
            position,
            name: f.name.clone(),
            layers: f.layers.len(),
            alpha0,
            skipped: None,
            advise: None,
            advise_stable: true,
            advise_time: Timing::default(),
            engine: None,
            engine_stable: true,
            engine_time: Timing::default(),
        };
        let output_index = caps.output_index(frame.output);
        result.skipped = if output_index.is_none() {
            Some("unknown-output".into())
        } else {
            f.layers
                .iter()
                .find(|l| missing.contains(&l.buffer))
                .map(|l| format!("buffer-{}-not-made", l.buffer))
        };
        let Some(output_index) = output_index.filter(|_| result.skipped.is_none()) else {
            frames.push(result);
            continue;
        };
        let target = targets[output_index];
        let options = AdviseOptions {
            compose: target.map(|_| COMPOSE_TARGET),
            ..AdviseOptions::default()
        };

        let mut samples = Vec::with_capacity(iterations as usize);
        for _ in 0..iterations {
            let device = engine.backend_mut();
            let mut unmatched = 0;
            let mut fatal = None;
            let start = Instant::now();
            let advice = advise(&frame, &caps, &buffers, &options, |plan, target_at| {
                let checked = match (target_at, target) {
                    (None, _) => Some(device.check(&frame, plan)),
                    (Some(at), Some(id)) => {
                        check_composed(device, &frame, plan, at, id, &caps, &buffers)
                    }
                    (Some(_), None) => None,
                };
                match checked {
                    Some(result) => core_verdict(result, &mut fatal),
                    None => {
                        unmatched += 1;
                        CoreVerdict::TryNext
                    }
                }
            });
            samples.push(nanos(start));
            let mut refusals = device.take_refusals();
            if let Some(error) = fatal {
                refusals.push(format!("fatal:{}", word(&error)));
            }
            let one = advise_result(advice, &kept, unmatched, refusals);
            match &result.advise {
                None => result.advise = Some(one),
                Some(first) => result.advise_stable &= *first == one,
            }
        }
        result.advise_time = timing(&samples);

        samples.clear();
        for _ in 0..iterations {
            let start = Instant::now();
            let planned = static_plan(&frame, &caps, &buffers);
            let validated = engine.validate(&frame);
            samples.push(nanos(start));
            let refusals = engine.backend_mut().take_refusals();
            let one = EngineResult {
                plan: match &planned {
                    Ok(_) => Verdict::Accept,
                    Err(e) => plan_verdict(e),
                },
                verdict: match &validated {
                    Ok(_) => Verdict::Accept,
                    Err(Error::Plan(e)) => plan_verdict(e),
                    Err(e) => Verdict::Reject(word(e)),
                },
                planes: validated
                    .as_ref()
                    .map(|p| plan_planes(p, &kept))
                    .unwrap_or_default(),
                refusals,
            };
            match &result.engine {
                None => result.engine = Some(one),
                Some(first) => result.engine_stable &= *first == one,
            }
        }
        result.engine_time = timing(&samples);
        frames.push(result);
    }

    Ok(Run {
        driver,
        outputs: caps.outputs.iter().map(|o| o.id.0).collect(),
        planes: caps.planes.iter().map(|p| p.id.0).collect(),
        iterations,
        notes,
        frames,
    })
}

// -------------------------------------------------------------------- join

/// How `advise` and libliftoff compare on one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Class {
    /// Both accepted, with the same number of layers on planes. Not the
    /// same assignment: the planes may differ.
    SameSplit,
    /// Both accepted; `advise` put more layers on planes.
    AdviseMorePlanes,
    /// Both accepted; libliftoff put more layers on planes.
    LiftoffMorePlanes,
    /// Both refused.
    BothReject,
    /// One accepted and the other refused.
    VerdictDisagree,
    /// One side did not run the frame, with the reason.
    NotCompared(String),
}

impl std::fmt::Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Class::SameSplit => f.write_str("same-split"),
            Class::AdviseMorePlanes => f.write_str("advise-more-planes"),
            Class::LiftoffMorePlanes => f.write_str("liftoff-more-planes"),
            Class::BothReject => f.write_str("both-reject"),
            Class::VerdictDisagree => f.write_str("verdict-disagree"),
            Class::NotCompared(reason) => write!(f, "not-compared({reason})"),
        }
    }
}

/// The agreement class of one frame. `advise` is `None` when the Rust side
/// skipped the frame; `liftoff` is `None` when the driver's output has no
/// line for it (or none was given).
pub fn classify(advise: Option<&AdviseResult>, liftoff: Option<&LiftoffFrame>) -> Class {
    let Some(liftoff) = liftoff else {
        return Class::NotCompared("no-liftoff".into());
    };
    if matches!(liftoff.verdict, Verdict::Skipped(_)) {
        return Class::NotCompared("liftoff-skipped".into());
    }
    let Some(advise) = advise.filter(|a| !matches!(a.verdict, Verdict::Skipped(_))) else {
        return Class::NotCompared("advise-skipped".into());
    };
    match (&advise.verdict, &liftoff.verdict) {
        (Verdict::Accept, Verdict::Accept) => match advise.placed.0.cmp(&liftoff.placed.0) {
            std::cmp::Ordering::Equal => Class::SameSplit,
            std::cmp::Ordering::Greater => Class::AdviseMorePlanes,
            std::cmp::Ordering::Less => Class::LiftoffMorePlanes,
        },
        (Verdict::Accept, _) | (_, Verdict::Accept) => Class::VerdictDisagree,
        _ => Class::BothReject,
    }
}

/// The index of the first frame in the driver's output: 0 or 1, whichever
/// makes every line's name the name of the file's frame at that index.
/// With no lines it is 0.
pub fn index_base(frames: &[xcheck::Frame], liftoff: &[LiftoffFrame]) -> Result<usize, String> {
    let fits = |base: usize| {
        liftoff.iter().all(|l| {
            l.index
                .checked_sub(base)
                .and_then(|p| frames.get(p))
                .is_some_and(|f| f.name == l.name)
        })
    };
    if fits(0) {
        Ok(0)
    } else if fits(1) {
        Ok(1)
    } else {
        Err(
            "the driver's output is not for this frame file: an index names a different frame"
                .into(),
        )
    }
}

/// What is known at run time about the run, for the header. It names no
/// host and no address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// Date of the run, `YYYY-MM-DD` (UTC).
    pub date: String,
    /// Kernel name, release and machine, without the node name.
    pub kernel: String,
    /// The device node as given, such as `/dev/dri/card1`.
    pub device: String,
    /// File name of the frame file (no directory).
    pub input: String,
    /// The frame file's origin line.
    pub origin: String,
    /// The backend options, see [`options_word`].
    pub options: String,
    /// Whether a C driver output was joined.
    pub liftoff: bool,
}

fn planes_word(planes: &[(usize, Option<u32>)]) -> String {
    if planes.is_empty() {
        return "-".into();
    }
    let parts: Vec<String> = planes
        .iter()
        .map(|(layer, plane)| match plane {
            Some(id) => format!("{layer}:{id}"),
            None => format!("{layer}:-"),
        })
        .collect();
    parts.join(",")
}

fn list_word<T: std::fmt::Display>(items: &[T]) -> String {
    if items.is_empty() {
        return "-".into();
    }
    let parts: Vec<String> = items.iter().map(ToString::to_string).collect();
    parts.join(",")
}

/// The result file: `#` header lines, one `frame` line per frame of the
/// file with all three planners, `#` summary lines and a final
/// `done frames=<n>`. The frame index is the driver's when its output is
/// joined (see [`index_base`]), otherwise the position from 0.
pub fn render(
    header: &Header,
    x: &XCheck,
    run: &Run,
    liftoff: Option<&[LiftoffFrame]>,
) -> Result<String, String> {
    let base = match liftoff {
        Some(lines) => index_base(&x.frames, lines)?,
        None => 0,
    };
    let mut out = String::new();
    let build = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let _ = writeln!(out, "# liftoff-crosscheck real 1");
    let _ = writeln!(out, "# date: {}", header.date);
    let _ = writeln!(out, "# kernel: {}", header.kernel);
    let _ = writeln!(out, "# driver: {}", run.driver);
    let _ = writeln!(out, "# device: {}", header.device);
    let _ = writeln!(
        out,
        "# libliftoff: {}",
        if header.liftoff {
            format!("{LIFTOFF_PIN}, joined from the C driver's output")
        } else {
            format!("not run (pin {LIFTOFF_PIN})")
        }
    );
    let _ = writeln!(out, "# input: {}", header.input);
    let _ = writeln!(out, "# origin: {}", header.origin);
    let _ = writeln!(out, "# options: {}", header.options);
    let _ = writeln!(
        out,
        "# compose-target: XR24 linear opaque, the size of the output"
    );
    let _ = writeln!(out, "# device-outputs: {}", list_word(&run.outputs));
    let _ = writeln!(out, "# device-planes: {}", list_word(&run.planes));
    let _ = writeln!(out, "# iterations: {}", run.iterations);
    let _ = writeln!(
        out,
        "# timing: observed {}; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over {} iterations, {build} build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures",
        header.date, run.iterations
    );
    let _ = writeln!(
        out,
        "# claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed"
    );
    for note in &run.notes {
        let _ = writeln!(out, "# note: {note}");
    }

    let mut classes: Vec<(String, usize)> = Vec::new();
    for f in &run.frames {
        let index = f.position + base;
        let line = liftoff.and_then(|lines| lines.iter().find(|l| l.index == index));
        let class = classify(f.advise.as_ref(), line);
        let _ = write!(
            out,
            "frame {index} {} layers={} alpha0={}",
            f.name,
            f.layers,
            list_word(&f.alpha0)
        );
        if let Some(reason) = &f.skipped {
            let _ = write!(out, " skipped={reason}");
        }
        if let Some(a) = &f.advise {
            let blockers: Vec<String> = a
                .blockers
                .iter()
                .map(|(layer, blocker)| format!("{layer}:{blocker}"))
                .collect();
            let _ = write!(
                out,
                " advise={} advise_placed={}/{} advise_planes={} advise_composed={} advise_blockers={} advise_target={} advise_candidates={} advise_checks={} advise_unmatched={} advise_refusals={} advise_stable={} advise_median_ns={} advise_p99_ns={}",
                a.verdict,
                a.placed.0,
                a.placed.1,
                planes_word(&a.planes),
                list_word(&a.composed),
                list_word(&blockers),
                a.target.map_or_else(|| "-".to_string(), |p| p.to_string()),
                a.candidates,
                a.checks,
                a.unmatched,
                list_word(&a.refusals),
                u8::from(f.advise_stable),
                f.advise_time.median_ns,
                f.advise_time.p99_ns,
            );
        }
        if let Some(e) = &f.engine {
            let _ = write!(
                out,
                " plan={} engine={} engine_planes={} engine_refusals={} engine_stable={} engine_median_ns={} engine_p99_ns={}",
                e.plan,
                e.verdict,
                planes_word(&e.planes),
                list_word(&e.refusals),
                u8::from(f.engine_stable),
                f.engine_time.median_ns,
                f.engine_time.p99_ns,
            );
        }
        match line {
            None => {
                let _ = write!(out, " liftoff=not-run");
            }
            Some(l) if matches!(l.verdict, Verdict::Skipped(_)) => {
                let _ = write!(out, " liftoff={}", l.verdict);
            }
            Some(l) => {
                let _ = write!(
                    out,
                    " liftoff={} liftoff_placed={}/{} liftoff_planes={} liftoff_composed={} liftoff_apply_ns={} liftoff_test_ns={}",
                    l.verdict,
                    l.placed.0,
                    l.placed.1,
                    planes_word(&l.planes),
                    list_word(&l.composed),
                    l.apply_ns,
                    l.test_ns,
                );
            }
        }
        let _ = writeln!(out, " class={class}");
        let label = class.to_string();
        match classes.iter_mut().find(|(c, _)| *c == label) {
            Some(entry) => entry.1 += 1,
            None => classes.push((label, 1)),
        }
    }
    classes.sort();
    let summary: Vec<String> = classes.iter().map(|(c, n)| format!("{c}={n}")).collect();
    let _ = writeln!(out, "# classes: {}", list_word(&summary).replace(',', " "));
    let _ = writeln!(out, "done frames={}", run.frames.len());
    Ok(out)
}

// ---------------------------------------------------------------- run time

/// Today's date in UTC as `YYYY-MM-DD`, from the system clock.
pub fn utc_date() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    civil_date((seconds / 86_400) as i64)
}

/// The date `days` after 1970-01-01 (proleptic Gregorian calendar).
pub fn civil_date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Kernel name, release and machine as `uname -srm` prints them, read from
/// `/proc/sys/kernel` so that the node name is never touched.
pub fn kernel_uname() -> String {
    let read = |name: &str| {
        std::fs::read_to_string(format!("/proc/sys/kernel/{name}"))
            .map(|s| s.trim().to_string())
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unknown".into())
    };
    format!(
        "{} {} {}",
        read("ostype"),
        read("osrelease"),
        std::env::consts::ARCH
    )
}
