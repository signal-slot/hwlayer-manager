//! `--max-compositions` and the `precompose-fill` row: two follow-ups of
//! the pre-composition fallback (`docs/precomposition-design.md` §10 (b)
//! and (c)) for the harness. The `--precompose` rows themselves are in
//! `precompose.rs`; this module adds no code there.
//!
//! # `--max-compositions 2`
//!
//! With `--precompose` only. The session calls
//! [`Engine::set_max_compositions`] with the value
//! (`docs/precomposition-q10-multi.md`), so that a frame that no single
//! composition places may be planned with two disjoint ones. The `VERDICT`
//! reason then adds how many compositions each committed composed frame had
//! ([`verdict_note`]): `max-compositions 2: 1 composition in N frames, 2 in
//! M frames`. Rows A1-A6 have one engine-writable layer (layer 0), so their
//! frames get at most one composition: the note says so by its counts
//! rather than by assumption.
//!
//! # `precompose-fill`
//!
//! The stopped-producer row (`docs/precomposition-q10-stopped-producer.md`
//! §5, test 11 for the engine side). It implies `--precompose`:
//!
//! 1. The producer of the destination layer *D* (layer 0) presents one
//!    frame with an overlay (layer 1), then stops.
//! 2. For each of `--frames` frames ([`FILL_FRAMES`] by default) the engine
//!    fills one of two alternating engine-writable spares from a
//!    registered background *G* with [`Engine::fill_buffer`]; the overlay
//!    is redrawn (a white band moves across it); the frame is presented
//!    with the spare as *D*, so the overlay is blended into the spare when
//!    the output has too few planes, or shown on its own plane otherwise.
//! 3. The `VERDICT` reason gives the frames, the fills and their pixels,
//!    and the composed frames and their compositions.
//!
//! The fills use a blender of the row's own, bound to *G* and the spares;
//! the commits use the session's (`precompose.rs`). Both are CPU writes
//! into a framebuffer: a filled or composed frame is CPU pre-composition,
//! not hardware composition, and never counts toward M1-M3 (design §1).

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use composition_core::{BufferId, BufferLookup as _, BufferState, Layer, Plan, Rect, Size};
use composition_drm::DrmBlender;

use crate::draw::Op;
use crate::record::Record;
use crate::scenarios::{print_resources, Outcome};
use crate::session::{describe, planes_of, Options, ProducerMode, Session, LATCH_TIMEOUT};
use crate::stats::Usage;

type Scenario = fn(&Options) -> Result<Outcome, String>;

/// The name of the stopped-producer row.
pub const FILL_ROW: &str = "precompose-fill";

/// The scenarios of this module, for the scenario table: name, entry and
/// help text. `all` never runs them.
pub const SCENARIOS: [(&str, Scenario, &str); 1] = [(
    FILL_ROW,
    fill_row,
    "implies --precompose: the producer of the bottom layer stops; each frame the\n\
     \x20                 engine fills one of two spares from a background (Engine::fill_buffer)\n\
     \x20                 and the moving overlay is presented over it, --frames frames; CPU only",
)];

/// Whether `scenario` is a row of this module.
pub fn is_scenario(scenario: &str) -> bool {
    SCENARIOS.iter().any(|(name, _, _)| *name == scenario)
}

/// Default frame count of `precompose-fill` after the producer stopped.
pub const FILL_FRAMES: u32 = 120;

/// The values `--max-compositions` takes.
pub const MAX_COMPOSITIONS: [usize; 2] = [1, 2];

/// Parses the value of `--max-compositions`: 1 (the default) or 2.
pub fn parse_max_compositions(text: &str) -> Result<usize, String> {
    text.parse::<usize>()
        .ok()
        .filter(|n| MAX_COMPOSITIONS.contains(n))
        .ok_or_else(|| format!("--max-compositions: 1 or 2, not {text}"))
}

/// Refuses what this module does not define: `--max-compositions` without
/// `--precompose` (the fill row implies it), and the fill row with
/// external producers (their buffers are not bound to a blender) or a
/// `--provoke` trigger.
pub fn check_options(
    scenario: &str,
    precompose: bool,
    max_compositions: usize,
    producers: &ProducerMode,
    provoke: crate::provoke::Provoke,
) -> Result<(), String> {
    if max_compositions != 1 && !precompose && !is_scenario(scenario) {
        return Err("--max-compositions is for --precompose only".into());
    }
    if is_scenario(scenario) {
        if !matches!(producers, ProducerMode::Local) {
            return Err(format!("{scenario} is for --producers local only"));
        }
        if provoke != crate::provoke::Provoke::Off {
            return Err(format!("{scenario} does not combine with --provoke"));
        }
    }
    Ok(())
}

// ------------------------------------------------- per-frame counts

/// Committed composed frames with one composition, since [`reset`].
static ONE: AtomicU32 = AtomicU32::new(0);
/// Committed composed frames with two or more.
static MORE: AtomicU32 = AtomicU32::new(0);
/// Most compositions of one committed frame.
static MOST: AtomicU32 = AtomicU32::new(0);

/// Starts the counts of [`verdict_note`] again; called before a scenario.
pub fn reset() {
    ONE.store(0, Ordering::Relaxed);
    MORE.store(0, Ordering::Relaxed);
    MOST.store(0, Ordering::Relaxed);
}

/// Counts a committed frame of a plan with `compositions` compositions
/// (none: not counted).
pub fn count_frame(compositions: usize) {
    let n = u32::try_from(compositions).unwrap_or(u32::MAX);
    match n {
        0 => return,
        1 => ONE.fetch_add(1, Ordering::Relaxed),
        _ => MORE.fetch_add(1, Ordering::Relaxed),
    };
    MOST.fetch_max(n, Ordering::Relaxed);
}

/// What the `VERDICT` reason of a run with `--max-compositions` adds.
pub fn verdict_note(max: usize) -> String {
    note_text(
        max,
        ONE.load(Ordering::Relaxed),
        MORE.load(Ordering::Relaxed),
        MOST.load(Ordering::Relaxed),
    )
}

fn note_text(max: usize, one: u32, more: u32, most: u32) -> String {
    if one == 0 && more == 0 {
        return format!("max-compositions {max}: no frame composed");
    }
    let mut text = format!("max-compositions {max}: 1 composition in {one} frames, 2 in ");
    if most > 2 {
        text.push_str(&format!("{more} frames (up to {most})"));
    } else {
        text.push_str(&format!("{more} frames"));
    }
    text
}

// ------------------------------------------------- precompose-fill

/// The buffers and geometry of the fill row.
#[derive(Clone, Copy, Debug)]
pub struct FillLayout {
    /// The output's size, the size of *G* and of the spares.
    pub size: Size,
    /// The registered background the spares are filled from.
    pub background: BufferId,
    /// The two engine-writable spares, presented in turn as *D*.
    pub spares: [BufferId; 2],
    /// The overlay's two buffers, redrawn in turn.
    pub overlays: [BufferId; 2],
    /// The overlay's size.
    pub overlay_size: Size,
    /// Where the overlay is shown.
    pub overlay_at: Rect,
}

impl FillLayout {
    /// The layers of frame `n`: spare and overlay `n % 2`.
    pub fn layers(&self, n: u32) -> [Layer; 2] {
        let i = (n % 2) as usize;
        [
            Layer::new(self.spares[i], whole(self.size), whole(self.size), 0),
            Layer::new(
                self.overlays[i],
                whole(self.overlay_size),
                self.overlay_at,
                1,
            ),
        ]
    }
}

fn whole(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

/// What the fill loop needs of a session; [`Session`] on a device, an
/// engine on the fake backend in the tests.
pub trait FillHost {
    /// Waits until `id` is idle ([`BufferState::Ready`]).
    fn idle(&mut self, id: BufferId) -> Result<(), String>;
    /// [`Engine::fill_buffer`] of `spare` from `background`; the pixels.
    fn fill(&mut self, spare: BufferId, background: BufferId) -> Result<u32, String>;
    /// Whether `id` is marked blended ([`Engine::buffer_blended`]).
    fn blended(&self, id: BufferId) -> Option<bool>;
    /// Redraws overlay buffer `id` for frame `n`.
    fn draw_overlay(&mut self, id: BufferId, n: u32) -> Result<(), String>;
    /// Validates, commits and waits for the latch of `layers`; the plan.
    fn show(&mut self, layers: &[Layer]) -> Result<Plan, String>;
}

/// What the fill loop saw.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FillCounts {
    /// Frames presented with a filled spare as *D*.
    pub frames: u32,
    /// Successful fills.
    pub fills: u32,
    /// Pixels they wrote.
    pub fill_pixels: u64,
    /// Of `frames`, those whose plan had a composition.
    pub composed: u32,
    /// Compositions over those frames.
    pub compositions: u32,
    /// The planes of the last frame presented.
    pub last_planes: Vec<u32>,
    /// Checks that failed, in order; the loop stops at a fill or present
    /// that failed.
    pub failures: Vec<String>,
}

/// The frames after the producer of *D* stopped: `frames` times, fill a
/// spare from the background, redraw the overlay, present the spare under
/// it. A failure is recorded and stops the loop; an `Err` is one of the
/// host's (a stop, a buffer not released in time).
pub fn run_stopped_producer<H: FillHost>(
    host: &mut H,
    layout: &FillLayout,
    frames: u32,
) -> Result<FillCounts, String> {
    let mut counts = FillCounts::default();
    let area = u64::from(layout.size.width) * u64::from(layout.size.height);
    for n in 0..frames {
        let layers = layout.layers(n);
        let (spare, overlay) = (layers[0].buffer, layers[1].buffer);
        host.idle(spare)?;
        host.idle(overlay)?;
        let pixels = match host.fill(spare, layout.background) {
            Ok(pixels) => pixels,
            Err(error) => {
                counts
                    .failures
                    .push(format!("frame {n}: fill of buffer {}: {error}", spare.0));
                break;
            }
        };
        counts.fills += 1;
        counts.fill_pixels += u64::from(pixels);
        if u64::from(pixels) != area {
            counts.failures.push(format!(
                "frame {n}: fill of buffer {} wrote {pixels} pixels, expected {area}",
                spare.0
            ));
        }
        if host.blended(spare) != Some(false) {
            counts.failures.push(format!(
                "frame {n}: buffer {} is still marked blended after its fill",
                spare.0
            ));
        }
        host.draw_overlay(overlay, n)?;
        let plan = match host.show(&layers) {
            Ok(plan) => plan,
            Err(error) => {
                counts.failures.push(format!("frame {n}: {error}"));
                break;
            }
        };
        counts.frames += 1;
        counts.last_planes = planes_of(&plan);
        let compositions = plan.compositions().len();
        if compositions > 0 {
            counts.composed += 1;
            counts.compositions += u32::try_from(compositions).unwrap_or(u32::MAX);
            let step = format!("{FILL_ROW} frame {n}");
            counts
                .failures
                .extend(crate::precompose::check_composition(&step, &layers, &plan));
        } else if !plan.assignments().iter().any(|a| a.layer == 0) {
            counts
                .failures
                .push(format!("frame {n}: the spare is on no plane"));
        }
    }
    Ok(counts)
}

/// The `VERDICT` reason of a fill row whose checks passed.
pub fn fill_reason(layout: &FillLayout, counts: &FillCounts) -> String {
    format!(
        "stopped producer: {} frames from filled spares {},{} (background {}); \
         fills {} ({} pixels); composed {} frames ({} compositions)",
        counts.frames,
        layout.spares[0].0,
        layout.spares[1].0,
        layout.background.0,
        counts.fills,
        counts.fill_pixels,
        counts.composed,
        counts.compositions
    )
}

/// The overlay's picture at frame `n`: red, framed yellow, a white band
/// moving right by 8 pixels a frame.
pub fn overlay_ops(size: Size, n: u32, red: u32, yellow: u32, white: u32) -> Vec<Op> {
    let band_w = 32.min(size.width);
    let x = (n.wrapping_mul(8) % (size.width - band_w + 1)) as i32;
    vec![
        Op::Fill {
            rect: whole(size),
            colour: red,
        },
        Op::Border {
            rect: whole(size),
            thickness: 8,
            colour: yellow,
        },
        Op::Fill {
            rect: Rect::new(x, 0, band_w, size.height),
            colour: white,
        },
    ]
}

/// A framed full-size picture.
fn framed_ops(size: Size, fill: u32, edge: u32) -> Vec<Op> {
    vec![
        Op::Fill {
            rect: whole(size),
            colour: fill,
        },
        Op::Border {
            rect: whole(size),
            thickness: 8,
            colour: edge,
        },
    ]
}

/// [`FillHost`] on a session: its own blender for the fills.
struct SessionHost<'a> {
    s: &'a mut Session,
    blender: DrmBlender,
}

impl FillHost for SessionHost<'_> {
    fn idle(&mut self, id: BufferId) -> Result<(), String> {
        let deadline = Instant::now() + LATCH_TIMEOUT;
        while self.s.engine.buffer_state(id) != Some(BufferState::Ready) {
            let now = Instant::now();
            if now >= deadline {
                return Err(format!(
                    "buffer {} not released in time ({:?})",
                    id.0,
                    self.s.engine.buffer_state(id)
                ));
            }
            self.s.wait(deadline - now)?;
            self.s.drain()?;
        }
        Ok(())
    }

    fn fill(&mut self, spare: BufferId, background: BufferId) -> Result<u32, String> {
        crate::stop::check()?;
        let start = Instant::now();
        let result = self
            .s
            .engine
            .fill_buffer(spare, background, Some(&mut self.blender));
        let fill_us = crate::stats::micros(start.elapsed());
        Record::new("fill")
            .field("spare", spare.0)
            .field("background", background.0)
            .field(
                "pixels",
                result.as_ref().map_or("-".to_string(), |p| p.to_string()),
            )
            .field("fill_us", fill_us)
            .field(
                "result",
                match &result {
                    Ok(_) => "ok".to_string(),
                    Err(e) => describe(e).replace(' ', ""),
                },
            )
            .emit();
        result.map_err(|e| describe(&e))
    }

    fn blended(&self, id: BufferId) -> Option<bool> {
        self.s.engine.buffer_blended(id)
    }

    fn draw_overlay(&mut self, id: BufferId, n: u32) -> Result<(), String> {
        let p = self.s.palette;
        let size = self
            .s
            .infos()
            .buffer_info(id)
            .ok_or_else(|| format!("unknown buffer {}", id.0))?
            .size;
        self.s
            .redraw(id, &overlay_ops(size, n, p.red, p.yellow, p.white))
    }

    fn show(&mut self, layers: &[Layer]) -> Result<Plan, String> {
        let shown = self.s.present(layers)?;
        Record::new("commit")
            .field("step", FILL_ROW)
            .field("submission", shown.submission.0)
            .field("destination_buffer", layers[0].buffer.0)
            .field("compositions", shown.plan.compositions().len())
            .field("validate_us", shown.validate_us)
            .field("commit_us", shown.commit_us)
            .field("latency_us", shown.latency_us)
            .emit();
        Ok(shown.plan)
    }
}

/// `precompose-fill`: see the module documentation.
pub fn fill_row(o: &Options) -> Result<Outcome, String> {
    if !o.precompose {
        return Err(format!("{FILL_ROW} needs --precompose"));
    }
    let frames = o.frames.unwrap_or(FILL_FRAMES);
    if frames == 0 {
        return Err(format!("{FILL_ROW}: --frames must be at least 1"));
    }
    let mut s = Session::open(o, FILL_ROW)?;
    let p = s.palette;
    let usage = Usage::now();
    let size = s.size;
    let xrgb = composition_core::PixelFormat::XRGB8888;
    let overlay_size = Size::new((size.width / 2).max(1), (size.height / 2).max(1));
    let overlay_at = Rect::new(
        (size.width / 4) as i32,
        (size.height / 4) as i32,
        overlay_size.width,
        overlay_size.height,
    );
    // Layer 0's buffers are engine-writable (`precompose.rs`): the
    // producer's own D and the spares. The background is made for layer 1
    // so that it is not, and nothing is ever blended into it.
    let first = s.dumb(0, size, xrgb, &framed_ops(size, p.blue, p.white))?;
    let background = s.dumb(1, size, xrgb, &framed_ops(size, p.green, p.white))?;
    let spares = [
        s.dumb(0, size, xrgb, &framed_ops(size, p.black, p.black))?,
        s.dumb(0, size, xrgb, &framed_ops(size, p.black, p.black))?,
    ];
    let overlay_ops0 = overlay_ops(overlay_size, 0, p.red, p.yellow, p.white);
    let overlays = [
        s.dumb(1, overlay_size, xrgb, &overlay_ops0)?,
        s.dumb(1, overlay_size, xrgb, &overlay_ops0)?,
    ];
    let layout = FillLayout {
        size,
        background,
        spares,
        overlays,
        overlay_size,
        overlay_at,
    };
    Record::new("step")
        .field("label", FILL_ROW)
        .field("frames", frames)
        .field("background", background.0)
        .field(
            "spares",
            format!("{},{}", layout.spares[0].0, layout.spares[1].0),
        )
        .field(
            "expect",
            "blue full screen with white edge and a red rectangle with yellow edge for one \
             frame, then green with white edge (the filled spares) under the red rectangle, \
             a white band sweeping across it",
        )
        .emit();
    // The producer of D presents once, then stops.
    let live = [
        Layer::new(first, whole(size), whole(size), 0),
        Layer::new(overlays[1], whole(overlay_size), overlay_at, 1),
    ];
    let shown = s.present(&live)?;
    s.print_plan(FILL_ROW, &live, &shown.plan);
    Record::new("commit")
        .field("step", "precompose-fill-live")
        .field("submission", shown.submission.0)
        .field("destination_buffer", first.0)
        .field("compositions", shown.plan.compositions().len())
        .field("validate_us", shown.validate_us)
        .field("commit_us", shown.commit_us)
        .field("latency_us", shown.latency_us)
        .emit();
    Record::new("producer_stopped")
        .field("layer", 0)
        .field("last_buffer", first.0)
        .field("submission", shown.submission.0)
        .emit();
    let counts = {
        let mut blender = DrmBlender::new();
        for id in [background, spares[0], spares[1]] {
            blender
                .bind_dumb(s.engine.backend(), id)
                .map_err(|e| format!("bind buffer {} to the fill blender: {e}", id.0))?;
        }
        let mut host = SessionHost { s: &mut s, blender };
        run_stopped_producer(&mut host, &layout, frames)?
    };
    Record::new(FILL_ROW)
        .field("frames", counts.frames)
        .field("fills", counts.fills)
        .field("fill_pixels", counts.fill_pixels)
        .field("composed", counts.composed)
        .field("compositions", counts.compositions)
        .field(
            "planes_last",
            crate::record::list(counts.last_planes.iter()),
        )
        .emit();
    s.hold(FILL_ROW, o.seconds)?;
    print_resources(FILL_ROW, &usage);
    let mut failures = counts.failures.clone();
    if counts.frames != frames && failures.is_empty() {
        failures.push(format!("{} of {frames} frames presented", counts.frames));
    }
    let stopped = crate::stop::requested();
    Ok(if failures.is_empty() {
        Outcome {
            pass: true,
            reason: fill_reason(&layout, &counts),
            stopped,
            blocked: false,
        }
    } else {
        Outcome {
            pass: false,
            reason: failures.join("; "),
            stopped,
            blocked: false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::{
        BlendError, BlendMode, BufferFlags, BufferInfo, Capabilities, Engine, Error,
        FormatModifier, Frame, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
        PlaneKind, Zpos,
    };
    use composition_core::{NoTrace, Trace, TraceEvent};
    use composition_fake::{FakeBackend, HostBlender, HostImage};
    use composition_trace::LineTrace;

    const OUT: OutputId = OutputId(0);
    const SIZE: Size = Size::new(64, 48);
    const OVERLAY: Size = Size::new(16, 12);
    const AT: Rect = Rect::new(8, 8, 16, 12);
    const BACKGROUND: u32 = 0xFF00_FF00;
    const STALE: u32 = 0xFF11_1111;
    const RED: u32 = 0xFFFF_0000;
    const WHITE: u32 = 0xFFFF_FFFF;

    fn layout() -> FillLayout {
        FillLayout {
            size: SIZE,
            background: BufferId(1),
            spares: [BufferId(2), BufferId(3)],
            overlays: [BufferId(4), BufferId(5)],
            overlay_size: OVERLAY,
            overlay_at: AT,
        }
    }

    /// An engine on the fake backend with `planes` XRGB planes, the
    /// buffers of [`layout`] registered (the spares engine-writable) and a
    /// host blender holding their pictures.
    struct Fake<T: Trace = NoTrace> {
        engine: Engine<FakeBackend, T>,
        blender: HostBlender,
    }

    impl Fake {
        fn new(planes: u32, max_compositions: usize) -> Self {
            Self::with_trace(planes, max_compositions, NoTrace)
        }
    }

    /// A line sink the test can switch off, as `--trace` being absent.
    struct Gate {
        on: bool,
        line: LineTrace<String, fn() -> u64>,
    }

    impl Trace for Gate {
        fn enabled(&self) -> bool {
            self.on
        }
        fn record(&mut self, at: u64, event: TraceEvent<'_>) {
            self.line.record(at, event);
        }
    }

    impl Fake<Gate> {
        fn traced(planes: u32, max_compositions: usize, on: bool) -> Self {
            let clock: fn() -> u64 = || 77;
            Self::with_trace(
                planes,
                max_compositions,
                Gate {
                    on,
                    line: LineTrace::new(String::new(), clock),
                },
            )
        }

        fn events(&self) -> Vec<&str> {
            self.engine
                .trace()
                .line
                .writer()
                .lines()
                .filter_map(|l| l.split(' ').find_map(|f| f.strip_prefix("ev=")))
                .collect()
        }
    }

    impl<T: Trace> Fake<T> {
        fn with_trace(planes: u32, max_compositions: usize, trace: T) -> Self {
            let mut caps = Capabilities::default();
            caps.outputs
                .push(OutputCaps {
                    id: OUT,
                    size: SIZE,
                    refresh_mhz: 60_000,
                })
                .unwrap();
            for i in 0..planes {
                let mut plane = PlaneCaps {
                    id: PlaneId(31 + i),
                    kind: if i == 0 {
                        PlaneKind::Primary
                    } else {
                        PlaneKind::Overlay
                    },
                    outputs: 1,
                    zpos: Zpos::Fixed(i as i32),
                    blend_modes: BlendMode::Opaque.mask(),
                    ..PlaneCaps::default()
                };
                plane
                    .formats
                    .push(FormatModifier::linear(PixelFormat::XRGB8888))
                    .unwrap();
                caps.planes.push(plane).unwrap();
            }
            let mut engine = Engine::new(FakeBackend::new(caps)).with_trace(trace);
            engine.set_max_compositions(max_compositions);
            let mut blender = HostBlender::new();
            let l = layout();
            let buffers = [
                (l.background, SIZE, BufferFlags::NONE, BACKGROUND),
                (l.spares[0], SIZE, BufferFlags::ENGINE_WRITABLE, STALE),
                (l.spares[1], SIZE, BufferFlags::ENGINE_WRITABLE, STALE),
                (l.overlays[0], OVERLAY, BufferFlags::NONE, RED),
                (l.overlays[1], OVERLAY, BufferFlags::NONE, RED),
            ];
            for (id, size, flags, pixel) in buffers {
                let info = BufferInfo {
                    size,
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                };
                engine.register_buffer_with_flags(id, info, flags).unwrap();
                engine.finish_write(id).unwrap();
                blender.set_image(id, HostImage::filled(size.width, size.height, pixel));
            }
            Self { engine, blender }
        }

        fn drain(&mut self) {
            while self.engine.poll_event().unwrap().is_some() {}
        }
    }

    impl<T: Trace> FillHost for Fake<T> {
        fn idle(&mut self, id: BufferId) -> Result<(), String> {
            self.drain();
            match self.engine.buffer_state(id) {
                Some(BufferState::Ready) => Ok(()),
                state => Err(format!("buffer {} not idle: {state:?}", id.0)),
            }
        }

        fn fill(&mut self, spare: BufferId, background: BufferId) -> Result<u32, String> {
            self.engine
                .fill_buffer(spare, background, Some(&mut self.blender))
                .map_err(|e| format!("{e:?}"))
        }

        fn blended(&self, id: BufferId) -> Option<bool> {
            self.engine.buffer_blended(id)
        }

        fn draw_overlay(&mut self, id: BufferId, n: u32) -> Result<(), String> {
            self.engine.begin_write(id).map_err(|e| format!("{e:?}"))?;
            // A white column at x = n % width, over red.
            let x = n % OVERLAY.width;
            let image = HostImage::from_fn(OVERLAY.width, OVERLAY.height, |cx, _| {
                if cx == x {
                    WHITE
                } else {
                    RED
                }
            });
            self.blender.set_image(id, image);
            self.engine.finish_write(id).map_err(|e| format!("{e:?}"))
        }

        fn show(&mut self, layers: &[Layer]) -> Result<Plan, String> {
            let frame = Frame {
                output: OUT,
                layers,
            };
            let plan = self
                .engine
                .validate_with(&frame, crate::precompose::compose_mask(layers.len()))
                .map_err(|e| format!("validate: {e:?}"))?;
            self.engine
                .commit_with_blender(&frame, &plan, Some(&mut self.blender))
                .map_err(|e| format!("commit: {e:?}"))?;
            self.engine.backend_mut().vsync();
            self.drain();
            Ok(plan)
        }
    }

    #[test]
    fn one_plane_fills_a_spare_and_blends_the_overlay_each_frame() {
        let mut fake = Fake::new(1, 1);
        let l = layout();
        let counts = run_stopped_producer(&mut fake, &l, 50).unwrap();
        assert!(counts.failures.is_empty(), "{:?}", counts.failures);
        assert_eq!(counts.frames, 50);
        assert_eq!(counts.fills, 50);
        assert_eq!(counts.fill_pixels, 50 * u64::from(SIZE.width * SIZE.height));
        assert_eq!(counts.composed, 50);
        assert_eq!(counts.compositions, 50);
        assert_eq!(counts.last_planes, vec![31]);
        // One fill and one blend per frame, in that order, alternating spares.
        let calls = fake.blender.calls();
        assert_eq!(calls.len(), 100);
        for (n, pair) in calls.chunks(2).enumerate() {
            let spare = l.spares[n % 2];
            assert_eq!(pair[0].dst, spare, "frame {n}: fill");
            assert_eq!(pair[0].ops.len(), 1);
            assert_eq!(pair[0].ops[0].src, l.background);
            assert_eq!(pair[1].dst, spare, "frame {n}: blend");
            assert_eq!(pair[1].ops[0].src, l.overlays[n % 2]);
            assert!(pair.iter().all(|c| c.result.is_ok()));
        }
        // The last spare shows the background with the last overlay: no
        // stale pixel, and the moving column where frame 49 put it.
        let last = fake.blender.image(l.spares[1]).unwrap();
        assert_eq!(last.get(0, 0), BACKGROUND);
        assert_eq!(last.get(SIZE.width - 1, SIZE.height - 1), BACKGROUND);
        let column = 49 % OVERLAY.width;
        assert_eq!(last.get(AT.x as u32 + column, AT.y as u32), WHITE);
        assert_eq!(
            last.get(AT.x as u32 + (column + 1) % OVERLAY.width, AT.y as u32),
            RED
        );
        assert!(fill_reason(&l, &counts).contains("fills 50"));
        assert!(fill_reason(&l, &counts).contains("composed 50 frames (50 compositions)"));
    }

    /// With tracing on, every frame's `ev=fill` comes before the compose
    /// and commit lines of that frame; with it off, nothing is written.
    fn fill_trace_events(planes: u32, max: usize, on: bool) -> Vec<String> {
        let mut fake = Fake::traced(planes, max, on);
        let counts = run_stopped_producer(&mut fake, &layout(), 3).unwrap();
        assert!(counts.failures.is_empty(), "{:?}", counts.failures);
        assert_eq!(counts.fills, 3);
        fake.events().into_iter().map(String::from).collect()
    }

    #[test]
    fn tracing_on_writes_fill_before_compose_and_commit_of_each_frame() {
        for max in [1, 2] {
            let events = fill_trace_events(1, max, true);
            assert_eq!(
                events.iter().filter(|e| *e == "fill").count(),
                3,
                "{events:?}"
            );
            // Split into frames at each fill.
            let mut frames: Vec<Vec<&str>> = Vec::new();
            for e in &events {
                if e == "fill" {
                    frames.push(Vec::new());
                }
                frames.last_mut().expect("fill comes first").push(e);
            }
            assert_eq!(frames.len(), 3);
            for (n, frame) in frames.iter().enumerate() {
                let at = |name: &str| frame.iter().position(|e| *e == name);
                let (compose, commit) = (at("compose"), at("commit"));
                assert_eq!(frame[0], "fill", "max {max} frame {n}: {frame:?}");
                assert!(compose.is_some(), "max {max} frame {n}: {frame:?}");
                assert!(commit.is_some(), "max {max} frame {n}: {frame:?}");
                assert!(compose < commit, "max {max} frame {n}: {frame:?}");
            }
        }
    }

    #[test]
    fn tracing_on_with_planes_to_spare_still_writes_fill_before_commit() {
        let events = fill_trace_events(2, 2, true);
        let fill = events.iter().position(|e| e == "fill").unwrap();
        let commit = events.iter().position(|e| e == "commit").unwrap();
        assert!(fill < commit, "{events:?}");
        assert!(!events.iter().any(|e| e == "compose"), "{events:?}");
    }

    #[test]
    fn tracing_off_writes_no_fill_line() {
        for max in [1, 2] {
            assert_eq!(fill_trace_events(1, max, false), Vec::<String>::new());
        }
    }

    #[test]
    fn enough_planes_present_the_filled_spare_without_composition() {
        let mut fake = Fake::new(2, 2);
        let counts = run_stopped_producer(&mut fake, &layout(), 20).unwrap();
        assert!(counts.failures.is_empty(), "{:?}", counts.failures);
        assert_eq!((counts.frames, counts.fills), (20, 20));
        assert_eq!((counts.composed, counts.compositions), (0, 0));
        assert_eq!(counts.last_planes.len(), 2);
        // Only fills reached the blender.
        assert_eq!(fake.blender.calls().len(), 20);
        assert!(fake
            .blender
            .calls()
            .iter()
            .all(|c| c.ops[0].src == layout().background));
    }

    #[test]
    fn max_compositions_two_keeps_one_composition_for_one_destination() {
        let mut fake = Fake::new(1, 2);
        assert_eq!(fake.engine.max_compositions(), 2);
        let counts = run_stopped_producer(&mut fake, &layout(), 10).unwrap();
        assert!(counts.failures.is_empty(), "{:?}", counts.failures);
        assert_eq!((counts.composed, counts.compositions), (10, 10));
    }

    #[test]
    fn a_failed_fill_is_reported_and_stops_the_loop() {
        let mut fake = Fake::new(1, 1);
        // An even count: the second spare is on screen afterwards, so the
        // next run starts on the first one, idle.
        let counts = run_stopped_producer(&mut fake, &layout(), 4).unwrap();
        assert!(counts.failures.is_empty());
        fake.blender.fail_next(BlendError::Unsupported);
        let counts = run_stopped_producer(&mut fake, &layout(), 3).unwrap();
        assert_eq!((counts.frames, counts.fills), (0, 0));
        assert_eq!(counts.failures.len(), 1);
        assert!(counts.failures[0].starts_with("frame 0: fill of buffer 2"));
        // The failed fill spoiled the spare; the next fill recovers it.
        assert_eq!(fake.engine.buffer_blended(BufferId(2)), Some(true));
        let retry = run_stopped_producer(&mut fake, &layout(), 2).unwrap();
        assert!(retry.failures.is_empty(), "{:?}", retry.failures);
        assert_eq!((retry.frames, retry.composed), (2, 2));
    }

    #[test]
    fn a_spare_without_engine_writable_is_refused() {
        let mut fake = Fake::new(1, 1);
        let mut l = layout();
        l.spares[0] = l.overlays[1];
        let counts = run_stopped_producer(&mut fake, &l, 1).unwrap();
        assert_eq!(counts.fills, 0);
        assert!(
            counts.failures[0].contains("BufferNotWritable"),
            "{:?}",
            counts.failures
        );
        let error = fake
            .engine
            .fill_buffer(l.spares[1], l.spares[1], Some(&mut fake.blender))
            .unwrap_err();
        assert!(matches!(error, Error::Present(_)), "{error:?}");
    }

    #[test]
    fn max_compositions_values_and_note() {
        assert_eq!(parse_max_compositions("1"), Ok(1));
        assert_eq!(parse_max_compositions("2"), Ok(2));
        for bad in ["0", "3", "", "two", "-1", "2 "] {
            assert!(parse_max_compositions(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            note_text(2, 0, 0, 0),
            "max-compositions 2: no frame composed"
        );
        assert_eq!(
            note_text(2, 12, 0, 1),
            "max-compositions 2: 1 composition in 12 frames, 2 in 0 frames"
        );
        assert_eq!(
            note_text(2, 3, 4, 2),
            "max-compositions 2: 1 composition in 3 frames, 2 in 4 frames"
        );
    }

    #[test]
    fn count_frame_counts_frames_by_their_compositions() {
        // The statics are shared by the tests of this binary; only this
        // test touches them.
        reset();
        count_frame(0);
        assert_eq!(verdict_note(2), "max-compositions 2: no frame composed");
        count_frame(1);
        count_frame(1);
        count_frame(2);
        assert_eq!(
            verdict_note(2),
            "max-compositions 2: 1 composition in 2 frames, 2 in 1 frames"
        );
        reset();
        assert_eq!(verdict_note(2), "max-compositions 2: no frame composed");
    }

    #[test]
    fn options_refused_where_not_defined() {
        use crate::provoke::Provoke;
        let local = ProducerMode::Local;
        assert!(check_options("rotate", true, 2, &local, Provoke::Off).is_ok());
        assert!(check_options("rotate", false, 1, &local, Provoke::Off).is_ok());
        assert!(check_options("rotate", false, 2, &local, Provoke::Off).is_err());
        assert!(check_options(FILL_ROW, false, 2, &local, Provoke::Off).is_ok());
        let external = ProducerMode::External {
            device: "/dev/dri/card0".into(),
        };
        assert!(check_options(FILL_ROW, true, 1, &external, Provoke::Off).is_err());
        assert!(check_options(FILL_ROW, true, 1, &local, Provoke::LatchTimeout).is_err());
        assert!(is_scenario(FILL_ROW));
        assert!(!is_scenario("rotate"));
    }

    #[test]
    fn overlay_band_stays_inside_the_overlay() {
        for n in [0, 1, 7, 1000, u32::MAX] {
            for size in [Size::new(16, 4), Size::new(32, 4), Size::new(640, 4)] {
                let ops = overlay_ops(size, n, 1, 2, 3);
                let Op::Fill { rect, .. } = ops[2] else {
                    panic!("no band");
                };
                assert!(rect.x >= 0 && rect.x as u32 + rect.width <= size.width);
            }
        }
    }
}
