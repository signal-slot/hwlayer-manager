//! Random sequences against a reference model of the *blended* buffer rule
//! (`docs/precomposition-design.md`, §5 and §8).
//!
//! Seeded runs (a local xorshift PRNG, a fixed list of seeds) drive an
//! `Engine<FakeBackend>` with one plane and a `HostBlender` through
//! register (with and without `ENGINE_WRITABLE`), `begin_write`,
//! `finish_write`, `validate_with` with random masks,
//! `commit_with_blender`, injected backend commit failures, injected blend
//! failures and latches. After every step the engine is compared with a
//! small model written here, which knows nothing of the planner's search:
//! it takes the plan the engine made and predicts what the commit must do.
//!
//! The model covers:
//!
//! - when a commit is refused with `AlreadyBlended` (the destination was
//!   blended for another plan, or its blend failed, or a source was
//!   redrawn since), and in which order the other refusals come;
//! - when a blend must not repeat (the destination already holds this very
//!   composition, the retry after a failed backend commit);
//! - when the overlay buffers are released: at the return of the blend, not
//!   at a latch, and not while a submission still uses them;
//! - that the destination equals the picture rendered flat after every
//!   successful composed commit (and still does after a commit that failed
//!   once the blend was done);
//! - that no buffer is blended twice without `begin_write` in between,
//!   judged from the calls the blender saw, not from the engine's answers.
//!
//! The flat reference uses `blend_pixel` as the blender does: this checks
//! what the engine asks of the blender, not the arithmetic of the blend.
//! `replace_pending` is off. A mismatch panics with the seed and the step.
//! Nothing here is a hardware result.

use std::collections::BTreeMap;
use std::fmt::Debug;

use composition_core::{
    BackendError, BlendError, BlendMode, BufferFlags, BufferId, BufferInfo, BufferState,
    Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier,
    NoTrace, OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError,
    Rect, Size, SubmissionId, Transform, Zpos,
};
use composition_fake::{blend_pixel, FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const FULL: Rect = Rect::new(0, 0, W, H);
const UW: u32 = 16;
const UH: u32 = 8;
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

/// Candidate destinations (full output size).
const DS: [BufferId; 3] = [BufferId(1), BufferId(2), BufferId(3)];
/// Candidate overlays.
const US: [BufferId; 2] = [BufferId(11), BufferId(12)];

const SEEDS: [u64; 12] = [
    1,
    2,
    3,
    7,
    42,
    1234,
    0xDEAD_BEEF,
    0x0123_4567_89AB_CDEF,
    99_999,
    31_337,
    0xFFFF_FFFF,
    20_261_224,
];
const STEPS: usize = 3000;

const BACKEND_FAILURE: Error = Error::Backend(BackendError::Platform(-5));
const BLEND_FAILURE: BlendError = BlendError::Platform(-12);

// -------------------------------------------------------------------- rng

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 16) as usize % n
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

// ------------------------------------------------------------------ setup

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        plane_alpha: true,
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    for format in [XRGB, ARGB] {
        plane.formats.push(FormatModifier::linear(format)).unwrap();
    }
    caps.planes.push(plane).unwrap();
    caps
}

fn is_overlay(buffer: BufferId) -> bool {
    US.contains(&buffer)
}

fn info(buffer: BufferId) -> BufferInfo {
    let (w, h, format) = if is_overlay(buffer) {
        (UW, UH, ARGB)
    } else {
        (W, H, XRGB)
    };
    BufferInfo {
        size: Size::new(w, h),
        format,
        modifier: Modifier::LINEAR,
    }
}

/// What the producer draws: opaque pixels for a destination, premultiplied
/// pixels of every alpha for an overlay.
fn draw(rng: &mut Rng, buffer: BufferId) -> HostImage {
    if is_overlay(buffer) {
        HostImage::from_fn(UW, UH, |_, _| {
            let r = rng.next();
            let a = (r >> 56) as u32;
            let a = if r & 3 == 0 { 0xFF } else { a };
            let c = |shift: u32| (((r >> shift) & 0xFF) as u32 * a) / 255;
            a << 24 | c(0) << 16 | c(8) << 8 | c(16)
        })
    } else {
        HostImage::from_fn(W, H, |_, _| 0xFF00_0000 | (rng.next() >> 40) as u32)
    }
}

/// The frame the layers describe; a copy the test owns.
#[derive(Clone)]
struct Held {
    layers: Vec<Layer>,
    plan: Plan,
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

// ------------------------------------------------------------------ model

/// What the engine recorded when the buffer was blended into.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Blended {
    No,
    /// The blend failed: the pixels are not the producer's any more.
    Spoiled,
    /// A successful blend of a plan (its index in the interned plans) from
    /// sources of these write stamps.
    Key(usize, Vec<(BufferId, u64)>),
}

#[derive(Clone)]
struct Buf {
    flags: BufferFlags,
    /// Between `begin_write` and `finish_write`.
    open: bool,
    /// A new value at every `begin_write`.
    stamp: u64,
    blended: Blended,
    /// What the producer last drew.
    drawn: Option<HostImage>,
    /// What the destination must hold after the engine's blend.
    expected: Option<HostImage>,
}

struct Model {
    bufs: BTreeMap<BufferId, Buf>,
    pending: Option<(SubmissionId, BufferId)>,
    scanning: Option<BufferId>,
    events: Vec<DisplayEvent>,
    backend_failure: bool,
    blend_failure: bool,
    stamps: u64,
    plans: Vec<Plan>,
    /// Independent of the model's predictions: judged from the blender's
    /// calls. Set by a blend into the buffer, cleared by `begin_write`.
    blended_since_draw: BTreeMap<BufferId, bool>,
    calls_seen: usize,
    stats_already_blended: usize,
    stats_retries: usize,
}

/// What the commit of a held plan must do, by the rules of §5.
struct Prediction {
    result: Result<(), Error>,
    /// The blender is called.
    blend: bool,
    /// The backend is asked to commit.
    backend: bool,
}

impl Model {
    fn new() -> Self {
        Self {
            bufs: BTreeMap::new(),
            pending: None,
            scanning: None,
            events: Vec::new(),
            backend_failure: false,
            blend_failure: false,
            stamps: 0,
            plans: Vec::new(),
            blended_since_draw: BTreeMap::new(),
            calls_seen: 0,
            stats_already_blended: 0,
            stats_retries: 0,
        }
    }

    fn in_use(&self, buffer: BufferId) -> bool {
        self.pending.is_some_and(|(_, b)| b == buffer) || self.scanning == Some(buffer)
    }

    fn plan_index(&mut self, plan: &Plan) -> usize {
        match self.plans.iter().position(|p| p == plan) {
            Some(index) => index,
            None => {
                self.plans.push(*plan);
                self.plans.len() - 1
            }
        }
    }

    fn key(&mut self, plan: &Plan, sources: &[BufferId]) -> Blended {
        let index = self.plan_index(plan);
        Blended::Key(
            index,
            sources.iter().map(|s| (*s, self.bufs[s].stamp)).collect(),
        )
    }

    fn state(&self, buffer: BufferId) -> BufferState {
        if self.scanning == Some(buffer) {
            BufferState::Scanning
        } else if self.pending.is_some_and(|(_, b)| b == buffer) {
            BufferState::Submitted
        } else if self.bufs[&buffer].open {
            BufferState::Writable
        } else {
            BufferState::Ready
        }
    }

    /// The commit of `held`, by the rules, without changing anything.
    fn predict(&mut self, held: &Held) -> Prediction {
        let refused = |error: PresentError| Prediction {
            result: Err(Error::Present(error)),
            blend: false,
            backend: false,
        };
        let plan = &held.plan;
        let shown = held.layers[plan.assignments()[0].layer].buffer;
        if self.bufs[&shown].open {
            return refused(PresentError::BufferNotReady(shown));
        }
        if self.pending.is_some() {
            return refused(PresentError::Busy(OUT));
        }
        let mut needed = false;
        if let Some(composition) = plan.composition() {
            let destination = held.layers[composition.destination_layer()].buffer;
            assert_eq!(destination, shown);
            let sources: Vec<BufferId> = composition
                .sources()
                .iter()
                .map(|s| held.layers[s.layer].buffer)
                .collect();
            for buffer in std::iter::once(&destination).chain(&sources) {
                if self.bufs[buffer].open {
                    return refused(PresentError::BufferNotReady(*buffer));
                }
            }
            let key = self.key(plan, &sources);
            match &self.bufs[&destination].blended {
                Blended::No => needed = true,
                blended if *blended == key => self.stats_retries += 1,
                _ => {
                    self.stats_already_blended += 1;
                    return refused(PresentError::AlreadyBlended(destination));
                }
            }
            if needed && self.in_use(destination) {
                return refused(PresentError::BufferInUse(destination));
            }
        }
        let result = if needed && self.blend_failure {
            Err(Error::Blend(BLEND_FAILURE))
        } else if self.backend_failure {
            Err(BACKEND_FAILURE)
        } else {
            Ok(())
        };
        Prediction {
            result,
            blend: needed,
            backend: !(needed && self.blend_failure),
        }
    }
}

/// `base` with the blended layers' pictures over it, in order.
fn flat(model: &Model, held: &Held) -> HostImage {
    let composition = held.plan.composition().unwrap();
    let destination = held.layers[composition.destination_layer()].buffer;
    let mut out = model.bufs[&destination].drawn.clone().unwrap();
    for source in composition.sources() {
        let layer = &held.layers[source.layer];
        let top = model.bufs[&layer.buffer].drawn.as_ref().unwrap();
        for y in 0..source.source.height {
            for x in 0..source.source.width {
                let s = top.get(source.source.x as u32 + x, source.source.y as u32 + y);
                let (ox, oy) = (
                    source.destination.x as u32 + x,
                    source.destination.y as u32 + y,
                );
                out.set(
                    ox,
                    oy,
                    blend_pixel(out.get(ox, oy), s, layer.alpha, layer.blend),
                );
            }
        }
    }
    out
}

// ------------------------------------------------------------------ driver

struct Run {
    seed: u64,
    step: usize,
    op: String,
    rng: Rng,
    engine: Engine<FakeBackend, NoTrace>,
    blender: HostBlender,
    model: Model,
    held: Vec<Held>,
}

impl Run {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            step: 0,
            op: String::new(),
            rng: Rng(seed.max(1)),
            engine: Engine::new(FakeBackend::new(caps())),
            blender: HostBlender::new(),
            model: Model::new(),
            held: Vec::new(),
        }
    }

    fn fail(&self, what: &str, detail: String) -> ! {
        panic!(
            "precompose_random MISMATCH seed={} step={} op=[{}]: {what}: {detail}",
            self.seed, self.step, self.op
        );
    }

    fn ensure<T: PartialEq + Debug>(&self, what: &str, actual: T, expected: T) {
        if actual != expected {
            self.fail(what, format!("engine {actual:?}, model {expected:?}"));
        }
    }

    fn registered(&self, set: &[BufferId]) -> Vec<BufferId> {
        set.iter()
            .copied()
            .filter(|b| self.model.bufs.contains_key(b))
            .collect()
    }

    // ---- producer operations

    fn op_register(&mut self) {
        let all: Vec<BufferId> = DS.iter().chain(&US).copied().collect();
        let buffer = self.rng.pick(&all);
        let flags = if !is_overlay(buffer) && self.rng.chance(60) {
            BufferFlags::ENGINE_WRITABLE
        } else {
            BufferFlags::NONE
        };
        self.op = format!("register {buffer:?} {flags:?}");
        let result = self
            .engine
            .register_buffer_with_flags(buffer, info(buffer), flags);
        if self.model.bufs.contains_key(&buffer) {
            self.ensure(
                "register twice",
                result,
                Err(Error::Present(PresentError::DuplicateBuffer(buffer))),
            );
            return;
        }
        self.ensure("register", result, Ok(()));
        self.model.stamps += 1;
        let stamp = self.model.stamps;
        self.model.bufs.insert(
            buffer,
            Buf {
                flags,
                open: true,
                stamp,
                blended: Blended::No,
                drawn: None,
                expected: None,
            },
        );
        self.model.blended_since_draw.insert(buffer, false);
    }

    fn op_begin_write(&mut self, buffer: BufferId) {
        self.op = format!("begin_write {buffer:?}");
        let result = self.engine.begin_write(buffer);
        if !self.model.bufs.contains_key(&buffer) {
            self.ensure(
                "begin_write unknown",
                result,
                Err(Error::Present(PresentError::UnknownBuffer(buffer))),
            );
        } else if self.model.in_use(buffer) {
            self.ensure(
                "begin_write in use",
                result,
                Err(Error::Present(PresentError::BufferInUse(buffer))),
            );
        } else {
            self.ensure("begin_write", result, Ok(()));
            self.model.stamps += 1;
            let stamp = self.model.stamps;
            let buf = self.model.bufs.get_mut(&buffer).unwrap();
            buf.open = true;
            buf.stamp = stamp;
            buf.blended = Blended::No;
            buf.expected = None;
            self.model.blended_since_draw.insert(buffer, false);
        }
    }

    fn op_finish_write(&mut self, buffer: BufferId) {
        self.op = format!("finish_write {buffer:?}");
        let result = self.engine.finish_write(buffer);
        match self.model.bufs.get(&buffer) {
            None => self.ensure(
                "finish_write unknown",
                result,
                Err(Error::Present(PresentError::UnknownBuffer(buffer))),
            ),
            Some(buf) if !buf.open => self.ensure(
                "finish_write not open",
                result,
                Err(Error::Present(PresentError::BufferNotWritable(buffer))),
            ),
            Some(_) => {
                self.ensure("finish_write", result, Ok(()));
                let image = draw(&mut self.rng, buffer);
                self.blender.set_image(buffer, image.clone());
                let buf = self.model.bufs.get_mut(&buffer).unwrap();
                buf.open = false;
                buf.drawn = Some(image);
            }
        }
    }

    // ---- frames and plans

    fn new_frame(&mut self) -> Option<Vec<Layer>> {
        let ds = self.registered(&DS);
        let us = self.registered(&US);
        if self.rng.chance(25) || ds.is_empty() {
            let all: Vec<BufferId> = ds.iter().chain(&us).copied().collect();
            if all.is_empty() {
                return None;
            }
            let buffer = self.rng.pick(&all);
            return Some(vec![if is_overlay(buffer) {
                let r = Rect::new(0, 0, UW, UH);
                Layer::new(buffer, r, r, 0)
            } else {
                Layer::new(buffer, FULL, FULL, 0)
            }]);
        }
        if us.is_empty() {
            return Some(vec![Layer::new(self.rng.pick(&ds), FULL, FULL, 0)]);
        }
        let mut layers = vec![Layer::new(self.rng.pick(&ds), FULL, FULL, 0)];
        let count = if us.len() > 1 && self.rng.chance(35) {
            2
        } else {
            1
        };
        let mut pool = us;
        for z in 1..=count {
            let buffer = pool.remove(self.rng.below(pool.len()));
            let (x, y) = self.rng.pick(&[(0, 0), (10, 12), (30, 20), (48, 40)]);
            let mut layer = Layer::new(buffer, Rect::new(0, 0, UW, UH), Rect::new(x, y, UW, UH), z);
            layer.blend = BlendMode::Premultiplied;
            layer.alpha = self.rng.pick(&[0xFFFF, 0x8000, 0x4000]);
            layers.push(layer);
        }
        Some(layers)
    }

    fn op_validate(&mut self) {
        let Some(layers) = self.new_frame() else {
            self.op = "validate (no buffer)".into();
            return;
        };
        let mask = LayerMask::from_bits(self.rng.below(8) as u32);
        self.op = format!(
            "validate_with {:?} mask {:?}",
            layers
                .iter()
                .map(|l| (l.buffer.0, l.destination.x, l.destination.y, l.alpha))
                .collect::<Vec<_>>(),
            mask
        );
        let result = self.engine.validate_with(&frame(&layers), mask);
        // Feasible by the planner's contract: one plane, so every layer
        // above the first is blended into the first's buffer, which must be
        // engine-writable, and must be allowed by the mask.
        let feasible = layers.len() == 1
            || (self.model.bufs[&layers[0].buffer]
                .flags
                .contains(BufferFlags::ENGINE_WRITABLE)
                && (1..layers.len()).all(|i| mask.contains(i)));
        let plan = match (result, feasible) {
            (Ok(plan), true) => plan,
            (Err(_), false) => return,
            (result, _) => self.fail(
                "validate_with",
                format!("engine {result:?}, model feasible={feasible}"),
            ),
        };
        if layers.len() == 1 {
            self.ensure(
                "single layer composition",
                plan.composition().is_none(),
                true,
            );
            self.ensure("single layer assignments", plan.assignments().len(), 1);
        } else {
            let Some(composition) = plan.composition() else {
                self.fail("validate_with", "no composition for a stacked frame".into());
            };
            self.ensure("destination layer", composition.destination_layer(), 0);
            self.ensure("one plane", plan.assignments().len(), 1);
            self.ensure("one plane layer", plan.assignments()[0].layer, 0);
            let sources: Vec<(usize, Rect, Rect)> = composition
                .sources()
                .iter()
                .map(|s| (s.layer, s.source, s.destination))
                .collect();
            let wanted: Vec<(usize, Rect, Rect)> = (1..layers.len())
                .map(|i| (i, layers[i].source, layers[i].destination))
                .collect();
            self.ensure("blended layers", sources, wanted);
        }
        self.model.plan_index(&plan);
        let held = Held { layers, plan };
        if self.held.len() >= 6 {
            let slot = self.rng.below(self.held.len());
            self.held[slot] = held;
        } else {
            self.held.push(held);
        }
    }

    // ---- commit

    fn op_commit(&mut self) {
        if self.held.is_empty() {
            self.op = "commit (no plan)".into();
            return;
        }
        let held = self.held[self.rng.below(self.held.len())].clone();
        let prediction = self.model.predict(&held);
        self.op = format!(
            "commit {:?}",
            held.layers
                .iter()
                .map(|l| (l.buffer.0, l.destination.x, l.destination.y, l.alpha))
                .collect::<Vec<_>>()
        );
        let calls_before = self.blender.calls().len();
        let backend_before = self.engine.backend().commit_count();
        let result = self.engine.commit_with_blender(
            &frame(&held.layers),
            &held.plan,
            Some(&mut self.blender),
        );
        match (&result, &prediction.result) {
            (Ok(_), Ok(())) => {}
            (Err(actual), Err(expected)) => self.ensure("commit error", actual, expected),
            (actual, expected) => self.fail(
                "commit result",
                format!("engine {actual:?}, model {expected:?}"),
            ),
        }
        self.ensure(
            "blender calls",
            self.blender.calls().len() - calls_before,
            usize::from(prediction.blend),
        );
        self.ensure(
            "backend commits",
            self.engine.backend().commit_count() - backend_before,
            u32::from(result.is_ok()),
        );

        let shown = held.layers[held.plan.assignments()[0].layer].buffer;
        if let Some(composition) = held.plan.composition() {
            let destination = held.layers[composition.destination_layer()].buffer;
            let sources: Vec<BufferId> = composition
                .sources()
                .iter()
                .map(|s| held.layers[s.layer].buffer)
                .collect();
            if prediction.blend {
                // The call: the plan's operations in order.
                let call = self.blender.calls().last().unwrap().clone();
                self.ensure("blend destination", call.dst, destination);
                self.ensure(
                    "blend sources",
                    call.ops.iter().map(|o| o.src).collect::<Vec<_>>(),
                    sources.clone(),
                );
                for (op, source) in call.ops.iter().zip(composition.sources()) {
                    let layer = &held.layers[source.layer];
                    self.ensure(
                        "blend rectangles",
                        (op.src_rect, op.dst_rect),
                        (source.source, source.destination),
                    );
                    self.ensure(
                        "blend alpha and mode",
                        (op.alpha, op.mode),
                        (layer.alpha, layer.blend),
                    );
                }
                // The model's own failure on the buffer: the destination is
                // recorded blended whatever the outcome.
                if self.model.blend_failure {
                    self.model.blend_failure = false;
                    self.model.bufs.get_mut(&destination).unwrap().blended = Blended::Spoiled;
                    self.model.bufs.get_mut(&destination).unwrap().expected = None;
                } else {
                    let key = self.model.key(&held.plan, &sources);
                    let expected = flat(&self.model, &held);
                    let buf = self.model.bufs.get_mut(&destination).unwrap();
                    buf.blended = key;
                    buf.expected = Some(expected);
                }
                // The overlays are free when the blend returned, unless a
                // submission still uses them.
                for source in &sources {
                    if !self.model.in_use(*source) {
                        self.model
                            .events
                            .push(DisplayEvent::Released { buffer: *source });
                    }
                }
            }
        }
        if let Ok(submission) = result {
            self.model.pending = Some((submission, shown));
        }
        // An injected backend failure is used up by the commit that reached
        // the backend.
        if prediction.backend {
            self.model.backend_failure = false;
        }
    }

    fn op_latch(&mut self) {
        self.op = "vsync".into();
        self.engine.backend_mut().vsync();
        if let Some((submission, buffer)) = self.model.pending.take() {
            self.model.events.push(DisplayEvent::Presented {
                output: OUT,
                submission,
            });
            if let Some(old) = self.model.scanning.replace(buffer) {
                if old != buffer {
                    self.model
                        .events
                        .push(DisplayEvent::Released { buffer: old });
                }
            }
        }
    }

    // ---- checks after every step

    fn check(&mut self) {
        let mut seen = Vec::new();
        while let Some(event) = self.engine.poll_event().unwrap() {
            seen.push(event);
        }
        let expected = std::mem::take(&mut self.model.events);
        self.ensure("events", seen, expected);

        // The blender's calls, independently of what the model predicted: a
        // buffer is never blended twice without a begin_write in between.
        let calls = self.blender.calls().to_vec();
        for call in &calls[self.model.calls_seen..] {
            let blended = self
                .model
                .blended_since_draw
                .entry(call.dst)
                .or_insert(false);
            if *blended {
                self.fail(
                    "blended twice",
                    format!("{:?} blended again without begin_write", call.dst),
                );
            }
            *blended = true;
        }
        self.model.calls_seen = calls.len();

        let ids: Vec<BufferId> = self.model.bufs.keys().copied().collect();
        for id in ids {
            let blended = self.model.bufs[&id].blended != Blended::No;
            self.ensure(
                &format!("buffer_blended({id:?})"),
                self.engine.buffer_blended(id),
                Some(blended),
            );
            self.ensure(
                &format!("buffer_state({id:?})"),
                self.engine.buffer_state(id),
                Some(self.model.state(id)),
            );
        }
        for (id, buf) in &self.model.bufs {
            if let Some(expected) = &buf.expected {
                if self.blender.image(*id) != Some(expected) {
                    self.fail(
                        "destination pixels",
                        format!("{id:?} differs from the flat render"),
                    );
                }
            }
        }
        self.ensure(
            "pending submission",
            self.engine.backend().pending(OUT),
            self.model.pending.map(|(s, _)| s),
        );
    }

    fn run(&mut self) {
        for step in 0..STEPS {
            self.step = step;
            let registered = self.model.bufs.len();
            let all = DS.len() + US.len();
            let any: Vec<BufferId> = DS.iter().chain(&US).copied().collect();
            let buffer = self.rng.pick(&any);
            // Weights: registration dominates until everything exists.
            let roll = self.rng.below(100);
            let roll = if registered < all && roll < 30 {
                0
            } else {
                roll
            };
            match roll {
                0..=4 => self.op_register(),
                5..=14 => self.op_begin_write(buffer),
                15..=26 => self.op_finish_write(buffer),
                27..=36 => {
                    // A redraw in one go keeps buffers cycling.
                    self.op_begin_write(buffer);
                    if self.model.bufs.get(&buffer).is_some_and(|b| b.open) {
                        self.op_finish_write(buffer);
                    }
                }
                37..=51 => self.op_validate(),
                52..=71 => self.op_commit(),
                72..=76 => {
                    self.op = "inject backend commit failure".into();
                    self.engine.backend_mut().fail_next_commits(1);
                    self.model.backend_failure = true;
                }
                77..=81 => {
                    self.op = "inject blend failure".into();
                    self.blender.fail_next(BLEND_FAILURE);
                    self.model.blend_failure = true;
                }
                _ => self.op_latch(),
            }
            self.check();
        }
    }
}

#[test]
fn random_sequences_match_the_blended_rule() {
    let mut commits_ok = 0usize;
    let mut blends = 0usize;
    let mut already_blended = 0usize;
    let mut retries = 0usize;
    for seed in SEEDS {
        let mut run = Run::new(seed);
        run.run();
        commits_ok += run.engine.backend().commit_count() as usize;
        blends += run.blender.calls().len();
        already_blended += run.model.stats_already_blended;
        retries += run.model.stats_retries;
    }
    // The runs must exercise the rule, not just pass it.
    assert!(commits_ok > 200, "too few commits: {commits_ok}");
    assert!(blends > 100, "too few blends: {blends}");
    assert!(
        already_blended > 20,
        "too few AlreadyBlended: {already_blended}"
    );
    assert!(retries > 5, "too few retries without a blend: {retries}");
}
