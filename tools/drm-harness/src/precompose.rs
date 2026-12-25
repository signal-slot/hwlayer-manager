//! `--precompose` and `precompose-bench`: the harness side of the
//! pre-composition fallback (`docs/precomposition-design.md`).
//!
//! # `--precompose`
//!
//! The one-plane variants of rows A1-A6 (`docs/board-scenarios.md` §6). With
//! the option, a session ([`crate::session::Session`]):
//!
//! - registers the buffers of layer 0, the full-screen bottom layer *D*,
//!   [`BufferFlags::ENGINE_WRITABLE`], and binds every dumb buffer it makes
//!   to a [`DrmBlender`];
//! - validates each frame with [`Engine::validate_with`], every layer above
//!   layer 0 in the compose mask ([`compose_mask`]);
//! - commits with [`Engine::commit_with_blender`] and the blender, and
//!   prints a `compose` record for every commit of a plan with a
//!   composition;
//! - the scenarios redraw the whole of *D* before each present (design
//!   §3.1), see `scenarios.rs`.
//!
//! The planner takes planes first (design §4.3): on an output with enough
//! planes nothing is composed and the row runs as without the option. The
//! `VERDICT` reason then says `precompose: no composition`; when frames were
//! composed it says `composed N (layer 1 into layer 0, P pixels)`
//! ([`verdict_note`]), counted over the whole scenario (both engine runs of
//! `recovery`, both modes of `modeset`).
//!
//! A composed frame is a CPU-flattened framebuffer, not hardware
//! composition: it never counts toward M1-M3 (design §1).
//!
//! # `precompose-bench`
//!
//! Design §9: the time of the CPU blend per frame and per covered pixel on
//! a device, printed in the `PRECOMPOSE-BENCH v1` line format of
//! `scripts/precompose-bench-summary-README.md` and nothing else on
//! standard output. Nothing is committed and no DRM master is needed: the
//! bench allocates a dumb buffer at the output's size (the base) and one
//! dumb buffer per overlay, and times, with `CLOCK_MONOTONIC`, either
//!
//! - `path=blend`: the coverage map and `composition_blend::blend` over the
//!   two dumb buffers, mapped once outside the timing; or
//! - `path=blend+sync`: [`DrmBlender::blend`] over the same buffers exported
//!   as DMA-BUFs (mapped once when bound), so each blend includes its
//!   `DMA_BUF_IOCTL_SYNC` brackets and the coverage map; or
//! - `path=heap`: the control case. The same rectangles, coverage map and
//!   `blend_once` over the base and the overlay held in ordinary heap
//!   `Vec<u32>` memory (no mapped buffer, no DRM device access), allocated
//!   and filled outside the timing. It separates the cost of the blend
//!   arithmetic from the cost of reading and writing a mapped buffer. The
//!   default run prints the three paths per case, in the order `blend`,
//!   `blend+sync`, `heap` (heap last).

use std::fs::OpenOptions;
use std::os::fd::{AsFd, OwnedFd};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use composition_blend::{self as cb, CoverageMap, DstFormat, Params, SrcMode, Surface, SurfaceMut};
use composition_core::{
    BlendError, BlendMode, BlendOp, Blender, BufferFlags, BufferId, BufferInfo, Engine, Error,
    Frame, Layer, LayerMask, PixelFormat, Plan, Rect, SubmissionId, ALPHA_OPAQUE,
};
use composition_drm::{BufferLayout, Card, DrmBlender};
use drm::buffer::{Buffer as _, DrmFourcc};
use drm::control::Device as _;

use crate::record::{list, Record};
use crate::session::{describe, HarnessBackend};
use crate::trace::{now_ns, SharedTrace};

/// The layer whose buffers are engine-writable: the bottom one.
pub const DESTINATION_LAYER: usize = 0;

/// The engine a session drives.
type SessionEngine = Engine<HarnessBackend, SharedTrace>;

/// Composed commits since [`reset`].
static COMPOSED: AtomicU64 = AtomicU64::new(0);
/// Pixels the blends of those commits wrote.
static PIXELS: AtomicU64 = AtomicU64::new(0);
/// Union of the blended layers of those commits, as a bit mask.
static BLENDED: AtomicU32 = AtomicU32::new(0);
/// Union of their destination layers, as a bit mask.
static DESTINATIONS: AtomicU32 = AtomicU32::new(0);

/// Starts the counts of [`verdict_note`] again; called before a scenario.
pub fn reset() {
    COMPOSED.store(0, Ordering::Relaxed);
    PIXELS.store(0, Ordering::Relaxed);
    BLENDED.store(0, Ordering::Relaxed);
    DESTINATIONS.store(0, Ordering::Relaxed);
}

fn layers_text(mask: u32) -> String {
    let layers: Vec<u32> = (0..32).filter(|i| mask & (1 << i) != 0).collect();
    let noun = if layers.len() == 1 { "layer" } else { "layers" };
    format!("{noun} {}", list(layers.iter()))
}

/// What the `VERDICT` reason of a `--precompose` run adds: `composed N
/// (layer 1 into layer 0, P pixels)`, or `precompose: no composition, the
/// frames fit the planes` when nothing was composed (the word `composed`
/// appears only when a frame was).
pub fn verdict_note() -> String {
    note_text(
        COMPOSED.load(Ordering::Relaxed),
        PIXELS.load(Ordering::Relaxed),
        BLENDED.load(Ordering::Relaxed),
        DESTINATIONS.load(Ordering::Relaxed),
    )
}

fn note_text(composed: u64, pixels: u64, blended: u32, destinations: u32) -> String {
    if composed == 0 {
        return "precompose: no composition, the frames fit the planes".into();
    }
    format!(
        "composed {composed} ({} into {}, {pixels} pixels)",
        layers_text(blended),
        layers_text(destinations)
    )
}

/// The compose mask of a frame of `layers` layers: every layer above
/// [`DESTINATION_LAYER`].
pub fn compose_mask(layers: usize) -> LayerMask {
    (DESTINATION_LAYER + 1..layers).fold(LayerMask::EMPTY, |mask, layer| mask.with(layer))
}

/// The scenarios that take `--precompose`: rows A1-A6.
pub const SCENARIOS: [&str; 5] = ["two-planes", "rotate", "revoke", "modeset", "recovery"];

/// Refuses `--precompose` where it is not defined: another scenario, the
/// external producers (their buffers are DMA-BUFs the harness does not
/// bind), or a `--provoke` trigger (its extra frames are counted as if
/// every layer took a plane).
pub fn check_options(
    scenario: &str,
    producers: &crate::session::ProducerMode,
    provoke: crate::provoke::Provoke,
) -> Result<(), String> {
    if !SCENARIOS.contains(&scenario) {
        return Err(format!(
            "--precompose is for {}, not {scenario}",
            SCENARIOS.join(", ")
        ));
    }
    if !matches!(producers, crate::session::ProducerMode::Local) {
        return Err("--precompose is for --producers local only".into());
    }
    if provoke != crate::provoke::Provoke::Off {
        return Err("--precompose does not combine with --provoke".into());
    }
    Ok(())
}

/// [`Engine::validate_with`] with [`compose_mask`].
pub fn validate(engine: &mut SessionEngine, frame: &Frame<'_>) -> Result<Plan, Error> {
    engine.validate_with(frame, compose_mask(frame.layers.len()))
}

/// The plan checks of a composed frame of a scenario: layer 0 alone on a
/// plane, every other layer blended into it. Returns the failures.
pub fn check_composition(step: &str, layers: &[Layer], plan: &Plan) -> Vec<String> {
    let mut failures = Vec::new();
    let Some(composition) = plan.composition() else {
        return vec![format!("{step}: the plan has no composition")];
    };
    if composition.destination_layer() != DESTINATION_LAYER {
        failures.push(format!(
            "{step}: composed into layer {}, expected layer {DESTINATION_LAYER}",
            composition.destination_layer()
        ));
    }
    for layer in DESTINATION_LAYER + 1..layers.len() {
        if !composition.blends(layer) {
            failures.push(format!("{step}: layer {layer} is not blended"));
        }
    }
    let assigned: Vec<usize> = plan.assignments().iter().map(|a| a.layer).collect();
    if assigned != [DESTINATION_LAYER] {
        failures.push(format!(
            "{step}: layers {} on planes, expected layer {DESTINATION_LAYER} alone",
            list(assigned.iter())
        ));
    }
    failures
}

/// A blender that measures what the one it wraps does.
struct Timed<'a> {
    inner: &'a mut DrmBlender,
    blends: u32,
    pixels: u64,
    ns: u64,
}

impl Blender for Timed<'_> {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        let start = now_ns();
        let result = self.inner.blend(dst, ops);
        self.ns += now_ns().saturating_sub(start);
        self.blends += 1;
        if let Ok(pixels) = result {
            self.pixels += u64::from(pixels);
        }
        result
    }
}

/// The `--precompose` state of a session: its blender.
#[derive(Debug, Default)]
pub struct Precompose {
    blender: DrmBlender,
}

impl Precompose {
    /// No buffer bound yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers the dumb buffer `id` made for `layer`, engine-writable if
    /// `layer` is [`DESTINATION_LAYER`], and binds it to the blender.
    pub fn register(
        &mut self,
        engine: &mut SessionEngine,
        layer: usize,
        id: BufferId,
        info: BufferInfo,
    ) -> Result<(), String> {
        let flags = if layer == DESTINATION_LAYER {
            BufferFlags::ENGINE_WRITABLE
        } else {
            BufferFlags::NONE
        };
        engine
            .register_buffer_with_flags(id, info, flags)
            .map_err(|e| describe(&e))?;
        self.blender
            .bind_dumb(engine.backend(), id)
            .map_err(|e| format!("bind buffer {} to the blender: {e}", id.0))
    }

    /// [`Engine::commit_with_blender`] with the blender. For a plan with a
    /// composition, prints a `compose` record: the submission (or `-`), the
    /// destination layer and buffer, the blended layers, the blend's pixels
    /// and time (`-` if the engine did not blend: a retry of a plan it had
    /// blended), and the result; a successful one counts for
    /// [`verdict_note`].
    pub fn commit(
        &mut self,
        engine: &mut SessionEngine,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<SubmissionId, Error> {
        let Some(composition) = plan.composition().copied() else {
            return engine.commit_with_blender(frame, plan, Some(&mut self.blender));
        };
        let mut timed = Timed {
            inner: &mut self.blender,
            blends: 0,
            pixels: 0,
            ns: 0,
        };
        let result = engine.commit_with_blender(frame, plan, Some(&mut timed));
        let destination = composition.destination_layer();
        let blended: u32 = composition
            .sources()
            .iter()
            .fold(0, |mask, s| mask | 1 << s.layer);
        let blended_layers: Vec<usize> = composition.sources().iter().map(|s| s.layer).collect();
        Record::new("compose")
            .field(
                "submission",
                result.map_or("-".to_string(), |s| s.0.to_string()),
            )
            .field("destination", destination)
            .field(
                "destination_buffer",
                frame
                    .layers
                    .get(destination)
                    .map_or("-".to_string(), |l| l.buffer.0.to_string()),
            )
            .field("blended", list(blended_layers.iter()))
            .field("pixels", timed.pixels)
            .field(
                "blend_us",
                if timed.blends > 0 {
                    (timed.ns / 1000).to_string()
                } else {
                    "-".to_string()
                },
            )
            .field(
                "result",
                match &result {
                    Ok(_) => "ok".to_string(),
                    Err(e) => describe(e).replace(' ', ""),
                },
            )
            .emit();
        if result.is_ok() {
            COMPOSED.fetch_add(1, Ordering::Relaxed);
            PIXELS.fetch_add(timed.pixels, Ordering::Relaxed);
            BLENDED.fetch_or(blended, Ordering::Relaxed);
            DESTINATIONS.fetch_or(1 << destination, Ordering::Relaxed);
        }
        result
    }
}

// ---------------------------------------------------------------- bench

/// Default timed iterations per case.
pub const BENCH_ITERATIONS: u32 = 100;
/// Most iterations per case.
pub const BENCH_MAX_ITERATIONS: u32 = 100_000;
/// Default overlay sizes (clipped to the output).
pub const BENCH_SIZES: [(u32, u32); 4] = [(64, 64), (256, 256), (1920, 120), (1920, 1080)];

/// A premultiplied, half-transparent overlay pixel: alpha 0x80 and colour
/// channels at most the alpha.
const TRANSLUCENT: u32 = 0x8080_4020;
/// An opaque overlay pixel (red).
const OPAQUE: u32 = 0xFFFF_0000;
/// The base's colour (blue).
const BASE: u32 = 0xFF00_2080;

/// What a case's overlay holds and how it is blended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// XRGB8888, `BlendMode::Opaque`: what rows A1-A6 compose (a copy).
    Opaque,
    /// ARGB8888, premultiplied, translucent: every pixel covered.
    Premul100,
    /// As `Premul100`, but only the top quarter of the rows covered (alpha
    /// non-zero), the rest fully transparent.
    Premul25,
}

impl Kind {
    /// All kinds, in the order the bench runs them.
    pub const ALL: [Kind; 3] = [Kind::Opaque, Kind::Premul100, Kind::Premul25];

    fn name(self) -> &'static str {
        match self {
            Kind::Opaque => "opaque",
            Kind::Premul100 => "premul100",
            Kind::Premul25 => "premul25",
        }
    }

    fn format(self) -> PixelFormat {
        match self {
            Kind::Opaque => PixelFormat::XRGB8888,
            _ => PixelFormat::ARGB8888,
        }
    }

    fn mode(self) -> BlendMode {
        match self {
            Kind::Opaque => BlendMode::Opaque,
            _ => BlendMode::Premultiplied,
        }
    }

    /// Rows of an overlay of height `h` with non-zero alpha.
    fn covered_rows(self, h: u32) -> u32 {
        match self {
            Kind::Premul25 => h.div_ceil(4),
            _ => h,
        }
    }

    /// The overlay's pixel at row `y` of `h`.
    fn pixel(self, y: u32, h: u32) -> u32 {
        match self {
            Kind::Opaque => OPAQUE,
            _ if y < self.covered_rows(h) => TRANSLUCENT,
            _ => 0,
        }
    }
}

/// How a case is timed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    /// The blend alone, on buffers mapped once.
    Blend,
    /// [`DrmBlender`] over DMA-BUFs: the blend with its sync brackets.
    BlendSync,
    /// The control case: the blend over ordinary heap memory.
    Heap,
}

impl Path {
    /// All paths, in the order the bench runs them (heap last).
    pub const ALL: [Path; 3] = [Path::Blend, Path::BlendSync, Path::Heap];

    fn name(self) -> &'static str {
        match self {
            Path::Blend => "blend",
            Path::BlendSync => "blend+sync",
            Path::Heap => "heap",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == text)
    }
}

/// One timed case's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseResult {
    /// Case name, `[A-Za-z0-9_.+-]+`.
    pub name: String,
    /// Destination rectangle, width and height.
    pub dst: (u32, u32),
    /// Source rectangle, width and height.
    pub src: (u32, u32),
    /// Pixels one blend writes.
    pub covered: u64,
    /// How it was timed.
    pub path: Path,
    /// Minimum, median and maximum nanoseconds per blend.
    pub ns: (u64, u64, u64),
}

/// The bench's settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchOptions {
    /// DRM device node.
    pub device: PathBuf,
    /// Connector, name or prefix, whose mode gives the output size.
    pub connector: Option<String>,
    /// Output size given on the command line, instead of a connector's.
    pub output: Option<(u32, u32)>,
    /// Timed iterations per case.
    pub iterations: u32,
    /// `soc=` of the header.
    pub soc: Option<String>,
    /// Overlay sizes.
    pub sizes: Vec<(u32, u32)>,
    /// Paths timed.
    pub paths: Vec<Path>,
}

impl Default for BenchOptions {
    fn default() -> Self {
        Self {
            device: PathBuf::from("/dev/dri/card0"),
            connector: None,
            output: None,
            iterations: BENCH_ITERATIONS,
            soc: None,
            sizes: BENCH_SIZES.to_vec(),
            paths: Path::ALL.to_vec(),
        }
    }
}

/// The usage of `precompose-bench`.
pub fn bench_usage() -> String {
    format!(
        "Usage: drm-harness precompose-bench [--device <PATH>] [--connector <NAME>]\n\
         \x20      [--output <WxH>] [--iterations <N>] [--soc <NAME>] [--sizes <WxH,...>]\n\
         \x20      [--paths <blend,blend+sync,heap>]\n\
         \n\
         Times the CPU pre-composition blend (docs/precomposition-design.md section 9):\n\
         overlays of each size (clipped to the output, centred), as opaque XRGB8888, as\n\
         premultiplied translucent ARGB8888 covering all rows and covering the top quarter,\n\
         blended over a dumb buffer at the output size. path=blend times the coverage map\n\
         and the blend on dumb buffers mapped once; path=blend+sync times DrmBlender over\n\
         the same buffers exported as DMA-BUFs (sync brackets included); path=heap is the\n\
         control case, the same blend over ordinary heap memory (no mapped buffer). CLOCK_MONOTONIC.\n\
         Prints only the PRECOMPOSE-BENCH v1 lines (scripts/precompose-bench-summary-README.md);\n\
         commits nothing, needs no DRM master. Timings only, never a display result.\n\
         \x20 --device <PATH>      DRM device node [default: /dev/dri/card0]\n\
         \x20 --connector <NAME>   connector whose mode gives the output size [default: the\n\
         \x20                      first connected one]\n\
         \x20 --output <WxH>       output size, instead of a connector's\n\
         \x20 --iterations <N>     timed blends per case [default: {BENCH_ITERATIONS}, at most \
         {BENCH_MAX_ITERATIONS}]\n\
         \x20 --soc <NAME>         soc= of the header [default: the last devicetree compatible,\n\
         \x20                      else unknown]\n\
         \x20 --sizes <WxH,...>    overlay sizes [default: 64x64,256x256,1920x120,1920x1080]\n\
         \x20 --paths <LIST>       blend, blend+sync, heap, or a comma list [default: all three]\n\
         Exit 0 if every case ran, 1 if the device failed, 2 on a usage error.\n"
    )
}

/// Parses `WxH`, both at least 1.
pub fn parse_size(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.split_once('x')?;
    let w: u32 = w.parse().ok()?;
    let h: u32 = h.parse().ok()?;
    (w >= 1 && h >= 1).then_some((w, h))
}

/// A `soc=` value: no spaces, only `[A-Za-z0-9_.,+-]`, others become `_`.
fn soc_value(text: &str) -> String {
    let cleaned: String = text
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "_.,+-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "unknown".into()
    } else {
        cleaned
    }
}

/// The last string of a devicetree `compatible` property (the SoC on the
/// boards seen so far, such as `fsl,imx8mp`).
fn soc_from_compatible(bytes: &[u8]) -> Option<String> {
    bytes
        .split(|b| *b == 0)
        .rfind(|s| !s.is_empty())
        .map(|s| soc_value(&String::from_utf8_lossy(s)))
}

/// Parses the arguments after `precompose-bench`. `Ok(None)` for `--help`.
pub fn parse_bench(args: &[String]) -> Result<Option<BenchOptions>, String> {
    let mut o = BenchOptions::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = |name: &str| match inline.clone() {
            Some(text) => Ok(text),
            None => match iter.next() {
                Some(next) if !next.starts_with("--") => Ok(next.clone()),
                _ => Err(format!("precompose-bench: {name} needs a value")),
            },
        };
        match key {
            "-h" | "--help" => return Ok(None),
            "--device" => o.device = PathBuf::from(value(key)?),
            "--connector" => o.connector = Some(value(key)?),
            "--output" => {
                let text = value(key)?;
                o.output = Some(
                    parse_size(&text)
                        .ok_or_else(|| format!("precompose-bench: --output: not WxH: {text}"))?,
                );
            }
            "--iterations" => {
                let text = value(key)?;
                let n: u32 = text
                    .parse()
                    .map_err(|_| format!("precompose-bench: --iterations: not a number: {text}"))?;
                if !(1..=BENCH_MAX_ITERATIONS).contains(&n) {
                    return Err(format!(
                        "precompose-bench: --iterations must be between 1 and {BENCH_MAX_ITERATIONS}"
                    ));
                }
                o.iterations = n;
            }
            "--soc" => o.soc = Some(soc_value(&value(key)?)),
            "--sizes" => {
                let text = value(key)?;
                o.sizes = text
                    .split(',')
                    .map(|s| {
                        parse_size(s)
                            .ok_or_else(|| format!("precompose-bench: --sizes: not WxH: {s}"))
                    })
                    .collect::<Result<_, _>>()?;
                let mut seen = o.sizes.clone();
                seen.sort_unstable();
                seen.dedup();
                if seen.len() != o.sizes.len() {
                    return Err("precompose-bench: --sizes: a size is given twice".into());
                }
            }
            "--paths" => {
                let text = value(key)?;
                let mut paths = Vec::new();
                for p in text.split(',') {
                    let path = Path::parse(p)
                        .ok_or_else(|| format!("precompose-bench: --paths: unknown path {p}"))?;
                    if !paths.contains(&path) {
                        paths.push(path);
                    }
                }
                o.paths = paths;
            }
            other => return Err(format!("precompose-bench: unknown argument {other}")),
        }
    }
    Ok(Some(o))
}

/// Minimum, median (the lower middle one for an even count) and maximum of
/// `samples`, each at least 1 ns (a clock that did not move is counted as
/// 1 ns, so that `ns_median >= 1` holds). `None` without samples.
pub fn summary(samples: &mut [u64]) -> Option<(u64, u64, u64)> {
    if samples.is_empty() {
        return None;
    }
    samples.sort_unstable();
    let median = samples[(samples.len() - 1) / 2];
    Some((
        samples[0].max(1),
        median.max(1),
        samples[samples.len() - 1].max(1),
    ))
}

/// `YYYY-MM-DDTHH:MM:SSZ` of `secs` since the Unix epoch (UTC).
pub fn utc_iso(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// The `PRECOMPOSE-BENCH v1` header line.
pub fn header_line(
    date: &str,
    soc: &str,
    output: (u32, u32),
    format: PixelFormat,
    iterations: u32,
) -> String {
    format!(
        "PRECOMPOSE-BENCH v1 date={date} soc={soc} output={}x{} format={} iterations={iterations}",
        output.0,
        output.1,
        crate::session::fourcc(format)
    )
}

/// A `BENCH` line.
pub fn case_line(c: &CaseResult) -> String {
    format!(
        "BENCH case={} dst={}x{} src={}x{} covered={} path={} ns_min={} ns_median={} ns_max={}",
        c.name,
        c.dst.0,
        c.dst.1,
        c.src.0,
        c.src.1,
        c.covered,
        c.path.name(),
        c.ns.0,
        c.ns.1,
        c.ns.2
    )
}

/// The `BENCH-END` line.
pub fn end_line(cases: usize) -> String {
    format!("BENCH-END cases={cases}")
}

/// The name of a case: `<W>x<H>-<kind>-<path>` with the size asked for.
pub fn case_name(size: (u32, u32), kind: Kind, path: Path) -> String {
    format!("{}x{}-{}-{}", size.0, size.1, kind.name(), path.name())
}

/// The overlay of `size` clipped to `output`, and its top-left corner when
/// centred on it.
pub fn placement(size: (u32, u32), output: (u32, u32)) -> ((u32, u32), (u32, u32)) {
    let (w, h) = (size.0.min(output.0), size.1.min(output.1));
    ((w, h), ((output.0 - w) / 2, (output.1 - h) / 2))
}

/// Fills `pixels` (rows of `stride` words) with `kind`'s overlay of `w`x`h`.
fn fill_overlay(pixels: &mut [u32], stride: usize, w: u32, h: u32, kind: Kind) {
    for y in 0..h {
        let row = y as usize * stride;
        pixels[row..row + w as usize].fill(kind.pixel(y, h));
    }
}

/// `composition-blend`'s parameters of `kind` over an XRGB8888 base.
fn bench_params(kind: Kind) -> Params {
    Params {
        dst_format: DstFormat::Xrgb8888,
        mode: match kind {
            Kind::Opaque => SrcMode::Opaque,
            _ => SrcMode::Premultiplied,
        },
        plane_alpha: ALPHA_OPAQUE,
    }
}

/// One timed blend of `path=blend`: the coverage map over the source (for
/// a mode that reads alpha), then the blend. Returns the pixels written.
fn blend_once(
    dst: &mut SurfaceMut,
    pos: (u32, u32),
    src: &Surface,
    params: &Params,
    map_words: &mut Vec<u32>,
) -> Result<u32, cb::Error> {
    let rect = cb::Rect {
        x: 0,
        y: 0,
        w: src.width,
        h: src.height,
    };
    if params.mode == SrcMode::Opaque {
        return cb::blend(dst, pos, src, rect, params, None);
    }
    let need = CoverageMap::words_needed(src.width, src.height).ok_or(cb::Error::BadSurface)?;
    map_words.resize(need, 0);
    let mut map = CoverageMap::new(map_words, src.width, src.height)?;
    map.rebuild_damage(src, &[rect])?;
    cb::blend(dst, pos, src, rect, params, Some(&map))
}

/// Times `iterations` calls of `once`, which returns the pixels written.
/// Returns the pixels of the first call and the per-call nanoseconds.
fn time_blends<E>(
    iterations: u32,
    mut once: impl FnMut() -> Result<u32, E>,
) -> Result<(u64, Vec<u64>), E> {
    let mut covered = 0u64;
    let mut samples = Vec::with_capacity(iterations as usize);
    for i in 0..iterations {
        let start = now_ns();
        let pixels = once()?;
        samples.push(now_ns().saturating_sub(start));
        if i == 0 {
            covered = u64::from(pixels);
        }
    }
    Ok((covered, samples))
}

/// `path=heap` of one case: the same blend on host memory (the base and
/// the overlay as word vectors allocated and filled outside the timing).
pub fn host_case(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    iterations: u32,
) -> Result<CaseResult, String> {
    let ((w, h), pos) = placement(size, output);
    let mut base = vec![BASE; output.0 as usize * output.1 as usize];
    let mut overlay = vec![0u32; w as usize * h as usize];
    fill_overlay(&mut overlay, w as usize, w, h, kind);
    let params = bench_params(kind);
    let mut words = Vec::new();
    let src = Surface {
        pixels: &overlay,
        width: w,
        height: h,
        stride: w,
    };
    let mut dst = SurfaceMut {
        pixels: &mut base,
        width: output.0,
        height: output.1,
        stride: output.0,
    };
    let (covered, mut samples) = time_blends(iterations, || {
        blend_once(&mut dst, pos, &src, &params, &mut words)
    })
    .map_err(|e| format!("blend: {e:?}"))?;
    Ok(CaseResult {
        name: case_name(size, kind, Path::Heap),
        dst: (w, h),
        src: (w, h),
        covered,
        path: Path::Heap,
        ns: summary(&mut samples).ok_or("no samples")?,
    })
}

/// The output size of the bench on `card`: `--output`, else the mode of
/// the connector asked for (or of the first connected one).
fn output_size(card: &Card, o: &BenchOptions) -> Result<(u32, u32), String> {
    if let Some(size) = o.output {
        return Ok(size);
    }
    let pairings = crate::session::pairings(card).map_err(|e| format!("connectors: {e}"))?;
    let chosen = match &o.connector {
        Some(want) => {
            let names: Vec<&str> = pairings.iter().map(|p| p.connector.as_str()).collect();
            let found = crate::conn_names::pick(names.iter().copied(), want);
            found
                .chosen
                .map(|(index, _)| index)
                .ok_or_else(|| crate::conn_names::no_match_message(names, want, "output"))?
        }
        None => {
            if pairings.is_empty() {
                return Err("no connected output; give --output WxH".into());
            }
            0
        }
    };
    let (w, h) = pairings[chosen].mode.size();
    Ok((u32::from(w), u32::from(h)))
}

fn os(context: &str, e: std::io::Error) -> String {
    format!("{context}: {e}")
}

/// A dumb buffer of the bench, destroyed when dropped.
struct Dumb<'a> {
    card: &'a Card,
    buffer: Option<drm::control::dumbbuffer::DumbBuffer>,
}

impl<'a> Dumb<'a> {
    fn new(card: &'a Card, size: (u32, u32), fourcc: DrmFourcc) -> Result<Self, String> {
        let buffer = card
            .create_dumb_buffer(size, fourcc, 32)
            .map_err(|e| os("create dumb buffer", e))?;
        Ok(Self {
            card,
            buffer: Some(buffer),
        })
    }

    fn get(&mut self) -> &mut drm::control::dumbbuffer::DumbBuffer {
        self.buffer.as_mut().expect("present until dropped")
    }

    fn pitch(&self) -> u32 {
        self.buffer.as_ref().map_or(0, |b| b.pitch())
    }

    /// Exports the buffer read-write (`DRM_CLOEXEC | DRM_RDWR`).
    fn export(&self) -> Result<OwnedFd, String> {
        const FLAGS: u32 = 0o2_000_000 | 0o2;
        let handle = self
            .buffer
            .as_ref()
            .expect("present until dropped")
            .handle();
        self.card
            .buffer_to_prime_fd(handle, FLAGS)
            .map_err(|e| os("export dumb buffer", e))
    }
}

impl Drop for Dumb<'_> {
    fn drop(&mut self) {
        if let Some(buffer) = self.buffer.take() {
            let _ = self.card.destroy_dumb_buffer(buffer);
        }
    }
}

/// The pixel words of a dumb buffer's mapping.
fn mapped_words(bytes: &mut [u8]) -> Result<&mut [u32], String> {
    bytemuck::try_cast_slice_mut(bytes).map_err(|e| format!("mapping as words: {e:?}"))
}

/// Runs every case on the device. Returns the header and case lines.
fn bench_device(o: &BenchOptions) -> Result<Vec<String>, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&o.device)
        .map_err(|e| os(&format!("open {}", o.device.display()), e))?;
    let card = Card::from_fd(OwnedFd::from(file));
    let output = output_size(&card, o)?;
    let soc = o.soc.clone().unwrap_or_else(|| {
        std::fs::read("/proc/device-tree/compatible")
            .ok()
            .and_then(|b| soc_from_compatible(&b))
            .unwrap_or_else(|| "unknown".into())
    });
    let date = utc_iso(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    );
    let mut lines = vec![header_line(
        &date,
        &soc,
        output,
        PixelFormat::XRGB8888,
        o.iterations,
    )];
    let mut base = Dumb::new(&card, output, DrmFourcc::Xrgb8888)?;
    let base_pitch = base.pitch();
    {
        let mut map = card
            .map_dumb_buffer(base.get())
            .map_err(|e| os("map the base", e))?;
        let words = mapped_words(map.as_mut())?;
        let stride = base_pitch as usize / 4;
        for y in 0..output.1 as usize {
            words[y * stride..y * stride + output.0 as usize].fill(BASE);
        }
    }
    let base_fd = if o.paths.contains(&Path::BlendSync) {
        Some(base.export()?)
    } else {
        None
    };
    let mut cases = 0usize;
    for &size in &o.sizes {
        let ((w, h), pos) = placement(size, output);
        for kind in Kind::ALL {
            let fourcc = match kind {
                Kind::Opaque => DrmFourcc::Xrgb8888,
                _ => DrmFourcc::Argb8888,
            };
            let mut overlay = Dumb::new(&card, (w, h), fourcc)?;
            let pitch = overlay.pitch();
            {
                let mut map = card
                    .map_dumb_buffer(overlay.get())
                    .map_err(|e| os("map an overlay", e))?;
                fill_overlay(mapped_words(map.as_mut())?, pitch as usize / 4, w, h, kind);
            }
            let params = bench_params(kind);
            for &path in &o.paths {
                let (covered, mut samples) = match path {
                    Path::Heap => {
                        let result = host_case(output, size, kind, o.iterations)
                            .map_err(|e| format!("{}: {e}", case_name(size, kind, path)))?;
                        lines.push(case_line(&result));
                        cases += 1;
                        continue;
                    }
                    Path::Blend => {
                        let mut dmap = card
                            .map_dumb_buffer(base.get())
                            .map_err(|e| os("map the base", e))?;
                        let mut smap = card
                            .map_dumb_buffer(overlay.get())
                            .map_err(|e| os("map an overlay", e))?;
                        let src = Surface {
                            pixels: mapped_words(smap.as_mut())?,
                            width: w,
                            height: h,
                            stride: pitch / 4,
                        };
                        let mut dst = SurfaceMut {
                            pixels: mapped_words(dmap.as_mut())?,
                            width: output.0,
                            height: output.1,
                            stride: base_pitch / 4,
                        };
                        let mut words = Vec::new();
                        time_blends(o.iterations, || {
                            blend_once(&mut dst, pos, &src, &params, &mut words)
                        })
                        .map_err(|e| format!("blend: {e:?}"))?
                    }
                    Path::BlendSync => {
                        let (dst_id, src_id) = (BufferId(1), BufferId(2));
                        let mut blender = DrmBlender::new();
                        let base_fd = base_fd.as_ref().ok_or("base not exported")?;
                        blender
                            .bind_dmabuf(
                                dst_id,
                                base_fd.as_fd(),
                                BufferLayout {
                                    width: output.0,
                                    height: output.1,
                                    pitch: base_pitch,
                                    offset: 0,
                                    format: PixelFormat::XRGB8888,
                                },
                            )
                            .map_err(|e| os("bind the base DMA-BUF", e))?;
                        let overlay_fd = overlay.export()?;
                        blender
                            .bind_dmabuf(
                                src_id,
                                overlay_fd.as_fd(),
                                BufferLayout {
                                    width: w,
                                    height: h,
                                    pitch,
                                    offset: 0,
                                    format: kind.format(),
                                },
                            )
                            .map_err(|e| os("bind an overlay DMA-BUF", e))?;
                        let op = BlendOp {
                            src: src_id,
                            src_rect: Rect::new(0, 0, w, h),
                            dst_rect: Rect::new(pos.0 as i32, pos.1 as i32, w, h),
                            alpha: ALPHA_OPAQUE,
                            mode: kind.mode(),
                        };
                        time_blends(o.iterations, || blender.blend(dst_id, &[op]))
                            .map_err(|e| format!("DrmBlender: {e:?}"))?
                    }
                };
                let name = case_name(size, kind, path);
                if covered == 0 {
                    return Err(format!("{name}: the blend wrote no pixel"));
                }
                let result = CaseResult {
                    name,
                    dst: (w, h),
                    src: (w, h),
                    covered,
                    path,
                    ns: summary(&mut samples).ok_or("no samples")?,
                };
                lines.push(case_line(&result));
                cases += 1;
            }
        }
    }
    lines.push(end_line(cases));
    Ok(lines)
}

/// `drm-harness precompose-bench`: prints the v1 lines, or nothing and the
/// reason on standard error.
pub fn bench_main(args: &[String]) -> ExitCode {
    let options = match parse_bench(args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            print!("{}", bench_usage());
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("drm-harness: {message}\n");
            eprint!("{}", bench_usage());
            return ExitCode::from(2);
        }
    };
    match bench_device(&options) {
        Ok(lines) => {
            // All at once at the end: a failed case leaves no partial log
            // the summariser would refuse anyway.
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("drm-harness precompose-bench: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::Size;

    #[test]
    fn the_mask_holds_every_layer_above_the_bottom_one() {
        assert!(compose_mask(1).is_empty());
        let two = compose_mask(2);
        assert!(!two.contains(0));
        assert!(two.contains(1));
        assert!(!two.contains(2));
        let four = compose_mask(4);
        assert_eq!(four.bits(), 0b1110);
    }

    #[test]
    fn the_note_says_composed_only_when_a_frame_was() {
        let none = note_text(0, 0, 0, 0);
        assert!(!none.contains("composed"), "{none}");
        assert_eq!(
            note_text(600, 1_000, 0b10, 0b1),
            "composed 600 (layer 1 into layer 0, 1000 pixels)"
        );
        assert_eq!(
            note_text(2, 7, 0b110, 0b1),
            "composed 2 (layers 1,2 into layer 0, 7 pixels)"
        );
    }

    #[test]
    fn the_verdict_line_with_the_note_keeps_its_parsable_prefix() {
        let reason = format!(
            "2 buffers on planes 31 (bottom,top); {}",
            note_text(1, 9, 2, 1)
        );
        let line = crate::record::verdict_line("two-planes", true, &reason);
        assert!(line.starts_with("VERDICT two-planes PASS "), "{line}");
        assert!(
            line.contains("composed 1 (layer 1 into layer 0, 9 pixels)"),
            "{line}"
        );
    }

    #[test]
    fn the_counters_reset_and_count() {
        reset();
        assert_eq!(COMPOSED.load(Ordering::Relaxed), 0);
        COMPOSED.fetch_add(3, Ordering::Relaxed);
        PIXELS.fetch_add(30, Ordering::Relaxed);
        BLENDED.fetch_or(2, Ordering::Relaxed);
        DESTINATIONS.fetch_or(1, Ordering::Relaxed);
        assert_eq!(COMPOSED.load(Ordering::Relaxed), 3);
        assert!(verdict_note().starts_with("composed 3 "));
        reset();
        assert_eq!(COMPOSED.load(Ordering::Relaxed), 0);
    }

    /// A plan of the planner over a one-plane output, with the bottom
    /// buffer engine-writable: the composition the scenarios check.
    fn planned(
        planes: u32,
        mask: LayerMask,
    ) -> (Vec<Layer>, Result<Plan, composition_core::PlanError>) {
        use composition_core::caps::{Capabilities, OutputCaps, PlaneCaps, PlaneKind};
        use composition_core::{presentation::Presentation, OutputId, PlaneId};
        let size = Size::new(64, 32);
        let mut caps = Capabilities::EMPTY;
        caps.outputs
            .push(OutputCaps {
                id: OutputId(1),
                size,
                ..OutputCaps::default()
            })
            .unwrap();
        for n in 0..planes {
            let mut plane = PlaneCaps {
                id: PlaneId(31 + n),
                kind: if n == 0 {
                    PlaneKind::Primary
                } else {
                    PlaneKind::Overlay
                },
                outputs: 1,
                blend_modes: BlendMode::Opaque.mask(),
                zpos: composition_core::caps::Zpos::Fixed(n as i32),
                ..PlaneCaps::default()
            };
            plane
                .formats
                .push(composition_core::caps::FormatModifier::linear(
                    PixelFormat::XRGB8888,
                ))
                .unwrap();
            caps.planes.push(plane).unwrap();
        }
        let mut presentation = Presentation::new();
        let info = |size| BufferInfo {
            size,
            format: PixelFormat::XRGB8888,
            modifier: composition_core::Modifier::LINEAR,
        };
        let top = Size::new(32, 16);
        presentation
            .register_with_flags(BufferId(1), info(size), BufferFlags::ENGINE_WRITABLE)
            .unwrap();
        presentation.register(BufferId(2), info(top)).unwrap();
        presentation.finish_write(BufferId(1)).unwrap();
        presentation.finish_write(BufferId(2)).unwrap();
        let layers = vec![
            Layer::new(
                BufferId(1),
                Rect::new(0, 0, 64, 32),
                Rect::new(0, 0, 64, 32),
                0,
            ),
            Layer::new(
                BufferId(2),
                Rect::new(0, 0, 32, 16),
                Rect::new(16, 8, 32, 16),
                1,
            ),
        ];
        let frame = Frame {
            output: OutputId(1),
            layers: &layers,
        };
        let plan = composition_core::planner::plan_with_mask(
            &frame,
            &caps,
            &presentation,
            composition_core::planner::SearchLimits::default(),
            mask,
            |_| composition_core::planner::Verdict::Accept,
        );
        (layers, plan)
    }

    #[test]
    fn a_one_plane_plan_with_the_mask_passes_the_composition_check() {
        let (layers, plan) = planned(1, compose_mask(2));
        let plan = plan.expect("composed plan");
        assert!(plan.composition().is_some());
        assert_eq!(check_composition("t", &layers, &plan), Vec::<String>::new());
        // Without the mask the frame does not fit one plane.
        let (_, refused) = planned(1, LayerMask::EMPTY);
        assert!(refused.is_err(), "{refused:?}");
    }

    #[test]
    fn the_composition_check_refuses_a_plan_without_one() {
        // Two planes: the planner takes planes first, even with the mask.
        let (layers, plan) = planned(2, compose_mask(2));
        let plan = plan.expect("plan on two planes");
        assert!(plan.composition().is_none());
        assert_eq!(plan.assignments().len(), 2);
        let failures = check_composition("t", &layers, &plan);
        assert_eq!(failures, vec!["t: the plan has no composition".to_string()]);
    }

    #[test]
    fn bench_options_parse_and_refuse() {
        let args = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        let o = parse_bench(&args("")).unwrap().unwrap();
        assert_eq!(o, BenchOptions::default());
        let o = parse_bench(&args(
            "--device /dev/dri/card1 --output 1024x768 --iterations 5 --soc fsl,imx8mp \
             --sizes 64x64,1920x120 --paths blend+sync,heap",
        ))
        .unwrap()
        .unwrap();
        assert_eq!(o.device, PathBuf::from("/dev/dri/card1"));
        assert_eq!(o.output, Some((1024, 768)));
        assert_eq!(o.iterations, 5);
        assert_eq!(o.soc.as_deref(), Some("fsl,imx8mp"));
        assert_eq!(o.sizes, vec![(64, 64), (1920, 120)]);
        assert_eq!(o.paths, vec![Path::BlendSync, Path::Heap]);
        assert_eq!(
            parse_bench(&args("")).unwrap().unwrap().paths,
            vec![Path::Blend, Path::BlendSync, Path::Heap]
        );
        assert!(parse_bench(&args("--paths heap")).unwrap().is_some());
        assert!(parse_bench(&args("--paths heap,bogus")).is_err());
        assert!(parse_bench(&args("--help")).unwrap().is_none());
        for bad in [
            "--iterations 0",
            "--iterations x",
            "--output 0x5",
            "--sizes 64x64,64x64",
            "--paths sync",
            "--soc",
            "extra",
        ] {
            assert!(parse_bench(&args(bad)).is_err(), "{bad}");
        }
        assert_eq!(soc_value("a b/c"), "a_b_c");
        assert_eq!(soc_value(""), "unknown");
        assert_eq!(
            soc_from_compatible(b"atmark,armadillo-x2\0fsl,imx8mp\0").as_deref(),
            Some("fsl,imx8mp")
        );
    }

    #[test]
    fn summary_min_median_max() {
        assert_eq!(summary(&mut []), None);
        assert_eq!(summary(&mut [5, 1, 3]), Some((1, 3, 5)));
        assert_eq!(summary(&mut [4, 1, 3, 2]), Some((1, 2, 4)));
        assert_eq!(summary(&mut [0, 0]), Some((1, 1, 1)));
    }

    #[test]
    fn utc_iso_dates() {
        assert_eq!(utc_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_iso(951_782_400), "2000-02-29T00:00:00Z");
        // 2026-12-24T10:00:00Z
        assert_eq!(utc_iso(1_798_106_400), "2026-12-24T10:00:00Z");
    }

    #[test]
    fn placement_clips_and_centres() {
        assert_eq!(placement((64, 64), (1920, 1080)), ((64, 64), (928, 508)));
        assert_eq!(placement((1920, 1080), (1024, 768)), ((1024, 768), (0, 0)));
        assert_eq!(placement((1920, 120), (1024, 768)), ((1024, 120), (0, 324)));
    }

    #[test]
    fn host_cases_cover_what_their_kind_says() {
        let output = (320, 240);
        let full = host_case(output, (64, 64), Kind::Premul100, 3).unwrap();
        assert_eq!(full.covered, 64 * 64);
        let quarter = host_case(output, (64, 64), Kind::Premul25, 3).unwrap();
        assert_eq!(quarter.covered, 64 * 16);
        let opaque = host_case(output, (400, 10), Kind::Opaque, 2).unwrap();
        assert_eq!((opaque.src, opaque.covered), ((320, 10), 320 * 10));
        assert!(full.ns.0 <= full.ns.1 && full.ns.1 <= full.ns.2 && full.ns.1 >= 1);
    }

    #[test]
    fn host_blend_writes_the_expected_pixels() {
        // Opaque: a copy. Premultiplied alpha 0x80 over the base: d*(1-a)+s.
        let ((w, h), pos) = placement((4, 4), (8, 8));
        let mut base = vec![BASE; 64];
        let mut overlay = vec![0u32; 16];
        fill_overlay(&mut overlay, 4, w, h, Kind::Opaque);
        let src = Surface {
            pixels: &overlay,
            width: 4,
            height: 4,
            stride: 4,
        };
        let mut dst = SurfaceMut {
            pixels: &mut base,
            width: 8,
            height: 8,
            stride: 8,
        };
        let n = blend_once(
            &mut dst,
            pos,
            &src,
            &bench_params(Kind::Opaque),
            &mut Vec::new(),
        );
        assert_eq!(n, Ok(16));
        assert_eq!(base[2 * 8 + 2], OPAQUE);
        assert_eq!(base[0], BASE);
    }

    #[test]
    fn lines_follow_the_v1_format() {
        let header = header_line(
            "2026-12-24T10:00:00Z",
            "fsl,imx8mp",
            (1920, 1080),
            PixelFormat::XRGB8888,
            100,
        );
        assert_eq!(
            header,
            "PRECOMPOSE-BENCH v1 date=2026-12-24T10:00:00Z soc=fsl,imx8mp output=1920x1080 \
             format=XR24 iterations=100"
        );
        let case = CaseResult {
            name: case_name((64, 64), Kind::Premul25, Path::BlendSync),
            dst: (64, 64),
            src: (64, 64),
            covered: 1024,
            path: Path::BlendSync,
            ns: (1, 2, 3),
        };
        assert_eq!(
            case_line(&case),
            "BENCH case=64x64-premul25-blend+sync dst=64x64 src=64x64 covered=1024 \
             path=blend+sync ns_min=1 ns_median=2 ns_max=3"
        );
        let heap = CaseResult {
            name: case_name((1920, 1080), Kind::Opaque, Path::Heap),
            dst: (1920, 1080),
            src: (1920, 1080),
            covered: 2073600,
            path: Path::Heap,
            ns: (1, 2, 3),
        };
        assert_eq!(
            case_line(&heap),
            "BENCH case=1920x1080-opaque-heap dst=1920x1080 src=1920x1080 covered=2073600 \
             path=heap ns_min=1 ns_median=2 ns_max=3"
        );
        assert_eq!(end_line(24), "BENCH-END cases=24");
    }

    /// A bench log made of host cases (real timings of the blend on host
    /// memory) in the v1 format, as `precompose-bench` prints it.
    fn canned_log() -> String {
        let output = (640, 360);
        let mut lines = vec![header_line(
            &utc_iso(1_798_106_400),
            "host-test",
            output,
            PixelFormat::XRGB8888,
            3,
        )];
        let mut n = 0;
        for size in [(64, 64), (256, 256), (1920, 120), (1920, 1080)] {
            for kind in Kind::ALL {
                // The heap case is real; the two mapped-buffer paths' lines
                // have the same shape: the summary accepts all path names.
                let heap = host_case(output, size, kind, 3).unwrap();
                assert_eq!(heap.path, Path::Heap);
                for path in [Path::Blend, Path::BlendSync] {
                    let mut mapped = heap.clone();
                    mapped.path = path;
                    mapped.name = case_name(size, kind, path);
                    lines.push(case_line(&mapped));
                    n += 1;
                }
                lines.push(case_line(&heap));
                n += 1;
            }
        }
        lines.push(end_line(n));
        lines.join("\n") + "\n"
    }

    #[test]
    fn a_canned_bench_log_is_accepted_by_the_summary_script() {
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../scripts/precompose-bench-summary.py");
        let dir = std::env::temp_dir().join(format!("precompose-bench-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("bench.log");
        std::fs::write(&log, canned_log()).unwrap();
        let out = std::process::Command::new("python3")
            .arg("-I")
            .arg(&script)
            .arg(&log)
            .output();
        let _ = std::fs::remove_dir_all(&dir);
        let out = match out {
            Ok(out) => out,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                eprintln!("python3 not found: summary check skipped");
                return;
            }
            Err(e) => panic!("python3: {e}"),
        };
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "exit {:?}: {}{stdout}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(stdout.contains("Verdict: OK, 36 cases"), "{stdout}");
        assert!(
            stdout.contains("| 64x64-premul25-blend+sync | 64x64 | 64x64 | 1024 |"),
            "{stdout}"
        );
        assert!(
            stdout.contains("| 64x64-premul25-heap | 64x64 | 64x64 | 1024 | heap |"),
            "{stdout}"
        );
    }
}
