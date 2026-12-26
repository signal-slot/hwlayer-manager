//! Random sequences of fill, present, latch and spoil against a small model
//! of `Engine::fill_buffer` (`docs/precomposition-q10-stopped-producer.md`).
//!
//! Seeded runs (a local xorshift PRNG, a fixed list of seeds, a bounded
//! number of steps) drive an `Engine<FakeBackend>` with one plane and a
//! `HostBlender` over four buffers: a background `G`, two engine-writable
//! spares `SA` and `SB`, and an overlay `U`. Each step is one of: a fill of
//! a spare from some buffer, a frame whose destination is a spare
//! (`validate_with` and `commit_with_blender`), a latch, `begin_write` or
//! `finish_write` of a buffer (a redraw by its producer), or arming a
//! failure of the next blend. After every step the engine is compared with
//! a model written here:
//!
//! - a refusal changes nothing (states, marks, pixels, blender calls,
//!   commits), and arrives in the documented order of checks;
//! - a failed fill, or a failed blend of a frame, spoils the spare: it is
//!   refused as a destination (`AlreadyBlended`) until filled or redrawn;
//! - a filled spare is `Ready`, not blended, and holds the background;
//! - a spare submitted or on screen is never filled or redrawn, and its
//!   pixels do not change;
//! - a composed spare holds the picture rendered flat, independently of
//!   the engine; nothing panics.
//!
//! A composed spare is not presented again, so the retry of a plan and the
//! other refusals of `AlreadyBlended` are left to the other precompose
//! tests. Trace events are not checked. A mismatch panics with the seed and
//! the step. Nothing here is a hardware result.

use composition_core::{
    BlendError, BlendMode, BufferFlags, BufferId, BufferInfo, BufferState, Capabilities, Engine,
    Error, FormatModifier, Frame, Layer, LayerMask, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, Transform, Zpos,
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

const G: BufferId = BufferId(1);
const SA: BufferId = BufferId(2);
const SB: BufferId = BufferId(3);
const U: BufferId = BufferId(4);
const ALL: [BufferId; 4] = [G, SA, SB, U];
const SPARES: [BufferId; 2] = [SA, SB];

const SEEDS: [u64; 10] = [
    1,
    2,
    3,
    7,
    42,
    1234,
    0xDEAD_BEEF,
    0x0123_4567_89AB_CDEF,
    31_337,
    20_261_226,
];
const STEPS: usize = 1500;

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

fn info(buffer: BufferId) -> BufferInfo {
    let (w, h, format) = if buffer == U {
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

/// A random image for `buffer`; the overlay is premultiplied ARGB.
fn image_for(buffer: BufferId, rng: &mut Rng) -> HostImage {
    let k = rng.next() as u32;
    if buffer == U {
        HostImage::from_fn(UW, UH, |x, y| {
            let a = (x * 17 + y * 3 + k) % 256;
            let c = |v: u32| (v * a) / 255;
            a << 24 | c((x * 9 + k) % 256) << 16 | c((y * 31) % 256) << 8 | c(k % 256)
        })
    } else {
        HostImage::from_fn(W, H, |x, y| {
            0xFF00_0000
                | ((x * 3 + k) % 256) << 16
                | ((y * 5 + k / 7) % 256) << 8
                | ((k >> 9) % 256)
        })
    }
}

// ------------------------------------------------------------------ model

/// The mark of the engine on a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    /// Not blended: usable as a destination.
    Clean,
    /// A frame was composed into it.
    Composed,
    /// A failed blend or fill left it half written.
    Spoiled,
}

#[derive(Clone, Debug)]
struct Buf {
    writing: bool,
    mark: Mark,
    /// What the pixels must be, when the model knows.
    content: Option<HostImage>,
}

struct Model {
    bufs: [Buf; 4],
    /// The spare submitted but not latched.
    pending: Option<BufferId>,
    /// The spare on screen.
    scanning: Option<BufferId>,
    /// A failure is armed in the blender and not yet consumed.
    armed: bool,
}

fn index(buffer: BufferId) -> usize {
    ALL.iter().position(|b| *b == buffer).unwrap()
}

impl Model {
    fn buf(&self, buffer: BufferId) -> &Buf {
        &self.bufs[index(buffer)]
    }

    fn buf_mut(&mut self, buffer: BufferId) -> &mut Buf {
        &mut self.bufs[index(buffer)]
    }

    fn in_use(&self, buffer: BufferId) -> bool {
        self.pending == Some(buffer) || self.scanning == Some(buffer)
    }

    fn state(&self, buffer: BufferId) -> BufferState {
        if self.pending == Some(buffer) {
            BufferState::Submitted
        } else if self.scanning == Some(buffer) {
            BufferState::Scanning
        } else if self.buf(buffer).writing {
            BufferState::Writable
        } else {
            BufferState::Ready
        }
    }
}

// ------------------------------------------------------------------- rig

/// Everything observable that a refusal must leave as it was.
#[derive(Debug, PartialEq)]
struct Snapshot {
    states: Vec<(Option<BufferState>, Option<bool>, Option<HostImage>)>,
    calls: usize,
    commits: u32,
}

#[derive(Default)]
struct Tally {
    fills_ok: usize,
    fills_failed: usize,
    fills_refused: usize,
    frames_ok: usize,
    frames_failed: usize,
    frames_spoiled_refused: usize,
    redraws: usize,
    latches: usize,
}

struct Rig {
    engine: Engine<FakeBackend>,
    blender: HostBlender,
    model: Model,
    rng: Rng,
    tally: Tally,
}

fn overlay_layer(x: i32, y: i32) -> Layer {
    let mut layer = Layer::new(U, Rect::new(0, 0, UW, UH), Rect::new(x, y, UW, UH), 1);
    layer.blend = BlendMode::Premultiplied;
    layer
}

/// The picture rendered flat: the overlay over `base`, as the blender must
/// have made it.
fn flat(base: &HostImage, top: &HostImage, layer: &Layer) -> HostImage {
    let mut out = base.clone();
    let d = layer.destination;
    for y in 0..d.height {
        for x in 0..d.width {
            let (ox, oy) = (d.x as u32 + x, d.y as u32 + y);
            let pixel = blend_pixel(out.get(ox, oy), top.get(x, y), layer.alpha, layer.blend);
            out.set(ox, oy, pixel);
        }
    }
    out
}

impl Rig {
    fn new(seed: u64) -> Rig {
        let mut engine = Engine::new(FakeBackend::new(caps()));
        let mut blender = HostBlender::new();
        let mut rng = Rng(seed);
        let mut bufs = Vec::new();
        for id in ALL {
            let flags = if SPARES.contains(&id) {
                BufferFlags::ENGINE_WRITABLE
            } else {
                BufferFlags::NONE
            };
            engine
                .register_buffer_with_flags(id, info(id), flags)
                .unwrap();
            engine.finish_write(id).unwrap();
            let image = image_for(id, &mut rng);
            blender.set_image(id, image.clone());
            bufs.push(Buf {
                writing: false,
                mark: Mark::Clean,
                content: Some(image),
            });
        }
        Rig {
            engine,
            blender,
            model: Model {
                bufs: bufs.try_into().unwrap(),
                pending: None,
                scanning: None,
                armed: false,
            },
            rng,
            tally: Tally::default(),
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            states: ALL
                .iter()
                .map(|b| {
                    (
                        self.engine.buffer_state(*b),
                        self.engine.buffer_blended(*b),
                        self.blender.image(*b).cloned(),
                    )
                })
                .collect(),
            calls: self.blender.calls().len(),
            commits: self.engine.backend().commit_count(),
        }
    }

    /// Reads every event, so that latches reach the engine's bookkeeping.
    fn drain(&mut self) {
        while self.engine.poll_event().unwrap().is_some() {}
    }

    // ---------------------------------------------------------- steps

    fn fill(&mut self) {
        let spare = self.rng.pick(&SPARES);
        let other = if spare == SA { SB } else { SA };
        let background = self.rng.pick(&[G, G, G, other, U, spare]);
        let before = self.snapshot();
        let result = self
            .engine
            .fill_buffer(spare, background, Some(&mut self.blender));

        let refusal = if background == spare {
            Some(Error::Present(PresentError::DuplicateBuffer(spare)))
        } else if self.model.in_use(spare) {
            Some(Error::Present(PresentError::BufferInUse(spare)))
        } else if self.model.buf(spare).writing {
            Some(Error::Present(PresentError::BufferNotReady(spare)))
        } else if self.model.buf(background).writing {
            Some(Error::Present(PresentError::BufferNotReady(background)))
        } else if background == U {
            Some(Error::Blend(BlendError::Unsupported))
        } else {
            None
        };
        if let Some(error) = refusal {
            assert_eq!(result, Err(error), "fill {spare:?} from {background:?}");
            assert_eq!(self.snapshot(), before, "a refused fill changed something");
            self.tally.fills_refused += 1;
            return;
        }

        // The blender ran: a failure armed before is consumed.
        let armed = std::mem::take(&mut self.model.armed);
        let source = self.model.buf(background).content.clone();
        let entry = self.model.buf_mut(spare);
        if armed {
            assert_eq!(result, Err(Error::Blend(BLEND_FAILURE)));
            entry.mark = Mark::Spoiled;
            entry.content = None;
            self.tally.fills_failed += 1;
        } else {
            assert_eq!(result, Ok(W * H));
            entry.mark = Mark::Clean;
            entry.content = source;
            self.tally.fills_ok += 1;
            // A filled spare is ready and not blended.
            assert_eq!(self.engine.buffer_state(spare), Some(BufferState::Ready));
            assert_eq!(self.engine.buffer_blended(spare), Some(false));
        }
        assert_eq!(self.blender.calls().len(), before.calls + 1);
        assert_eq!(self.engine.backend().commit_count(), before.commits);
    }

    fn present(&mut self) {
        let spare = self.rng.pick(&SPARES);
        // A composed spare would be a retry or a refusal of another kind;
        // a submission still pending refuses every frame: latch first.
        if self.model.buf(spare).mark == Mark::Composed || self.model.pending.is_some() {
            return self.latch();
        }
        let x = self.rng.below((W - UW) as usize) as i32;
        let y = self.rng.below((H - UH) as usize) as i32;
        let layers = [Layer::new(spare, FULL, FULL, 0), overlay_layer(x, y)];
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        let blocked = self.model.buf(spare).writing || self.model.buf(U).writing;
        let before = self.snapshot();

        let plan = match self.engine.validate_with(&frame, LayerMask::EMPTY.with(1)) {
            Ok(plan) => plan,
            Err(error) => {
                assert!(blocked, "validate refused with nothing writing: {error:?}");
                assert_eq!(self.snapshot(), before);
                return;
            }
        };
        assert!(plan.composition().is_some());
        let result = self
            .engine
            .commit_with_blender(&frame, &plan, Some(&mut self.blender));

        if blocked {
            assert!(
                matches!(result, Err(Error::Present(PresentError::BufferNotReady(_)))),
                "{result:?}"
            );
            assert_eq!(self.snapshot(), before);
        } else if self.model.buf(spare).mark == Mark::Spoiled {
            // A spoiled spare is refused without a blend.
            assert_eq!(
                result,
                Err(Error::Present(PresentError::AlreadyBlended(spare)))
            );
            assert_eq!(self.snapshot(), before);
            self.tally.frames_spoiled_refused += 1;
        } else if std::mem::take(&mut self.model.armed) {
            // The blend fails: the spare is spoiled, nothing is submitted.
            assert_eq!(result, Err(Error::Blend(BLEND_FAILURE)));
            let entry = self.model.buf_mut(spare);
            entry.mark = Mark::Spoiled;
            entry.content = None;
            assert_eq!(self.blender.calls().len(), before.calls + 1);
            assert_eq!(self.engine.backend().commit_count(), before.commits);
            self.tally.frames_failed += 1;
        } else {
            result.unwrap_or_else(|e| panic!("frame into {spare:?}: {e:?}"));
            let overlay = self.model.buf(U).content.clone().unwrap();
            let entry = self.model.buf_mut(spare);
            entry.content = entry
                .content
                .as_ref()
                .map(|base| flat(base, &overlay, &layers[1]));
            entry.mark = Mark::Composed;
            self.model.pending = Some(spare);
            assert_eq!(self.blender.calls().len(), before.calls + 1);
            assert_eq!(self.engine.backend().commit_count(), before.commits + 1);
            self.tally.frames_ok += 1;
        }
    }

    fn latch(&mut self) {
        self.engine.backend_mut().vsync();
        self.drain();
        if let Some(spare) = self.model.pending.take() {
            self.model.scanning = Some(spare);
        }
        self.tally.latches += 1;
    }

    fn begin_write(&mut self) {
        let buffer = self.rng.pick(&ALL);
        let before = self.snapshot();
        let result = self.engine.begin_write(buffer);
        if self.model.in_use(buffer) {
            assert_eq!(
                result,
                Err(Error::Present(PresentError::BufferInUse(buffer)))
            );
            assert_eq!(self.snapshot(), before);
            return;
        }
        result.unwrap();
        // The producer draws: the engine's mark is gone with the old frame.
        let image = image_for(buffer, &mut self.rng);
        self.blender.set_image(buffer, image.clone());
        let entry = self.model.buf_mut(buffer);
        entry.writing = true;
        entry.mark = Mark::Clean;
        entry.content = Some(image);
        self.tally.redraws += 1;
    }

    fn finish_write(&mut self) {
        let buffer = self.rng.pick(&ALL);
        let before = self.snapshot();
        let result = self.engine.finish_write(buffer);
        if self.model.buf(buffer).writing {
            result.unwrap();
            self.model.buf_mut(buffer).writing = false;
        } else {
            assert_eq!(
                result,
                Err(Error::Present(PresentError::BufferNotWritable(buffer)))
            );
            assert_eq!(self.snapshot(), before);
        }
    }

    fn arm(&mut self) {
        if !self.model.armed {
            self.blender.fail_next(BLEND_FAILURE);
            self.model.armed = true;
        }
    }

    // --------------------------------------------------------- check

    fn check(&self) {
        for buffer in ALL {
            let entry = self.model.buf(buffer);
            assert_eq!(
                self.engine.buffer_state(buffer),
                Some(self.model.state(buffer)),
                "state of {buffer:?}"
            );
            assert_eq!(
                self.engine.buffer_blended(buffer),
                Some(entry.mark != Mark::Clean),
                "blended mark of {buffer:?}"
            );
            if let Some(content) = &entry.content {
                assert_eq!(
                    self.blender.image(buffer),
                    Some(content),
                    "pixels of {buffer:?}"
                );
            }
        }
        // At most one submission is pending and it is the spare model says.
        let pending = self.engine.backend().pending(OUT).is_some();
        assert_eq!(pending, self.model.pending.is_some());
    }
}

fn run(seed: u64) -> Tally {
    let mut rig = Rig::new(seed);
    rig.check();
    for step in 0..STEPS {
        let roll = rig.rng.below(100);
        let label = format!("seed {seed:#x} step {step} roll {roll}");
        let step_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            match roll {
                0..=29 => rig.fill(),
                30..=57 => rig.present(),
                58..=69 => rig.latch(),
                70..=77 => rig.begin_write(),
                78..=95 => rig.finish_write(),
                _ => rig.arm(),
            }
            rig.drain();
            rig.check();
        }));
        if let Err(panic) = step_result {
            eprintln!("model mismatch: {label}");
            std::panic::resume_unwind(panic);
        }
    }
    rig.tally
}

#[test]
fn random_fill_present_latch_and_spoil_sequences_match_the_model() {
    let mut total = Tally::default();
    for seed in SEEDS {
        let t = run(seed);
        total.fills_ok += t.fills_ok;
        total.fills_failed += t.fills_failed;
        total.fills_refused += t.fills_refused;
        total.frames_ok += t.frames_ok;
        total.frames_failed += t.frames_failed;
        total.frames_spoiled_refused += t.frames_spoiled_refused;
        total.redraws += t.redraws;
        total.latches += t.latches;
    }
    // The run must have reached every branch the model checks.
    assert!(total.fills_ok > 100, "{}", total.fills_ok);
    assert!(total.fills_failed > 10, "{}", total.fills_failed);
    assert!(total.fills_refused > 100, "{}", total.fills_refused);
    assert!(total.frames_ok > 100, "{}", total.frames_ok);
    assert!(total.frames_failed > 5, "{}", total.frames_failed);
    assert!(
        total.frames_spoiled_refused > 5,
        "{}",
        total.frames_spoiled_refused
    );
    assert!(total.redraws > 100 && total.latches > 100);
}
