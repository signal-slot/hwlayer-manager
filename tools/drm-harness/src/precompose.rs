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
//! `--blend-mode` ([`BlenderMode`], for measurements) selects the blender's
//! strategy, with a shadow of the output's size; `compose` records then end
//! with `mode= path=`.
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
//!   arithmetic from the cost of reading and writing a mapped buffer; or
//! - `path=shadow` (design §9.5, a cached shadow buffer plus copy): the
//!   same coverage map and `blend_once`, with the mapped overlay dumb
//!   buffer as the source, into a heap `Vec<u32>` shadow of the whole
//!   output (allocated once per case and filled from the mapped base,
//!   outside the timing), then a row-by-row copy of the overlay's
//!   destination rectangle from the shadow into the base dumb buffer,
//!   mapped once with no `DMA_BUF_IOCTL_SYNC` brackets. Each iteration
//!   reads the clock three times (before the blend, between blend and copy,
//!   after the copy) and the case prints three lines from the same
//!   iterations: `path=shadow-blend` (the blend into the shadow),
//!   `path=shadow-copy` (the copy into the mapping) and `path=shadow` (both,
//!   per iteration, not the sum of the two summaries). Their `covered` is
//!   the pixels the blend wrote, as on the other paths; the copy moves the
//!   whole destination rectangle (`dst`), which for `premul25` is more. After
//!   the timing the bench checks that the mapping equals the shadow over
//!   the rectangle.
//!
//! The default run prints, per case, `blend`, `blend+sync`, `heap`,
//! `shadow-blend`, `shadow-copy`, `shadow`. The header and the line shape
//! stay `PRECOMPOSE-BENCH v1`: the shadow paths only add `path=` values.
//!
//! Eight more paths are opt-in: only `--paths` selects them, so the default
//! run's lines, their order and their count stay as above.
//!
//! - `--paths shadow-heapsrc`: `path=shadow` with the overlay source in
//!   cacheable heap memory, a `Vec<u32>` copy of the overlay filled the same
//!   way (allocated and filled outside the timing), instead of the mapped
//!   overlay dumb buffer. Everything else is as for `path=shadow`: a heap
//!   shadow of the whole output filled from the mapped base, the copy of the
//!   destination rectangle into the base mapping, three clock reads per
//!   iteration, three lines from the same iterations
//!   (`path=shadow-heapsrc-blend`, `path=shadow-heapsrc-copy`,
//!   `path=shadow-heapsrc`), and the check after the timing that the mapping
//!   equals the shadow over the rectangle. Set against `path=shadow`, it
//!   separates reading the overlay from a mapping from the rest.
//! - `--paths shadow-refresh`: the cost of refreshing the shadow from the
//!   mapped base. Each iteration copies the overlay's destination rectangle
//!   row by row from the base mapping (a read from the mapping, no
//!   `DMA_BUF_IOCTL_SYNC` brackets) into a heap shadow of the whole output,
//!   allocated once outside the timing. One line, `path=shadow-refresh`;
//!   its `covered` is the pixels copied (the whole `dst` rectangle, for
//!   every kind, so `premul25` copies as much as `opaque`). After the timing
//!   the bench checks that the shadow equals the mapping over the rectangle.
//! - `--paths shadow-frame`: one whole pre-composed frame per iteration.
//!   Four clock reads: t0; the overlay's destination rectangle read from a
//!   mapped, unblended base into a heap shadow of the whole output; t1; the
//!   coverage map and `blend_once` of the mapped overlay into the shadow; t2;
//!   the rectangle copied from the shadow into the target mapping; t3. No
//!   `DMA_BUF_IOCTL_SYNC` brackets, as on the other shadow paths. Four lines
//!   from the same iterations, in this order: `path=shadow-frame-refresh`
//!   (t1-t0), `path=shadow-frame-blend` (t2-t1), `path=shadow-frame-copy`
//!   (t3-t2) and `path=shadow-frame` (t3-t0, per iteration, not the sum of
//!   the three summaries). `covered` is the pixels the blend wrote on all
//!   four, as for `shadow`; the refresh and the copy move the whole `dst`
//!   rectangle, which for `premul25` is more.
//! - `--paths shadow-frame-heapsrc`: the same with the overlay read from a
//!   heap copy, filled the same way outside the timing (as for
//!   `shadow-heapsrc`). Lines `path=shadow-frame-heapsrc-refresh`,
//!   `path=shadow-frame-heapsrc-blend`, `path=shadow-frame-heapsrc-copy`,
//!   `path=shadow-frame-heapsrc`.
//! - `--paths shadow-frame-copysrc`: `path=shadow-frame` with the overlay
//!   first copied out of its mapping (source option S3 of
//!   `docs/drm-blender-shadow-options.md` §7). Five clock reads: t0; the
//!   refresh, as for `shadow-frame`; t1; the overlay's pixels copied row by
//!   row from the mapped overlay into a heap buffer of the overlay's size; t2;
//!   the coverage map and `blend_once` of that heap buffer into the shadow;
//!   t3; the rectangle copied from the shadow into the target mapping; t4. No
//!   `DMA_BUF_IOCTL_SYNC` brackets. Five lines from the same iterations, in
//!   this order: `path=shadow-frame-copysrc-refresh` (t1-t0),
//!   `path=shadow-frame-copysrc-source` (t2-t1, the overlay copy),
//!   `path=shadow-frame-copysrc-blend` (t3-t2),
//!   `path=shadow-frame-copysrc-copy` (t4-t3) and
//!   `path=shadow-frame-copysrc` (t4-t0, per iteration, not the sum of the
//!   four summaries). `covered` is the pixels the blend wrote on all five; the
//!   overlay copy moves the whole overlay, as the refresh and the copy move
//!   the whole `dst` rectangle. The heap buffer is allocated once, outside the
//!   timing, and every word of it is then set to a value that no overlay
//!   holds, which touches its pages and drops any earlier content; after the
//!   timing it must equal the mapped overlay, or the case fails.
//! - `--paths map`: what [`DrmBlender`] pays in every blend of one operation
//!   to reach its dumb buffers, which the other paths leave out because they
//!   map once outside the timing. Each iteration maps the base, then the
//!   overlay (`map_dumb_buffer`: one `MAP_DUMB` ioctl and one `mmap` each),
//!   touches both mappings, then unmaps the overlay, then the base (the order
//!   of `DrmBlender`). The touch reads one word in every page that the
//!   overlay's pixels lie on, and writes one word (the base colour) in every
//!   page that the destination rectangle lies on, so that the page faults a
//!   blend would take fall in it. Four clock reads: t0; both maps; t1; the
//!   touch; t2; both unmaps; t3. Three lines from the same iterations, in
//!   this order: `path=map-unmap` ((t1-t0)+(t3-t2), the bare maps and
//!   unmaps), `path=map-touch` (t2-t1, the page faults plus the accesses
//!   themselves) and `path=map` (t3-t0). The unmap follows the touch, so it
//!   includes tearing down the touched pages. Nothing is blended: `covered`
//!   is the pixels of the `dst` rectangle, for every kind.
//! - `--paths direct`: a direct copy for opaque overlays. Each iteration
//!   writes `source | 0xFF000000` row by row over the destination rectangle
//!   into the base mapping, from the mapped overlay, both mapped once
//!   outside the timing, without loading the destination and without
//!   `DMA_BUF_IOCTL_SYNC` brackets. One line, `path=direct`, for the
//!   `opaque` kind only: the two translucent kinds need the destination, so
//!   they print no line. Before the timing the rectangle is filled with a
//!   value no blend writes; after it the case fails unless the rectangle
//!   equals the normal opaque blend, computed apart in heap memory.
//! - `--paths direct-heapsrc`: the same with the overlay read from a heap
//!   copy, filled the same way outside the timing. One line,
//!   `path=direct-heapsrc`, for the `opaque` kind only.
//!
//! The one-frame paths must never refresh from an earlier result, and the
//! base buffer is written by the blend and shadow paths of the same run. So a
//! run that selects one of them (and no other run) allocates one more dumb
//! buffer at the output size, fills it with the base colour, maps it once and
//! from then on only reads it: it is the refresh source. The copy goes to the
//! base buffer. This is like a double-buffered client whose producer's frame
//! stays intact, and no restore step sits between the timed iterations.
//! Before the timing the target's rectangle and the shadow are filled with a
//! value that is neither the base colour nor a blend result. After it the
//! case fails unless the target's rectangle equals one blend of the overlay
//! over the base colour, computed apart in heap memory (so a missed refresh
//! or copy, or a blend over an earlier premultiplied result, is refused), and
//! the refresh source still holds the base colour over the rectangle.
//!
//! Lines come in the order of `--paths`; with `--paths
//! blend,blend+sync,heap,shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc`
//! a case prints the six default lines and then `shadow-heapsrc-blend`,
//! `shadow-heapsrc-copy`, `shadow-heapsrc`, `shadow-refresh`, the four
//! `shadow-frame` lines and the four `shadow-frame-heapsrc` lines. With
//! `,shadow-frame-copysrc` added its five lines follow. With
//! `,map,direct,direct-heapsrc` added, `map-unmap`, `map-touch` and `map`
//! follow, and for `opaque` then `direct` and `direct-heapsrc`.
//!
//! `--gap-us N` (opt-in, at most one second) sleeps N microseconds before
//! every timed iteration of every selected path ([`Rounds`]), as a compositor
//! that blends once per frame leaves its core idle in between; what is timed
//! stays the same. The sleep ends right before the iteration's first clock
//! read, with no work of the bench in between: the untimed work of a case
//! (allocating, filling and mapping the buffers) comes before the first
//! sleep, storing the samples of an iteration before the next one, and the
//! pixel check after the last iteration. The header of such a log ends with
//! ` gap_us=N`. Without the option, or with 0, nothing sleeps and the header
//! has no such field.

use std::fs::OpenOptions;
use std::hint::black_box;
use std::os::fd::{AsFd, OwnedFd};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use composition_blend::{self as cb, CoverageMap, DstFormat, Params, SrcMode, Surface, SurfaceMut};
use composition_core::{
    BlendError, BlendMode, BlendOp, Blender, BufferFlags, BufferId, BufferInfo, Engine, Error,
    Frame, Layer, LayerMask, PixelFormat, Plan, Rect, Size, SubmissionId, ALPHA_OPAQUE,
};
use composition_drm::{BlendPaths, BlendStrategy, BufferLayout, Card, DrmBlender, ShadowSource};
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

/// `--blend-mode`: the strategy of the `--precompose` blender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlenderMode {
    InPlace,
    Direct,
    ShadowS1,
    ShadowS3,
}

impl BlenderMode {
    /// The option's values.
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "in-place" => Ok(Self::InPlace),
            "direct" => Ok(Self::Direct),
            "shadow-s1" => Ok(Self::ShadowS1),
            "shadow-s3" => Ok(Self::ShadowS3),
            other => Err(format!("--blend-mode: unknown mode {other}")),
        }
    }

    /// Short name, for the records.
    pub fn name(self) -> &'static str {
        match self {
            Self::InPlace => "in-place",
            Self::Direct => "direct",
            Self::ShadowS1 => "shadow-s1",
            Self::ShadowS3 => "shadow-s3",
        }
    }

    /// The shadow's capacity in pixels on an output of `size`: all of it
    /// under a shadow mode, 0 under the others.
    fn shadow_pixels(self, size: Size) -> usize {
        match self {
            Self::InPlace | Self::Direct => 0,
            Self::ShadowS1 | Self::ShadowS3 => size.width as usize * size.height as usize,
        }
    }

    fn strategy(self, size: Size) -> BlendStrategy {
        let capacity = self.shadow_pixels(size);
        match self {
            Self::InPlace => BlendStrategy::InPlace,
            Self::Direct => BlendStrategy::Direct,
            Self::ShadowS1 => BlendStrategy::Shadow {
                source: ShadowSource::Mapped,
                capacity,
            },
            Self::ShadowS3 => BlendStrategy::Shadow {
                source: ShadowSource::Copied,
                capacity,
            },
        }
    }

    /// The `blend_mode` record of a blender on an output of `size`.
    /// `heap_bytes` is the shadow and, under `shadow-s3`, the overlay copy.
    fn record(self, size: Size) -> Record {
        let pixels = self.shadow_pixels(size);
        let blocks = if self == Self::ShadowS3 { 2 } else { 1 };
        Record::new("blend_mode")
            .field("mode", self.name())
            .field("shadow_pixels", pixels)
            .field("heap_bytes", 4 * pixels * blocks)
    }
}

/// The names of the paths of [`path_mask`], by bit.
const PATHS: [&str; 4] = ["in-place", "direct", "shadow-s1", "shadow-s3"];

/// `paths` as bits in the order of [`PATHS`].
fn path_mask(paths: BlendPaths) -> usize {
    [
        paths.in_place(),
        paths.direct(),
        paths.shadow_s1(),
        paths.shadow_s3(),
    ]
    .iter()
    .enumerate()
    .fold(0, |mask, (bit, taken)| mask | usize::from(*taken) << bit)
}

/// The `path=` value of a mask: the names joined with `+`, or `-`.
fn path_text(mask: usize) -> String {
    let names: Vec<&str> = PATHS
        .iter()
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, name)| *name)
        .collect();
    if names.is_empty() {
        "-".into()
    } else {
        names.join("+")
    }
}

/// Composed commits since [`reset`], by the [`path_mask`] of their blends.
static PATH_FRAMES: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16];
/// Whether the `blend_mode` record was printed since [`reset`].
static MODE_SHOWN: AtomicBool = AtomicBool::new(false);

/// Starts the counts of [`verdict_note`] again; called before a scenario.
pub fn reset() {
    COMPOSED.store(0, Ordering::Relaxed);
    PIXELS.store(0, Ordering::Relaxed);
    BLENDED.store(0, Ordering::Relaxed);
    DESTINATIONS.store(0, Ordering::Relaxed);
    for frames in &PATH_FRAMES {
        frames.store(0, Ordering::Relaxed);
    }
    MODE_SHOWN.store(false, Ordering::Relaxed);
}

fn layers_text(mask: u32) -> String {
    let layers: Vec<u32> = (0..32).filter(|i| mask & (1 << i) != 0).collect();
    let noun = if layers.len() == 1 { "layer" } else { "layers" };
    format!("{noun} {}", list(layers.iter()))
}

/// What the `VERDICT` reason of a `--precompose` run adds: `composed N
/// (layer 1 into layer 0, P pixels)`, or `precompose: no composition, the
/// frames fit the planes` when nothing was composed (the word `composed`
/// appears only when a frame was). With `--blend-mode`, composed frames add
/// `; blend mode <mode> (<path> <frames>, ...)`.
pub fn verdict_note(mode: Option<BlenderMode>) -> String {
    let composed = COMPOSED.load(Ordering::Relaxed);
    let mut note = note_text(
        composed,
        PIXELS.load(Ordering::Relaxed),
        BLENDED.load(Ordering::Relaxed),
        DESTINATIONS.load(Ordering::Relaxed),
    );
    if let Some(mode) = mode.filter(|_| composed > 0) {
        let frames = std::array::from_fn(|i| PATH_FRAMES[i].load(Ordering::Relaxed));
        note.push_str(&mode_text(mode, &frames));
    }
    note
}

/// The blend mode part of the note: the frames of each `path=` value that
/// occurred, `-` (the engine did not blend) last.
fn mode_text(mode: BlenderMode, frames: &[u64; 16]) -> String {
    let paths: Vec<String> = (1..frames.len())
        .chain([0])
        .filter(|&mask| frames[mask] > 0)
        .map(|mask| format!("{} {}", path_text(mask), frames[mask]))
        .collect();
    format!("; blend mode {} ({})", mode.name(), paths.join(", "))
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
    /// [`path_mask`] of the paths of all its blends.
    paths: usize,
}

impl Blender for Timed<'_> {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        let start = now_ns();
        let result = self.inner.blend(dst, ops);
        self.ns += now_ns().saturating_sub(start);
        self.blends += 1;
        self.paths |= path_mask(self.inner.last_paths());
        if let Ok(pixels) = result {
            self.pixels += u64::from(pixels);
        }
        result
    }
}

/// The `--precompose` state of a session: its blender.
#[derive(Debug)]
pub struct Precompose {
    blender: DrmBlender,
    /// `--blend-mode`; `None` without the option, which blends in place.
    mode: Option<BlenderMode>,
}

impl Precompose {
    /// No buffer bound yet, on an output of `size`. With a `mode` the
    /// blender's strategy is set here, before any blend, and the first call
    /// since [`reset`] prints the `blend_mode` record.
    pub fn new(mode: Option<BlenderMode>, size: Size) -> Result<Self, String> {
        let mut blender = DrmBlender::new();
        if let Some(mode) = mode {
            blender
                .set_strategy(mode.strategy(size))
                .map_err(|e| format!("--blend-mode {}: {e}", mode.name()))?;
            if !MODE_SHOWN.swap(true, Ordering::Relaxed) {
                mode.record(size).emit();
            }
        }
        Ok(Self { blender, mode })
    }

    /// The `--blend-mode` the blender was made with.
    pub fn mode(&self) -> Option<BlenderMode> {
        self.mode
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
    /// blended), and the result, then with `--blend-mode` the mode and the
    /// paths the blender took; a successful one counts for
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
            paths: 0,
        };
        let result = engine.commit_with_blender(frame, plan, Some(&mut timed));
        let destination = composition.destination_layer();
        let blended: u32 = composition
            .sources()
            .iter()
            .fold(0, |mask, s| mask | 1 << s.layer);
        let blended_layers: Vec<usize> = composition.sources().iter().map(|s| s.layer).collect();
        ComposeRecord {
            submission: result.map_or("-".to_string(), |s| s.0.to_string()),
            destination,
            destination_buffer: frame
                .layers
                .get(destination)
                .map_or("-".to_string(), |l| l.buffer.0.to_string()),
            blended: list(blended_layers.iter()),
            pixels: timed.pixels,
            blend_us: if timed.blends > 0 {
                (timed.ns / 1000).to_string()
            } else {
                "-".to_string()
            },
            result: match &result {
                Ok(_) => "ok".to_string(),
                Err(e) => describe(e).replace(' ', ""),
            },
            mode: self.mode.map(|mode| (mode, timed.paths)),
        }
        .record()
        .emit();
        if result.is_ok() {
            COMPOSED.fetch_add(1, Ordering::Relaxed);
            PIXELS.fetch_add(timed.pixels, Ordering::Relaxed);
            BLENDED.fetch_or(blended, Ordering::Relaxed);
            DESTINATIONS.fetch_or(1 << destination, Ordering::Relaxed);
            PATH_FRAMES[timed.paths].fetch_add(1, Ordering::Relaxed);
        }
        result
    }
}

/// The fields of a `compose` record.
struct ComposeRecord {
    submission: String,
    destination: usize,
    destination_buffer: String,
    blended: String,
    pixels: u64,
    blend_us: String,
    result: String,
    /// With `--blend-mode`: the mode and the [`path_mask`] of the blends.
    mode: Option<(BlenderMode, usize)>,
}

impl ComposeRecord {
    fn record(&self) -> Record {
        Record::new("compose")
            .field("submission", &self.submission)
            .field("destination", self.destination)
            .field("destination_buffer", &self.destination_buffer)
            .field("blended", &self.blended)
            .field("pixels", self.pixels)
            .field("blend_us", &self.blend_us)
            .field("result", &self.result)
            .field_opt("mode", self.mode.map(|(mode, _)| mode.name()))
            .field_opt("path", self.mode.map(|(_, paths)| path_text(paths)))
    }
}

// ---------------------------------------------------------------- bench

/// Default timed iterations per case.
pub const BENCH_ITERATIONS: u32 = 100;
/// Most iterations per case.
pub const BENCH_MAX_ITERATIONS: u32 = 100_000;
/// Longest `--gap-us`: one second.
pub const BENCH_MAX_GAP_US: u32 = 1_000_000;
/// Default overlay sizes (clipped to the output).
pub const BENCH_SIZES: [(u32, u32); 4] = [(64, 64), (256, 256), (1920, 120), (1920, 1080)];

/// A premultiplied, half-transparent overlay pixel: alpha 0x80 and colour
/// channels at most the alpha.
const TRANSLUCENT: u32 = 0x8080_4020;
/// An opaque overlay pixel (red).
const OPAQUE: u32 = 0xFFFF_0000;
/// The base's colour (blue).
const BASE: u32 = 0xFF00_2080;
/// What the one-frame paths fill the target rectangle and the shadow with
/// before the timing, `shadow-frame-copysrc` its heap overlay too, and the
/// direct paths the target rectangle: neither [`BASE`] nor a result of any
/// [`Kind`]'s blend nor a pixel of any [`Kind`]'s overlay.
const UNWRITTEN: u32 = 0x5A5A_5A5A;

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
    /// The blend part of [`Path::Shadow`]: into the cached heap shadow.
    ShadowBlend,
    /// The copy part of [`Path::Shadow`]: the destination rectangle from the
    /// shadow into the mapped base.
    ShadowCopy,
    /// Blend into a cached heap shadow plus the copy into the mapped base,
    /// timed together in each iteration.
    Shadow,
    /// Opt-in: the blend part of [`Path::ShadowHeapsrc`].
    ShadowHeapsrcBlend,
    /// Opt-in: the copy part of [`Path::ShadowHeapsrc`].
    ShadowHeapsrcCopy,
    /// Opt-in: [`Path::Shadow`] with the overlay source in a heap copy
    /// (cacheable memory) instead of the mapped overlay dumb buffer.
    ShadowHeapsrc,
    /// Opt-in: the refresh of the shadow from the mapped base, the
    /// destination rectangle read from the mapping into the heap shadow.
    ShadowRefresh,
    /// Opt-in: the refresh part of [`Path::ShadowFrame`].
    ShadowFrameRefresh,
    /// Opt-in: the blend part of [`Path::ShadowFrame`].
    ShadowFrameBlend,
    /// Opt-in: the copy part of [`Path::ShadowFrame`].
    ShadowFrameCopy,
    /// Opt-in: one whole pre-composed frame, the refresh of the shadow from
    /// a mapped base that is never written, the blend and the copy into the
    /// target mapping, timed together in each iteration.
    ShadowFrame,
    /// Opt-in: the refresh part of [`Path::ShadowFrameHeapsrc`].
    ShadowFrameHeapsrcRefresh,
    /// Opt-in: the blend part of [`Path::ShadowFrameHeapsrc`].
    ShadowFrameHeapsrcBlend,
    /// Opt-in: the copy part of [`Path::ShadowFrameHeapsrc`].
    ShadowFrameHeapsrcCopy,
    /// Opt-in: [`Path::ShadowFrame`] with the overlay source in a heap copy.
    ShadowFrameHeapsrc,
    /// Opt-in: the refresh part of [`Path::ShadowFrameCopysrc`].
    ShadowFrameCopysrcRefresh,
    /// Opt-in: the overlay copy of [`Path::ShadowFrameCopysrc`], from the
    /// mapped overlay into a heap buffer.
    ShadowFrameCopysrcSource,
    /// Opt-in: the blend part of [`Path::ShadowFrameCopysrc`].
    ShadowFrameCopysrcBlend,
    /// Opt-in: the copy part of [`Path::ShadowFrameCopysrc`], from the shadow
    /// into the target mapping.
    ShadowFrameCopysrcCopy,
    /// Opt-in: [`Path::ShadowFrame`] with the mapped overlay copied into a
    /// heap buffer in each iteration, and blended from there.
    ShadowFrameCopysrc,
    /// Opt-in: the maps and unmaps of [`Path::Map`], without the touch.
    MapUnmap,
    /// Opt-in: the touch part of [`Path::Map`], one word per page.
    MapTouch,
    /// Opt-in: the base and the overlay mapped, touched and unmapped in each
    /// iteration, as [`DrmBlender`] maps the dumb buffers of one operation.
    Map,
    /// Opt-in, [`Kind::Opaque`] only: `source | 0xFF000000` written over the
    /// rectangle of the mapped base, the destination never loaded.
    Direct,
    /// Opt-in: [`Path::Direct`] with the overlay source in a heap copy.
    DirectHeapsrc,
}

impl Path {
    /// All paths, in the order the bench prints them.
    pub const ALL: [Path; 6] = [
        Path::Blend,
        Path::BlendSync,
        Path::Heap,
        Path::ShadowBlend,
        Path::ShadowCopy,
        Path::Shadow,
    ];
    /// The three lines of one shadow measurement, in their order.
    pub const SHADOW: [Path; 3] = [Path::ShadowBlend, Path::ShadowCopy, Path::Shadow];
    /// The three lines of one `shadow-heapsrc` measurement, in their order.
    pub const SHADOW_HEAPSRC: [Path; 3] = [
        Path::ShadowHeapsrcBlend,
        Path::ShadowHeapsrcCopy,
        Path::ShadowHeapsrc,
    ];
    /// The four lines of one `shadow-frame` measurement, in their order.
    pub const SHADOW_FRAME: [Path; 4] = [
        Path::ShadowFrameRefresh,
        Path::ShadowFrameBlend,
        Path::ShadowFrameCopy,
        Path::ShadowFrame,
    ];
    /// The four lines of one `shadow-frame-heapsrc` measurement, in their
    /// order.
    pub const SHADOW_FRAME_HEAPSRC: [Path; 4] = [
        Path::ShadowFrameHeapsrcRefresh,
        Path::ShadowFrameHeapsrcBlend,
        Path::ShadowFrameHeapsrcCopy,
        Path::ShadowFrameHeapsrc,
    ];
    /// The five lines of one `shadow-frame-copysrc` measurement, in their
    /// order.
    pub const SHADOW_FRAME_COPYSRC: [Path; 5] = [
        Path::ShadowFrameCopysrcRefresh,
        Path::ShadowFrameCopysrcSource,
        Path::ShadowFrameCopysrcBlend,
        Path::ShadowFrameCopysrcCopy,
        Path::ShadowFrameCopysrc,
    ];
    /// The three lines of one `map` measurement, in their order.
    pub const MAP: [Path; 3] = [Path::MapUnmap, Path::MapTouch, Path::Map];

    fn name(self) -> &'static str {
        match self {
            Path::Blend => "blend",
            Path::BlendSync => "blend+sync",
            Path::Heap => "heap",
            Path::ShadowBlend => "shadow-blend",
            Path::ShadowCopy => "shadow-copy",
            Path::Shadow => "shadow",
            Path::ShadowHeapsrcBlend => "shadow-heapsrc-blend",
            Path::ShadowHeapsrcCopy => "shadow-heapsrc-copy",
            Path::ShadowHeapsrc => "shadow-heapsrc",
            Path::ShadowRefresh => "shadow-refresh",
            Path::ShadowFrameRefresh => "shadow-frame-refresh",
            Path::ShadowFrameBlend => "shadow-frame-blend",
            Path::ShadowFrameCopy => "shadow-frame-copy",
            Path::ShadowFrame => "shadow-frame",
            Path::ShadowFrameHeapsrcRefresh => "shadow-frame-heapsrc-refresh",
            Path::ShadowFrameHeapsrcBlend => "shadow-frame-heapsrc-blend",
            Path::ShadowFrameHeapsrcCopy => "shadow-frame-heapsrc-copy",
            Path::ShadowFrameHeapsrc => "shadow-frame-heapsrc",
            Path::ShadowFrameCopysrcRefresh => "shadow-frame-copysrc-refresh",
            Path::ShadowFrameCopysrcSource => "shadow-frame-copysrc-source",
            Path::ShadowFrameCopysrcBlend => "shadow-frame-copysrc-blend",
            Path::ShadowFrameCopysrcCopy => "shadow-frame-copysrc-copy",
            Path::ShadowFrameCopysrc => "shadow-frame-copysrc",
            Path::MapUnmap => "map-unmap",
            Path::MapTouch => "map-touch",
            Path::Map => "map",
            Path::Direct => "direct",
            Path::DirectHeapsrc => "direct-heapsrc",
        }
    }

    /// Whether the path has a line for `kind`: the direct copies are for the
    /// opaque kind only, every other path runs all of them.
    fn runs(self, kind: Kind) -> bool {
        !matches!(self, Path::Direct | Path::DirectHeapsrc) || kind == Kind::Opaque
    }

    /// Whether the path refreshes from the unblended base, the extra buffer
    /// only the one-frame paths need.
    fn needs_unblended_base(self) -> bool {
        Path::SHADOW_FRAME.contains(&self)
            || Path::SHADOW_FRAME_HEAPSRC.contains(&self)
            || Path::SHADOW_FRAME_COPYSRC.contains(&self)
    }

    /// The paths a `--paths` item selects: `shadow` and `shadow-heapsrc`
    /// select their three lines, `shadow-frame` and `shadow-frame-heapsrc`
    /// their four, `shadow-frame-copysrc` its five, `map` its three (they come
    /// from the same iterations); the parts (`shadow-blend`, `shadow-copy`, `shadow-heapsrc-blend`,
    /// `shadow-frame-refresh`, `map-touch` and so on) are not selectable
    /// alone.
    fn parse_selection(text: &str) -> Option<&'static [Path]> {
        match text {
            "blend" => Some(&[Path::Blend]),
            "blend+sync" => Some(&[Path::BlendSync]),
            "heap" => Some(&[Path::Heap]),
            "shadow" => Some(&Path::SHADOW),
            "shadow-heapsrc" => Some(&Path::SHADOW_HEAPSRC),
            "shadow-refresh" => Some(&[Path::ShadowRefresh]),
            "shadow-frame" => Some(&Path::SHADOW_FRAME),
            "shadow-frame-heapsrc" => Some(&Path::SHADOW_FRAME_HEAPSRC),
            "shadow-frame-copysrc" => Some(&Path::SHADOW_FRAME_COPYSRC),
            "map" => Some(&Path::MAP),
            "direct" => Some(&[Path::Direct]),
            "direct-heapsrc" => Some(&[Path::DirectHeapsrc]),
            _ => None,
        }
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

/// How the timed iterations of a case run: how many, and the idle gap before
/// each (0: back to back).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rounds {
    /// Timed iterations.
    pub iterations: u32,
    /// Microseconds slept before each iteration, outside the timing.
    pub gap_us: u32,
}

impl Rounds {
    /// The iteration numbers. Each is handed out after the gap, so a loop
    /// body that starts with a clock read times nothing of the sleep and has
    /// nothing between the two.
    fn paced(self) -> impl Iterator<Item = u32> {
        (0..self.iterations).inspect(move |_| {
            if self.gap_us > 0 {
                std::thread::sleep(Duration::from_micros(self.gap_us.into()));
            }
        })
    }

    /// An empty sample vector with room for every iteration.
    fn samples(self) -> Vec<u64> {
        Vec::with_capacity(self.iterations as usize)
    }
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
    /// Microseconds slept before each timed iteration; 0 for back to back.
    pub gap_us: u32,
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
            gap_us: 0,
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
         \x20      [--paths <blend,blend+sync,heap,shadow,shadow-heapsrc,shadow-refresh,\n\
         \x20               shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc,\n\
         \x20               map,direct,direct-heapsrc>]\n\
         \x20      [--gap-us <N>]\n\
         \n\
         Times the CPU pre-composition blend (docs/precomposition-design.md section 9):\n\
         overlays of each size (clipped to the output, centred), as opaque XRGB8888, as\n\
         premultiplied translucent ARGB8888 covering all rows and covering the top quarter,\n\
         blended over a dumb buffer at the output size. path=blend times the coverage map\n\
         and the blend on dumb buffers mapped once; path=blend+sync times DrmBlender over\n\
         the same buffers exported as DMA-BUFs (sync brackets included); path=heap is the\n\
         control case, the same blend over ordinary heap memory (no mapped buffer).\n\
         path=shadow blends the mapped overlay into a cached heap shadow of the output, then\n\
         copies the overlay's rectangle row by row into the base dumb buffer, mapped once,\n\
         no sync brackets; it prints three lines from the same iterations: path=shadow-blend\n\
         (the blend), path=shadow-copy (the copy) and path=shadow (both). CLOCK_MONOTONIC.\n\
         Per case the lines come in the order blend, blend+sync, heap, shadow-blend,\n\
         shadow-copy, shadow.\n\
         Opt-in, only with --paths (never in the default run): shadow-heapsrc is path=shadow\n\
         with the overlay source in a heap copy (cacheable memory) instead of the mapped\n\
         overlay; it prints path=shadow-heapsrc-blend, path=shadow-heapsrc-copy and\n\
         path=shadow-heapsrc from the same iterations. shadow-refresh times the refresh of\n\
         the shadow from the mapping: the overlay's rectangle read row by row from the base\n\
         dumb buffer, mapped once, into a heap shadow; covered= is the pixels copied.\n\
         shadow-frame times one whole frame per iteration: the overlay's rectangle read from\n\
         an unblended mapped base into a heap shadow, the blend of the mapped overlay into\n\
         the shadow, and the copy of the rectangle into the base dumb buffer, no sync\n\
         brackets; it prints path=shadow-frame-refresh, path=shadow-frame-blend,\n\
         path=shadow-frame-copy and path=shadow-frame (all three) from the same iterations.\n\
         shadow-frame-heapsrc is the same with the overlay in a heap copy; its lines are\n\
         path=shadow-frame-heapsrc-refresh, -blend, -copy and path=shadow-frame-heapsrc.\n\
         shadow-frame-copysrc is shadow-frame with the mapped overlay first copied row by row\n\
         into a heap buffer, inside the timing, and blended from there: refresh, overlay\n\
         copy, blend, copy. It prints five lines from the same iterations:\n\
         path=shadow-frame-copysrc-refresh, -source (the overlay copy), -blend, -copy and\n\
         path=shadow-frame-copysrc (all four parts). The heap buffer is allocated and\n\
         cleared once, outside the timing.\n\
         On these thirteen lines covered= is the pixels the blend wrote; refresh and copy move\n\
         the whole rectangle. The unblended base is one more dumb buffer at the output size,\n\
         allocated only for these three paths, filled once and then only read, so no iteration\n\
         blends over an earlier result; the pixels are checked after the timing.\n\
         map times what DrmBlender adds to every blend by mapping its dumb buffers again:\n\
         per iteration it maps the base, then the overlay, touches both, then unmaps the\n\
         overlay, then the base. It prints three lines from the same iterations:\n\
         path=map-unmap is the two maps plus the two unmaps, without the touch;\n\
         path=map-touch is the touch alone: one word read in each page of the overlay's\n\
         pixels and one word written in each page of its rectangle in the base, that is the\n\
         page faults plus these accesses; path=map is all of it. Nothing is blended;\n\
         covered= is the pixels of the rectangle.\n\
         direct copies an opaque overlay straight into the base: source | 0xFF000000 written\n\
         row by row over the rectangle, the destination never loaded, both buffers mapped\n\
         once, no sync brackets. direct-heapsrc is the same with the overlay in a heap copy.\n\
         One line each, path=direct and path=direct-heapsrc, for the opaque overlays only;\n\
         the premultiplied ones print no line. After the timing the pixels are checked\n\
         against the normal opaque blend.\n\
         Lines come in the order of --paths.\n\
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
         \x20 --paths <LIST>       blend, blend+sync, heap, shadow (its three lines),\n\
         \x20                      shadow-heapsrc (its three lines), shadow-refresh, shadow-frame\n\
         \x20                      (its four lines), shadow-frame-heapsrc (its four lines),\n\
         \x20                      shadow-frame-copysrc (its five lines), map (its three lines),\n\
         \x20                      direct, direct-heapsrc, or a comma list\n\
         \x20                      [default: blend,blend+sync,heap,shadow]\n\
         \x20 --gap-us <N>         opt-in: sleep N microseconds before each timed iteration, outside\n\
         \x20                      the timed interval, on every selected path, so that no\n\
         \x20                      iteration starts right after the one before; the header then\n\
         \x20                      ends with gap_us=N [default: 0, back to back; at most\n\
         \x20                      {BENCH_MAX_GAP_US}]\n\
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
            "--gap-us" => {
                let text = value(key)?;
                let n: u32 = text
                    .parse()
                    .map_err(|_| format!("precompose-bench: --gap-us: not a number: {text}"))?;
                if n > BENCH_MAX_GAP_US {
                    return Err(format!(
                        "precompose-bench: --gap-us must be at most {BENCH_MAX_GAP_US} (one second)"
                    ));
                }
                o.gap_us = n;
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
                    let selected = Path::parse_selection(p)
                        .ok_or_else(|| format!("precompose-bench: --paths: unknown path {p}"))?;
                    for &path in selected {
                        if !paths.contains(&path) {
                            paths.push(path);
                        }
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

/// The `PRECOMPOSE-BENCH v1` header line. A paced run has one more field at
/// its end, `gap_us=`; a back-to-back run has none.
pub fn header_line(
    date: &str,
    soc: &str,
    output: (u32, u32),
    format: PixelFormat,
    rounds: Rounds,
) -> String {
    let mut line = format!(
        "PRECOMPOSE-BENCH v1 date={date} soc={soc} output={}x{} format={} iterations={}",
        output.0,
        output.1,
        crate::session::fourcc(format),
        rounds.iterations
    );
    if rounds.gap_us > 0 {
        line.push_str(&format!(" gap_us={}", rounds.gap_us));
    }
    line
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

/// Times the calls of `once` that `rounds` asks for; `once` returns the
/// pixels written. Returns the pixels of the first call and the per-call
/// nanoseconds.
fn time_blends<E>(
    rounds: Rounds,
    mut once: impl FnMut() -> Result<u32, E>,
) -> Result<(u64, Vec<u64>), E> {
    let mut covered = 0u64;
    let mut samples = rounds.samples();
    for i in rounds.paced() {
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
    rounds: Rounds,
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
    let (covered, mut samples) = time_blends(rounds, || {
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

/// Copies the `size` rectangle at `pos` from `shadow` (rows of
/// `shadow_stride` words) into `dst`, the bytes of a mapping whose rows are
/// `pitch` bytes apart, row by row with `copy_from_slice`. The caller
/// guarantees the rectangle lies inside both.
pub fn copy_rect(
    shadow: &[u32],
    shadow_stride: usize,
    dst: &mut [u8],
    pitch: usize,
    pos: (u32, u32),
    size: (u32, u32),
) {
    let (x, w) = (pos.0 as usize, size.0 as usize);
    for y in pos.1 as usize..(pos.1 + size.1) as usize {
        let row = &shadow[y * shadow_stride + x..y * shadow_stride + x + w];
        let at = y * pitch + x * 4;
        dst[at..at + w * 4].copy_from_slice(bytemuck::cast_slice(row));
    }
}

/// Whether `dst` (rows `pitch` bytes apart) equals `shadow` (rows of
/// `shadow_stride` words) over the `size` rectangle at `pos`.
pub fn rect_matches(
    shadow: &[u32],
    shadow_stride: usize,
    dst: &[u8],
    pitch: usize,
    pos: (u32, u32),
    size: (u32, u32),
) -> bool {
    let (x, w) = (pos.0 as usize, size.0 as usize);
    (pos.1 as usize..(pos.1 + size.1) as usize).all(|y| {
        let row = &shadow[y * shadow_stride + x..y * shadow_stride + x + w];
        let at = y * pitch + x * 4;
        dst[at..at + w * 4] == *bytemuck::cast_slice::<u32, u8>(row)
    })
}

/// `path=shadow` (or `path=shadow-heapsrc`) of one case: `src` (the
/// overlay, `kind`'s of the clipped `size`; the mapped overlay for
/// `shadow`, a heap copy for `shadow-heapsrc`) blended into a heap shadow of
/// the whole `output`, then the overlay's rectangle copied into `base`, the
/// base's mapping (rows `pitch` bytes apart). The shadow is allocated and
/// filled from `base` once, outside the timing, and reused by every
/// iteration. Returns the results of `lines` (the blend, the copy and both:
/// [`Path::SHADOW`] or [`Path::SHADOW_HEAPSRC`]), in that order, all from
/// the same iterations; refuses a case whose blend wrote no pixel or whose
/// `base` differs from the shadow over the rectangle afterwards.
#[allow(clippy::too_many_arguments)]
pub fn shadow_case(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    rounds: Rounds,
    src: &Surface,
    base: &mut [u8],
    pitch: usize,
    lines: [Path; 3],
) -> Result<[CaseResult; 3], String> {
    let ((w, h), pos) = placement(size, output);
    let width = output.0 as usize;
    let row_bytes = width * 4;
    if pitch < row_bytes || base.len() < pitch * (output.1 as usize).saturating_sub(1) + row_bytes {
        return Err("the base mapping is smaller than the output".into());
    }
    let mut shadow = vec![0u32; width * output.1 as usize];
    for (y, row) in shadow.chunks_exact_mut(width).enumerate() {
        bytemuck::cast_slice_mut::<u32, u8>(row)
            .copy_from_slice(&base[y * pitch..y * pitch + row_bytes]);
    }
    let params = bench_params(kind);
    let mut words = Vec::new();
    let mut covered = 0u64;
    let mut samples: [Vec<u64>; 3] = std::array::from_fn(|_| rounds.samples());
    for i in rounds.paced() {
        let t0 = now_ns();
        let pixels = {
            let mut dst = SurfaceMut {
                pixels: &mut shadow,
                width: output.0,
                height: output.1,
                stride: output.0,
            };
            blend_once(&mut dst, pos, src, &params, &mut words)
                .map_err(|e| format!("blend: {e:?}"))?
        };
        let t1 = now_ns();
        copy_rect(&shadow, width, base, pitch, pos, (w, h));
        let t2 = now_ns();
        samples[0].push(t1.saturating_sub(t0));
        samples[1].push(t2.saturating_sub(t1));
        samples[2].push(t2.saturating_sub(t0));
        if i == 0 {
            covered = u64::from(pixels);
        }
    }
    let name = case_name(size, kind, lines[2]);
    if covered == 0 {
        return Err(format!("{name}: the blend wrote no pixel"));
    }
    if !rect_matches(&shadow, width, base, pitch, pos, (w, h)) {
        return Err(format!("{name}: the mapping differs from the shadow"));
    }
    let mut results = Vec::with_capacity(3);
    for (path, samples) in lines.into_iter().zip(samples.iter_mut()) {
        results.push(CaseResult {
            name: case_name(size, kind, path),
            dst: (w, h),
            src: (w, h),
            covered,
            path,
            ns: summary(samples).ok_or("no samples")?,
        });
    }
    results
        .try_into()
        .map_err(|_| "three shadow results".to_string())
}

/// [`shadow_case`] on host memory: the overlay and a stand-in for the
/// mapping (rows `pitch` bytes apart, filled with the base colour) in heap
/// vectors, the results named after `lines`. Returns the results and the
/// stand-in after the run. With [`Path::SHADOW_HEAPSRC`] this is the whole
/// of `path=shadow-heapsrc` but for the base being a real mapping.
#[cfg(test)]
fn host_shadow_case(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    rounds: Rounds,
    pitch: usize,
    lines: [Path; 3],
) -> Result<([CaseResult; 3], Vec<u8>), String> {
    let ((w, h), _) = placement(size, output);
    let mut overlay = vec![0u32; w as usize * h as usize];
    fill_overlay(&mut overlay, w as usize, w, h, kind);
    let src = Surface {
        pixels: &overlay,
        width: w,
        height: h,
        stride: w,
    };
    let mut base = vec![0u8; pitch * output.1 as usize];
    for row in base.chunks_exact_mut(pitch) {
        let used = (output.0 as usize * 4).min(pitch);
        for px in row[..used].chunks_exact_mut(4) {
            px.copy_from_slice(&BASE.to_ne_bytes());
        }
    }
    let results = shadow_case(output, size, kind, rounds, &src, &mut base, pitch, lines)?;
    Ok((results, base))
}

/// Copies the `size` rectangle at `pos` from `src`, the bytes of a mapping
/// whose rows are `pitch` bytes apart, into `shadow` (rows of
/// `shadow_stride` words), row by row with `copy_from_slice`: the reverse of
/// [`copy_rect`]. The caller guarantees the rectangle lies inside both.
pub fn read_rect(
    src: &[u8],
    pitch: usize,
    shadow: &mut [u32],
    shadow_stride: usize,
    pos: (u32, u32),
    size: (u32, u32),
) {
    let (x, w) = (pos.0 as usize, size.0 as usize);
    for y in pos.1 as usize..(pos.1 + size.1) as usize {
        let row = &mut shadow[y * shadow_stride + x..y * shadow_stride + x + w];
        let at = y * pitch + x * 4;
        bytemuck::cast_slice_mut::<u32, u8>(row).copy_from_slice(&src[at..at + w * 4]);
    }
}

/// `path=shadow-refresh` of one case: the overlay's destination rectangle
/// (`size` clipped and centred on `output`) read from `base`, the base's
/// mapping (rows `pitch` bytes apart), into a heap shadow of the whole
/// output, as a shadow is refreshed after something else wrote the
/// mapping. The shadow is allocated once, outside the timing; each
/// iteration copies the rectangle. `covered` is the pixels copied (the whole
/// rectangle, whatever `kind`); refuses a case whose shadow differs from
/// `base` over the rectangle afterwards.
pub fn refresh_case(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    rounds: Rounds,
    base: &[u8],
    pitch: usize,
) -> Result<CaseResult, String> {
    let ((w, h), pos) = placement(size, output);
    let width = output.0 as usize;
    if pitch < width * 4 || base.len() < pitch * (output.1 as usize).saturating_sub(1) + width * 4 {
        return Err("the base mapping is smaller than the output".into());
    }
    let mut shadow = vec![0u32; width * output.1 as usize];
    let pixels = w * h;
    let (covered, mut samples) = time_blends(rounds, || {
        read_rect(base, pitch, &mut shadow, width, pos, (w, h));
        Ok::<u32, String>(pixels)
    })?;
    let name = case_name(size, kind, Path::ShadowRefresh);
    if !rect_matches(&shadow, width, base, pitch, pos, (w, h)) {
        return Err(format!("{name}: the shadow differs from the mapping"));
    }
    Ok(CaseResult {
        name,
        dst: (w, h),
        src: (w, h),
        covered,
        path: Path::ShadowRefresh,
        ns: summary(&mut samples).ok_or("no samples")?,
    })
}

/// Checks the buffers after a one-frame case: `source` still holds [`BASE`]
/// over the overlay's rectangle, and `target` holds there exactly one blend
/// of `src` over [`BASE`], computed here in heap memory. A target blended
/// more than once with a premultiplied overlay therefore fails.
#[allow(clippy::too_many_arguments)]
fn check_frame(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    src: &Surface,
    source: &[u8],
    source_pitch: usize,
    target: &[u8],
    target_pitch: usize,
) -> Result<(), String> {
    let (clipped, pos) = placement(size, output);
    let width = output.0 as usize;
    let base = vec![BASE; width * output.1 as usize];
    if !rect_matches(&base, width, source, source_pitch, pos, clipped) {
        return Err("the refresh source no longer holds the base colour".into());
    }
    check_one_blend(output, size, kind, src, target, target_pitch)
}

/// Checks that `target` (rows `pitch` bytes apart) holds, over the overlay's
/// rectangle, exactly one blend of `src` over [`BASE`], computed here in heap
/// memory.
fn check_one_blend(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    src: &Surface,
    target: &[u8],
    pitch: usize,
) -> Result<(), String> {
    let (clipped, pos) = placement(size, output);
    let width = output.0 as usize;
    let mut expected = vec![BASE; width * output.1 as usize];
    let mut dst = SurfaceMut {
        pixels: &mut expected,
        width: output.0,
        height: output.1,
        stride: output.0,
    };
    blend_once(&mut dst, pos, src, &bench_params(kind), &mut Vec::new())
        .map_err(|e| format!("blend: {e:?}"))?;
    if !rect_matches(&expected, width, target, pitch, pos, clipped) {
        return Err("the target differs from one blend over the base colour".into());
    }
    Ok(())
}

/// `path=shadow-frame` (or `path=shadow-frame-heapsrc`) of one case: one
/// whole pre-composed frame per iteration. The overlay's rectangle is read
/// from `source`, the mapping of the unblended base, into a heap shadow of
/// the whole `output`; `src` (the mapped overlay, or its heap copy) is
/// blended into the shadow; the rectangle is copied into `target`, the
/// base's mapping. The rows of the two mappings are `source_pitch` and
/// `target_pitch` bytes apart.
///
/// `source` is only read, so no iteration blends over an earlier result. The
/// shadow and the target's rectangle hold [`UNWRITTEN`] before the timing, so
/// the check afterwards ([`check_frame`]) also shows that the refresh and the
/// copy ran.
///
/// Returns the results of `lines` (the refresh, the blend, the copy and all
/// three: [`Path::SHADOW_FRAME`] or [`Path::SHADOW_FRAME_HEAPSRC`]), in that
/// order, all from the same iterations. `covered` is the pixels the blend
/// wrote; the refresh and the copy move the whole rectangle.
#[allow(clippy::too_many_arguments)]
pub fn frame_case(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    rounds: Rounds,
    src: &Surface,
    source: &[u8],
    source_pitch: usize,
    target: &mut [u8],
    target_pitch: usize,
    lines: [Path; 4],
) -> Result<[CaseResult; 4], String> {
    let ((w, h), pos) = placement(size, output);
    let width = output.0 as usize;
    let fits = |len: usize, pitch: usize| {
        pitch >= width * 4 && len >= pitch * (output.1 as usize).saturating_sub(1) + width * 4
    };
    if !fits(source.len(), source_pitch) || !fits(target.len(), target_pitch) {
        return Err("a base mapping is smaller than the output".into());
    }
    let mut shadow = vec![UNWRITTEN; width * output.1 as usize];
    copy_rect(&shadow, width, target, target_pitch, pos, (w, h));
    let params = bench_params(kind);
    let mut words = Vec::new();
    let mut covered = 0u64;
    let mut samples: [Vec<u64>; 4] = std::array::from_fn(|_| rounds.samples());
    for i in rounds.paced() {
        let t0 = now_ns();
        read_rect(source, source_pitch, &mut shadow, width, pos, (w, h));
        let t1 = now_ns();
        let pixels = {
            let mut dst = SurfaceMut {
                pixels: &mut shadow,
                width: output.0,
                height: output.1,
                stride: output.0,
            };
            blend_once(&mut dst, pos, src, &params, &mut words)
                .map_err(|e| format!("blend: {e:?}"))?
        };
        let t2 = now_ns();
        copy_rect(&shadow, width, target, target_pitch, pos, (w, h));
        let t3 = now_ns();
        samples[0].push(t1.saturating_sub(t0));
        samples[1].push(t2.saturating_sub(t1));
        samples[2].push(t3.saturating_sub(t2));
        samples[3].push(t3.saturating_sub(t0));
        if i == 0 {
            covered = u64::from(pixels);
        }
    }
    let name = case_name(size, kind, lines[3]);
    if covered == 0 {
        return Err(format!("{name}: the blend wrote no pixel"));
    }
    check_frame(
        output,
        size,
        kind,
        src,
        source,
        source_pitch,
        target,
        target_pitch,
    )
    .map_err(|e| format!("{name}: {e}"))?;
    let mut results = Vec::with_capacity(4);
    for (path, samples) in lines.into_iter().zip(samples.iter_mut()) {
        results.push(CaseResult {
            name: case_name(size, kind, path),
            dst: (w, h),
            src: (w, h),
            covered,
            path,
            ns: summary(samples).ok_or("no samples")?,
        });
    }
    results
        .try_into()
        .map_err(|_| "four one-frame results".to_string())
}

/// `path=shadow-frame-copysrc` of one case: [`frame_case`] with one more timed
/// step, the copy of the overlay out of its mapping. Per iteration the
/// overlay's rectangle is read from `source`, the mapping of the unblended
/// base, into a heap shadow of the whole `output`; the overlay is read row by
/// row from `overlay`, its mapping, into a heap buffer of its (clipped) size;
/// that heap buffer is blended into the shadow; the rectangle is copied into
/// `target`, the base's mapping. The rows of the three mappings are
/// `source_pitch`, `overlay_pitch` and `target_pitch` bytes apart.
///
/// The shadow, the target's rectangle and the heap overlay hold [`UNWRITTEN`]
/// before the timing. Afterwards the heap overlay must equal the mapped one,
/// which shows that the overlay copy ran, and the checks of `shadow-frame`
/// ([`check_frame`]) follow.
///
/// Returns the results of [`Path::SHADOW_FRAME_COPYSRC`], in that order, all
/// from the same iterations. `covered` is the pixels the blend wrote.
#[allow(clippy::too_many_arguments)]
pub fn frame_copysrc_case(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    rounds: Rounds,
    overlay: &[u8],
    overlay_pitch: usize,
    source: &[u8],
    source_pitch: usize,
    target: &mut [u8],
    target_pitch: usize,
) -> Result<[CaseResult; 5], String> {
    let ((w, h), pos) = placement(size, output);
    let width = output.0 as usize;
    let holds = |len: usize, pitch: usize, (w, h): (u32, u32)| {
        let row = w as usize * 4;
        pitch >= row && len >= pitch * (h as usize).saturating_sub(1) + row
    };
    if !holds(source.len(), source_pitch, output) || !holds(target.len(), target_pitch, output) {
        return Err("a base mapping is smaller than the output".into());
    }
    if !holds(overlay.len(), overlay_pitch, (w, h)) {
        return Err("the overlay mapping is smaller than the overlay".into());
    }
    let mut shadow = vec![UNWRITTEN; width * output.1 as usize];
    copy_rect(&shadow, width, target, target_pitch, pos, (w, h));
    // Written, not only allocated: its pages are there before the timing.
    let mut heap_overlay = vec![UNWRITTEN; w as usize * h as usize];
    let params = bench_params(kind);
    let mut words = Vec::new();
    let mut covered = 0u64;
    let mut samples: [Vec<u64>; 5] = std::array::from_fn(|_| rounds.samples());
    for i in rounds.paced() {
        let t0 = now_ns();
        read_rect(source, source_pitch, &mut shadow, width, pos, (w, h));
        let t1 = now_ns();
        read_rect(
            overlay,
            overlay_pitch,
            &mut heap_overlay,
            w as usize,
            (0, 0),
            (w, h),
        );
        let t2 = now_ns();
        let pixels = {
            let src = Surface {
                pixels: &heap_overlay,
                width: w,
                height: h,
                stride: w,
            };
            let mut dst = SurfaceMut {
                pixels: &mut shadow,
                width: output.0,
                height: output.1,
                stride: output.0,
            };
            blend_once(&mut dst, pos, &src, &params, &mut words)
                .map_err(|e| format!("blend: {e:?}"))?
        };
        let t3 = now_ns();
        copy_rect(&shadow, width, target, target_pitch, pos, (w, h));
        let t4 = now_ns();
        samples[0].push(t1.saturating_sub(t0));
        samples[1].push(t2.saturating_sub(t1));
        samples[2].push(t3.saturating_sub(t2));
        samples[3].push(t4.saturating_sub(t3));
        samples[4].push(t4.saturating_sub(t0));
        if i == 0 {
            covered = u64::from(pixels);
        }
    }
    let name = case_name(size, kind, Path::ShadowFrameCopysrc);
    if covered == 0 {
        return Err(format!("{name}: the blend wrote no pixel"));
    }
    if !rect_matches(
        &heap_overlay,
        w as usize,
        overlay,
        overlay_pitch,
        (0, 0),
        (w, h),
    ) {
        return Err(format!("{name}: the heap overlay differs from the mapped"));
    }
    check_frame(
        output,
        size,
        kind,
        &Surface {
            pixels: &heap_overlay,
            width: w,
            height: h,
            stride: w,
        },
        source,
        source_pitch,
        target,
        target_pitch,
    )
    .map_err(|e| format!("{name}: {e}"))?;
    let mut results = Vec::with_capacity(5);
    for (path, samples) in Path::SHADOW_FRAME_COPYSRC
        .into_iter()
        .zip(samples.iter_mut())
    {
        results.push(CaseResult {
            name: case_name(size, kind, path),
            dst: (w, h),
            src: (w, h),
            covered,
            path,
            ns: summary(samples).ok_or("no samples")?,
        });
    }
    results
        .try_into()
        .map_err(|_| "five one-frame results".to_string())
}

/// Writes `src | 0xFF000000` over the rectangle of `src`'s size at `pos` in
/// `dst` (rows of `stride` words), row by row: an opaque XRGB8888 overlay
/// copied without loading the destination. The caller guarantees the
/// rectangle lies inside `dst`.
pub fn direct_copy(src: &Surface, dst: &mut [u32], stride: usize, pos: (u32, u32)) {
    let (x, w) = (pos.0 as usize, src.width as usize);
    for y in 0..src.height as usize {
        let from = y * src.stride as usize;
        let to = (pos.1 as usize + y) * stride + x;
        for (d, s) in dst[to..to + w].iter_mut().zip(&src.pixels[from..from + w]) {
            *d = s | 0xFF00_0000;
        }
    }
}

/// `path=direct` (or `path=direct-heapsrc`) of one opaque case: `src` (the
/// mapped overlay, or its heap copy) written with [`direct_copy`] into
/// `base`, the words of the base's mapping (rows of `stride` words). The
/// rectangle holds [`UNWRITTEN`] before the timing; afterwards it must equal
/// the normal opaque blend ([`check_one_blend`]). `covered` is the whole
/// rectangle.
pub fn direct_case(
    output: (u32, u32),
    size: (u32, u32),
    rounds: Rounds,
    src: &Surface,
    base: &mut [u32],
    stride: usize,
    path: Path,
) -> Result<CaseResult, String> {
    let ((w, h), pos) = placement(size, output);
    let width = output.0 as usize;
    if stride < width || base.len() < stride * (output.1 as usize).saturating_sub(1) + width {
        return Err("the base mapping is smaller than the output".into());
    }
    for y in pos.1 as usize..(pos.1 + h) as usize {
        let at = y * stride + pos.0 as usize;
        base[at..at + w as usize].fill(UNWRITTEN);
    }
    let (covered, mut samples) = time_blends(rounds, || {
        direct_copy(src, base, stride, pos);
        // Keeps the stores of every iteration, not only of the last one.
        black_box(&mut *base);
        Ok::<u32, String>(w * h)
    })?;
    let name = case_name(size, Kind::Opaque, path);
    check_one_blend(
        output,
        size,
        Kind::Opaque,
        src,
        bytemuck::cast_slice(base),
        stride * 4,
    )
    .map_err(|e| format!("{name}: {e}"))?;
    Ok(CaseResult {
        name,
        dst: (w, h),
        src: (w, h),
        covered,
        path,
        ns: summary(&mut samples).ok_or("no samples")?,
    })
}

/// The word index, in a page-aligned mapping with rows `pitch` bytes apart,
/// of the first word of the `size` rectangle at `pos` in every page of
/// `page` bytes that the rectangle lies on, each page once, in order.
pub fn page_words(pitch: usize, pos: (u32, u32), size: (u32, u32), page: usize) -> Vec<usize> {
    let mut words = Vec::new();
    let mut next = 0;
    for y in pos.1 as usize..(pos.1 + size.1) as usize {
        let start = y * pitch + pos.0 as usize * 4;
        let end = start + size.0 as usize * 4;
        for p in (start / page).max(next)..end.div_ceil(page) {
            words.push(start.max(p * page) / 4);
            next = p + 1;
        }
    }
    words
}

/// Reads the words `src_at` of `src` and writes [`BASE`] into the words
/// `dst_at` of `dst`.
fn touch(dst: &mut [u32], dst_at: &[usize], src: &[u32], src_at: &[usize]) {
    black_box(src_at.iter().fold(0, |all, &at| all ^ src[at]));
    for &at in dst_at {
        dst[at] = BASE;
    }
    black_box(dst);
}

/// A buffer that [`map_case`] maps; dropping the mapping unmaps it.
trait Mappable {
    fn map(&mut self) -> Result<impl AsMut<[u8]>, String>;
}

/// `path=map` of one case: what `DrmBlender` does in a blend of one
/// operation to reach its dumb buffers. Each iteration maps `base`, then
/// `overlay`, touches one word per page of `page` bytes ([`touch`]: the
/// overlay's pixels read, its rectangle in the base written), and unmaps the
/// overlay, then the base. `pitches` are the bytes between the rows of the
/// base and of the overlay.
///
/// Returns the results of [`Path::MAP`], in that order, all from the same
/// iterations: the maps and unmaps without the touch, the touch, and all of
/// it. `covered` is the pixels of the rectangle, whatever `kind`.
#[allow(clippy::too_many_arguments)]
fn map_case(
    output: (u32, u32),
    size: (u32, u32),
    kind: Kind,
    rounds: Rounds,
    base: &mut impl Mappable,
    overlay: &mut impl Mappable,
    pitches: (usize, usize),
    page: usize,
) -> Result<[CaseResult; 3], String> {
    let ((w, h), pos) = placement(size, output);
    let dst_at = page_words(pitches.0, pos, (w, h), page);
    let src_at = page_words(pitches.1, (0, 0), (w, h), page);
    let mut samples: [Vec<u64>; 3] = std::array::from_fn(|_| rounds.samples());
    for _ in rounds.paced() {
        let t0 = now_ns();
        let mut dmap = base.map()?;
        let mut smap = overlay.map()?;
        let t1 = now_ns();
        touch(
            mapped_words(dmap.as_mut())?,
            &dst_at,
            mapped_words(smap.as_mut())?,
            &src_at,
        );
        let t2 = now_ns();
        drop(smap);
        drop(dmap);
        let t3 = now_ns();
        samples[0].push(t1.saturating_sub(t0) + t3.saturating_sub(t2));
        samples[1].push(t2.saturating_sub(t1));
        samples[2].push(t3.saturating_sub(t0));
    }
    let mut results = Vec::with_capacity(3);
    for (path, samples) in Path::MAP.into_iter().zip(samples.iter_mut()) {
        results.push(CaseResult {
            name: case_name(size, kind, path),
            dst: (w, h),
            src: (w, h),
            covered: u64::from(w) * u64::from(h),
            path,
            ns: summary(samples).ok_or("no samples")?,
        });
    }
    results
        .try_into()
        .map_err(|_| "three map results".to_string())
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

impl Mappable for Dumb<'_> {
    /// The same `drm` crate call as `DrmBlender`'s: a `MAP_DUMB` ioctl and an
    /// `mmap`, undone by a `munmap` when the mapping is dropped.
    fn map(&mut self) -> Result<impl AsMut<[u8]>, String> {
        let card = self.card;
        card.map_dumb_buffer(self.get())
            .map_err(|e| os("map a dumb buffer", e))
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
    let rounds = Rounds {
        iterations: o.iterations,
        gap_us: o.gap_us,
    };
    let mut lines = vec![header_line(
        &date,
        &soc,
        output,
        PixelFormat::XRGB8888,
        rounds,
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
    // The refresh source of the one-frame paths: filled here, only read
    // afterwards (the base is written by every other mapped path).
    let mut unblended = if o.paths.iter().any(|p| p.needs_unblended_base()) {
        Some(Dumb::new(&card, output, DrmFourcc::Xrgb8888)?)
    } else {
        None
    };
    let unblended_pitch = unblended.as_ref().map_or(0, Dumb::pitch) as usize;
    let mut unblended_map = match unblended.as_mut() {
        Some(buffer) => Some(
            card.map_dumb_buffer(buffer.get())
                .map_err(|e| os("map the unblended base", e))?,
        ),
        None => None,
    };
    if let Some(map) = unblended_map.as_mut() {
        let words = mapped_words(map.as_mut())?;
        let stride = unblended_pitch / 4;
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
            for &path in o.paths.iter().filter(|p| p.runs(kind)) {
                let (covered, mut samples) = match path {
                    Path::Heap => {
                        let result = host_case(output, size, kind, rounds)
                            .map_err(|e| format!("{}: {e}", case_name(size, kind, path)))?;
                        lines.push(case_line(&result));
                        cases += 1;
                        continue;
                    }
                    // Printed with path=shadow-blend: one measurement.
                    Path::ShadowCopy | Path::Shadow => continue,
                    Path::ShadowBlend => {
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
                        let results = shadow_case(
                            output,
                            size,
                            kind,
                            rounds,
                            &src,
                            dmap.as_mut(),
                            base_pitch as usize,
                            Path::SHADOW,
                        )?;
                        for result in &results {
                            lines.push(case_line(result));
                            cases += 1;
                        }
                        continue;
                    }
                    // Printed with path=shadow-heapsrc-blend: one measurement.
                    Path::ShadowHeapsrcCopy | Path::ShadowHeapsrc => continue,
                    Path::ShadowHeapsrcBlend => {
                        let mut dmap = card
                            .map_dumb_buffer(base.get())
                            .map_err(|e| os("map the base", e))?;
                        // The overlay in cacheable heap memory, filled as
                        // the mapped one, outside the timing.
                        let mut heap_overlay = vec![0u32; w as usize * h as usize];
                        fill_overlay(&mut heap_overlay, w as usize, w, h, kind);
                        let src = Surface {
                            pixels: &heap_overlay,
                            width: w,
                            height: h,
                            stride: w,
                        };
                        let results = shadow_case(
                            output,
                            size,
                            kind,
                            rounds,
                            &src,
                            dmap.as_mut(),
                            base_pitch as usize,
                            Path::SHADOW_HEAPSRC,
                        )?;
                        for result in &results {
                            lines.push(case_line(result));
                            cases += 1;
                        }
                        continue;
                    }
                    Path::ShadowRefresh => {
                        let dmap = card
                            .map_dumb_buffer(base.get())
                            .map_err(|e| os("map the base", e))?;
                        let result = refresh_case(
                            output,
                            size,
                            kind,
                            rounds,
                            dmap.as_ref(),
                            base_pitch as usize,
                        )?;
                        lines.push(case_line(&result));
                        cases += 1;
                        continue;
                    }
                    // Printed with the refresh line: one measurement.
                    Path::ShadowFrameBlend
                    | Path::ShadowFrameCopy
                    | Path::ShadowFrame
                    | Path::ShadowFrameHeapsrcBlend
                    | Path::ShadowFrameHeapsrcCopy
                    | Path::ShadowFrameHeapsrc
                    | Path::ShadowFrameCopysrcSource
                    | Path::ShadowFrameCopysrcBlend
                    | Path::ShadowFrameCopysrcCopy
                    | Path::ShadowFrameCopysrc => continue,
                    Path::ShadowFrameRefresh | Path::ShadowFrameHeapsrcRefresh => {
                        let source = unblended_map.as_ref().ok_or("no unblended base")?;
                        let mut dmap = card
                            .map_dumb_buffer(base.get())
                            .map_err(|e| os("map the base", e))?;
                        let mut smap;
                        let mut heap_overlay;
                        let (src, frame_lines) = if path == Path::ShadowFrameRefresh {
                            smap = card
                                .map_dumb_buffer(overlay.get())
                                .map_err(|e| os("map an overlay", e))?;
                            let src = Surface {
                                pixels: mapped_words(smap.as_mut())?,
                                width: w,
                                height: h,
                                stride: pitch / 4,
                            };
                            (src, Path::SHADOW_FRAME)
                        } else {
                            heap_overlay = vec![0u32; w as usize * h as usize];
                            fill_overlay(&mut heap_overlay, w as usize, w, h, kind);
                            let src = Surface {
                                pixels: &heap_overlay,
                                width: w,
                                height: h,
                                stride: w,
                            };
                            (src, Path::SHADOW_FRAME_HEAPSRC)
                        };
                        let results = frame_case(
                            output,
                            size,
                            kind,
                            rounds,
                            &src,
                            source.as_ref(),
                            unblended_pitch,
                            dmap.as_mut(),
                            base_pitch as usize,
                            frame_lines,
                        )?;
                        for result in &results {
                            lines.push(case_line(result));
                            cases += 1;
                        }
                        continue;
                    }
                    Path::ShadowFrameCopysrcRefresh => {
                        let source = unblended_map.as_ref().ok_or("no unblended base")?;
                        let mut dmap = card
                            .map_dumb_buffer(base.get())
                            .map_err(|e| os("map the base", e))?;
                        let smap = card
                            .map_dumb_buffer(overlay.get())
                            .map_err(|e| os("map an overlay", e))?;
                        let results = frame_copysrc_case(
                            output,
                            size,
                            kind,
                            rounds,
                            smap.as_ref(),
                            pitch as usize,
                            source.as_ref(),
                            unblended_pitch,
                            dmap.as_mut(),
                            base_pitch as usize,
                        )?;
                        for result in &results {
                            lines.push(case_line(result));
                            cases += 1;
                        }
                        continue;
                    }
                    // Printed with path=map-unmap: one measurement.
                    Path::MapTouch | Path::Map => continue,
                    Path::MapUnmap => {
                        let results = map_case(
                            output,
                            size,
                            kind,
                            rounds,
                            &mut base,
                            &mut overlay,
                            (base_pitch as usize, pitch as usize),
                            rustix::param::page_size(),
                        )?;
                        for result in &results {
                            lines.push(case_line(result));
                            cases += 1;
                        }
                        continue;
                    }
                    Path::Direct | Path::DirectHeapsrc => {
                        let mut dmap = card
                            .map_dumb_buffer(base.get())
                            .map_err(|e| os("map the base", e))?;
                        let mut smap;
                        let mut heap_overlay;
                        let src = if path == Path::Direct {
                            smap = card
                                .map_dumb_buffer(overlay.get())
                                .map_err(|e| os("map an overlay", e))?;
                            Surface {
                                pixels: mapped_words(smap.as_mut())?,
                                width: w,
                                height: h,
                                stride: pitch / 4,
                            }
                        } else {
                            heap_overlay = vec![0u32; w as usize * h as usize];
                            fill_overlay(&mut heap_overlay, w as usize, w, h, kind);
                            Surface {
                                pixels: &heap_overlay,
                                width: w,
                                height: h,
                                stride: w,
                            }
                        };
                        let result = direct_case(
                            output,
                            size,
                            rounds,
                            &src,
                            mapped_words(dmap.as_mut())?,
                            base_pitch as usize / 4,
                            path,
                        )?;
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
                        time_blends(rounds, || {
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
                        time_blends(rounds, || blender.blend(dst_id, &[op]))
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

    /// `iterations` without a gap, as in a run without `--gap-us`.
    fn back_to_back(iterations: u32) -> Rounds {
        Rounds {
            iterations,
            gap_us: 0,
        }
    }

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

    fn compose(mode: Option<(BlenderMode, usize)>) -> String {
        ComposeRecord {
            submission: "3".into(),
            destination: 0,
            destination_buffer: "2".into(),
            blended: "1".into(),
            pixels: 518_400,
            blend_us: "1500".into(),
            result: "ok".into(),
            mode,
        }
        .record()
        .to_string()
    }

    #[test]
    fn the_compose_record_names_mode_and_path_only_with_the_option() {
        let plain = "compose submission=3 destination=0 destination_buffer=2 blended=1 \
                     pixels=518400 blend_us=1500 result=ok";
        assert_eq!(compose(None), plain);
        for (mode, paths, tail) in [
            (BlenderMode::InPlace, 0b0001, "mode=in-place path=in-place"),
            (BlenderMode::Direct, 0b0010, "mode=direct path=direct"),
            (
                BlenderMode::ShadowS1,
                0b0100,
                "mode=shadow-s1 path=shadow-s1",
            ),
            (
                BlenderMode::ShadowS3,
                0b1000,
                "mode=shadow-s3 path=shadow-s3",
            ),
            (
                BlenderMode::Direct,
                0b0011,
                "mode=direct path=in-place+direct",
            ),
            (BlenderMode::ShadowS1, 0, "mode=shadow-s1 path=-"),
        ] {
            assert_eq!(compose(Some((mode, paths))), format!("{plain} {tail}"));
        }
    }

    #[test]
    fn the_note_names_the_mode_and_the_frames_of_each_path() {
        let mut frames = [0; 16];
        frames[0b0100] = 600;
        assert_eq!(
            mode_text(BlenderMode::ShadowS1, &frames),
            "; blend mode shadow-s1 (shadow-s1 600)"
        );
        frames[0b0001] = 2;
        frames[0] = 1;
        assert_eq!(
            mode_text(BlenderMode::ShadowS1, &frames),
            "; blend mode shadow-s1 (in-place 2, shadow-s1 600, - 1)"
        );
    }

    #[test]
    fn the_blend_mode_record_and_strategy_follow_the_output_size() {
        let size = Size {
            width: 1920,
            height: 1080,
        };
        for (name, pixels, bytes) in [
            ("in-place", 0, 0),
            ("direct", 0, 0),
            ("shadow-s1", 2_073_600, 8_294_400),
            ("shadow-s3", 2_073_600, 16_588_800),
        ] {
            let mode = BlenderMode::parse(name).unwrap();
            assert_eq!(
                mode.record(size).to_string(),
                format!("blend_mode mode={name} shadow_pixels={pixels} heap_bytes={bytes}")
            );
        }
        assert_eq!(
            BlenderMode::ShadowS3.strategy(size),
            BlendStrategy::Shadow {
                source: ShadowSource::Copied,
                capacity: 2_073_600
            }
        );
        assert!(BlenderMode::parse("shadow").is_err());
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
        let plain = "composed 3 (layer 1 into layer 0, 30 pixels)";
        assert_eq!(verdict_note(None), plain);
        PATH_FRAMES[0b0010].fetch_add(3, Ordering::Relaxed);
        assert_eq!(verdict_note(None), plain);
        assert_eq!(
            verdict_note(Some(BlenderMode::Direct)),
            format!("{plain}; blend mode direct (direct 3)")
        );
        reset();
        assert_eq!(
            verdict_note(Some(BlenderMode::Direct)),
            "precompose: no composition, the frames fit the planes"
        );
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
            vec![
                Path::Blend,
                Path::BlendSync,
                Path::Heap,
                Path::ShadowBlend,
                Path::ShadowCopy,
                Path::Shadow
            ]
        );
        assert!(parse_bench(&args("--paths heap")).unwrap().is_some());
        // `shadow` selects its three lines, once, in their order.
        assert_eq!(
            parse_bench(&args("--paths shadow")).unwrap().unwrap().paths,
            Path::SHADOW.to_vec()
        );
        assert_eq!(
            parse_bench(&args("--paths=heap,shadow,blend,shadow"))
                .unwrap()
                .unwrap()
                .paths,
            vec![
                Path::Heap,
                Path::ShadowBlend,
                Path::ShadowCopy,
                Path::Shadow,
                Path::Blend
            ]
        );
        assert!(parse_bench(&args("--paths heap,bogus")).is_err());
        assert!(parse_bench(&args("--help")).unwrap().is_none());
        for bad in [
            "--iterations 0",
            "--iterations x",
            "--output 0x5",
            "--sizes 64x64,64x64",
            "--paths sync",
            "--paths shadow-blend",
            "--paths shadow-copy",
            "--paths shadow+copy",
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
        let full = host_case(output, (64, 64), Kind::Premul100, back_to_back(3)).unwrap();
        assert_eq!(full.covered, 64 * 64);
        let quarter = host_case(output, (64, 64), Kind::Premul25, back_to_back(3)).unwrap();
        assert_eq!(quarter.covered, 64 * 16);
        let opaque = host_case(output, (400, 10), Kind::Opaque, back_to_back(2)).unwrap();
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
            back_to_back(100),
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
        for (path, text) in [
            (Path::ShadowBlend, "shadow-blend"),
            (Path::ShadowCopy, "shadow-copy"),
            (Path::Shadow, "shadow"),
        ] {
            let shadow = CaseResult {
                name: case_name((256, 256), Kind::Premul100, path),
                dst: (256, 256),
                src: (256, 256),
                covered: 65536,
                path,
                ns: (4, 5, 6),
            };
            assert_eq!(
                case_line(&shadow),
                format!(
                    "BENCH case=256x256-premul100-{text} dst=256x256 src=256x256 covered=65536 \
                     path={text} ns_min=4 ns_median=5 ns_max=6"
                )
            );
        }
        assert_eq!(end_line(24), "BENCH-END cases=24");
    }

    #[test]
    fn the_copy_writes_the_rectangle_into_a_pitched_mapping() {
        // An 6x4 shadow, a stand-in mapping of 4 rows of 32 bytes (24 of
        // pixels, 8 of padding), the 3x2 rectangle at (2, 1).
        let shadow: Vec<u32> = (0..24).map(|i| 0x0100_0000 + i).collect();
        let mut dst = vec![0xEEu8; 32 * 4];
        assert!(!rect_matches(&shadow, 6, &dst, 32, (2, 1), (3, 2)));
        copy_rect(&shadow, 6, &mut dst, 32, (2, 1), (3, 2));
        assert!(rect_matches(&shadow, 6, &dst, 32, (2, 1), (3, 2)));
        for y in 0..4usize {
            for x in 0..8usize {
                let at = y * 32 + x * 4;
                let got = u32::from_ne_bytes(dst[at..at + 4].try_into().unwrap());
                let inside = (1..3).contains(&y) && (2..5).contains(&x);
                let want = if inside {
                    shadow[y * 6 + x]
                } else {
                    0xEEEE_EEEE
                };
                assert_eq!(got, want, "({x}, {y})");
            }
        }
    }

    #[test]
    fn the_shadow_path_blends_into_the_shadow_and_copies_into_the_mapping() {
        // 16x8 output, a pitch with 16 bytes of padding per row, an 8x4
        // overlay centred at (4, 2).
        let (output, pitch) = ((16, 8), 16 * 4 + 16);
        let pixel = |base: &[u8], x: usize, y: usize| {
            let at = y * pitch + x * 4;
            u32::from_ne_bytes(base[at..at + 4].try_into().unwrap())
        };
        let (results, base) = host_shadow_case(
            output,
            (8, 4),
            Kind::Opaque,
            back_to_back(3),
            pitch,
            Path::SHADOW,
        )
        .unwrap();
        let paths: Vec<Path> = results.iter().map(|r| r.path).collect();
        assert_eq!(paths, Path::SHADOW.to_vec());
        let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "8x4-opaque-shadow-blend",
                "8x4-opaque-shadow-copy",
                "8x4-opaque-shadow"
            ]
        );
        for r in &results {
            assert_eq!((r.dst, r.src, r.covered), ((8, 4), (8, 4), 32));
            assert!(r.ns.0 <= r.ns.1 && r.ns.1 <= r.ns.2 && r.ns.1 >= 1);
        }
        for y in 0..8 {
            for x in 0..16 {
                let inside = (2..6).contains(&y) && (4..12).contains(&x);
                assert_eq!(pixel(&base, x, y), if inside { OPAQUE } else { BASE });
            }
            // The padding is never written.
            assert!(base[y * pitch + 64..(y + 1) * pitch]
                .iter()
                .all(|b| *b == 0));
        }
        // Premultiplied alpha 0x80 over the base, the top quarter covered:
        // the copy moves the whole rectangle, the blend writes one row. The
        // shadow is reused, so two iterations blend twice (as path=heap and
        // path=blend do on their base).
        let (results, base) = host_shadow_case(
            output,
            (8, 4),
            Kind::Premul25,
            back_to_back(2),
            pitch,
            Path::SHADOW,
        )
        .unwrap();
        assert_eq!(results[0].covered, 8);
        let mut want = vec![BASE; 16 * 8];
        let overlay = vec![TRANSLUCENT; 8];
        let src = Surface {
            pixels: &overlay,
            width: 8,
            height: 1,
            stride: 8,
        };
        let mut dst = SurfaceMut {
            pixels: &mut want,
            width: 16,
            height: 8,
            stride: 16,
        };
        for _ in 0..2 {
            blend_once(
                &mut dst,
                (4, 2),
                &src,
                &bench_params(Kind::Premul25),
                &mut Vec::new(),
            )
            .unwrap();
        }
        assert_ne!(want[2 * 16 + 4], BASE);
        for y in 0..8 {
            for x in 0..16 {
                assert_eq!(pixel(&base, x, y), want[y * 16 + x], "({x}, {y})");
            }
        }
        // A mapping smaller than the output is refused.
        assert!(host_shadow_case(
            output,
            (8, 4),
            Kind::Opaque,
            back_to_back(1),
            60,
            Path::SHADOW
        )
        .is_err());
    }

    /// A bench log made of host cases (real timings of the blend on host
    /// memory) in the v1 format, as `precompose-bench` prints it: the
    /// default paths, with `opt_in` then the opt-in paths `shadow-heapsrc`
    /// and `shadow-refresh`, and with `frame` then the opt-in one-frame paths
    /// `shadow-frame` and `shadow-frame-heapsrc`, as `--paths` with that
    /// order prints them.
    fn canned_log(opt_in: bool, frame: bool) -> String {
        let output = (640, 360);
        let mut lines = vec![header_line(
            &utc_iso(1_798_106_400),
            "host-test",
            output,
            PixelFormat::XRGB8888,
            back_to_back(3),
        )];
        let mut n = 0;
        for size in [(64, 64), (256, 256), (1920, 120), (1920, 1080)] {
            for kind in Kind::ALL {
                // The heap case is real; the two mapped-buffer paths' lines
                // have the same shape: the summary accepts all path names.
                let heap = host_case(output, size, kind, back_to_back(3)).unwrap();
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
                // The shadow lines are real too (a heap stand-in for the
                // mapping), in the order the bench prints them.
                let (shadow, _) =
                    host_shadow_case(output, size, kind, back_to_back(3), 640 * 4, Path::SHADOW)
                        .unwrap();
                for result in &shadow {
                    lines.push(case_line(result));
                    n += 1;
                }
                if opt_in {
                    let (heapsrc, base) = host_shadow_case(
                        output,
                        size,
                        kind,
                        back_to_back(3),
                        640 * 4,
                        Path::SHADOW_HEAPSRC,
                    )
                    .unwrap();
                    for result in &heapsrc {
                        lines.push(case_line(result));
                        n += 1;
                    }
                    let refresh =
                        refresh_case(output, size, kind, back_to_back(3), &base, 640 * 4).unwrap();
                    lines.push(case_line(&refresh));
                    n += 1;
                }
                if frame {
                    let source = pitched(output, 640 * 4, BASE);
                    for paths in [Path::SHADOW_FRAME, Path::SHADOW_FRAME_HEAPSRC] {
                        let (results, _) = host_frame_case(
                            output,
                            size,
                            kind,
                            back_to_back(3),
                            (&source, 640 * 4),
                            640 * 4,
                            paths,
                        )
                        .unwrap();
                        for result in &results {
                            lines.push(case_line(result));
                            n += 1;
                        }
                    }
                }
            }
        }
        lines.push(end_line(n));
        lines.join("\n") + "\n"
    }

    /// The summary script's standard output for `log`, or `None` (the
    /// check skipped) without python3. Panics if the script refuses it.
    fn summarise_with_script(log: &str, tag: &str) -> Option<String> {
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../scripts/precompose-bench-summary.py");
        let dir =
            std::env::temp_dir().join(format!("precompose-bench-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bench.log");
        std::fs::write(&path, log).unwrap();
        let out = std::process::Command::new("python3")
            .arg("-I")
            .arg(&script)
            .arg(&path)
            .output();
        let _ = std::fs::remove_dir_all(&dir);
        let out = match out {
            Ok(out) => out,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                eprintln!("python3 not found: summary check skipped");
                return None;
            }
            Err(e) => panic!("python3: {e}"),
        };
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(
            out.status.success(),
            "exit {:?}: {}{stdout}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        Some(stdout)
    }

    #[test]
    fn a_canned_bench_log_is_accepted_by_the_summary_script() {
        let Some(stdout) = summarise_with_script(&canned_log(false, false), "default") else {
            return;
        };
        assert!(stdout.contains("Verdict: OK, 72 cases"), "{stdout}");
        assert!(
            stdout.contains("| 64x64-premul25-blend+sync | 64x64 | 64x64 | 1024 |"),
            "{stdout}"
        );
        assert!(
            stdout.contains("| 64x64-premul25-heap | 64x64 | 64x64 | 1024 | heap |"),
            "{stdout}"
        );
        for path in ["shadow-blend", "shadow-copy", "shadow"] {
            assert!(
                stdout.contains(&format!(
                    "| 64x64-premul25-{path} | 64x64 | 64x64 | 1024 | {path} |"
                )),
                "{stdout}"
            );
        }
    }

    #[test]
    fn a_canned_log_with_the_opt_in_paths_is_accepted_by_the_summary_script() {
        let Some(stdout) = summarise_with_script(&canned_log(true, false), "opt-in") else {
            return;
        };
        // 4 sizes x 3 kinds x (6 default + 4 opt-in lines).
        assert!(stdout.contains("Verdict: OK, 120 cases"), "{stdout}");
        for path in [
            "shadow-heapsrc-blend",
            "shadow-heapsrc-copy",
            "shadow-heapsrc",
        ] {
            assert!(
                stdout.contains(&format!(
                    "| 64x64-premul25-{path} | 64x64 | 64x64 | 1024 | {path} |"
                )),
                "{stdout}"
            );
        }
        // The refresh copies the whole rectangle, whatever the kind.
        assert!(
            stdout.contains(
                "| 64x64-premul25-shadow-refresh | 64x64 | 64x64 | 4096 | shadow-refresh |"
            ),
            "{stdout}"
        );
    }

    #[test]
    fn the_default_selection_is_the_six_paths_in_their_order() {
        let six = [
            Path::Blend,
            Path::BlendSync,
            Path::Heap,
            Path::ShadowBlend,
            Path::ShadowCopy,
            Path::Shadow,
        ];
        assert_eq!(Path::ALL, six);
        assert_eq!(BenchOptions::default().paths, six.to_vec());
        let names: Vec<&str> = Path::ALL.iter().map(|p| p.name()).collect();
        assert_eq!(
            names,
            [
                "blend",
                "blend+sync",
                "heap",
                "shadow-blend",
                "shadow-copy",
                "shadow"
            ]
        );
        // No opt-in path is in the default run.
        for opt_in in [
            Path::ShadowHeapsrcBlend,
            Path::ShadowHeapsrcCopy,
            Path::ShadowHeapsrc,
            Path::ShadowRefresh,
        ]
        .into_iter()
        .chain(Path::SHADOW_FRAME)
        .chain(Path::SHADOW_FRAME_HEAPSRC)
        .chain(Path::SHADOW_FRAME_COPYSRC)
        .chain(Path::MAP)
        .chain([Path::Direct, Path::DirectHeapsrc])
        {
            assert!(!BenchOptions::default().paths.contains(&opt_in));
        }
    }

    #[test]
    fn the_opt_in_selections_parse() {
        let args = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        let paths = |t: &str| parse_bench(&args(t)).unwrap().unwrap().paths;
        assert_eq!(
            paths("--paths shadow-heapsrc"),
            Path::SHADOW_HEAPSRC.to_vec()
        );
        assert_eq!(paths("--paths shadow-refresh"), vec![Path::ShadowRefresh]);
        assert_eq!(
            Path::SHADOW_HEAPSRC.map(Path::name),
            [
                "shadow-heapsrc-blend",
                "shadow-heapsrc-copy",
                "shadow-heapsrc"
            ]
        );
        assert_eq!(Path::ShadowRefresh.name(), "shadow-refresh");
        // The whole list: the six default lines, then the opt-in ones.
        let mut all = Path::ALL.to_vec();
        all.extend(Path::SHADOW_HEAPSRC);
        all.push(Path::ShadowRefresh);
        assert_eq!(
            paths("--paths=blend,blend+sync,heap,shadow,shadow-heapsrc,shadow-refresh"),
            all
        );
        // Given twice, selected once.
        assert_eq!(
            paths("--paths shadow-refresh,shadow-heapsrc,shadow-refresh"),
            vec![
                Path::ShadowRefresh,
                Path::ShadowHeapsrcBlend,
                Path::ShadowHeapsrcCopy,
                Path::ShadowHeapsrc
            ]
        );
        for bad in [
            "--paths shadow-heapsrc-blend",
            "--paths shadow-heapsrc-copy",
            "--paths shadow-heap",
            "--paths heapsrc",
            "--paths refresh",
            "--paths shadow+refresh",
        ] {
            assert!(parse_bench(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_heapsrc_shadow_path_writes_what_the_shadow_path_writes() {
        // The same 16x8 output and padded pitch as the shadow test: with the
        // overlay in heap memory the mapping ends the same, the lines carry
        // the shadow-heapsrc names.
        let (output, pitch) = ((16, 8), 16 * 4 + 16);
        for kind in Kind::ALL {
            let (results, base) = host_shadow_case(
                output,
                (8, 4),
                kind,
                back_to_back(2),
                pitch,
                Path::SHADOW_HEAPSRC,
            )
            .unwrap();
            let (shadow, want) =
                host_shadow_case(output, (8, 4), kind, back_to_back(2), pitch, Path::SHADOW)
                    .unwrap();
            assert_eq!(base, want, "{kind:?}");
            let paths: Vec<Path> = results.iter().map(|r| r.path).collect();
            assert_eq!(paths, Path::SHADOW_HEAPSRC.to_vec());
            let name = kind.name();
            let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
            assert_eq!(
                names,
                [
                    format!("8x4-{name}-shadow-heapsrc-blend"),
                    format!("8x4-{name}-shadow-heapsrc-copy"),
                    format!("8x4-{name}-shadow-heapsrc"),
                ]
            );
            for (r, s) in results.iter().zip(&shadow) {
                assert_eq!((r.dst, r.src, r.covered), (s.dst, s.src, s.covered));
                assert!(r.ns.0 <= r.ns.1 && r.ns.1 <= r.ns.2 && r.ns.1 >= 1);
            }
        }
        let (results, base) = host_shadow_case(
            output,
            (8, 4),
            Kind::Opaque,
            back_to_back(1),
            pitch,
            Path::SHADOW_HEAPSRC,
        )
        .unwrap();
        assert_eq!(results[0].covered, 32);
        let at = |x: usize, y: usize| {
            let i = y * pitch + x * 4;
            u32::from_ne_bytes(base[i..i + 4].try_into().unwrap())
        };
        assert_eq!(at(4, 2), OPAQUE);
        assert_eq!(at(3, 2), BASE);
    }

    #[test]
    fn the_read_takes_the_rectangle_out_of_a_pitched_mapping() {
        // A stand-in mapping of 4 rows of 32 bytes (6 pixels, 8 bytes of
        // padding), every pixel its own value; the 3x2 rectangle at (2, 1)
        // into a 6x4 shadow.
        let mut src = vec![0xEEu8; 32 * 4];
        for y in 0..4usize {
            for x in 0..6usize {
                let v = 0x0200_0000 + (y * 6 + x) as u32;
                src[y * 32 + x * 4..y * 32 + x * 4 + 4].copy_from_slice(&v.to_ne_bytes());
            }
        }
        let mut shadow = vec![0u32; 24];
        assert!(!rect_matches(&shadow, 6, &src, 32, (2, 1), (3, 2)));
        read_rect(&src, 32, &mut shadow, 6, (2, 1), (3, 2));
        assert!(rect_matches(&shadow, 6, &src, 32, (2, 1), (3, 2)));
        for y in 0..4usize {
            for x in 0..6usize {
                let inside = (1..3).contains(&y) && (2..5).contains(&x);
                let want = if inside {
                    0x0200_0000 + (y * 6 + x) as u32
                } else {
                    0
                };
                assert_eq!(shadow[y * 6 + x], want, "({x}, {y})");
            }
        }
    }

    #[test]
    fn the_refresh_path_copies_the_rectangle_from_the_mapping() {
        // 16x8 output, 16 bytes of padding per row, every pixel its own
        // value; an 8x4 overlay centred at (4, 2), and one clipped.
        let (output, pitch) = ((16u32, 8u32), 16 * 4 + 16);
        let mut base = vec![0xEEu8; pitch * 8];
        for y in 0..8usize {
            for x in 0..16usize {
                let v = 0x0300_0000 + (y * 16 + x) as u32;
                base[y * pitch + x * 4..y * pitch + x * 4 + 4].copy_from_slice(&v.to_ne_bytes());
            }
        }
        let before = base.clone();
        for kind in Kind::ALL {
            let r = refresh_case(output, (8, 4), kind, back_to_back(3), &base, pitch).unwrap();
            assert_eq!(r.path, Path::ShadowRefresh);
            assert_eq!(r.name, format!("8x4-{}-shadow-refresh", kind.name()));
            // The pixels copied: the whole rectangle, whatever the kind.
            assert_eq!((r.dst, r.src, r.covered), ((8, 4), (8, 4), 32));
            assert!(r.ns.0 <= r.ns.1 && r.ns.1 <= r.ns.2 && r.ns.1 >= 1);
        }
        let clipped =
            refresh_case(output, (40, 2), Kind::Opaque, back_to_back(1), &base, pitch).unwrap();
        assert_eq!((clipped.dst, clipped.covered), ((16, 2), 32));
        // The mapping is only read.
        assert_eq!(base, before);
        // A mapping smaller than the output is refused.
        assert!(refresh_case(output, (8, 4), Kind::Opaque, back_to_back(1), &base, 60).is_err());
        assert!(refresh_case(
            output,
            (8, 4),
            Kind::Opaque,
            back_to_back(1),
            &base[..pitch * 7],
            pitch
        )
        .is_err());
    }

    /// A stand-in for a mapping of `output`: rows `pitch` bytes apart, the
    /// pixels `value`, the padding 0xEE.
    fn pitched(output: (u32, u32), pitch: usize, value: u32) -> Vec<u8> {
        let mut bytes = vec![0xEEu8; pitch * output.1 as usize];
        for row in bytes.chunks_exact_mut(pitch) {
            for px in row[..output.0 as usize * 4].chunks_exact_mut(4) {
                px.copy_from_slice(&value.to_ne_bytes());
            }
        }
        bytes
    }

    /// What the target's pixels outside the rectangle hold before a run.
    const OUTSIDE: u32 = 0x1122_3344;

    /// The overlay's pixels of a case, rows of the clipped width.
    fn overlay_words(output: (u32, u32), size: (u32, u32), kind: Kind) -> Vec<u32> {
        let ((w, h), _) = placement(size, output);
        let mut overlay = vec![0u32; w as usize * h as usize];
        fill_overlay(&mut overlay, w as usize, w, h, kind);
        overlay
    }

    /// `pixels` (rows of the clipped width) as the source of a case.
    fn overlay_surface(output: (u32, u32), size: (u32, u32), pixels: &[u32]) -> Surface<'_> {
        let ((w, h), _) = placement(size, output);
        Surface {
            pixels,
            width: w,
            height: h,
            stride: w,
        }
    }

    /// [`frame_case`] on host memory: refreshed from `source` (bytes and
    /// pitch), copied into a stand-in target filled with [`OUTSIDE`]. Returns
    /// the results and the target after the run.
    fn host_frame_case(
        output: (u32, u32),
        size: (u32, u32),
        kind: Kind,
        rounds: Rounds,
        source: (&[u8], usize),
        target_pitch: usize,
        lines: [Path; 4],
    ) -> Result<([CaseResult; 4], Vec<u8>), String> {
        let overlay = overlay_words(output, size, kind);
        let mut target = pitched(output, target_pitch, OUTSIDE);
        let results = frame_case(
            output,
            size,
            kind,
            rounds,
            &overlay_surface(output, size, &overlay),
            source.0,
            source.1,
            &mut target,
            target_pitch,
            lines,
        )?;
        Ok((results, target))
    }

    /// [`TRANSLUCENT`] once over [`BASE`], worked out by hand: per channel
    /// the source plus the base times 127/255, rounded; the unused byte 0xFF.
    const ONCE: u32 = 0xFF80_5060;

    #[test]
    fn the_one_frame_selections_parse_and_their_parts_do_not() {
        let args = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        let paths = |t: &str| parse_bench(&args(t)).unwrap().unwrap().paths;
        let names = |t: &str| paths(t).into_iter().map(Path::name).collect::<Vec<_>>();
        assert_eq!(
            names("--paths shadow-frame"),
            [
                "shadow-frame-refresh",
                "shadow-frame-blend",
                "shadow-frame-copy",
                "shadow-frame"
            ]
        );
        assert_eq!(
            names("--paths shadow-frame-heapsrc"),
            [
                "shadow-frame-heapsrc-refresh",
                "shadow-frame-heapsrc-blend",
                "shadow-frame-heapsrc-copy",
                "shadow-frame-heapsrc"
            ]
        );
        // In the order of --paths, each once.
        let mut both = Path::SHADOW_FRAME_HEAPSRC.to_vec();
        both.extend(Path::SHADOW_FRAME);
        assert_eq!(
            paths("--paths shadow-frame-heapsrc,shadow-frame,shadow-frame-heapsrc"),
            both
        );
        for bad in [
            "shadow-frame-refresh",
            "shadow-frame-blend",
            "shadow-frame-copy",
            "shadow-frame-heapsrc-refresh",
            "shadow-frame-heapsrc-blend",
            "shadow-frame-heapsrc-copy",
            "shadow-frame-heap",
            "frame",
        ] {
            assert!(
                parse_bench(&args(&format!("--paths {bad}"))).is_err(),
                "{bad}"
            );
        }
        // Only the one-frame paths ask for the extra buffer.
        assert!(both.iter().all(|p| p.needs_unblended_base()));
        assert!(
            !paths("--paths blend,blend+sync,heap,shadow,shadow-heapsrc,shadow-refresh")
                .iter()
                .any(|p| p.needs_unblended_base())
        );
    }

    #[test]
    fn the_usage_lists_the_one_frame_paths_as_opt_in() {
        let usage = bench_usage();
        let (before, opt_in) = usage.split_once("Opt-in, only with --paths").unwrap();
        assert!(opt_in.contains("shadow-frame times one whole frame"));
        assert!(opt_in.contains("shadow-frame-heapsrc is the same"));
        // Before the opt-in text only the option's list names them.
        assert_eq!(before.matches("shadow-frame").count(), 3);
        assert!(opt_in.contains("shadow-frame-copysrc is shadow-frame with the mapped overlay"));
        assert!(opt_in.contains("path=shadow-frame-copysrc-refresh, -source (the overlay copy)"));
        // So do the map and direct paths, with what each line contains.
        for text in [
            "path=map-unmap is the two maps plus the two unmaps",
            "path=map-touch is the touch alone",
            "path=map is all of it",
            "path=direct and path=direct-heapsrc, for the opaque overlays only",
        ] {
            assert!(opt_in.contains(text), "{text}");
        }
        assert_eq!(before.matches("map,direct,direct-heapsrc").count(), 1);
        assert_eq!(before.matches("direct").count(), 2);
        assert!(usage.contains("[default: blend,blend+sync,heap,shadow]"));
    }

    #[test]
    fn the_one_frame_path_writes_one_blend_however_many_iterations() {
        // 16x8 output, an 8x4 overlay centred at (4, 2), both pitches larger
        // than the 64-byte row and different.
        let (output, size) = ((16, 8), (8, 4));
        let (source_pitch, target_pitch) = (64 + 16, 64 + 32);
        let source = pitched(output, source_pitch, BASE);
        let before = source.clone();
        for lines in [Path::SHADOW_FRAME, Path::SHADOW_FRAME_HEAPSRC] {
            for (kind, covered, top, rest) in [
                (Kind::Opaque, 32, OPAQUE, OPAQUE),
                (Kind::Premul100, 32, ONCE, ONCE),
                (Kind::Premul25, 8, ONCE, BASE),
            ] {
                let (results, target) = host_frame_case(
                    output,
                    size,
                    kind,
                    back_to_back(5),
                    (&source, source_pitch),
                    target_pitch,
                    lines,
                )
                .unwrap();
                assert_eq!(results.each_ref().map(|r| r.path), lines);
                for r in &results {
                    assert_eq!(r.name, format!("8x4-{}-{}", kind.name(), r.path.name()));
                    assert_eq!((r.dst, r.src, r.covered), (size, size, covered));
                    assert!(r.ns.0 <= r.ns.1 && r.ns.1 <= r.ns.2 && r.ns.1 >= 1);
                }
                let mut want = pitched(output, target_pitch, OUTSIDE);
                for y in 2..6 {
                    let value = if y == 2 { top } else { rest };
                    for x in 4..12 {
                        let at = y * target_pitch + x * 4;
                        want[at..at + 4].copy_from_slice(&value.to_ne_bytes());
                    }
                }
                // The rectangle, the pixels around it and the padding.
                assert_eq!(target, want, "{kind:?}");
                assert_eq!(source, before, "{kind:?}");
            }
        }
        for result in [BASE, OPAQUE, ONCE] {
            assert_ne!(UNWRITTEN, result);
        }
        // An overlay larger than the output is clipped to it.
        let (clipped, _) = host_frame_case(
            output,
            (40, 2),
            Kind::Opaque,
            back_to_back(2),
            (&source, source_pitch),
            target_pitch,
            Path::SHADOW_FRAME,
        )
        .unwrap();
        assert_eq!((clipped[3].dst, clipped[3].covered), ((16, 2), 32));
        // A mapping smaller than the output is refused, on either side.
        for (source, target_pitch) in [
            ((&source[..], 60), target_pitch),
            ((&source[..source_pitch * 7], source_pitch), target_pitch),
            ((&source[..], source_pitch), 64 - 4),
        ] {
            let overlay = overlay_words(output, size, Kind::Opaque);
            let refused = frame_case(
                output,
                size,
                Kind::Opaque,
                back_to_back(1),
                &overlay_surface(output, size, &overlay),
                source.0,
                source.1,
                &mut vec![0u8; target_pitch * 8],
                target_pitch,
                Path::SHADOW_FRAME,
            );
            assert!(refused.unwrap_err().contains("smaller than the output"));
        }
    }

    #[test]
    fn a_compounded_frame_is_refused() {
        let (output, size, pitch) = ((16, 8), (8, 4), 64 + 16);
        let clean = pitched(output, pitch, BASE);
        for kind in [Kind::Premul100, Kind::Premul25] {
            let overlay = overlay_words(output, size, kind);
            let src = overlay_surface(output, size, &overlay);
            let check = |source: &[u8], target: &[u8]| {
                check_frame(output, size, kind, &src, source, pitch, target, pitch)
            };
            // The shadow path does not refresh: one iteration blends once,
            // two blend the second time over the first result.
            let once = host_shadow_case(output, size, kind, back_to_back(1), pitch, Path::SHADOW)
                .unwrap()
                .1;
            let twice = host_shadow_case(output, size, kind, back_to_back(2), pitch, Path::SHADOW)
                .unwrap()
                .1;
            assert_eq!(check(&clean, &once), Ok(()));
            let refused = check(&clean, &twice).unwrap_err();
            assert!(refused.contains("differs from one blend"), "{refused}");
            // A target never copied into, and a source that was written.
            let refused = check(&clean, &pitched(output, pitch, UNWRITTEN)).unwrap_err();
            assert!(refused.contains("differs from one blend"), "{refused}");
            let refused = check(&once, &once).unwrap_err();
            assert!(refused.contains("refresh source"), "{refused}");
            // The whole case refuses to refresh from an earlier result.
            let refused = host_frame_case(
                output,
                size,
                kind,
                back_to_back(2),
                (&once, pitch),
                pitch,
                Path::SHADOW_FRAME,
            )
            .unwrap_err();
            assert!(
                refused.starts_with(&format!("8x4-{}-shadow-frame: ", kind.name())),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_canned_log_with_the_one_frame_paths_is_accepted_by_the_summary_script() {
        let log = canned_log(true, true);
        // The lines of one case, in order: 6 default, 4 opt-in, 8 one-frame.
        let paths: Vec<&str> = log
            .lines()
            .filter(|l| l.starts_with("BENCH case=64x64-premul25-"))
            .map(|l| l.split(" path=").nth(1).unwrap())
            .map(|l| l.split(' ').next().unwrap())
            .collect();
        assert_eq!(paths.len(), 18);
        assert_eq!(
            paths[10..],
            [
                "shadow-frame-refresh",
                "shadow-frame-blend",
                "shadow-frame-copy",
                "shadow-frame",
                "shadow-frame-heapsrc-refresh",
                "shadow-frame-heapsrc-blend",
                "shadow-frame-heapsrc-copy",
                "shadow-frame-heapsrc"
            ]
        );
        let Some(stdout) = summarise_with_script(&log, "frame") else {
            return;
        };
        // 4 sizes x 3 kinds x 18 lines.
        assert!(stdout.contains("Verdict: OK, 216 cases"), "{stdout}");
        // covered is the blend's on every line, the refresh and copy included.
        for path in &paths[10..] {
            assert!(
                stdout.contains(&format!(
                    "| 64x64-premul25-{path} | 64x64 | 64x64 | 1024 | {path} |"
                )),
                "{stdout}"
            );
        }
    }

    /// `kind`'s overlay of the clipped `size` as a stand-in for its mapping:
    /// rows `pitch` bytes apart, the padding 0xEE.
    fn mapped_overlay(output: (u32, u32), size: (u32, u32), kind: Kind, pitch: usize) -> Vec<u8> {
        let (clipped, _) = placement(size, output);
        let mut bytes = pitched(clipped, pitch, UNWRITTEN);
        let words = overlay_words(output, size, kind);
        copy_rect(
            &words,
            clipped.0 as usize,
            &mut bytes,
            pitch,
            (0, 0),
            clipped,
        );
        bytes
    }

    /// [`frame_copysrc_case`] on host memory, the overlay and the refresh
    /// source as bytes and pitch, the target as for [`host_frame_case`] with
    /// 32 bytes of padding per row. Returns the results and the target.
    fn host_copysrc_case(
        output: (u32, u32),
        size: (u32, u32),
        kind: Kind,
        rounds: Rounds,
        overlay: (&[u8], usize),
        source: (&[u8], usize),
    ) -> Result<([CaseResult; 5], Vec<u8>), String> {
        let target_pitch = output.0 as usize * 4 + 32;
        let mut target = pitched(output, target_pitch, OUTSIDE);
        let results = frame_copysrc_case(
            output,
            size,
            kind,
            rounds,
            overlay.0,
            overlay.1,
            source.0,
            source.1,
            &mut target,
            target_pitch,
        )?;
        Ok((results, target))
    }

    #[test]
    fn the_copysrc_selection_parses_and_its_parts_do_not() {
        let args = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        let paths = |t: &str| parse_bench(&args(t)).unwrap().unwrap().paths;
        let names: Vec<&str> = paths("--paths shadow-frame-copysrc")
            .into_iter()
            .map(Path::name)
            .collect();
        assert_eq!(
            names,
            [
                "shadow-frame-copysrc-refresh",
                "shadow-frame-copysrc-source",
                "shadow-frame-copysrc-blend",
                "shadow-frame-copysrc-copy",
                "shadow-frame-copysrc"
            ]
        );
        for part in &names[..4] {
            assert!(parse_bench(&args(&format!("--paths {part}"))).is_err());
        }
        assert!(parse_bench(&args("--paths copysrc")).is_err());
        // In the order of --paths, each once.
        let mut both = Path::SHADOW_FRAME_COPYSRC.to_vec();
        both.extend(Path::SHADOW_FRAME);
        assert_eq!(
            paths("--paths shadow-frame-copysrc,shadow-frame,shadow-frame-copysrc"),
            both
        );
        assert!(both.iter().all(|p| p.needs_unblended_base()));
        for kind in Kind::ALL {
            assert!(both.iter().all(|p| p.runs(kind)));
        }
    }

    #[test]
    fn the_copysrc_path_writes_what_the_one_frame_path_writes() {
        // 16x8 output, an 8x4 overlay centred at (4, 2), every mapping with a
        // pitch of its own that is larger than its row.
        let (output, size) = ((16, 8), (8, 4));
        let (overlay_pitch, source_pitch) = (32 + 16, 64 + 16);
        let source = pitched(output, source_pitch, BASE);
        let before = source.clone();
        for kind in Kind::ALL {
            let overlay = mapped_overlay(output, size, kind, overlay_pitch);
            let (results, target) = host_copysrc_case(
                output,
                size,
                kind,
                back_to_back(5),
                (&overlay, overlay_pitch),
                (&source, source_pitch),
            )
            .unwrap();
            let (frame, want) = host_frame_case(
                output,
                size,
                kind,
                back_to_back(5),
                (&source, source_pitch),
                64 + 32,
                Path::SHADOW_FRAME,
            )
            .unwrap();
            // The rectangle, the pixels around it and the padding.
            assert_eq!(target, want, "{kind:?}");
            assert_eq!(source, before, "{kind:?}");
            assert_eq!(
                results.each_ref().map(|r| r.path),
                Path::SHADOW_FRAME_COPYSRC
            );
            for r in &results {
                assert_eq!(r.name, format!("8x4-{}-{}", kind.name(), r.path.name()));
                assert_eq!((r.dst, r.src, r.covered), (size, size, frame[3].covered));
                assert!(r.ns.0 <= r.ns.1 && r.ns.1 <= r.ns.2 && r.ns.1 >= 1);
            }
            // The total spans all four parts of an iteration.
            assert!(results[..4].iter().all(|r| r.ns.2 <= results[4].ns.2));
            // What the heap overlay is cleared to is in no overlay, so the
            // check after the timing sees every pixel that was not copied.
            assert!(!overlay_words(output, size, kind).contains(&UNWRITTEN));
        }
        // An overlay larger than the output is clipped to it.
        let row = mapped_overlay(output, (40, 2), Kind::Opaque, 64);
        let clipped = host_copysrc_case(
            output,
            (40, 2),
            Kind::Opaque,
            back_to_back(2),
            (&row, 64),
            (&source, source_pitch),
        )
        .unwrap()
        .0;
        assert_eq!((clipped[4].dst, clipped[4].covered), ((16, 2), 32));
    }

    #[test]
    fn the_copysrc_path_refuses_wrong_pixels_and_small_mappings() {
        let (output, size) = ((16, 8), (8, 4));
        let clean = pitched(output, 64, BASE);
        for kind in Kind::ALL {
            let overlay = mapped_overlay(output, size, kind, 32);
            let run = |overlay: (&[u8], usize), source: (&[u8], usize)| {
                host_copysrc_case(output, size, kind, back_to_back(2), overlay, source)
            };
            // Refreshed from anything but the base colour.
            let refused = run((&overlay, 32), (&pitched(output, 64, OUTSIDE), 64)).unwrap_err();
            let name = format!("8x4-{}-shadow-frame-copysrc: ", kind.name());
            assert!(refused.starts_with(&name), "{refused}");
            assert!(refused.contains("refresh source"), "{refused}");
            // Mappings that do not hold their pixels.
            for (overlay, source, why) in [
                ((&overlay[..], 28), (&clean[..], 64), "than the overlay"),
                ((&overlay[..127], 32), (&clean[..], 64), "than the overlay"),
                ((&overlay[..], 32), (&clean[..], 60), "than the output"),
                ((&overlay[..], 32), (&clean[..511], 64), "than the output"),
            ] {
                let refused = run(overlay, source).unwrap_err();
                assert!(refused.contains(why), "{refused}");
            }
        }
    }

    #[test]
    fn a_log_with_the_copysrc_path_is_accepted_by_the_summary_script() {
        let output = (640, 360);
        let source = pitched(output, 640 * 4, BASE);
        let mut lines = vec![header_line(
            &utc_iso(1_798_106_400),
            "host-test",
            output,
            PixelFormat::XRGB8888,
            back_to_back(3),
        )];
        for size in BENCH_SIZES {
            for kind in Kind::ALL {
                let overlay = mapped_overlay(output, size, kind, 640 * 4);
                let (results, _) = host_copysrc_case(
                    output,
                    size,
                    kind,
                    back_to_back(3),
                    (&overlay, 640 * 4),
                    (&source, 640 * 4),
                )
                .unwrap();
                lines.extend(results.iter().map(case_line));
            }
        }
        lines.push(end_line(lines.len() - 1));
        let Some(stdout) = summarise_with_script(&(lines.join("\n") + "\n"), "copysrc") else {
            return;
        };
        // 4 sizes x 3 kinds x 5 lines, covered= the blend's on every one.
        assert!(stdout.contains("Verdict: OK, 60 cases"), "{stdout}");
        for path in Path::SHADOW_FRAME_COPYSRC.map(Path::name) {
            assert!(
                stdout.contains(&format!(
                    "| 64x64-premul25-{path} | 64x64 | 64x64 | 1024 | {path} |"
                )),
                "{stdout}"
            );
        }
    }

    #[test]
    fn the_map_and_direct_selections_parse_and_the_map_parts_do_not() {
        let args = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        let names = |t: &str| {
            let paths = parse_bench(&args(t)).unwrap().unwrap().paths;
            paths.into_iter().map(Path::name).collect::<Vec<_>>()
        };
        assert_eq!(names("--paths map"), ["map-unmap", "map-touch", "map"]);
        assert_eq!(names("--paths direct"), ["direct"]);
        assert_eq!(names("--paths direct-heapsrc"), ["direct-heapsrc"]);
        // In the order of --paths, each once.
        assert_eq!(
            names("--paths direct-heapsrc,map,heap,direct,map"),
            [
                "direct-heapsrc",
                "map-unmap",
                "map-touch",
                "map",
                "heap",
                "direct"
            ]
        );
        for bad in [
            "map-unmap",
            "map-touch",
            "unmap",
            "direct-map",
            "direct+sync",
        ] {
            assert!(
                parse_bench(&args(&format!("--paths {bad}"))).is_err(),
                "{bad}"
            );
        }
        for kind in Kind::ALL {
            for path in [Path::Direct, Path::DirectHeapsrc] {
                assert_eq!(path.runs(kind), kind == Kind::Opaque);
            }
            assert!(Path::ALL.iter().chain(&Path::MAP).all(|p| p.runs(kind)));
            assert!(!Path::MAP.iter().any(|p| p.needs_unblended_base()));
        }
    }

    #[test]
    fn every_page_of_the_rectangle_is_touched_once() {
        let page = 4096;
        for (pitch, pos, size) in [
            // 1920x1080 output: a page holds parts of one or two rows.
            (7680, (928, 508), (64, 64)),
            (7680, (0, 0), (1920, 1080)),
            (7680, (0, 480), (1920, 120)),
            // Several rows per page, and a pitch that is no divisor of it.
            (256, (0, 0), (64, 64)),
            (400, (7, 3), (50, 90)),
            // A row over many pages, starting inside one.
            (40_000, (1000, 1), (9000, 2)),
        ] {
            let mut pages = std::collections::BTreeMap::new();
            for y in pos.1 as usize..(pos.1 + size.1) as usize {
                for x in pos.0 as usize..(pos.0 + size.0) as usize {
                    let word = y * pitch / 4 + x;
                    pages.entry(word * 4 / page).or_insert(word);
                }
            }
            let want: Vec<usize> = pages.into_values().collect();
            assert_eq!(
                page_words(pitch, pos, size, page),
                want,
                "{pitch} {pos:?} {size:?}"
            );
        }
    }

    /// A stand-in dumb buffer: its bytes, and a log of its maps and unmaps.
    struct FakeBuffer<'a> {
        name: &'static str,
        words: Vec<u32>,
        log: &'a std::cell::RefCell<Vec<String>>,
    }

    struct FakeMapping<'b> {
        name: &'static str,
        words: &'b mut [u32],
        log: &'b std::cell::RefCell<Vec<String>>,
    }

    impl AsMut<[u8]> for FakeMapping<'_> {
        fn as_mut(&mut self) -> &mut [u8] {
            bytemuck::cast_slice_mut(self.words)
        }
    }

    impl Drop for FakeMapping<'_> {
        fn drop(&mut self) {
            self.log.borrow_mut().push(format!("unmap {}", self.name));
        }
    }

    impl Mappable for FakeBuffer<'_> {
        fn map(&mut self) -> Result<impl AsMut<[u8]>, String> {
            self.log.borrow_mut().push(format!("map {}", self.name));
            Ok(FakeMapping {
                name: self.name,
                words: &mut self.words,
                log: self.log,
            })
        }
    }

    /// [`map_case`] on stand-ins with 64-byte pages. Returns the results, the
    /// base (filled with [`OUTSIDE`] before) and the log.
    fn host_map_case(
        output: (u32, u32),
        size: (u32, u32),
        kind: Kind,
        rounds: Rounds,
    ) -> ([CaseResult; 3], Vec<u32>, Vec<String>) {
        let log = std::cell::RefCell::new(Vec::new());
        let ((w, _), _) = placement(size, output);
        let mut base = FakeBuffer {
            name: "base",
            words: vec![OUTSIDE; output.0 as usize * output.1 as usize],
            log: &log,
        };
        let mut overlay = FakeBuffer {
            name: "overlay",
            words: overlay_words(output, size, kind),
            log: &log,
        };
        let results = map_case(
            output,
            size,
            kind,
            rounds,
            &mut base,
            &mut overlay,
            (output.0 as usize * 4, w as usize * 4),
            64,
        )
        .unwrap();
        let words = base.words;
        (results, words, log.into_inner())
    }

    #[test]
    fn the_map_path_maps_touches_and_unmaps_in_the_order_of_the_blender() {
        // 32x8 output: two 64-byte pages per row. The 8x4 overlay at (12, 2)
        // lies on both pages of its rows, from word 12 and from word 16.
        for kind in Kind::ALL {
            let (results, base, log) = host_map_case((32, 8), (8, 4), kind, back_to_back(2));
            let once = ["map base", "map overlay", "unmap overlay", "unmap base"];
            assert_eq!(log, [once, once].concat());
            assert_eq!(results.each_ref().map(|r| r.path), Path::MAP);
            for r in &results {
                assert_eq!(r.name, format!("8x4-{}-{}", kind.name(), r.path.name()));
                assert_eq!((r.dst, r.src, r.covered), ((8, 4), (8, 4), 32));
                assert!(r.ns.0 <= r.ns.1 && r.ns.1 <= r.ns.2 && r.ns.1 >= 1);
            }
            let mut want = vec![OUTSIDE; 32 * 8];
            for y in 2..6 {
                want[y * 32 + 12] = BASE;
                want[y * 32 + 16] = BASE;
            }
            assert_eq!(base, want);
        }
    }

    /// [`direct_case`] of `pixels` into a stand-in base of `stride` words per
    /// row filled with [`OUTSIDE`]. Returns the result and the base.
    fn host_direct_case(
        output: (u32, u32),
        size: (u32, u32),
        pixels: &[u32],
        stride: usize,
        path: Path,
    ) -> Result<(CaseResult, Vec<u32>), String> {
        let mut base = vec![OUTSIDE; stride * output.1 as usize];
        let src = overlay_surface(output, size, pixels);
        let result = direct_case(output, size, back_to_back(3), &src, &mut base, stride, path)?;
        Ok((result, base))
    }

    #[test]
    fn the_direct_path_writes_what_the_opaque_blend_writes() {
        // 16x8 output, 4 words of padding per row, an 8x4 overlay at (4, 2).
        // Every pixel its own value, with every kind of unused top byte.
        let (output, size, stride) = ((16, 8), (8, 4), 16 + 4);
        let pixels: Vec<u32> = (0..32u32).map(|i| (i * 0x0811_1111) ^ 0x1234).collect();
        assert!(pixels.iter().any(|p| p >> 24 != 0xFF));
        let mut want = vec![OUTSIDE; stride * 8];
        let mut dst = SurfaceMut {
            pixels: &mut want,
            width: 16,
            height: 8,
            stride: stride as u32,
        };
        blend_once(
            &mut dst,
            (4, 2),
            &overlay_surface(output, size, &pixels),
            &bench_params(Kind::Opaque),
            &mut Vec::new(),
        )
        .unwrap();
        for path in [Path::Direct, Path::DirectHeapsrc] {
            let (r, base) = host_direct_case(output, size, &pixels, stride, path).unwrap();
            // The rectangle, the pixels around it and the padding.
            assert_eq!(base, want);
            assert_eq!(base[2 * stride + 4], pixels[0] | 0xFF00_0000);
            assert_eq!(r.name, format!("8x4-opaque-{}", path.name()));
            assert_eq!((r.path, r.dst, r.src, r.covered), (path, size, size, 32));
            assert!(r.ns.0 <= r.ns.1 && r.ns.1 <= r.ns.2 && r.ns.1 >= 1);
        }
        // Clipped to the output; a base smaller than the output is refused.
        let row = overlay_words(output, (40, 2), Kind::Opaque);
        let (r, _) = host_direct_case(output, (40, 2), &row, stride, Path::Direct).unwrap();
        assert_eq!((r.dst, r.covered), ((16, 2), 32));
        let refused = host_direct_case(output, size, &pixels, 15, Path::Direct).unwrap_err();
        assert!(refused.contains("smaller than the output"), "{refused}");
    }

    #[test]
    fn the_direct_check_refuses_other_pixels_than_the_opaque_blend() {
        let (output, size) = ((16, 8), (8, 4));
        // An overlay whose unused byte is 0: the blend sets it to 0xFF.
        let pixels = vec![OPAQUE & 0x00FF_FFFF; 32];
        let src = overlay_surface(output, size, &pixels);
        let check = |target: &[u32]| {
            let bytes = bytemuck::cast_slice(target);
            check_one_blend(output, size, Kind::Opaque, &src, bytes, 64)
        };
        let filled = |value: u32| vec![value; 16 * 8];
        assert_eq!(check(&filled(OPAQUE)), Ok(()));
        // Copied without the 0xFF byte, never written, one pixel missed.
        let mut missed = filled(OPAQUE);
        missed[5 * 16 + 11] = UNWRITTEN;
        for wrong in [filled(OPAQUE & 0x00FF_FFFF), filled(UNWRITTEN), missed] {
            let refused = check(&wrong).unwrap_err();
            assert!(refused.contains("differs from one blend"), "{refused}");
        }
    }

    #[test]
    fn a_log_with_the_map_and_direct_paths_is_accepted_by_the_summary_script() {
        let output = (640, 360);
        let args = ["--paths".to_string(), "map,direct,direct-heapsrc".into()];
        let paths = parse_bench(&args).unwrap().unwrap().paths;
        let mut lines = vec![header_line(
            &utc_iso(1_798_106_400),
            "host-test",
            output,
            PixelFormat::XRGB8888,
            back_to_back(3),
        )];
        for size in BENCH_SIZES {
            for kind in Kind::ALL {
                let mut map = host_map_case(output, size, kind, back_to_back(3))
                    .0
                    .into_iter();
                let pixels = overlay_words(output, size, kind);
                for &path in paths.iter().filter(|p| p.runs(kind)) {
                    let result = if Path::MAP.contains(&path) {
                        map.next().unwrap()
                    } else {
                        host_direct_case(output, size, &pixels, 640, path)
                            .unwrap()
                            .0
                    };
                    assert_eq!(result.path, path);
                    lines.push(case_line(&result));
                }
            }
        }
        let names = |kind: &str| -> Vec<&str> {
            let start = format!("BENCH case=64x64-{kind}-");
            lines
                .iter()
                .filter_map(|l| l.strip_prefix(&start)?.split(' ').next())
                .collect()
        };
        assert_eq!(
            names("opaque"),
            ["map-unmap", "map-touch", "map", "direct", "direct-heapsrc"]
        );
        for kind in ["premul100", "premul25"] {
            assert_eq!(names(kind), ["map-unmap", "map-touch", "map"]);
        }
        lines.push(end_line(lines.len() - 1));
        let log = lines.join("\n") + "\n";
        let Some(stdout) = summarise_with_script(&log, "map-direct") else {
            return;
        };
        // 4 sizes x (5 opaque + 3 + 3 lines).
        assert!(stdout.contains("Verdict: OK, 44 cases"), "{stdout}");
        // covered is the whole rectangle, whatever the kind.
        assert!(
            stdout.contains("| 64x64-premul25-map-touch | 64x64 | 64x64 | 4096 | map-touch |"),
            "{stdout}"
        );
    }

    #[test]
    fn the_gap_option_parses_and_refuses() {
        let args = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        let gap = |t: &str| parse_bench(&args(t)).unwrap().unwrap().gap_us;
        assert_eq!(gap(""), 0);
        assert_eq!(gap("--gap-us 16667"), 16_667);
        assert_eq!(gap("--gap-us=2000 --paths heap"), 2000);
        assert_eq!(gap("--gap-us 1000000"), BENCH_MAX_GAP_US);
        // 0 is the run without the option.
        assert_eq!(
            parse_bench(&args("--gap-us 0")),
            Ok(Some(BenchOptions::default()))
        );
        for (bad, why) in [
            ("--gap-us 1000001", "at most 1000000"),
            ("--gap-us 99999999999", "not a number"),
            ("--gap-us x", "not a number"),
            ("--gap-us 2ms", "not a number"),
            ("--gap-us 1.5", "not a number"),
            ("--gap-us -1", "not a number"),
            ("--gap-us=", "not a number"),
            ("--gap-us", "needs a value"),
            ("--gap-us --soc x", "needs a value"),
        ] {
            let refused = parse_bench(&args(bad)).unwrap_err();
            assert!(refused.contains(why), "{bad}: {refused}");
        }
    }

    #[test]
    fn only_a_paced_header_names_the_gap() {
        let header = |rounds| {
            header_line(
                "2026-12-24T10:00:00Z",
                "fsl,imx8mp",
                (1920, 1080),
                PixelFormat::XRGB8888,
                rounds,
            )
        };
        let plain = "PRECOMPOSE-BENCH v1 date=2026-12-24T10:00:00Z soc=fsl,imx8mp \
                     output=1920x1080 format=XR24 iterations=100";
        assert_eq!(header(back_to_back(100)), plain);
        let paced = Rounds {
            iterations: 100,
            gap_us: 2000,
        };
        assert_eq!(header(paced), format!("{plain} gap_us=2000"));
    }

    #[test]
    fn every_path_sleeps_before_each_iteration_and_does_not_time_it() {
        // Tiny cases, so that a sample holding the 20 ms sleep stands out.
        let (output, size, kind) = ((16, 8), (8, 4), Kind::Opaque);
        let rounds = Rounds {
            iterations: 3,
            gap_us: 20_000,
        };
        let pixels = overlay_words(output, size, kind);
        let base = pitched(output, 64, BASE);
        let paced = |what: &str, run: &dyn Fn() -> Vec<CaseResult>| {
            let start = std::time::Instant::now();
            let results = run();
            // One sleep per iteration, the first included.
            assert!(start.elapsed() >= Duration::from_millis(60), "{what}");
            for r in results {
                assert!(r.ns.0 < 20_000_000, "{what}: {r:?}");
            }
        };
        paced("heap", &|| {
            vec![host_case(output, size, kind, rounds).unwrap()]
        });
        for lines in [Path::SHADOW, Path::SHADOW_HEAPSRC] {
            paced("shadow", &|| {
                let run = host_shadow_case(output, size, kind, rounds, 64, lines);
                run.unwrap().0.to_vec()
            });
        }
        paced("shadow-refresh", &|| {
            vec![refresh_case(output, size, kind, rounds, &base, 64).unwrap()]
        });
        for lines in [Path::SHADOW_FRAME, Path::SHADOW_FRAME_HEAPSRC] {
            paced("shadow-frame", &|| {
                let run = host_frame_case(output, size, kind, rounds, (&base, 64), 64, lines);
                run.unwrap().0.to_vec()
            });
        }
        paced("shadow-frame-copysrc", &|| {
            let overlay = mapped_overlay(output, size, kind, 48);
            let run = host_copysrc_case(output, size, kind, rounds, (&overlay, 48), (&base, 64));
            run.unwrap().0.to_vec()
        });
        paced("map", &|| {
            host_map_case(output, size, kind, rounds).0.to_vec()
        });
        paced("direct", &|| {
            let mut base = vec![OUTSIDE; 16 * 8];
            let src = overlay_surface(output, size, &pixels);
            vec![direct_case(output, size, rounds, &src, &mut base, 16, Path::Direct).unwrap()]
        });
    }

    #[test]
    fn a_paced_log_is_labelled_by_the_summary_script() {
        let plain = canned_log(false, false);
        assert!(!plain.contains("gap_us"));
        let paced = plain.replacen(" iterations=3\n", " iterations=3 gap_us=2000\n", 1);
        let header = header_line(
            &utc_iso(1_798_106_400),
            "host-test",
            (640, 360),
            PixelFormat::XRGB8888,
            Rounds {
                iterations: 3,
                gap_us: 2000,
            },
        );
        assert_eq!(paced.lines().next(), Some(header.as_str()));
        let (Some(plain), Some(paced)) = (
            summarise_with_script(&plain, "unpaced"),
            summarise_with_script(&paced, "paced"),
        ) else {
            return;
        };
        assert!(!plain.contains("gap_us"), "{plain}");
        assert!(paced.starts_with("Table: "), "{paced}");
        let caption = paced.lines().next().unwrap();
        assert!(caption.contains("gap_us=2000"), "{caption}");
        assert!(paced.contains("Verdict: OK, 72 cases"), "{paced}");
    }
}
