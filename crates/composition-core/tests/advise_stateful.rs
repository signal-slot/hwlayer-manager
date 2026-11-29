//! Harness for the tests of `docs/engine-advise-stateful-design.md` §6
//! ("Tests it would need"), with the stateless `composition_core::advise` as
//! the baseline.
//!
//! This file holds the pieces the stateful tests of §6 need, and exercises
//! each of them now against the stateless advisor only:
//!
//! * a seeded SplitMix64 generator and three hand-typed hardware fixtures
//!   (shapes of the AM62P, the i.MX95 and the STM32MP257, not the recorded
//!   capability tables);
//! * frame-sequence builders for §6 tests 3, 4, 5 and 9 (a layer that
//!   alternates around the composed run, a composed run that becomes illegal
//!   at frame `k`, a smaller run that becomes legal for `N` frames with an
//!   optional worse frame in between, and per-layer stable keys with buffer
//!   ids that change every frame);
//! * a counting accept callback that refuses one assignment signature
//!   (§6 test 6);
//! * a legality checker that builds the reduced frame and lets `plan` judge
//!   it (§6 tests 3-4);
//! * counters for run changes and plane-set changes over a sequence of
//!   `Advice`.
//!
//! The stateful tests of §6 follow the helpers (see "stateful tests"). The helpers are general on purpose: a sequence
//! carries its capabilities, composition target, frames and layer keys.
//!
//! Every result is a host result of the planner on fixtures. Nothing here is
//! measured on hardware, and nothing claims that a compositor or a DRM
//! driver accepts the advice.
//!
//! Provenance (copied, not shared, so the existing files stay unchanged):
//! `Rng` and the fixtures `am62p_like`, `imx95_like`, `ltdc_like` come from
//! `tests/advise.rs`; the reduced-frame construction and legality check are
//! a reduced form of `reduced_frame`, `plan_reduced` and
//! `reduced_frame_is_legal_and_run_is_contiguous` there (the plane judge is
//! `composition_core::planner::plan`). The reduced form handles layers that
//! are fully on the output or fully off it; a layer partly off the output
//! panics, because no builder here makes one.
//!
//! A failure prints the seed. `ADVISE_STATEFUL_CASES=<n>` changes the number
//! of random sequences.

// The stateful tests added later use helpers this file does not yet call.
#![allow(dead_code)]

use composition_core::advise_stateful::{report_outcome, reset};
use composition_core::limits::MAX_LAYERS;
use composition_core::planner::plan;
use composition_core::{
    advise, advise_with_memory, Advice, AdviceError, AdviseMemory, AdviseOptions, Assignment,
    BlendMode, Blocker, BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget,
    FormatModifier, Frame, Layer, LayerTraits, Modifier, Outcome, OutputCaps, OutputId,
    PixelFormat, Placement, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, ResourceGroup, ScaleLimits,
    Size, StatefulAdvice, StatefulError, StatefulOptions, Transform, Verdict, Zpos, MAX_REFUSALS,
};

// ---------------------------------------------------------------- generator

/// SplitMix64, as in `tests/advise.rs`.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

// ----------------------------------------------------------------- fixtures

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
/// A fourcc no plane lists: a layer in it can be placed on no plane, so it
/// must be in the composed run.
const HWL0: PixelFormat = PixelFormat::fourcc(b"HWL0");
const ALL_BLENDS: u8 = 0b111;
const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
/// The buffer id of the composition layer in a reduced frame.
const TARGET: BufferId = BufferId(0xdead_0000);

fn single_output(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps
}

fn with_formats(mut p: PlaneCaps, formats: &[PixelFormat]) -> PlaneCaps {
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    p
}

/// Shaped like the AM62P tidss video port: two planes, both stack anywhere
/// in 0..=1, one scales.
fn am62p_like() -> Capabilities {
    let mut caps = single_output(Size::new(WIDTH, HEIGHT));
    let formats = [
        XR24,
        AR24,
        PixelFormat::RGB565,
        PixelFormat::NV12,
        PixelFormat::YUYV,
    ];
    for (id, scaling) in [
        (
            31,
            Some(ScaleLimits {
                max_upscale: 8 << 16,
                max_downscale: 4 << 16,
            }),
        ),
        (41, None),
    ] {
        let p = PlaneCaps {
            id: PlaneId(id),
            kind: if id == 31 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            scaling,
            plane_alpha: true,
            blend_modes: ALL_BLENDS,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        caps.planes.push(with_formats(p, &formats)).unwrap();
    }
    caps
}

/// Shaped like the i.MX95 DPU: six planes in 0..=5 and shared scalers.
fn imx95_like() -> Capabilities {
    let mut caps = single_output(Size::new(WIDTH, HEIGHT));
    let formats = [
        XR24,
        AR24,
        PixelFormat::RGB565,
        PixelFormat::NV12,
        PixelFormat::YUYV,
    ];
    for i in 0..6u32 {
        let p = PlaneCaps {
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
            blend_modes: ALL_BLENDS,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 5 },
            ..PlaneCaps::default()
        };
        caps.planes.push(with_formats(p, &formats)).unwrap();
    }
    for (consumers, capacity) in [
        (LayerTraits::SCALED.union(LayerTraits::YUV), 4),
        (LayerTraits::SCALED_H, 1),
        (LayerTraits::SCALED_V, 1),
    ] {
        caps.resource_groups
            .push(ResourceGroup {
                consumers,
                planes: 0b11_1111,
                capacity,
            })
            .unwrap();
    }
    caps
}

/// Shaped like the STM32MP257 LTDC: three planes in 0..=2, premultiplied
/// blend only, no scaling.
fn ltdc_like() -> Capabilities {
    let mut caps = single_output(Size::new(WIDTH, HEIGHT));
    let rgb = [XR24, AR24, PixelFormat::RGB565];
    for (id, extra) in [
        (34, &[PixelFormat::YUYV][..]),
        (42, &[PixelFormat::YUYV, PixelFormat::NV12][..]),
        (49, &[][..]),
    ] {
        let p = PlaneCaps {
            id: PlaneId(id),
            kind: if id == 34 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 2 },
            ..PlaneCaps::default()
        };
        let p = with_formats(with_formats(p, &rgb), extra);
        caps.planes.push(p).unwrap();
    }
    caps
}

fn target_with(blend: BlendMode) -> ComposeTarget {
    ComposeTarget {
        format: XR24,
        modifier: Modifier::LINEAR,
        blend,
    }
}

// ---------------------------------------------------------------- sequences

/// One frame of a sequence: the layers, their buffer metadata and one stable
/// key per layer (the identity the stateful advisor matches on, §3.1).
#[derive(Clone, Debug)]
struct FrameData {
    layers: Vec<Layer>,
    buffers: Vec<(BufferId, BufferInfo)>,
    keys: Vec<u64>,
}

impl BufferLookup for FrameData {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers
            .iter()
            .find(|(id, _)| *id == buffer)
            .map(|(_, info)| *info)
    }
}

/// What one layer of a hand-built frame looks like.
#[derive(Clone, Copy, Debug)]
struct Spec {
    key: u64,
    z: i32,
    format: PixelFormat,
}

const fn spec(key: u64, z: i32, format: PixelFormat) -> Spec {
    Spec { key, z, format }
}

/// A frame of full-output opaque layers, one per spec, with buffer id
/// `index + 1`.
fn full_frame(specs: &[Spec]) -> FrameData {
    let full = Rect::new(0, 0, WIDTH, HEIGHT);
    let mut frame = FrameData {
        layers: Vec::new(),
        buffers: Vec::new(),
        keys: Vec::new(),
    };
    for (i, s) in specs.iter().enumerate() {
        let id = BufferId(1 + i as u32);
        frame.buffers.push((
            id,
            BufferInfo {
                size: Size::new(WIDTH, HEIGHT),
                format: s.format,
                modifier: Modifier::LINEAR,
            },
        ));
        frame.layers.push(Layer::new(id, full, full, s.z));
        frame.keys.push(s.key);
    }
    frame
}

/// A caller's frames for one output over time, with the hardware they run
/// on.
#[derive(Clone, Debug)]
struct Sequence {
    name: &'static str,
    caps: Capabilities,
    target: ComposeTarget,
    frames: Vec<FrameData>,
}

impl Sequence {
    fn options(&self) -> AdviseOptions {
        AdviseOptions {
            compose: Some(self.target),
            ..AdviseOptions::default()
        }
    }

    /// The stateless advice of frame `f` with a check that accepts all.
    fn advise_frame(&self, f: usize) -> Result<Advice, AdviceError> {
        self.advise_frame_with(f, |_, _| Verdict::Accept)
    }

    fn advise_frame_with(
        &self,
        f: usize,
        accept: impl FnMut(&Plan, Option<usize>) -> Verdict,
    ) -> Result<Advice, AdviceError> {
        let frame = &self.frames[f];
        let view = Frame {
            output: OUT,
            layers: &frame.layers,
        };
        advise(&view, &self.caps, frame, &self.options(), accept)
    }

    /// The stateless advice of every frame; panics on an error.
    fn stateless(&self) -> Vec<Advice> {
        (0..self.frames.len())
            .map(|f| {
                self.advise_frame(f)
                    .unwrap_or_else(|e| panic!("{}: frame {f}: {e:?}", self.name))
            })
            .collect()
    }
}

/// Layer keys of the hand-built scenarios: layer `i` has key `KEY + i`.
const KEY: u64 = 0x4b45_5900;

/// Scenario (a), §6 test 3: three full layers on the AM62P shape, two
/// planes. The top layer is in a format no plane takes on every odd frame
/// (`AlternateAt::Top`), which forces the run to include it; on even frames
/// the stateless tie-break takes the lowest run of the same size. Or
/// (`AlternateAt::Below`) an extra layer appears below, on odd frames, with
/// the top layer always in the unplaceable format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AlternateAt {
    Top,
    Below,
}

fn alternating_layer(frames: usize, at: AlternateAt) -> Sequence {
    let frames = (0..frames)
        .map(|f| {
            let odd = f % 2 == 1;
            match at {
                AlternateAt::Top => full_frame(&[
                    spec(KEY, 10, XR24),
                    spec(KEY + 1, 11, XR24),
                    spec(KEY + 2, 12, if odd { HWL0 } else { XR24 }),
                ]),
                AlternateAt::Below => {
                    let mut specs = vec![
                        spec(KEY + 1, 11, XR24),
                        spec(KEY + 2, 12, XR24),
                        spec(KEY + 3, 13, HWL0),
                    ];
                    if odd {
                        specs.insert(0, spec(KEY, 10, XR24));
                    }
                    full_frame(&specs)
                }
            }
        })
        .collect();
    Sequence {
        name: match at {
            AlternateAt::Top => "alternating top layer",
            AlternateAt::Below => "layer alternating below the run",
        },
        caps: am62p_like(),
        target: target_with(BlendMode::Opaque),
        frames,
    }
}

/// Scenario (b), §6 test 4: the composed run becomes illegal at frame `k`.
/// Before `k` the frames are three full layers and the stateless run is
/// the lowest pair; from `k` on the top layer, which that run leaves on a
/// plane, is in a format no plane takes, so the old run is no longer legal.
/// Returns the sequence; frame `k` is the first with an illegal old run.
fn run_becomes_illegal(frames: usize, k: usize) -> Sequence {
    assert!(k < frames);
    let frames = (0..frames)
        .map(|f| {
            full_frame(&[
                spec(KEY, 10, XR24),
                spec(KEY + 1, 11, XR24),
                spec(KEY + 2, 12, if f >= k { HWL0 } else { XR24 }),
            ])
        })
        .collect();
    Sequence {
        name: "run becomes illegal",
        caps: am62p_like(),
        target: target_with(BlendMode::Opaque),
        frames,
    }
}

/// The two frame shapes of scenario (c): `Large` is four full layers (two
/// planes: three layers must be composed); `Small` drops the top one (two
/// layers composed). A smaller run becomes legal when `Small` follows
/// `Large`.
fn run_size_frame(small: bool) -> FrameData {
    let mut specs = vec![
        spec(KEY, 10, XR24),
        spec(KEY + 1, 11, XR24),
        spec(KEY + 2, 12, XR24),
        spec(KEY + 3, 13, XR24),
    ];
    if small {
        specs.pop();
    }
    full_frame(&specs)
}

/// Scenario (c), §6 test 5: one `Large` frame, then `n` frames on which a
/// smaller run is legal (`Small`). With `worse_at = Some(i)`, the `i`-th of
/// those `n` frames (0-based) is `Large` again, the worse frame that resets
/// a streak.
fn smaller_run_legal(n: usize, worse_at: Option<usize>) -> Sequence {
    let mut frames = vec![run_size_frame(false)];
    for i in 0..n {
        frames.push(run_size_frame(worse_at != Some(i)));
    }
    Sequence {
        name: "smaller run legal",
        caps: am62p_like(),
        target: target_with(BlendMode::Opaque),
        frames,
    }
}

/// Scenario (e), §6 test 9: the same layers and keys on every frame, but
/// each frame's buffers have new ids. Wraps any sequence; keys are kept.
fn rotate_buffers(seq: &Sequence) -> Sequence {
    let mut out = seq.clone();
    for (f, frame) in out.frames.iter_mut().enumerate() {
        for (i, layer) in frame.layers.iter_mut().enumerate() {
            let old = layer.buffer;
            let new = BufferId(0x1000 + (f as u32) * 0x100 + i as u32);
            for (id, _) in frame.buffers.iter_mut().filter(|(id, _)| *id == old) {
                *id = new;
            }
            layer.buffer = new;
        }
    }
    out.name = "rotating buffers";
    out
}

/// A random sequence on one of the fixtures: layers on the output, mostly
/// fully visible and sometimes entirely off it, with keys that follow each
/// layer from frame to frame and a few changes per frame.
fn random_sequence(
    seed: u64,
    caps: Capabilities,
    target: ComposeTarget,
    frames: usize,
) -> Sequence {
    let mut rng = Rng::new(seed);
    let count = rng.range(0, 7) as usize;
    let mut layers: Vec<(u64, Layer, BufferInfo)> = (0..count)
        .map(|i| random_layer(&mut rng, KEY + i as u64, i as i32))
        .collect();
    let mut next_key = KEY + count as u64;
    let mut out = Vec::new();
    for _ in 0..frames {
        // A few per-frame changes: drop, add or restyle a layer.
        if !layers.is_empty() && rng.chance(20) {
            layers.remove(rng.below(layers.len() as u64) as usize);
        }
        if layers.len() < 7 && rng.chance(25) {
            let z = rng.range(0, 8) as i32;
            layers.push(random_layer(&mut rng, next_key, z));
            next_key += 1;
        }
        if !layers.is_empty() && rng.chance(30) {
            let i = rng.below(layers.len() as u64) as usize;
            layers[i] = random_layer(&mut rng, layers[i].0, layers[i].1.z_order);
        }
        let mut frame = FrameData {
            layers: Vec::new(),
            buffers: Vec::new(),
            keys: Vec::new(),
        };
        for (i, (key, layer, info)) in layers.iter().enumerate() {
            let id = BufferId(1 + i as u32);
            frame.buffers.push((id, *info));
            frame.layers.push(Layer {
                buffer: id,
                ..*layer
            });
            frame.keys.push(*key);
        }
        out.push(frame);
    }
    Sequence {
        name: "random",
        caps,
        target,
        frames: out,
    }
}

fn random_layer(rng: &mut Rng, key: u64, z: i32) -> (u64, Layer, BufferInfo) {
    let formats = [XR24, AR24, PixelFormat::RGB565, HWL0];
    let blends = [BlendMode::Opaque, BlendMode::Premultiplied];
    let info = BufferInfo {
        size: Size::new(WIDTH, HEIGHT),
        format: formats[rng.below(formats.len() as u64) as usize],
        modifier: Modifier::LINEAR,
    };
    // Mostly the whole output, otherwise a smaller window inside it, and
    // rarely a window entirely beyond the right edge (hidden).
    let (w, h) = if rng.chance(60) {
        (WIDTH, HEIGHT)
    } else {
        (rng.range(64, 960) as u32, rng.range(64, 540) as u32)
    };
    let x = if rng.chance(8) {
        WIDTH as i32 + rng.range(0, 100) as i32
    } else {
        rng.range(0, (WIDTH - w) as i64) as i32
    };
    let y = rng.range(0, (HEIGHT - h) as i64) as i32;
    let mut layer = Layer::new(BufferId(0), Rect::new(0, 0, w, h), Rect::new(x, y, w, h), z);
    layer.blend = blends[rng.below(blends.len() as u64) as usize];
    (key, layer, info)
}

// ------------------------------------------------------------ legality check

/// The lookup of a reduced frame: the frame's buffers plus the target.
struct Reduced<'a> {
    frame: &'a FrameData,
    target_info: BufferInfo,
}

impl BufferLookup for Reduced<'_> {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        if buffer == TARGET {
            Some(self.target_info)
        } else {
            self.frame.buffer_info(buffer)
        }
    }
}

/// Frame indices of the layers on the output in stacking order (bottom
/// first, equal `z_order` in frame order). A layer entirely off the output
/// is left out; one partly off it is not supported by this checker.
fn stacking(frame: &FrameData) -> Vec<usize> {
    let mut v: Vec<usize> = Vec::new();
    for (i, l) in frame.layers.iter().enumerate() {
        let d = l.destination;
        let (right, bottom) = (d.x as i64 + d.width as i64, d.y as i64 + d.height as i64);
        if d.x as i64 >= WIDTH as i64 || d.y as i64 >= HEIGHT as i64 || right <= 0 || bottom <= 0 {
            continue;
        }
        assert!(
            d.x >= 0 && d.y >= 0 && right <= WIDTH as i64 && bottom <= HEIGHT as i64,
            "layer {i} is partly off the output; the checker does not clip"
        );
        v.push(i);
    }
    v.sort_by_key(|&i| (frame.layers[i].z_order, i));
    v
}

/// The frame the caller would present after composing stacking positions
/// `run` into one full-output layer: positions become `z_order`, hidden
/// layers are left out, the composition layer takes the lowest position of
/// the run. The second value maps reduced index to frame index (`None` for
/// the composition layer).
fn reduced_frame(
    frame: &FrameData,
    target: &ComposeTarget,
    run: Option<(usize, usize)>,
) -> (Vec<Layer>, Vec<Option<usize>>) {
    let full = Rect::new(0, 0, WIDTH, HEIGHT);
    let mut layers = Vec::new();
    let mut map = Vec::new();
    for (position, index) in stacking(frame).into_iter().enumerate() {
        let z = position as i32;
        match run {
            Some((low, _)) if position == low => {
                let mut t = Layer::new(TARGET, full, full, z);
                t.blend = target.blend;
                layers.push(t);
                map.push(None);
            }
            Some((low, high)) if low < position && position <= high => {}
            _ => {
                layers.push(Layer {
                    z_order: z,
                    ..frame.layers[index]
                });
                map.push(Some(index));
            }
        }
    }
    (layers, map)
}

/// Checks `advice` for frame `f` of `seq` as the stateless note's tests 2-3
/// do: the run agrees with the composed layers, and the reduced frame is
/// accepted by `plan`, with plane assignments equal to the advice's. `Err`
/// names what is wrong.
fn check_legal(seq: &Sequence, f: usize, advice: &Advice) -> Result<(), String> {
    check_legal_with(seq, f, advice, true)
}

/// `check_legal`; with `strict == false` the advised assignments need not
/// equal the ones `plan` picks for the reduced frame (a refusing check
/// moves layers to other planes), only the reduced frame must plan.
fn check_legal_with(seq: &Sequence, f: usize, advice: &Advice, strict: bool) -> Result<(), String> {
    let frame = &seq.frames[f];
    if advice.layers().len() != frame.layers.len() {
        return Err("advice has a different layer count".into());
    }
    let order = stacking(frame);
    let composed: Vec<usize> = order
        .iter()
        .enumerate()
        .filter(|(_, &i)| advice.layers()[i].placement == Placement::Compose)
        .map(|(p, _)| p)
        .collect();
    let run = advice.compose_run();
    match (run, composed.first(), composed.last()) {
        (None, None, None) => {}
        (Some((low, high)), Some(&first), Some(&last))
            if (low, high) == (first, last) && composed.len() == high - low + 1 => {}
        _ => return Err(format!("run {run:?}, composed positions {composed:?}")),
    }
    if advice.compose().is_some() != run.is_some() {
        return Err("composition assignment and run disagree".into());
    }
    for l in advice.layers() {
        if (l.placement == Placement::Compose) != (l.blocker != Blocker::None) {
            return Err(format!("placement and blocker disagree: {l:?}"));
        }
    }

    let (layers, map) = reduced_frame(frame, &seq.target, run);
    let view = Frame {
        output: OUT,
        layers: &layers,
    };
    let lookup = Reduced {
        frame,
        target_info: BufferInfo {
            size: Size::new(WIDTH, HEIGHT),
            format: seq.target.format,
            modifier: seq.target.modifier,
        },
    };
    let planned = plan(&view, &seq.caps, &lookup)
        .map_err(|e| format!("the reduced frame does not plan: {e:?}"))?;
    if planned.assignments().len() != advice.promoted() + run.map_or(0, |_| 1) {
        return Err("assignment count differs".into());
    }
    if !strict {
        return Ok(());
    }
    let mut used = 0u32;
    for a in planned.assignments() {
        if used >> a.plane_index & 1 == 1 {
            return Err("reduced plan reuses a plane".into());
        }
        used |= 1 << a.plane_index;
        let (expect_layer, advised) = match map[a.layer] {
            None => (composition_layer(), advice.compose().copied()),
            Some(i) => match advice.layers()[i].placement {
                Placement::Plane(x) => (i, Some(x)),
                other => return Err(format!("layer {i} planned, advised {other:?}")),
            },
        };
        let want = Assignment {
            layer: expect_layer,
            ..*a
        };
        if advised != Some(want) {
            return Err(format!("advised {advised:?}, reduced plan {want:?}"));
        }
    }
    Ok(())
}

fn composition_layer() -> usize {
    composition_core::COMPOSE_LAYER
}

/// `check_legal` for every advice of a sequence.
fn assert_all_legal(seq: &Sequence, advices: &[Advice]) {
    assert_eq!(advices.len(), seq.frames.len());
    for (f, a) in advices.iter().enumerate() {
        if let Err(why) = check_legal(seq, f, a) {
            panic!("{}: frame {f}: {why}", seq.name);
        }
    }
}

// ----------------------------------------------------- counting and refusing

/// The assignments of a plan as the signature of an assignment set: the
/// same layers on the same planes at the same positions.
type Signature = Vec<Assignment>;

fn signature(plan: &Plan) -> Signature {
    plan.assignments().to_vec()
}

/// Scenario (d), §6 test 6: an accept callback that refuses one signature
/// and counts its calls. `accept` is the closure to pass to `advise`.
#[derive(Debug, Default)]
struct RefusingAccept {
    refuse: Option<Signature>,
    /// Calls of the callback, refused or not.
    calls: u32,
    /// Calls that were given the refused signature.
    refused: u32,
}

impl RefusingAccept {
    fn new(refuse: Signature) -> Self {
        Self {
            refuse: Some(refuse),
            ..Self::default()
        }
    }

    /// Counts only; refuses nothing.
    fn counting() -> Self {
        Self::default()
    }

    fn accept(&mut self, plan: &Plan, _compose_index: Option<usize>) -> Verdict {
        self.calls += 1;
        if self.refuse.as_deref() == Some(plan.assignments()) {
            self.refused += 1;
            Verdict::TryNext
        } else {
            Verdict::Accept
        }
    }
}

/// The signature the stateless search of frame `f` accepts first.
fn first_accepted_signature(seq: &Sequence, f: usize) -> Option<Signature> {
    let mut seen = None;
    seq.advise_frame_with(f, |p, _| {
        seen = Some(signature(p));
        Verdict::Accept
    })
    .ok()?;
    seen
}

// ------------------------------------------------------------ change counters

/// Number of adjacent pairs whose composed run differs (`None` counts as a
/// value).
fn run_changes(advices: &[Advice]) -> usize {
    advices
        .windows(2)
        .filter(|w| w[0].compose_run() != w[1].compose_run())
        .count()
}

/// The planes in use by an advice, as a bit set over indices of
/// `Capabilities::planes`: promoted layers and the composition target.
fn plane_set(advice: &Advice) -> u64 {
    let mut set = 0u64;
    for l in advice.layers() {
        if let Placement::Plane(a) = l.placement {
            set |= 1 << a.plane_index;
        }
    }
    if let Some(a) = advice.compose() {
        set |= 1 << a.plane_index;
    }
    set
}

/// Number of adjacent pairs whose set of planes in use differs.
fn plane_set_changes(advices: &[Advice]) -> usize {
    advices
        .windows(2)
        .filter(|w| plane_set(&w[0]) != plane_set(&w[1]))
        .count()
}

/// Number of adjacent pairs where any layer's placement differs, keyed by
/// layer key so a layer that keeps its key but moves in the frame still
/// counts as itself. A layer present in only one of the two frames is not
/// compared.
fn placement_changes(seq: &Sequence, advices: &[Advice]) -> usize {
    let mut changes = 0;
    for f in 1..advices.len() {
        let (prev, cur) = (&seq.frames[f - 1], &seq.frames[f]);
        let moved = cur.keys.iter().enumerate().any(|(i, key)| {
            let Some(j) = prev.keys.iter().position(|k| k == key) else {
                return false;
            };
            let plane = |a: &Advice, n: usize| match a.layers()[n].placement {
                Placement::Plane(x) => Some(x.plane_index),
                _ => None,
            };
            plane(&advices[f - 1], j) != plane(&advices[f], i)
        });
        changes += usize::from(moved);
    }
    changes
}

// ------------------------------------------------------------------- tests

fn cases() -> u64 {
    std::env::var("ADVISE_STATEFUL_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300)
}

/// Every hand-built scenario, as used by the stateless baseline tests.
fn scenarios() -> Vec<Sequence> {
    vec![
        alternating_layer(8, AlternateAt::Top),
        alternating_layer(8, AlternateAt::Below),
        run_becomes_illegal(6, 3),
        run_becomes_illegal(6, 0),
        smaller_run_legal(4, None),
        smaller_run_legal(4, Some(2)),
        rotate_buffers(&alternating_layer(8, AlternateAt::Top)),
        rotate_buffers(&smaller_run_legal(4, Some(1))),
    ]
}

/// Every advice of every scenario is `Ok` and legal.
#[test]
fn scenarios_are_ok_and_legal_stateless() {
    for seq in scenarios() {
        assert_all_legal(&seq, &seq.stateless());
    }
}

/// The counts over a scenario replayed twice are equal, and so is each
/// advice.
#[test]
fn replay_is_deterministic() {
    for seq in scenarios() {
        let (a, b) = (seq.stateless(), seq.stateless());
        assert_eq!(a, b, "{}", seq.name);
        assert_eq!(run_changes(&a), run_changes(&b));
        assert_eq!(plane_set_changes(&a), plane_set_changes(&b));
        assert_eq!(placement_changes(&seq, &a), placement_changes(&seq, &b));
    }
}

/// The stateless tie-break flaps: a layer that alternates above or below
/// the run changes the run on frames after the first.
#[test]
fn alternating_layer_changes_the_stateless_run() {
    for at in [AlternateAt::Top, AlternateAt::Below] {
        let seq = alternating_layer(8, at);
        let advices = seq.stateless();
        assert!(advices.iter().all(|a| a.compose_run().is_some()), "{at:?}");
        assert!(run_changes(&advices) >= 1, "{at:?}");
        // A constant sequence never changes.
        let constant = Sequence {
            frames: vec![seq.frames[0].clone(); 8],
            ..seq.clone()
        };
        assert_eq!(run_changes(&constant.stateless()), 0, "{at:?}");
        assert_eq!(plane_set_changes(&constant.stateless()), 0, "{at:?}");
    }
}

/// Scenario (b): before `k` the old run is legal; at `k` the frame's
/// stateless advice is a different run, and keeping the old run is illegal
/// (`plan` refuses the reduced frame).
#[test]
fn old_run_is_illegal_from_k() {
    let (frames, k) = (6, 3);
    let seq = run_becomes_illegal(frames, k);
    let advices = seq.stateless();
    let old = advices[0].compose_run();
    assert!(old.is_some());
    for (f, a) in advices.iter().enumerate() {
        assert_eq!(a.compose_run() == old, f < k, "frame {f}");
        // The old run applied to this frame's layers.
        let (layers, _) = reduced_frame(&seq.frames[f], &seq.target, old);
        let lookup = Reduced {
            frame: &seq.frames[f],
            target_info: BufferInfo {
                size: Size::new(WIDTH, HEIGHT),
                format: seq.target.format,
                modifier: seq.target.modifier,
            },
        };
        let view = Frame {
            output: OUT,
            layers: &layers,
        };
        assert_eq!(plan(&view, &seq.caps, &lookup).is_ok(), f < k, "frame {f}");
    }
    assert_eq!(run_changes(&advices), 1);
}

/// Scenario (c): the large frame composes a longer run than the small one;
/// the worse frame in the variant brings the long run back.
#[test]
fn smaller_run_scenario_shapes() {
    let len = |a: &Advice| a.compose_run().map(|(l, h)| h - l + 1);
    let plain = smaller_run_legal(4, None);
    let advices = plain.stateless();
    assert_eq!(advices.len(), 5);
    assert!(len(&advices[0]) > len(&advices[1]));
    assert!(advices[1..].iter().all(|a| len(a) == len(&advices[1])));
    assert_eq!(run_changes(&advices), 1);

    let worse = smaller_run_legal(4, Some(2));
    let advices = worse.stateless();
    let long = len(&advices[0]);
    assert_eq!(len(&advices[3]), long, "the worse frame is the large one");
    for f in [1, 2, 4] {
        assert!(len(&advices[f]) < long, "frame {f}");
    }
    assert!(run_changes(&advices) >= 2);
}

/// Scenario (e): keys are stable, buffer ids change on every frame, and the
/// stateless advice does not depend on them.
#[test]
fn rotating_buffers_keep_keys_and_advice() {
    let base = alternating_layer(8, AlternateAt::Top);
    let rotated = rotate_buffers(&base);
    for f in 1..rotated.frames.len() {
        let (prev, cur) = (&rotated.frames[f - 1], &rotated.frames[f]);
        assert_eq!(prev.keys, cur.keys);
        for (a, b) in prev.layers.iter().zip(&cur.layers) {
            assert_ne!(a.buffer, b.buffer, "frame {f}");
        }
    }
    for (b, r) in base.frames.iter().zip(&rotated.frames) {
        assert_eq!(b.keys, r.keys);
        // Every layer's buffer still resolves.
        assert!(r.layers.iter().all(|l| r.buffer_info(l.buffer).is_some()));
    }
    let strip =
        |advices: Vec<Advice>| -> Vec<_> { advices.iter().map(|a| a.layers().to_vec()).collect() };
    assert_eq!(strip(base.stateless()), strip(rotated.stateless()));
    assert_eq!(
        run_changes(&base.stateless()),
        run_changes(&rotated.stateless())
    );
}

/// Scenario (d): the counting accept is called as the stateless search
/// implies. Accept-all counting equals `backend_checks`; refusing the first
/// accepted signature is seen exactly once, costs calls, and gives a
/// different, still legal advice.
#[test]
fn refusing_accept_is_called_as_the_search_implies() {
    for seq in [
        alternating_layer(2, AlternateAt::Top),
        smaller_run_legal(1, None),
    ] {
        for f in 0..seq.frames.len() {
            let mut counting = RefusingAccept::counting();
            let base = seq
                .advise_frame_with(f, |p, c| counting.accept(p, c))
                .unwrap();
            assert_eq!(counting.calls, base.backend_checks(), "{} {f}", seq.name);
            assert!(counting.calls >= 1);
            assert_eq!(counting.refused, 0);

            let sig = first_accepted_signature(&seq, f).expect("some check call");
            let mut refusing = RefusingAccept::new(sig.clone());
            let advice = seq
                .advise_frame_with(f, |p, c| refusing.accept(p, c))
                .unwrap();
            assert_eq!(refusing.calls, advice.backend_checks());
            assert_eq!(
                refusing.refused, 1,
                "{} {f}: signature offered once",
                seq.name
            );
            assert!(refusing.calls > counting.calls, "{} {f}", seq.name);
            assert_ne!(advice.layers(), base.layers(), "{} {f}", seq.name);
            // The refused plan is not the advised one, and the advice is
            // still legal.
            let mut tmp = seq.clone();
            tmp.frames = vec![seq.frames[f].clone()];
            if let Err(why) = check_legal_with(&tmp, 0, &advice, false) {
                // Not strict: the refusal moves layers to planes `plan`
                // does not pick on its own.
                panic!("{} {f}: {why}", seq.name);
            }
        }
    }
}

/// The limits on a call's checks bound a refusing accept's calls.
#[test]
fn refusing_accept_respects_the_check_limit() {
    let seq = alternating_layer(1, AlternateAt::Top);
    let sig = first_accepted_signature(&seq, 0).unwrap();
    let mut seq = seq;
    let mut options = seq.options();
    options.limits.backend_checks = 2;
    seq.target = options.compose.unwrap();
    let mut refusing = RefusingAccept::new(sig);
    let frame = &seq.frames[0];
    let view = Frame {
        output: OUT,
        layers: &frame.layers,
    };
    let _ = advise(&view, &seq.caps, frame, &options, |p, c| {
        refusing.accept(p, c)
    });
    assert!(refusing.calls <= 2);
}

/// The counters on hand-made advice: constant, alternating, and the three
/// definitions differ as documented.
#[test]
fn counters_on_known_sequences() {
    let seq = alternating_layer(6, AlternateAt::Top);
    let advices = seq.stateless();
    let a = &advices[0];
    let b = &advices[1];
    assert_ne!(a.compose_run(), b.compose_run());
    assert_eq!(run_changes(&[]), 0);
    assert_eq!(run_changes(&advices[..1]), 0);
    assert_eq!(run_changes(&[*a, *a, *a]), 0);
    assert_eq!(run_changes(&[*a, *b, *a, *b]), 3);
    assert_eq!(plane_set_changes(&[*a, *a]), 0);
    assert!(plane_set_changes(&[*a, *b]) <= 1);
}

/// Random sequences on the three fixtures: every stateless advice is `Ok`
/// and legal, replay is deterministic, counts agree.
#[test]
fn random_sequences_are_ok_and_legal_stateless() {
    type Hardware = (&'static str, fn() -> Capabilities, BlendMode);
    let hardware: [Hardware; 3] = [
        ("am62p", am62p_like, BlendMode::Opaque),
        ("imx95", imx95_like, BlendMode::Opaque),
        ("ltdc", ltdc_like, BlendMode::Premultiplied),
    ];
    let mut rng = Rng::new(0x5eed_57a7_e000_0001);
    for case in 0..cases() {
        let seed = rng.next();
        let (name, caps, blend) = hardware[(case % 3) as usize];
        let seq = random_sequence(seed, caps(), target_with(blend), 6);
        let first: Vec<Advice> = (0..seq.frames.len())
            .map(|f| {
                seq.advise_frame(f)
                    .unwrap_or_else(|e| panic!("{name} seed {seed:#x} frame {f}: {e:?}"))
            })
            .collect();
        for (f, a) in first.iter().enumerate() {
            if let Err(why) = check_legal(&seq, f, a) {
                panic!("{name} seed {seed:#x} frame {f}: {why}");
            }
        }
        let second = seq.stateless();
        assert_eq!(first, second, "{name} seed {seed:#x}");
        assert_eq!(run_changes(&first), run_changes(&second));
        assert_eq!(plane_set_changes(&first), plane_set_changes(&second));
        assert_eq!(
            placement_changes(&seq, &first),
            placement_changes(&seq, &second)
        );
    }
}

/// The random generator and fixtures are themselves deterministic.
#[test]
fn generator_is_deterministic() {
    let mut a = Rng::new(7);
    let mut b = Rng::new(7);
    assert!((0..16).all(|_| a.next() == b.next()));
    let s1 = random_sequence(11, am62p_like(), target_with(BlendMode::Opaque), 4);
    let s2 = random_sequence(11, am62p_like(), target_with(BlendMode::Opaque), 4);
    assert_eq!(format!("{:?}", s1.frames), format!("{:?}", s2.frames));
}

// ------------------------------------------------------------ stateful tests
//
// §6 tests of the note: host results on fixtures only. Nothing here is a
// board figure and none claims a compositor accepts the advice.

impl Sequence {
    /// One stateful call for frame `f`; keys are given when `keys` is true.
    #[allow(clippy::too_many_arguments)]
    fn stateful_call(
        &self,
        memory: &mut AdviseMemory,
        f: usize,
        hold: u16,
        ttl: u16,
        keys: bool,
        epoch: u32,
        accept: impl FnMut(&Plan, Option<usize>) -> Verdict,
    ) -> Result<StatefulAdvice, StatefulError> {
        let frame = &self.frames[f];
        let view = Frame {
            output: OUT,
            layers: &frame.layers,
        };
        let options = StatefulOptions {
            advise: self.options(),
            layer_keys: if keys { &frame.keys } else { &[] },
            hold_frames: hold,
            refusal_ttl_frames: ttl,
        };
        advise_with_memory(memory, &view, &self.caps, frame, &options, epoch, accept)
    }

    /// Every frame through one fresh memory with an accepting check.
    fn stateful(&self, hold: u16, ttl: u16) -> Vec<StatefulAdvice> {
        let mut memory = AdviseMemory::new();
        (0..self.frames.len())
            .map(|f| {
                self.stateful_call(&mut memory, f, hold, ttl, true, 1, |_, _| Verdict::Accept)
                    .unwrap_or_else(|e| panic!("{}: frame {f}: {e:?}", self.name))
            })
            .collect()
    }

    /// One call with an accepting check on a shared memory, hold, ttl 0.
    fn call(&self, memory: &mut AdviseMemory, f: usize, hold: u16) -> StatefulAdvice {
        self.stateful_call(memory, f, hold, 0, true, 1, |_, _| Verdict::Accept)
            .unwrap()
    }
}

fn plain(advices: &[StatefulAdvice]) -> Vec<Advice> {
    advices.iter().map(|a| *a.advice()).collect()
}

type Hardware = (&'static str, fn() -> Capabilities, BlendMode);

fn hardware() -> [Hardware; 3] {
    [
        ("am62p", am62p_like, BlendMode::Opaque),
        ("imx95", imx95_like, BlendMode::Opaque),
        ("ltdc", ltdc_like, BlendMode::Premultiplied),
    ]
}

/// Random sequences for the property tests.
fn random_sequences(salt: u64, frames: usize) -> Vec<(String, Sequence)> {
    let mut rng = Rng::new(0x5eed_57a7_e000_0000 ^ salt);
    (0..cases())
        .map(|case| {
            let seed = rng.next();
            let (name, caps, blend) = hardware()[(case % 3) as usize];
            (
                format!("{name} seed {seed:#x}"),
                random_sequence(seed, caps(), target_with(blend), frames),
            )
        })
        .collect()
}

/// Hand-built scenarios, the hidden-top scene and random sequences.
fn all_sequences(salt: u64) -> Vec<(String, Sequence)> {
    let mut all: Vec<(String, Sequence)> = scenarios()
        .into_iter()
        .map(|s| (s.name.to_string(), s))
        .collect();
    all.push(("hidden top".into(), hidden_top(5, Some(2))));
    all.extend(random_sequences(salt, 6));
    all
}

/// A deterministic, plan-dependent refusal (about a third of the plans with
/// two or more assignments).
fn refuse_some(plan: &Plan, _: Option<usize>) -> Verdict {
    let sum: usize = plan
        .assignments()
        .iter()
        .map(|a| a.plane_index * 3 + a.layer)
        .sum();
    if plan.assignments().len() >= 2 && sum % 3 == 0 {
        Verdict::TryNext
    } else {
        Verdict::Accept
    }
}

/// Whether running `run` (stacking positions) is a legal choice for frame
/// `f`, as `check_legal` judges it: the reduced frame plans.
fn run_is_legal(seq: &Sequence, f: usize, run: Option<(usize, usize)>) -> bool {
    let frame = &seq.frames[f];
    if let Some((_, high)) = run {
        if high >= stacking(frame).len() {
            return false;
        }
    }
    let (layers, _) = reduced_frame(frame, &seq.target, run);
    let lookup = Reduced {
        frame,
        target_info: BufferInfo {
            size: Size::new(WIDTH, HEIGHT),
            format: seq.target.format,
            modifier: seq.target.modifier,
        },
    };
    let view = Frame {
        output: OUT,
        layers: &layers,
    };
    plan(&view, &seq.caps, &lookup).is_ok()
}

/// Four full layers on two planes (a run of three composed). From frame 1
/// on, the top layer is entirely off the output on every frame but the one
/// at `worse_at` (0-based among those `n`), so a run of two is legal. The
/// layer count and keys stay the same, so the remembered run applies.
fn hidden_top(n: usize, worse_at: Option<usize>) -> Sequence {
    let mut frames = vec![run_size_frame(false)];
    for i in 0..n {
        let mut frame = run_size_frame(false);
        if worse_at != Some(i) {
            frame.layers[3].destination.x = WIDTH as i32 + 16;
        }
        frames.push(frame);
    }
    Sequence {
        name: "hidden top layer",
        caps: am62p_like(),
        target: target_with(BlendMode::Opaque),
        frames,
    }
}

fn run_len_of(a: &StatefulAdvice) -> usize {
    a.advice().compose_run().map_or(0, |(l, h)| h - l + 1)
}

fn run_of(a: &StatefulAdvice) -> Option<(usize, usize)> {
    a.advice().compose_run()
}

/// (1) Zero equivalence: with both settings 0 the advice is the stateless
/// one, counters included, on a memory that has seen earlier frames.
#[test]
fn zero_settings_equal_the_stateless_advice() {
    for (label, seq) in &all_sequences(1) {
        let stateless = seq.stateless();
        for keys in [true, false] {
            let mut memory = AdviseMemory::new();
            for (f, want) in stateless.iter().enumerate() {
                let got = seq
                    .stateful_call(&mut memory, f, 0, 0, keys, 1, |_, _| Verdict::Accept)
                    .unwrap();
                assert_eq!(got.advice(), want, "{label} frame {f}");
                assert_eq!(got.advice().candidates(), want.candidates());
                assert_eq!(got.advice().backend_checks(), want.backend_checks());
                assert_eq!(got.from_memory_skips(), 0);
                assert!(!got.held());
                // An empty frame has no keys to use.
                assert_eq!(got.identity_used(), keys && !seq.frames[f].keys.is_empty());
            }
        }
        // With a refusing check, which records nothing at ttl 0.
        let mut memory = AdviseMemory::new();
        for f in 0..seq.frames.len() {
            let want = seq.advise_frame_with(f, refuse_some);
            let got = seq.stateful_call(&mut memory, f, 0, 0, true, 1, refuse_some);
            match (want, got) {
                (Ok(w), Ok(g)) => assert_eq!(g.advice(), &w, "{label} frame {f}"),
                (Err(w), Err(StatefulError::Advise(g))) => assert_eq!(g, w, "{label} frame {f}"),
                (w, g) => panic!("{label} frame {f}: {w:?} vs {g:?}"),
            }
            assert_eq!(memory.refusal_count(), 0);
        }
    }
}

/// (2) Legality is never traded for stability: every stateful advice passes
/// the checker whatever `hold_frames` is.
#[test]
fn stateful_advice_is_always_legal() {
    for (label, seq) in &all_sequences(2) {
        for hold in [0u16, 1, 2, 3, 100] {
            for ttl in [0u16, 3] {
                let advices = plain(&seq.stateful(hold, ttl));
                for (f, a) in advices.iter().enumerate() {
                    if let Err(why) = check_legal(seq, f, a) {
                        panic!("{label} hold {hold} ttl {ttl} frame {f}: {why}");
                    }
                }
            }
        }
    }
}

/// (2) The call after the previous run turns illegal leaves it, whatever
/// `hold_frames` is.
#[test]
fn illegal_previous_run_is_left_at_once() {
    for hold in [0u16, 1, 2, 5, u16::MAX] {
        let (frames, k) = (6, 3);
        let seq = run_becomes_illegal(frames, k);
        let advices = plain(&seq.stateful(hold, 0));
        let old = advices[0].compose_run();
        for (f, a) in advices.iter().enumerate() {
            assert_eq!(a.compose_run() == old, f < k, "hold {hold} frame {f}");
        }
        assert!(!run_is_legal(&seq, k, old));
    }
    // On random sequences: when the previous run is illegal on this frame,
    // the new run is another one.
    for (label, seq) in random_sequences(3, 6) {
        for hold in [1u16, 4] {
            let advices = plain(&seq.stateful(hold, 0));
            for f in 1..advices.len() {
                let old = advices[f - 1].compose_run();
                if seq.frames[f].layers.len() == seq.frames[f - 1].layers.len()
                    && !run_is_legal(&seq, f, old)
                {
                    assert_ne!(
                        advices[f].compose_run(),
                        old,
                        "{label} hold {hold} frame {f}"
                    );
                }
            }
        }
    }
}

/// (3) No flapping: stateful run changes are at most the stateless ones,
/// and a change away from a run only happens when that run is illegal.
#[test]
fn alternating_layer_does_not_flap() {
    for at in [AlternateAt::Top, AlternateAt::Below] {
        let seq = alternating_layer(10, at);
        let stateless = run_changes(&seq.stateless());
        for hold in [1u16, 2, 3, 6] {
            let advices = plain(&seq.stateful(hold, 0));
            let changes = run_changes(&advices);
            assert!(
                changes <= stateless,
                "{at:?} hold {hold}: {changes} > {stateless}"
            );
            for f in 1..advices.len() {
                if advices[f].compose_run() != advices[f - 1].compose_run() {
                    assert!(
                        !run_is_legal(&seq, f, advices[f - 1].compose_run()),
                        "{at:?} hold {hold} frame {f}"
                    );
                }
            }
        }
        // With hold 0 the hysteresis is off: exactly the stateless advice.
        assert_eq!(plain(&seq.stateful(0, 0)), seq.stateless());
    }
    // Top-alternating scene: the stateless run changes on every frame, the
    // stateful one fewer times (read from this fixture).
    let seq = alternating_layer(10, AlternateAt::Top);
    assert_eq!(run_changes(&seq.stateless()), 9);
    assert!(run_changes(&plain(&seq.stateful(2, 0))) < 9);
}

/// (3) With `hold_frames = N` the run does not change before the streak
/// reaches N: frames 1..N keep the first run and report `held`.
#[test]
fn hold_delays_the_switch_to_a_smaller_run() {
    for hold in 1u16..=4 {
        let seq = hidden_top(6, None);
        let advices = seq.stateful(hold, 0);
        let base = seq.stateless();
        assert!(
            base[1].compose_run().map_or(0, |(l, h)| h - l + 1) < run_len_of(&advices[0]),
            "the scene needs a smaller legal run"
        );
        for f in 1..advices.len() {
            let held = f < hold as usize;
            assert_eq!(
                run_of(&advices[f]) == run_of(&advices[0]),
                held,
                "hold {hold} frame {f}"
            );
            assert_eq!(advices[f].held(), held, "hold {hold} frame {f}");
        }
    }
}

/// (4) The switch happens on the N-th consecutive better frame, and a worse
/// frame in between resets the streak.
#[test]
fn promotion_is_exactly_on_the_nth_better_frame() {
    let hold = 3u16;
    let seq = hidden_top(6, None);
    let advices = seq.stateful(hold, 0);
    let long = run_of(&advices[0]);
    assert_eq!(run_of(&advices[1]), long);
    assert_eq!(run_of(&advices[2]), long);
    let small = run_of(&advices[3]);
    assert_ne!(small, long);
    assert!(run_len_of(&advices[3]) < run_len_of(&advices[0]));
    assert!(!advices[3].held());
    assert!(advices[4..].iter().all(|a| run_of(a) == small));

    // Frames: 0 large, 1 better, 2 worse, 3 better, 4 better, 5 better.
    let seq = hidden_top(5, Some(1));
    let advices = seq.stateful(hold, 0);
    for (f, a) in advices.iter().enumerate().take(5).skip(1) {
        assert_eq!(run_of(a), long, "frame {f} still holds the long run");
    }
    assert!(run_len_of(&advices[5]) < run_len_of(&advices[0]));
    let held: Vec<bool> = advices.iter().map(|a| a.held()).collect();
    assert_eq!(held, [false, true, false, true, true, false]);

    // hold 1 switches on the first better frame.
    let advices = hidden_top(3, None).stateful(1, 0);
    assert!(run_len_of(&advices[1]) < run_len_of(&advices[0]));

    // Committed reports in between change nothing.
    let seq = hidden_top(5, Some(1));
    let mut memory = AdviseMemory::new();
    let mut with_reports = Vec::new();
    for f in 0..seq.frames.len() {
        with_reports.push(seq.call(&mut memory, f, hold));
        report_outcome(&mut memory, OUT, Outcome::Committed, 0).unwrap();
    }
    assert_eq!(with_reports, seq.stateful(hold, 0));
}

/// The first signature the stateless search of frame 0 accepts.
fn first_signature(seq: &Sequence) -> Signature {
    first_accepted_signature(seq, 0).unwrap()
}

/// (5) A refused signature reaches the check once, is skipped for the TTL
/// and is tried again after it.
#[test]
fn refusal_is_skipped_then_retried_after_the_ttl() {
    let seq = smaller_run_legal(0, None);
    let sig = first_signature(&seq);
    for ttl in [1u16, 2, 5] {
        let mut memory = AdviseMemory::new();
        let mut accept = RefusingAccept::new(sig.clone());
        let mut seen_refused = 0;
        for call in 0..(2 * ttl as usize + 4) {
            let before = accept.calls;
            let advice = seq
                .stateful_call(&mut memory, 0, 0, ttl, true, 1, |p, c| accept.accept(p, c))
                .unwrap();
            let used = accept.calls - before;
            assert!(used <= advice.advice().backend_checks(), "call {call}");
            let refused_now = accept.refused > seen_refused;
            seen_refused = accept.refused;
            // The refusal at call 0 covers the next `ttl` calls.
            if call % (ttl as usize + 1) == 0 {
                assert!(refused_now, "ttl {ttl} call {call}: reaches the check");
                assert_eq!(advice.from_memory_skips(), 0, "ttl {ttl} call {call}");
            } else {
                assert!(!refused_now, "ttl {ttl} call {call}: must be skipped");
                assert_eq!(advice.from_memory_skips(), 1, "ttl {ttl} call {call}");
            }
        }
    }
}

/// (5) A changed geometry or changed keys is another signature and is not
/// skipped.
#[test]
fn changed_geometry_or_keys_is_not_skipped() {
    let seq = smaller_run_legal(0, None);
    let sig = first_signature(&seq);
    let mut memory = AdviseMemory::new();
    let mut accept = RefusingAccept::new(sig.clone());
    seq.stateful_call(&mut memory, 0, 0, 10, true, 1, |p, c| accept.accept(p, c))
        .unwrap();
    assert_eq!(accept.refused, 1);
    assert_eq!(memory.refusal_count(), 1);
    let again = seq
        .stateful_call(&mut memory, 0, 0, 10, true, 1, |_, _| Verdict::Accept)
        .unwrap();
    assert_eq!(again.from_memory_skips(), 1);

    // Changed geometry: nothing is skipped and the first candidate reaches
    // the check as another plan.
    let mut moved = seq.clone();
    for l in &mut moved.frames[0].layers {
        l.source = Rect::new(0, 0, 1900, 1000);
        l.destination = Rect::new(0, 0, 1900, 1000);
    }
    let mut first = None;
    let advice = moved
        .stateful_call(&mut memory, 0, 0, 10, true, 1, |p, _| {
            first.get_or_insert_with(|| signature(p));
            Verdict::Accept
        })
        .unwrap();
    assert_eq!(advice.from_memory_skips(), 0);
    assert_ne!(first.as_ref(), Some(&sig));

    // Changed keys, same geometry: the refused plan reaches the check again.
    let mut rekeyed = seq.clone();
    for k in &mut rekeyed.frames[0].keys {
        *k += 1000;
    }
    let advice = rekeyed
        .stateful_call(&mut memory, 0, 0, 10, true, 1, |p, c| accept.accept(p, c))
        .unwrap();
    assert_eq!(advice.from_memory_skips(), 0);
    assert_eq!(
        accept.refused, 2,
        "the refused plan reached the check again"
    );

    // Keys given versus not given is another identity too.
    let advice = seq
        .stateful_call(&mut memory, 0, 0, 10, false, 1, |_, _| Verdict::Accept)
        .unwrap();
    assert_eq!(advice.from_memory_skips(), 0);
    assert!(!advice.identity_used());
}

/// (5) The check is never called more often than `backend_checks`, under
/// random refusals with skips.
#[test]
fn accept_calls_never_exceed_backend_checks() {
    for (label, seq) in random_sequences(5, 6) {
        let mut memory = AdviseMemory::new();
        for f in 0..seq.frames.len() {
            let mut calls = 0u32;
            let r = seq.stateful_call(&mut memory, f, 2, 4, true, 1, |p, c| {
                calls += 1;
                refuse_some(p, c)
            });
            if let Ok(a) = r {
                assert!(calls <= a.advice().backend_checks(), "{label} frame {f}");
            }
        }
    }
}

/// (6) `CommitFailed` refuses the last advice (the next one differs when an
/// alternative exists) and drops the previous run; `Committed` changes
/// nothing.
#[test]
fn commit_failed_changes_the_next_advice() {
    let seq = smaller_run_legal(0, None);
    for hold in [0u16, 2] {
        let mut memory = AdviseMemory::new();
        let first = seq
            .stateful_call(&mut memory, 0, hold, 6, true, 1, |_, _| Verdict::Accept)
            .unwrap();
        assert!(memory.has_advice());
        let kept = memory;
        report_outcome(&mut memory, OUT, Outcome::Committed, 6).unwrap();
        assert_eq!(memory, kept, "Committed changes nothing");
        report_outcome(&mut memory, OUT, Outcome::CommitFailed, 6).unwrap();
        assert_eq!(memory.refusal_count(), 1);
        let second = seq
            .stateful_call(&mut memory, 0, hold, 6, true, 1, |_, _| Verdict::Accept)
            .unwrap();
        assert_ne!(
            second.advice().layers(),
            first.advice().layers(),
            "hold {hold}"
        );
        assert_eq!(second.from_memory_skips(), 1);
    }
    // With a time to live of 0 nothing is recorded, but the streak and the
    // previous run are dropped: a held run is not kept after the failure.
    let seq = hidden_top(4, None);
    let hold = 3;
    let mut memory = AdviseMemory::new();
    seq.call(&mut memory, 0, hold);
    assert!(seq.call(&mut memory, 1, hold).held());
    report_outcome(&mut memory, OUT, Outcome::CommitFailed, 0).unwrap();
    assert_eq!(memory.refusal_count(), 0);
    let b = seq.call(&mut memory, 2, hold);
    assert!(!b.held());
    assert_eq!(b.advice(), &seq.advise_frame(2).unwrap());
}

/// (6) Without a prior advice, or for another output, `report_outcome` is an
/// error and the memory is untouched.
#[test]
fn report_outcome_errors_change_nothing() {
    for outcome in [Outcome::Committed, Outcome::CommitFailed] {
        let mut memory = AdviseMemory::new();
        let before = memory;
        assert_eq!(
            report_outcome(&mut memory, OUT, outcome, 4),
            Err(StatefulError::NoPriorAdvice)
        );
        assert_eq!(memory, before);

        let seq = smaller_run_legal(0, None);
        seq.call(&mut memory, 0, 1);
        let before = memory;
        let other = OutputId(7);
        assert_eq!(
            report_outcome(&mut memory, other, outcome, 4),
            Err(StatefulError::WrongOutput {
                memory: OUT,
                given: other
            })
        );
        assert_eq!(memory, before);

        reset(&mut memory);
        assert_eq!(
            report_outcome(&mut memory, OUT, outcome, 4),
            Err(StatefulError::NoPriorAdvice)
        );
    }
    // An advise call for another output is an error and leaves the memory.
    let seq = smaller_run_legal(0, None);
    let mut memory = AdviseMemory::new();
    seq.call(&mut memory, 0, 1);
    let before = memory;
    let frame = &seq.frames[0];
    let view = Frame {
        output: OutputId(9),
        layers: &frame.layers,
    };
    let options = StatefulOptions {
        advise: seq.options(),
        ..StatefulOptions::default()
    };
    let r = advise_with_memory(&mut memory, &view, &seq.caps, frame, &options, 1, |_, _| {
        Verdict::Accept
    });
    assert!(r.is_err());
    assert_eq!(memory, before);
}

/// (7) A changed epoch clears the memory; so does `reset`. The next call is
/// the stateless advice.
#[test]
fn epoch_change_and_reset_clear_the_memory() {
    let seq = hidden_top(3, None);
    let hold = 3;
    let sig = first_signature(&seq);
    for clear in ["epoch", "reset"] {
        let mut memory = AdviseMemory::new();
        let mut accept = RefusingAccept::new(sig.clone());
        seq.stateful_call(&mut memory, 0, hold, 9, true, 1, |p, c| accept.accept(p, c))
            .unwrap();
        assert!(memory.refusal_count() >= 1);
        let held = seq
            .stateful_call(&mut memory, 1, hold, 9, true, 1, |_, _| Verdict::Accept)
            .unwrap();
        assert!(held.held(), "the memory is in effect before {clear}");
        let epoch = if clear == "epoch" { 2 } else { 1 };
        if clear == "reset" {
            reset(&mut memory);
            assert_eq!(memory, AdviseMemory::new());
            assert_eq!(memory.output(), None);
        }
        let after = seq
            .stateful_call(&mut memory, 2, hold, 9, true, epoch, |_, _| Verdict::Accept)
            .unwrap();
        assert_eq!(after.advice(), &seq.advise_frame(2).unwrap(), "{clear}");
        assert!(!after.held());
        assert_eq!(memory.refusal_count(), 0);
        assert_eq!(memory.tick(), 1, "{clear}: the cleared memory counts anew");
        assert_eq!(memory.output(), Some(OUT));
    }
    // An epoch that stays the same keeps everything.
    let mut memory = AdviseMemory::new();
    seq.stateful_call(&mut memory, 0, hold, 9, true, 5, |_, _| Verdict::Accept)
        .unwrap();
    let kept = seq
        .stateful_call(&mut memory, 1, hold, 9, true, 5, |_, _| Verdict::Accept)
        .unwrap();
    assert!(kept.held());
}

/// (8) Identity: buffers renamed every frame with the same keys keep the
/// memory; empty keys mean index identity; a wrong key count is an error
/// that leaves the memory alone.
#[test]
fn identity_is_the_keys_not_the_buffers() {
    let base = hidden_top(5, Some(2));
    let rotated = rotate_buffers(&base);
    for hold in [1u16, 3] {
        let (r, b) = (rotated.stateful(hold, 2), base.stateful(hold, 2));
        assert_eq!(plain(&r), plain(&b), "hold {hold}");
        let held = |v: &[StatefulAdvice]| v.iter().map(|a| a.held()).collect::<Vec<_>>();
        assert_eq!(held(&r), held(&b), "hold {hold}");
    }
    assert!(base.stateful(3, 0)[1].held());

    // Other keys on the next frame: the previous run is not matched, so the
    // stateless advice comes at once.
    let mut memory = AdviseMemory::new();
    base.call(&mut memory, 0, 3);
    let mut renamed = base.clone();
    for k in &mut renamed.frames[1].keys {
        *k ^= 0xff00;
    }
    let a = renamed.call(&mut memory, 1, 3);
    assert!(!a.held());
    assert_eq!(a.advice(), &base.advise_frame(1).unwrap());

    // Empty keys: identity_used is false and matching is by index.
    let mut memory = AdviseMemory::new();
    let a = base
        .stateful_call(&mut memory, 0, 3, 0, false, 1, |_, _| Verdict::Accept)
        .unwrap();
    assert!(!a.identity_used());
    let b = base
        .stateful_call(&mut memory, 1, 3, 0, false, 1, |_, _| Verdict::Accept)
        .unwrap();
    assert!(!b.identity_used() && b.held());

    // Key count mismatch.
    let before = memory;
    let frame = &base.frames[3];
    let view = Frame {
        output: OUT,
        layers: &frame.layers,
    };
    for bad in [&frame.keys[..3], &[1u64, 2, 3, 4, 5][..]] {
        let options = StatefulOptions {
            advise: base.options(),
            layer_keys: bad,
            hold_frames: 3,
            refusal_ttl_frames: 3,
        };
        let r = advise_with_memory(
            &mut memory,
            &view,
            &base.caps,
            frame,
            &options,
            1,
            |_, _| Verdict::Accept,
        );
        assert_eq!(
            r.err(),
            Some(StatefulError::KeyCount {
                expected: 4,
                got: bad.len()
            })
        );
        assert_eq!(memory, before);
    }
}

/// (9) More refusals than the ring holds: the oldest are overwritten and
/// nothing panics, also with `MAX_LAYERS` layers.
#[test]
fn refusal_ring_overflow_overwrites_the_oldest() {
    let mut overflowed = false;
    for n in [5usize, 6, MAX_LAYERS] {
        let specs: Vec<Spec> = (0..n)
            .map(|i| {
                spec(
                    KEY + i as u64,
                    i as i32,
                    if i % 2 == 0 { XR24 } else { AR24 },
                )
            })
            .collect();
        let seq = Sequence {
            name: "many layers",
            caps: imx95_like(),
            target: target_with(BlendMode::Opaque),
            frames: vec![full_frame(&specs)],
        };
        let mut memory = AdviseMemory::new();
        let mut order = Vec::new();
        // Ok or an error of the search; only the ring matters here.
        let _ = seq.stateful_call(&mut memory, 0, 0, 50, true, 1, |p, _| {
            order.push(signature(p));
            Verdict::TryNext
        });
        assert!(memory.refusal_count() <= MAX_REFUSALS, "n {n}");
        let mut distinct: Vec<Signature> = Vec::new();
        for s in &order {
            if !distinct.contains(s) {
                distinct.push(s.clone());
            }
        }
        if distinct.len() > MAX_REFUSALS {
            overflowed = true;
            assert_eq!(memory.refusal_count(), MAX_REFUSALS, "n {n}");
            let mut second = Vec::new();
            let _ = seq.stateful_call(&mut memory, 0, 0, 50, true, 1, |p, _| {
                second.push(signature(p));
                Verdict::TryNext
            });
            assert_eq!(second.first(), order.first(), "n {n}: oldest overwritten");
        }
    }
    assert!(overflowed, "some case must exceed the ring");
    // Through CommitFailed reports: many distinct advices, no panic.
    let seq = alternating_layer(12, AlternateAt::Below);
    let mut memory = AdviseMemory::new();
    for round in 0..3 {
        for f in 0..seq.frames.len() {
            // Once everything is refused the search may fail; that is fine.
            if seq
                .stateful_call(&mut memory, f, 1, 40, true, 1, |_, _| Verdict::Accept)
                .is_ok()
            {
                report_outcome(&mut memory, OUT, Outcome::CommitFailed, 40).unwrap();
            }
            assert!(memory.refusal_count() <= MAX_REFUSALS, "round {round}");
        }
    }
}

/// (10) The size of the memory. The value is read from this build (a host
/// compile); it is not a board figure.
#[test]
fn memory_size_is_pinned() {
    assert_eq!(std::mem::size_of::<AdviseMemory>(), 432);
}

/// (11) The same call sequence gives the same advice sequence.
#[test]
fn stateful_replay_is_deterministic() {
    for (label, seq) in random_sequences(11, 8) {
        let run = || {
            let mut memory = AdviseMemory::new();
            let mut out = Vec::new();
            for f in 0..seq.frames.len() {
                let r = seq.stateful_call(&mut memory, f, 2, 3, f % 4 != 3, 1, refuse_some);
                if r.is_ok() && f % 2 == 0 {
                    report_outcome(&mut memory, OUT, Outcome::CommitFailed, 3).unwrap();
                }
                out.push((r, memory));
            }
            out
        };
        assert_eq!(run(), run(), "{label}");
    }
}
