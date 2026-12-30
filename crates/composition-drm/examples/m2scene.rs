//! M2 scene: the Linux side of the WP3 Linux vs Zephyr comparison
//! (`SoW.md` §5.1 / WP3), writing `docs/trace-format.md` event lines.
//!
//! ```text
//! cargo run -p composition-drm --example m2scene -- [options]
//!
//!   --device PATH   DRM device (default /dev/dri/card0)
//!   --frames N      number of frames to commit (default 300)
//!   --output N      index of the output in the backend's capabilities (default 0)
//!   --profile P     driver profile: generic (default) or imx95 (`DriverProfile::Imx95Dpu`)
//!   --plane-alpha A plane alpha of `top`, decimal or 0x-hex (default 0x8000, the scene's);
//!                   any other value is a variant, not the scene, and the RUN line says
//!                   `alpha=A`. Meant for drivers without plane alpha (vkms), which refuse
//!                   the scene with `plan.no_plane ... reasons=0x10`
//!   --top-format F  format of `top`: AR24 (default, the scene's), NV12 or YUYV; the last
//!                   two are a variant, not the scene, and the RUN line says
//!                   `top_format=F`. Meant for outputs with one RGB plane and a YUV-only
//!                   overlay, which refuse the scene with FORMAT (0x2) in `reasons`
//!   --dry-run       open no device: print the RUN line, the scene and the plan
//!                   the planner makes for it on a modelled topology, then exit
//! ```
//!
//! # The scene
//!
//! Stage B of `docs/m2-linux-zephyr-comparison.md` §2, as pinned by
//! `crates/composition-core/tests/m2_scene.rs`, at fixed geometry (the move
//! test is not part of this example):
//!
//! - `base`: buffer 1 (and 3, the second slot), `W` x `H`, full output,
//!   z_order 0, linear `ARGB8888` (the agreed variant for both sides), opaque
//!   pixels, blend `Premultiplied`.
//! - `top`: buffer 2 (and 4), `W/3` x `H/3`, `ARGB8888`, blend
//!   `Premultiplied`, plane alpha `0x8000`, z_order 1, destination at
//!   (`W * 500 / 1280`, `H * 300 / 800`), which is (500, 300) on the
//!   1280 x 800 panel the docs assume.
//!
//! `W` x `H` is the mode of the output the backend reports; the docs' 1280 x
//! 800 is inferred, not measured, so the example does not force it. The
//! pixels are static: every frame commits the same picture from one of two
//! buffer slots, alternately, so a slot is free again once the next frame
//! latched.
//!
//! With `--top-format NV12` or `YUYV` the width and height of `top` are
//! rounded down to even numbers (at least 2), and its pixels are the scene's
//! colour in limited-range BT.601. The rest is as above.
//!
//! # What it does
//!
//! Opens the device, becomes DRM master (or exits with status 2; it never
//! stops other processes), creates the four dumb buffers and then, per
//! frame: `validate`, a non-blocking `commit` (the backend uses `NONBLOCK |
//! PAGE_FLIP_EVENT`), and a wait for that submission's page-flip event
//! before the next frame. At the end it commits an empty frame so that the
//! last buffers come back, and frees them.
//!
//! # Output
//!
//! ```text
//! # date: YYYY-MM-DD
//! # not a hardware result: host dry run                  (--dry-run only)
//! RUN date=YYYY-MM-DD side=linux stage=B tool=m2scene-<version> time=<ISO 8601 UTC> frames=N mode=device|dry-run [alpha=A] [top_format=F]
//! DEVICE / KERNEL / DRIVER / MODE lines
//! SCENE layer=base buffer=1,3 format=AR24 src=0,0,WxH dst=0,0,WxH zorder=0 blend=premultiplied alpha=0xffff
//! SCENE layer=top ...
//! CETRACE v=1 ev=hdr ...
//! CETRACE v=1 ev=validate ... / ev=commit ... / ev=latched ... / ev=released ...
//! RESULT frames=N committed=C latched=L dropped=D timeouts=T
//! VERDICT m2scene: DONE|FAIL <reason>
//! ```
//!
//! The `RUN` line's date is the system clock (UTC) when the run started; it
//! is the form `scripts/m2-compare-report.py` reads. `RESULT` counts every
//! commit, including the final empty frame. `CETRACE` lines follow
//! `docs/trace-format.md` §3: `t` and `at` are `CLOCK_MONOTONIC`
//! nanoseconds (the engine is given the same clock through `advance_time`,
//! hence `at_unit=same`); `latched` lines carry `tev`, the page-flip
//! event's vblank time, and the extra field `vseq`, the CRTC's vblank
//! counter; `validate` and `commit` carry `dur`, measured around the call.
//! The planner's per-candidate `check` entries are not written. Should the
//! monotonic time of the process not be readable (see `monotonic_base`),
//! `hdr` says `clock=rel_ns`, `t` counts from the start of the run, and the
//! latch time is written as `vbl_ns` instead of `tev`, because the two
//! clocks then have no common origin.
//!
//! Nothing here interprets the times: a log of this example is input for the
//! M2 comparison, not a result. Exit status 0 after `VERDICT ... DONE`, 1 for
//! a run that failed, 2 for a usage error or a device that cannot be used.

use std::collections::HashMap;
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayEvent, DropReason, Engine, Error, FormatModifier, Frame, Layer, LayerTraits, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind,
    PresentError, Rect, ResourceGroup, ScaleLimits, Size, SubmissionId, Trace, TraceEvent,
    Transform, Zpos,
};
use composition_drm::{DriverProfile, DrmBackend, DrmOptions, LatchInfo};
use drm::Device as _;

const USAGE: &str =
    "usage: m2scene [--device PATH] [--frames N] [--output N] [--profile generic|imx95] [--plane-alpha A] [--top-format AR24|NV12|YUYV] [--dry-run]";

/// Plane alpha of `top`: one half (`m2_scene.rs`).
const HALF_ALPHA: u16 = 0x8000;
/// Scene format on both sides (`docs/m2-linux-zephyr-comparison.md` §2).
const FORMAT: PixelFormat = PixelFormat::ARGB8888;
/// Buffer ids: slot 0 is (1, 2), slot 1 is (3, 4).
const SLOTS: [(BufferId, BufferId); 2] = [(BufferId(1), BufferId(2)), (BufferId(3), BufferId(4))];
/// How long to wait for one submission's page-flip event.
const LATCH_WAIT: Duration = Duration::from_secs(1);
/// Size the docs assume for the panel, used by the dry run only.
const DOC_SIZE: Size = Size::new(1280, 800);

struct Options {
    device: String,
    frames: u32,
    output: usize,
    profile: DriverProfile,
    plane_alpha: u16,
    top_format: PixelFormat,
    dry_run: bool,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        device: "/dev/dri/card0".into(),
        frames: 300,
        output: 0,
        profile: DriverProfile::Generic,
        plane_alpha: HALF_ALPHA,
        top_format: FORMAT,
        dry_run: false,
    };
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--device" => options.device = value("--device")?,
            "--frames" => options.frames = number(&value("--frames")?)?,
            "--output" => options.output = number(&value("--output")?)?,
            "--profile" => {
                options.profile = match value("--profile")?.as_str() {
                    "generic" => DriverProfile::Generic,
                    "imx95" => DriverProfile::Imx95Dpu,
                    other => return Err(format!("unknown profile {other}")),
                }
            }
            "--plane-alpha" => {
                let text = value("--plane-alpha")?;
                options.plane_alpha = match text.strip_prefix("0x") {
                    Some(hex) => {
                        u16::from_str_radix(hex, 16).map_err(|_| format!("bad number {text}"))?
                    }
                    None => number(&text)?,
                }
            }
            "--top-format" => {
                options.top_format = match value("--top-format")?.as_str() {
                    "AR24" => FORMAT,
                    "NV12" => PixelFormat::NV12,
                    "YUYV" => PixelFormat::YUYV,
                    other => return Err(format!("unknown top format {other}")),
                }
            }
            "--dry-run" => options.dry_run = true,
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(options)
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("bad number {text}"))
}

/// Current UTC date and time as (`YYYY-MM-DD`, ISO 8601), without a date
/// crate. Days to civil date after Howard Hinnant's `civil_from_days`.
fn utc_now() -> (String, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let rem = secs % 86_400;
    let date = format!("{year:04}-{month:02}-{day:02}");
    let time = format!(
        "{date}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem / 60 % 60,
        rem % 60
    );
    (date, time)
}

fn fourcc(format: PixelFormat) -> String {
    format
        .0
        .to_le_bytes()
        .iter()
        .map(|b| {
            if b.is_ascii_graphic() {
                *b as char
            } else {
                '?'
            }
        })
        .collect()
}

fn rect_text(r: Rect) -> String {
    format!("{},{},{}x{}", r.x, r.y, r.width, r.height)
}

/// The scene's two layers for an output of `size`, from buffer slot `slot`,
/// with `top` of `top_format`.
fn scene(size: Size, slot: usize, alpha: u16, top_format: PixelFormat) -> [Layer; 2] {
    let (base, top) = SLOTS[slot];
    let full = Rect::new(0, 0, size.width, size.height);
    let top_size = top_size(size, top_format);
    let x = (u64::from(size.width) * 500 / 1280) as i32;
    let y = (u64::from(size.height) * 300 / 800) as i32;
    [
        Layer {
            blend: BlendMode::Premultiplied,
            ..Layer::new(base, full, full, 0)
        },
        Layer {
            blend: BlendMode::Premultiplied,
            alpha,
            ..Layer::new(
                top,
                Rect::new(0, 0, top_size.width, top_size.height),
                Rect::new(x, y, top_size.width, top_size.height),
                1,
            )
        },
    ]
}

/// A third of the output each way; for a YUV `format` rounded down to even
/// numbers, because its chroma samples are shared by two pixels.
fn top_size(size: Size, format: PixelFormat) -> Size {
    let third = Size::new((size.width / 3).max(1), (size.height / 3).max(1));
    if format == FORMAT {
        third
    } else {
        Size::new((third.width & !1).max(2), (third.height & !1).max(2))
    }
}

fn buffer_info(size: Size, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    }
}

/// The two `SCENE` lines.
fn scene_lines(size: Size, alpha: u16, top_format: PixelFormat) -> [String; 2] {
    let names = ["base", "top"];
    let formats = [FORMAT, top_format];
    let slot0 = scene(size, 0, alpha, top_format);
    let slot1 = scene(size, 1, alpha, top_format);
    [0, 1].map(|i| {
        let layer = &slot0[i];
        format!(
            "SCENE layer={} buffer={},{} format={} src={} dst={} zorder={} blend=premultiplied alpha=0x{:04x}",
            names[i],
            layer.buffer.0,
            slot1[i].buffer.0,
            fourcc(formats[i]),
            rect_text(layer.source),
            rect_text(layer.destination),
            layer.z_order,
            layer.alpha
        )
    })
}

fn print_scene(size: Size, options: &Options) {
    for line in scene_lines(size, options.plane_alpha, options.top_format) {
        println!("{line}");
    }
}

/// The base layer: opaque dark grey. `top`: opaque light blue; the plane
/// alpha makes it half transparent. Byte order of `ARGB8888` in memory is
/// B, G, R, A.
const BASE_PIXEL: [u8; 4] = [0x20, 0x20, 0x20, 0xff];
const TOP_PIXEL: [u8; 4] = [0xff, 0xc0, 0x00, 0xff];
/// `TOP_PIXEL` as (Y, Cb, Cr) in limited-range BT.601, for R, G, B =
/// 0, 192, 255:
///
/// - Y  =  16 + ( 65.481 * R + 128.553 * G +  24.966 * B) / 255 = 137.76
/// - Cb = 128 + (-37.797 * R -  74.203 * G + 112.000 * B) / 255 = 184.13
/// - Cr = 128 + (112.000 * R -  93.786 * G -  18.214 * B) / 255 =  39.17
const TOP_YCBCR: [u8; 3] = [138, 184, 39];

fn fill(pixels: &mut [u8], pitch: usize, size: Size, pixel: [u8; 4]) {
    for row in pixels.chunks_mut(pitch).take(size.height as usize) {
        for px in row.chunks_exact_mut(4).take(size.width as usize) {
            px.copy_from_slice(&pixel);
        }
    }
}

/// Fills an NV12 buffer: the Y rows, then from `pitch * height` the rows of
/// (Cb, Cr) pairs, the layout of `DrmBackend::create_dumb_buffer`.
fn fill_nv12(pixels: &mut [u8], pitch: usize, size: Size, [y, cb, cr]: [u8; 3]) {
    let (width, height) = (size.width as usize, size.height as usize);
    let (luma, chroma) = pixels.split_at_mut(pitch * height);
    for row in luma.chunks_mut(pitch) {
        row[..width].fill(y);
    }
    for row in chroma.chunks_mut(pitch).take(height / 2) {
        for pair in row[..width].chunks_exact_mut(2) {
            pair.copy_from_slice(&[cb, cr]);
        }
    }
}

/// Fills a YUYV buffer: bytes Y, Cb, Y, Cr for each two pixels.
fn fill_yuyv(pixels: &mut [u8], pitch: usize, size: Size, [y, cb, cr]: [u8; 3]) {
    for row in pixels.chunks_mut(pitch).take(size.height as usize) {
        for pair in row[..size.width as usize * 2].chunks_exact_mut(4) {
            pair.copy_from_slice(&[y, cb, y, cr]);
        }
    }
}

/// Fills the `top` buffer with its colour in `format`.
fn fill_top(pixels: &mut [u8], pitch: usize, size: Size, format: PixelFormat) {
    match format {
        PixelFormat::NV12 => fill_nv12(pixels, pitch, size, TOP_YCBCR),
        PixelFormat::YUYV => fill_yuyv(pixels, pitch, size, TOP_YCBCR),
        _ => fill(pixels, pitch, size, TOP_PIXEL),
    }
}

// --- Clock -----------------------------------------------------------------

/// `CLOCK_MONOTONIC` in nanoseconds at `now`, read from the `Debug` form of
/// `Instant` (`Instant { tv_sec: S, tv_nsec: N }` on Linux; `Instant` is
/// `CLOCK_MONOTONIC` there). The crate's dependencies have no
/// `clock_gettime` without a feature change, so this is the only way to
/// put the commit times and the page-flip times on one clock. `None` when
/// the form is not recognised.
fn monotonic_base(now: Instant) -> Option<u64> {
    let text = format!("{now:?}");
    let field = |name: &str| -> Option<u64> {
        let rest = &text[text.find(name)? + name.len()..];
        let digits: String = rest
            .trim_start_matches([':', ' '])
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        digits.parse().ok()
    };
    let secs = field("tv_sec")?;
    let nanos = field("tv_nsec")?;
    (nanos < 1_000_000_000).then(|| secs * 1_000_000_000 + nanos)
}

#[derive(Clone, Copy)]
struct Clock {
    start: Instant,
    /// Monotonic nanoseconds at `start`, if known.
    base: Option<u64>,
}

impl Clock {
    fn new() -> Self {
        let start = Instant::now();
        Clock {
            start,
            base: monotonic_base(start),
        }
    }

    fn now(&self) -> u64 {
        self.base.unwrap_or(0) + self.start.elapsed().as_nanos() as u64
    }

    fn name(&self) -> &'static str {
        if self.base.is_some() {
            "monotonic_ns"
        } else {
            "rel_ns"
        }
    }
}

// --- Trace sink --------------------------------------------------------------

/// One recorded entry, formatted except for what needs the backend's latch
/// record (`tev`, `vseq` of a `latched` line).
struct Entry {
    seq: u64,
    text: String,
    latched: Option<(OutputId, SubmissionId)>,
}

/// Formats the engine's trace into `docs/trace-format.md` lines. The engine
/// owns the backend while it records, so entries are held until `flush`,
/// which also gets the page-flip records the backend kept.
struct Sink {
    clock: Clock,
    seq: u64,
    /// Clock value when the operation now running (validate, commit)
    /// started, for `dur`.
    op_start: Option<u64>,
    entries: Vec<Entry>,
    committed: u64,
    latched: u64,
    dropped: u64,
    timeouts: u64,
    lost: bool,
    last_latched: Option<SubmissionId>,
}

impl Sink {
    fn new(clock: Clock) -> Self {
        Sink {
            clock,
            seq: 1,
            op_start: None,
            entries: Vec::new(),
            committed: 0,
            latched: 0,
            dropped: 0,
            timeouts: 0,
            lost: false,
            last_latched: None,
        }
    }

    fn header(&self, board: &str) -> String {
        format!(
            "CETRACE v=1 ev=hdr seq=0 src=linux clock={} freq_hz=1000000000 t0={} at_unit=same build=\"composition-drm {} m2scene\" board=\"{}\"",
            self.clock.name(),
            self.clock.base.unwrap_or(0),
            env!("CARGO_PKG_VERSION"),
            board.replace('"', "'")
        )
    }

    /// Prints the held entries, with latch times from `latches`.
    fn flush(&mut self, latches: &HashMap<(OutputId, SubmissionId), LatchInfo>) {
        let base = self.clock.base;
        for entry in self.entries.drain(..) {
            let mut line = format!(
                "CETRACE v=1 ev={}",
                entry
                    .text
                    .replacen("\u{0}", &format!(" seq={}", entry.seq), 1,)
            );
            if let Some(info) = entry.latched.and_then(|key| latches.get(&key)) {
                let vbl = info.timestamp.as_nanos() as u64;
                match base {
                    Some(_) => line.push_str(&format!(" tev={vbl}")),
                    None => line.push_str(&format!(" vbl_ns={vbl}")),
                }
                line.push_str(&format!(" vseq={}", info.sequence));
            }
            println!("{line}");
        }
    }
}

fn assign_text(assignments: &[composition_core::Assignment]) -> String {
    assignments
        .iter()
        .map(|a| {
            format!(
                "{}:{}:{}:{}:{},{},{},{}:{},{},{},{}",
                a.layer,
                a.plane.0,
                a.plane_index,
                a.zpos,
                a.source.x,
                a.source.y,
                a.source.width,
                a.source.height,
                a.destination.x,
                a.destination.y,
                a.destination.width,
                a.destination.height
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// `result=` code and extras of `docs/trace-format.md` §3.7.
fn backend_code(error: BackendError) -> String {
    match error {
        BackendError::Rejected => "rejected".into(),
        BackendError::Busy => "busy".into(),
        BackendError::UnknownBuffer(b) => format!("unknown_buffer buf={}", b.0),
        BackendError::DeviceLost => "device_lost".into(),
        BackendError::Platform(errno) => format!("platform errno={errno}"),
    }
}

fn error_code(error: Error) -> String {
    match error {
        Error::StalePlan => "stale_plan".into(),
        Error::PlanMismatch => "plan_mismatch".into(),
        Error::Backend(e) => format!("backend.{}", backend_code(e)),
        // This example never composes; the code follows docs/trace-format.md.
        Error::Blend(e) => match e {
            BlendError::NoBlender => "blend.no_blender".into(),
            BlendError::UnknownBuffer(b) => format!("blend.unknown_buffer buf={}", b.0),
            BlendError::Unsupported => "blend.unsupported".into(),
            BlendError::Platform(errno) => format!("blend.platform errno={errno}"),
        },
        Error::Plan(e) => format!(
            "plan.{}",
            match e {
                PlanError::UnknownOutput(o) => format!("unknown_output out={}", o.0),
                PlanError::TooManyLayers { count } => format!("too_many_layers count={count}"),
                PlanError::UnknownBuffer { layer, buffer } => {
                    format!("unknown_buffer layer={layer} buf={}", buffer.0)
                }
                PlanError::InvalidSource { layer } => format!("invalid_source layer={layer}"),
                PlanError::InvalidDestination { layer } => {
                    format!("invalid_destination layer={layer}")
                }
                PlanError::CannotClip { layer } => format!("cannot_clip layer={layer}"),
                PlanError::NoPlane { layer, reasons } => {
                    format!("no_plane layer={layer} reasons=0x{:x}", reasons.bits())
                }
                PlanError::BackendRejected { candidates } => {
                    format!("backend_rejected candidates={candidates}")
                }
                PlanError::LimitExceeded => "limit_exceeded".into(),
                PlanError::Aborted => "aborted".into(),
            }
        ),
        Error::Present(e) => format!(
            "present.{}",
            match e {
                PresentError::UnknownBuffer(b) => format!("unknown_buffer buf={}", b.0),
                PresentError::DuplicateBuffer(b) => format!("duplicate_buffer buf={}", b.0),
                PresentError::BufferInUse(b) => format!("buffer_in_use buf={}", b.0),
                PresentError::BufferNotReady(b) => format!("buffer_not_ready buf={}", b.0),
                PresentError::BufferNotWritable(b) => format!("buffer_not_writable buf={}", b.0),
                PresentError::Busy(o) => format!("busy out={}", o.0),
                PresentError::UnexpectedLatch { output, submission } => {
                    format!("unexpected_latch out={} sub={}", output.0, submission.0)
                }
                PresentError::BufferTableFull => "buffer_table_full".into(),
                PresentError::TooManyOutputs => "too_many_outputs".into(),
                PresentError::TooManyBuffers => "too_many_buffers".into(),
                PresentError::EventQueueFull => "event_queue_full".into(),
                PresentError::AlreadyBlended(b) => format!("already_blended buf={}", b.0),
            }
        ),
    }
}

impl Trace for Sink {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        let t = self.clock.now();
        let dur = |start: Option<u64>| start.map_or(String::new(), |s| format!(" dur={}", t - s));
        // `\0` marks where `seq=` goes, so that `flush` writes it.
        let common = format!("\u{0} t={t} at={at}");
        let mut latched = None;
        let text = match event {
            // Not written: one entry per candidate, see the module doc.
            TraceEvent::Check { .. } => return,
            TraceEvent::Validate {
                output,
                layers,
                result,
            } => match result {
                Ok(a) => format!(
                    "validate{common} out={} layers={layers} n={} assign={} result=ok{}",
                    output.0,
                    a.len(),
                    assign_text(a),
                    dur(self.op_start)
                ),
                Err(e) => format!(
                    "validate{common} out={} layers={layers} result={}{}",
                    output.0,
                    error_code(e),
                    dur(self.op_start)
                ),
            },
            TraceEvent::Commit { output, result } => match result {
                Ok(sub) => {
                    self.committed += 1;
                    format!(
                        "commit{common} out={} result=ok sub={}{}",
                        output.0,
                        sub.0,
                        dur(self.op_start)
                    )
                }
                Err(e) => format!(
                    "commit{common} out={} result={}{}",
                    output.0,
                    error_code(e),
                    dur(self.op_start)
                ),
            },
            TraceEvent::Latched { output, submission } => {
                self.latched += 1;
                self.last_latched = Some(submission);
                latched = Some((output, submission));
                format!("latched{common} out={} sub={}", output.0, submission.0)
            }
            TraceEvent::Released { buffer, submission } => format!(
                "released{common} buf={} sub={}",
                buffer.0,
                submission.map_or("-".into(), |s| s.0.to_string())
            ),
            TraceEvent::Dropped {
                output,
                submission,
                reason,
            } => {
                self.dropped += 1;
                let reason = match reason {
                    DropReason::Replaced => "replaced",
                    DropReason::DeviceLost => "device_lost",
                };
                format!(
                    "dropped{common} out={} sub={} reason={reason}",
                    output.0, submission.0
                )
            }
            TraceEvent::LatchTimeout { output, submission } => {
                self.timeouts += 1;
                format!(
                    "latch_timeout{common} out={} sub={}",
                    output.0, submission.0
                )
            }
            // This example neither composes nor fills a spare; not written.
            TraceEvent::Compose { .. } | TraceEvent::Fill { .. } => return,
            TraceEvent::DeviceLost => {
                self.lost = true;
                format!("device_lost{common}")
            }
            TraceEvent::CapabilitiesChanged => format!("caps_changed{common}"),
        };
        self.entries.push(Entry {
            seq: self.seq,
            text,
            latched,
        });
        self.seq += 1;
    }
}

// --- Dry run -----------------------------------------------------------------

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

/// The i.MX95 DPU topology as `crates/composition-core/tests/m2_scene.rs`
/// models it (`linux_dpu`, read from source and docs, not from a device):
/// primary + 5 overlays, zpos 0..5, plane alpha, three blend modes, linear,
/// upscale only, the four resource groups of the DPU profile. Only the
/// formats this scene needs are listed.
fn modelled_dpu(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..6u32 {
        let mut p = PlaneCaps {
            id: PlaneId(i + 1),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            scaling: Some(ScaleLimits {
                max_upscale: 2048 << 16,
                max_downscale: 1 << 16,
            }),
            max_source: Some(Size::new(8192, 8192)),
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask()
                | BlendMode::Premultiplied.mask()
                | BlendMode::Coverage.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 5 },
            ..PlaneCaps::default()
        };
        for f in [PixelFormat::ARGB8888, PixelFormat::XRGB8888] {
            p.formats.push(FormatModifier::linear(f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    let all = 0b11_1111;
    for (consumers, capacity) in [
        (LayerTraits::ANY, 6),
        (LayerTraits::SCALED.union(LayerTraits::YUV), 4),
        (LayerTraits::SCALED_H, 1),
        (LayerTraits::SCALED_V, 1),
    ] {
        caps.resource_groups
            .push(ResourceGroup {
                consumers,
                planes: all,
                capacity,
            })
            .unwrap();
    }
    caps
}

/// One RGB primary plane and one overlay that takes only YUV, both with plane
/// alpha: the two planes of the HDMI CRTC in
/// `docs/observed/sl1680-luna-metrics-2026-12-29.md` (planes 40 and 32), as
/// the generic profile reports them. A model, not a device.
fn modelled_yuv_overlay(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let rgb: &[PixelFormat] = &[
        PixelFormat::XRGB8888,
        PixelFormat::ARGB8888,
        PixelFormat::XBGR8888,
        PixelFormat::ABGR8888,
    ];
    let yuv: &[PixelFormat] = &[
        PixelFormat::NV12,
        PixelFormat::NV21,
        PixelFormat::UYVY,
        PixelFormat::fourcc(b"VYUY"),
        PixelFormat::YUYV,
        PixelFormat::fourcc(b"YVYU"),
    ];
    for (id, kind, formats) in [(1, PlaneKind::Primary, rgb), (2, PlaneKind::Overlay, yuv)] {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 2 },
            ..PlaneCaps::default()
        };
        for f in formats {
            p.formats.push(FormatModifier::linear(*f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

/// Plans the scene, with `top` of `top_format`, on `caps`.
fn plan_scene(
    caps: &Capabilities,
    size: Size,
    alpha: u16,
    top_format: PixelFormat,
) -> Result<Plan, PlanError> {
    let layers = scene(size, 0, alpha, top_format);
    let buffers = Buffers(vec![
        (layers[0].buffer, buffer_info(size, FORMAT)),
        (
            layers[1].buffer,
            buffer_info(top_size(size, top_format), top_format),
        ),
    ]);
    let frame = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    plan(&frame, caps, &buffers)
}

fn dry_run(options: &Options, clock: Clock) -> ExitCode {
    println!(
        "NOTE dry run: no device opened, nothing committed; size {}x{} is the docs' inferred panel mode",
        DOC_SIZE.width, DOC_SIZE.height
    );
    println!("DEVICE {} (not opened)", options.device);
    print_scene(DOC_SIZE, options);
    let (model, caps) = if options.top_format == FORMAT {
        ("imx95-dpu-m2_scene", modelled_dpu(DOC_SIZE))
    } else {
        ("rgb-primary-yuv-overlay", modelled_yuv_overlay(DOC_SIZE))
    };
    match plan_scene(&caps, DOC_SIZE, options.plane_alpha, options.top_format) {
        Ok(p) => {
            println!(
                "PLAN model={model} n={} assign={}",
                p.assignments().len(),
                assign_text(p.assignments())
            );
            println!(
                "PLANNED frames={} commit=nonblocking wait=page-flip-per-frame profile={:?} clock={}",
                options.frames,
                options.profile,
                clock.name()
            );
            println!("VERDICT m2scene: DONE dry run");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("PLAN model={model} result={}", error_code(e.into()));
            println!("VERDICT m2scene: FAIL the modelled topology refused the scene");
            ExitCode::from(1)
        }
    }
}

// --- Device run --------------------------------------------------------------

fn take_latches(
    engine: &mut Engine<DrmBackend, Sink>,
    latches: &mut HashMap<(OutputId, SubmissionId), LatchInfo>,
) {
    for info in engine.backend_mut().take_latches() {
        latches.insert((info.output, info.submission), info);
    }
}

/// Handles events until `submission` latched, was dropped, or the wait
/// timed out.
fn wait_latch(
    engine: &mut Engine<DrmBackend, Sink>,
    latches: &mut HashMap<(OutputId, SubmissionId), LatchInfo>,
    output: OutputId,
    submission: SubmissionId,
) -> Result<(), String> {
    let deadline = Instant::now() + LATCH_WAIT;
    loop {
        let now = engine.trace().clock.now();
        engine.advance_time(now);
        let mut ended = false;
        loop {
            match engine.poll_event() {
                Ok(Some(DisplayEvent::Presented {
                    output: o,
                    submission: s,
                })) if o == output && s >= submission => ended = true,
                Ok(Some(DisplayEvent::Dropped {
                    output: o,
                    submission: s,
                })) if o == output && s == submission => ended = true,
                Ok(Some(DisplayEvent::DeviceLost)) => {
                    take_latches(engine, latches);
                    engine.trace_mut().flush(latches);
                    return Err("device lost".into());
                }
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(e) => return Err(format!("event error {e:?}")),
            }
        }
        take_latches(engine, latches);
        engine.trace_mut().flush(latches);
        if ended {
            return Ok(());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(format!(
                "submission {} not latched within {LATCH_WAIT:?}",
                submission.0
            ));
        }
        engine
            .backend()
            .wait_for_events(Some(left))
            .map_err(|e| format!("waiting for events: {e}"))?;
    }
}

fn cleanup(engine: &mut Engine<DrmBackend, Sink>) {
    let mut kept = 0;
    for (base, top) in SLOTS {
        for id in [base, top] {
            match engine.buffer_state(id) {
                Some(BufferState::Submitted | BufferState::Scanning) => kept += 1,
                Some(_) => {
                    let _ = engine.unregister_buffer(id);
                    let _ = engine.backend_mut().remove_buffer(id);
                }
                None => {
                    let _ = engine.backend_mut().remove_buffer(id);
                }
            }
        }
    }
    if kept > 0 {
        println!("CLEANUP {kept} buffer(s) still on screen, freed when the device is closed");
    }
}

fn fail(reason: impl std::fmt::Display, status: u8) -> ExitCode {
    println!("VERDICT m2scene: FAIL {reason}");
    ExitCode::from(status)
}

fn device_run(options: &Options, clock: Clock) -> ExitCode {
    println!("DEVICE {}", options.device);
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    println!("KERNEL {kernel}");
    let drm_options = DrmOptions {
        scaling: None,
        profile: options.profile,
    };
    let backend = match DrmBackend::open(&options.device, drm_options) {
        Ok(backend) => backend,
        Err(error) => return fail(format!("cannot open {}: {error}", options.device), 2),
    };
    let driver = backend.driver_name().unwrap_or_else(|_| "unknown".into());
    println!("DRIVER {driver} profile {:?}", options.profile);
    if let Err(error) = backend.card().acquire_master_lock() {
        return fail(
            format!(
                "DRM master unavailable on {}: {error} (another process holds it; this example never stops other processes)",
                options.device
            ),
            2,
        );
    }

    let mut engine = Engine::new(backend).with_trace(Sink::new(clock));
    let caps = *engine.capabilities();
    let Some(output) = caps.outputs.get(options.output).copied() else {
        return fail(
            format!(
                "no output {} ({} connected)",
                options.output,
                caps.outputs.len()
            ),
            2,
        );
    };
    let size = output.size;
    println!(
        "MODE {}x{}@{}.{:03}Hz output {} (crtc {})",
        size.width,
        size.height,
        output.refresh_mhz / 1000,
        output.refresh_mhz % 1000,
        options.output,
        output.id.0
    );
    print_scene(size, options);
    println!("{}", engine.trace().header(&driver));

    let mut errors = Vec::new();
    'create: for (base, top) in SLOTS {
        for (id, info) in [
            (base, buffer_info(size, FORMAT)),
            (
                top,
                buffer_info(top_size(size, options.top_format), options.top_format),
            ),
        ] {
            let made = engine
                .backend_mut()
                .create_dumb_buffer(id, info)
                .map_err(|e| format!("dumb buffer {}: {e}", id.0))
                .and_then(|()| {
                    engine
                        .register_buffer(id, info)
                        .map_err(|e| format!("register {}: {e:?}", id.0))
                })
                .and_then(|()| {
                    engine
                        .backend_mut()
                        .draw_dumb_buffer(id, |pixels, pitch| {
                            if id == base {
                                fill(pixels, pitch, info.size, BASE_PIXEL);
                            } else {
                                fill_top(pixels, pitch, info.size, info.format);
                            }
                        })
                        .map_err(|e| format!("draw {}: {e}", id.0))
                })
                .and_then(|()| {
                    engine
                        .finish_write(id)
                        .map_err(|e| format!("finish {}: {e:?}", id.0))
                });
            if let Err(error) = made {
                errors.push(error);
                break 'create;
            }
        }
    }

    let mut latches = HashMap::new();
    if errors.is_empty() {
        for frame_no in 0..options.frames {
            let layers = scene(
                size,
                frame_no as usize % SLOTS.len(),
                options.plane_alpha,
                options.top_format,
            );
            let frame = Frame {
                output: output.id,
                layers: &layers,
            };
            let now = clock.now();
            engine.advance_time(now);
            engine.trace_mut().op_start = Some(now);
            let plan = engine.validate(&frame);
            let now = clock.now();
            engine.trace_mut().op_start = Some(now);
            let committed = plan.and_then(|plan| engine.commit(&frame, &plan));
            engine.trace_mut().op_start = None;
            take_latches(&mut engine, &mut latches);
            engine.trace_mut().flush(&latches);
            let submission = match committed {
                Ok(submission) => submission,
                Err(error) => {
                    errors.push(format!("frame {frame_no}: {}", error_code(error)));
                    break;
                }
            };
            if let Err(error) = wait_latch(&mut engine, &mut latches, output.id, submission) {
                errors.push(format!("frame {frame_no}: {error}"));
                break;
            }
            // Keep the map small: only the latest latch matters from here on.
            latches.clear();
        }
    }

    // Commit an empty frame so that the last buffers come back.
    if engine.trace().committed > 0 && errors.is_empty() {
        let blank = Frame {
            output: output.id,
            layers: &[],
        };
        engine.advance_time(clock.now());
        match engine
            .validate(&blank)
            .and_then(|plan| engine.commit(&blank, &plan))
        {
            Ok(submission) => {
                if let Err(error) = wait_latch(&mut engine, &mut latches, output.id, submission) {
                    errors.push(format!("blank frame: {error}"));
                }
            }
            Err(error) => println!(
                "NOTE blank frame refused ({}); the last frame stays on screen until the device is closed",
                error_code(error)
            ),
        }
        take_latches(&mut engine, &mut latches);
        engine.trace_mut().flush(&latches);
    }
    cleanup(&mut engine);
    take_latches(&mut engine, &mut latches);
    engine.trace_mut().flush(&latches);

    let sink = engine.trace();
    println!(
        "RESULT frames={} committed={} latched={} dropped={} timeouts={}{}",
        options.frames,
        sink.committed,
        sink.latched,
        sink.dropped,
        sink.timeouts,
        if sink.lost { " device_lost=1" } else { "" }
    );
    if errors.is_empty() {
        println!("VERDICT m2scene: DONE");
        ExitCode::SUCCESS
    } else {
        fail(errors.join("; "), 1)
    }
}

/// The `RUN` line. What makes the run a variant comes last: `alpha=`, then
/// `top_format=`; the scene has neither.
fn run_line(options: &Options, date: &str, time: &str) -> String {
    let mut line = format!(
        "RUN date={date} side=linux stage=B tool=m2scene-{} time={time} frames={} mode={}",
        env!("CARGO_PKG_VERSION"),
        options.frames,
        if options.dry_run { "dry-run" } else { "device" },
    );
    if options.plane_alpha != HALF_ALPHA {
        line.push_str(&format!(" alpha=0x{:04x}", options.plane_alpha));
    }
    if options.top_format != FORMAT {
        line.push_str(&format!(" top_format={}", fourcc(options.top_format)));
    }
    line
}

fn main() -> ExitCode {
    let options = match parse_args(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("{message}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let clock = Clock::new();
    let (date, time) = utc_now();
    println!("# date: {date}");
    if options.dry_run {
        println!("# not a hardware result: host dry run");
    }
    println!("{}", run_line(&options, &date, &time));
    if options.dry_run {
        dry_run(&options, clock)
    } else {
        device_run(&options, clock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::RejectReasons;

    const NV12: PixelFormat = PixelFormat::NV12;
    const YUYV: PixelFormat = PixelFormat::YUYV;

    fn args(text: &str) -> Result<Options, String> {
        parse_args(text.split_whitespace().map(String::from))
    }

    fn run(text: &str) -> String {
        run_line(&args(text).unwrap(), "D", "T")
    }

    #[test]
    fn top_format_option() {
        assert_eq!(args("").unwrap().top_format, FORMAT);
        assert_eq!(args("--top-format AR24").unwrap().top_format, FORMAT);
        assert_eq!(args("--top-format NV12").unwrap().top_format, NV12);
        assert_eq!(args("--top-format YUYV").unwrap().top_format, YUYV);
        let both = args("--top-format NV12 --plane-alpha 0xffff --dry-run").unwrap();
        assert_eq!((both.top_format, both.plane_alpha), (NV12, 0xffff));
        assert!(both.dry_run);
        for bad in ["XR24", "NV21", "nv12", "YUYV,NV12"] {
            let error = args(&format!("--top-format {bad}")).err();
            assert_eq!(error, Some(format!("unknown top format {bad}")));
        }
        let error = args("--top-format").err();
        assert_eq!(error.as_deref(), Some("--top-format needs a value"));
    }

    #[test]
    fn run_line_names_the_variant_last() {
        let scene = concat!(
            "RUN date=D side=linux stage=B tool=m2scene-",
            env!("CARGO_PKG_VERSION"),
            " time=T frames=300 mode=device"
        );
        assert_eq!(run(""), scene);
        assert_eq!(run("--top-format AR24"), scene);
        assert_eq!(run("--top-format NV12"), format!("{scene} top_format=NV12"));
        assert_eq!(run("--top-format YUYV"), format!("{scene} top_format=YUYV"));
        assert_eq!(run("--plane-alpha 0xffff"), format!("{scene} alpha=0xffff"));
        assert_eq!(
            run("--top-format NV12 --plane-alpha 0xffff"),
            format!("{scene} alpha=0xffff top_format=NV12")
        );
        assert!(run("--dry-run --top-format YUYV").ends_with(" mode=dry-run top_format=YUYV"));
    }

    #[test]
    fn default_scene_lines_are_unchanged() {
        assert_eq!(
            scene_lines(DOC_SIZE, HALF_ALPHA, FORMAT),
            [
                "SCENE layer=base buffer=1,3 format=AR24 src=0,0,1280x800 dst=0,0,1280x800 zorder=0 blend=premultiplied alpha=0xffff",
                "SCENE layer=top buffer=2,4 format=AR24 src=0,0,426x266 dst=500,300,426x266 zorder=1 blend=premultiplied alpha=0x8000",
            ]
        );
        assert_eq!(
            scene_lines(Size::new(1920, 1080), HALF_ALPHA, FORMAT)[1],
            "SCENE layer=top buffer=2,4 format=AR24 src=0,0,640x360 dst=750,405,640x360 zorder=1 blend=premultiplied alpha=0x8000"
        );
    }

    #[test]
    fn variant_scene_lines_differ_in_the_top_format_only() {
        let size = Size::new(1920, 1080);
        let default = scene_lines(size, HALF_ALPHA, FORMAT);
        for (format, name) in [(NV12, "format=NV12"), (YUYV, "format=YUYV")] {
            let lines = scene_lines(size, HALF_ALPHA, format);
            assert_eq!(lines[0], default[0]);
            assert_eq!(lines[1], default[1].replace("format=AR24", name));
        }
    }

    #[test]
    fn variant_top_size_is_even() {
        for (output, rgb, yuv) in [
            ((1920, 1080), (640, 360), (640, 360)),
            ((1366, 768), (455, 256), (454, 256)),
            ((1024, 600), (341, 200), (340, 200)),
            ((1080, 1081), (360, 360), (360, 360)),
            ((1280, 1024), (426, 341), (426, 340)),
            ((5, 2), (1, 1), (2, 2)),
        ] {
            let output = Size::new(output.0, output.1);
            assert_eq!(top_size(output, FORMAT), Size::new(rgb.0, rgb.1));
            for format in [NV12, YUYV] {
                assert_eq!(top_size(output, format), Size::new(yuv.0, yuv.1));
            }
        }
        // The layer and its buffer have the same size.
        let top = scene(Size::new(1366, 768), 0, HALF_ALPHA, NV12)[1];
        assert_eq!((top.source.width, top.source.height), (454, 256));
        assert_eq!((top.destination.width, top.destination.height), (454, 256));
    }

    #[test]
    fn top_colour_is_limited_range_bt601() {
        let [b, g, r, _] = TOP_PIXEL.map(f64::from);
        assert_eq!((r, g, b), (0.0, 192.0, 255.0));
        let y = 16.0 + (65.481 * r + 128.553 * g + 24.966 * b) / 255.0;
        let cb = 128.0 + (-37.797 * r - 74.203 * g + 112.0 * b) / 255.0;
        let cr = 128.0 + (112.0 * r - 93.786 * g - 18.214 * b) / 255.0;
        assert_eq!([y, cb, cr].map(|v| v.round() as u8), TOP_YCBCR);
    }

    #[test]
    fn nv12_fill_keeps_the_padding() {
        // 4x2 at pitch 6, with a spare row after the CbCr plane.
        let mut buf = [0xee; 24];
        fill_nv12(&mut buf, 6, Size::new(4, 2), [1, 2, 3]);
        #[rustfmt::skip]
        assert_eq!(buf, [
            1, 1, 1, 1, 0xee, 0xee,
            1, 1, 1, 1, 0xee, 0xee,
            2, 3, 2, 3, 0xee, 0xee,
            0xee, 0xee, 0xee, 0xee, 0xee, 0xee,
        ]);
        let mut tight = [0; 6];
        fill_nv12(&mut tight, 2, Size::new(2, 2), [1, 2, 3]);
        assert_eq!(tight, [1, 1, 1, 1, 2, 3]);
    }

    #[test]
    fn yuyv_fill_keeps_the_padding() {
        // 2x2 at pitch 6, with a spare row.
        let mut buf = [0xee; 18];
        fill_yuyv(&mut buf, 6, Size::new(2, 2), [1, 2, 3]);
        #[rustfmt::skip]
        assert_eq!(buf, [
            1, 2, 1, 3, 0xee, 0xee,
            1, 2, 1, 3, 0xee, 0xee,
            0xee, 0xee, 0xee, 0xee, 0xee, 0xee,
        ]);
        let mut tight = [0; 8];
        fill_yuyv(&mut tight, 8, Size::new(4, 1), [1, 2, 3]);
        assert_eq!(tight, [1, 2, 1, 3, 1, 2, 1, 3]);
    }

    #[test]
    fn top_fill_follows_the_format() {
        let size = Size::new(2, 2);
        let [y, cb, cr] = TOP_YCBCR;
        let mut buf = [0; 16];
        fill_top(&mut buf, 8, size, FORMAT);
        assert_eq!(buf[..4], TOP_PIXEL);
        fill_top(&mut buf, 4, size, YUYV);
        assert_eq!(buf[4..8], [y, cb, y, cr]);
        fill_top(&mut buf, 4, size, NV12);
        assert_eq!(buf[8..10], [cb, cr]);
    }

    #[test]
    fn yuv_overlay_model_takes_only_the_variants() {
        let caps = modelled_yuv_overlay(DOC_SIZE);
        match plan_scene(&caps, DOC_SIZE, HALF_ALPHA, FORMAT) {
            Err(PlanError::NoPlane { layer: 1, reasons }) => {
                assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
            }
            other => panic!("{other:?}"),
        }
        for format in [NV12, YUYV] {
            for alpha in [HALF_ALPHA, 0xffff] {
                let plan = plan_scene(&caps, DOC_SIZE, alpha, format).unwrap();
                let planes: Vec<_> = plan.assignments().iter().map(|a| a.plane.0).collect();
                assert_eq!(planes, [1, 2]);
            }
        }
    }

    #[test]
    fn dpu_model_takes_the_scene() {
        let caps = modelled_dpu(DOC_SIZE);
        let plan = plan_scene(&caps, DOC_SIZE, HALF_ALPHA, FORMAT).unwrap();
        assert_eq!(
            assign_text(plan.assignments()),
            "0:1:0:0:0,0,1280,800:0,0,1280,800;1:2:1:1:0,0,426,266:500,300,426,266"
        );
    }
}
