//! §10 (b) of `docs/precomposition-design.md`, settled by
//! `docs/precomposition-q10-stopped-producer.md`: the overlay changes while
//! the producer of the destination *D* has stopped.
//!
//! The §5 refusal stays: a blended *D* is refused for any other plan, or
//! for the same plan after the overlay was redrawn, until its producer
//! redraws it. What the note adds is [`Engine::fill_buffer`]: the engine
//! copies a client-registered background *G* into a client-registered
//! engine-writable spare through the existing `Blender::blend` (one
//! `Opaque` op over the whole spare), and the client presents the frame
//! with the spare as *D*. Two spares alternate, since the one on screen
//! cannot be filled.
//!
//! Host tests over `FakeBackend` and the recording `HostBlender`, with the
//! adversarial orders of the note: the producer of *D* stops while the
//! overlay changes, a commit failure after a blend into a filled spare, a
//! failed fill, the producer coming back with `begin_write`, and the
//! existing `AlreadyBlended` refusal. Nothing here is a hardware result.

use composition_core::{
    BackendError, BlendError, BlendMode, BlendOp, BufferFlags, BufferId, BufferInfo, BufferState,
    Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier,
    NoTrace, OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadyToken, Rect, Size, SubmissionId, Trace, TraceEvent, Transform, Zpos, ALPHA_OPAQUE,
};
use composition_fake::{blend_pixel, FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const FULL: Rect = Rect::new(0, 0, W, H);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

/// The usual destination, whose producer stops.
const D: BufferId = BufferId(1);
/// The overlay's buffer.
const U: BufferId = BufferId(2);
/// Two spares, engine-writable, full output.
const SA: BufferId = BufferId(3);
const SB: BufferId = BufferId(4);
/// The background the spares are filled from (no flags, full output).
const G: BufferId = BufferId(5);
/// A second overlay, engine-writable, and its background, overlay-sized.
const U2: BufferId = BufferId(6);
const G2: BufferId = BufferId(7);
const UW: u32 = 16;
const UH: u32 = 8;

// ------------------------------------------------------------------ setup

/// One plane: a visible overlay never fits without a composition.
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

/// What the tests read back from the trace, owned.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Fill {
        spare: BufferId,
        background: BufferId,
        result: Result<u32, Error>,
    },
    Compose {
        submission: SubmissionId,
        pixels: u64,
    },
    Released(BufferId, Option<SubmissionId>),
    Commit(Result<SubmissionId, Error>),
    Latched(SubmissionId),
    Other,
}

#[derive(Default)]
struct Rec(Vec<Ev>);

impl Trace for Rec {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        self.0.push(match event {
            TraceEvent::Fill {
                spare,
                background,
                result,
                ..
            } => Ev::Fill {
                spare,
                background,
                result,
            },
            TraceEvent::Compose {
                submission, pixels, ..
            } => Ev::Compose { submission, pixels },
            TraceEvent::Released { buffer, submission } => Ev::Released(buffer, submission),
            TraceEvent::Commit { result, .. } => Ev::Commit(result),
            TraceEvent::Latched { submission, .. } => Ev::Latched(submission),
            _ => Ev::Other,
        });
    }
}

struct Rig<T: Trace = Rec> {
    engine: Engine<FakeBackend, T>,
    blender: HostBlender,
}

fn base() -> HostImage {
    HostImage::from_fn(W, H, |x, y| {
        0xFF00_0000 | ((x * 4 + 1) % 256) | ((y * 5 + 1) % 256) << 8 | 37 << 16
    })
}

/// The background: opaque, distinct from `base` and from the spares'
/// initial junk.
fn background() -> HostImage {
    HostImage::from_fn(W, H, |x, y| {
        0xFF00_0000 | ((x * 3) % 256) << 16 | ((x + y) % 256) << 8 | 0x40
    })
}

/// What a spare holds before any fill: neither the background nor `base`.
fn junk() -> HostImage {
    HostImage::filled(W, H, 0xFF12_3456)
}

/// A premultiplied overlay whose alpha varies from transparent to opaque.
fn overlay_image(seed: u32) -> HostImage {
    HostImage::from_fn(UW, UH, |x, y| {
        let a = (x * 17 + y * 3 + seed) % 256;
        let c = |k: u32| (k * a) / 255;
        a << 24 | c((x * 9 + seed) % 256) << 16 | c((y * 31) % 256) << 8 | c(seed % 256)
    })
}

fn info(w: u32, h: u32, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(w, h),
        format,
        modifier: Modifier::LINEAR,
    }
}

fn setup<T: Trace>(mut engine: Engine<FakeBackend, T>) -> Rig<T> {
    let mut blender = HostBlender::new();
    let full = info(W, H, XRGB);
    let small = info(UW, UH, ARGB);
    let writable = BufferFlags::ENGINE_WRITABLE;
    for (id, info, flags, image) in [
        (D, full, writable, base()),
        (U, small, BufferFlags::NONE, overlay_image(0)),
        (SA, full, writable, junk()),
        (SB, full, writable, junk()),
        (G, full, BufferFlags::NONE, background()),
        (U2, small, writable, overlay_image(50)),
        (G2, small, BufferFlags::NONE, overlay_image(60)),
    ] {
        engine.register_buffer_with_flags(id, info, flags).unwrap();
        engine.finish_write(id).unwrap();
        blender.set_image(id, image);
    }
    Rig { engine, blender }
}

fn rig() -> Rig {
    setup(Engine::new(FakeBackend::new(caps())).with_trace(Rec::default()))
}

fn untraced_rig() -> Rig<NoTrace> {
    setup(Engine::new(FakeBackend::new(caps())))
}

fn overlay_of(buffer: BufferId, x: i32, y: i32) -> Layer {
    let mut layer = Layer::new(buffer, Rect::new(0, 0, UW, UH), Rect::new(x, y, UW, UH), 1);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn layers(d: BufferId, x: i32, y: i32) -> [Layer; 2] {
    [Layer::new(d, FULL, FULL, 0), overlay_of(U, x, y)]
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn mask() -> LayerMask {
    LayerMask::EMPTY.with(1)
}

/// The fill the engine asks of the blender: an opaque copy of `G` over the
/// whole spare.
fn fill_op(background: BufferId, w: u32, h: u32) -> BlendOp {
    BlendOp {
        src: background,
        src_rect: Rect::new(0, 0, w, h),
        dst_rect: Rect::new(0, 0, w, h),
        alpha: ALPHA_OPAQUE,
        mode: BlendMode::Opaque,
    }
}

impl<T: Trace> Rig<T> {
    fn plan(&mut self, layers: &[Layer]) -> Plan {
        let plan = self.engine.validate_with(&frame(layers), mask()).unwrap();
        let composition = plan.composition().expect("a composition");
        assert_eq!(composition.destination_layer(), 0);
        plan
    }

    fn commit(&mut self, layers: &[Layer], plan: &Plan) -> Result<SubmissionId, Error> {
        self.engine
            .commit_with_blender(&frame(layers), plan, Some(&mut self.blender))
    }

    fn present(&mut self, layers: &[Layer]) -> Result<SubmissionId, Error> {
        let plan = self.plan(layers);
        self.commit(layers, &plan)
    }

    fn fill(&mut self, spare: BufferId, background: BufferId) -> Result<u32, Error> {
        self.engine
            .fill_buffer(spare, background, Some(&mut self.blender))
    }

    fn image(&self, buffer: BufferId) -> HostImage {
        self.blender.image(buffer).unwrap().clone()
    }

    fn calls(&self) -> usize {
        self.blender.calls().len()
    }

    fn events(&mut self) -> Vec<DisplayEvent> {
        std::iter::from_fn(|| self.engine.poll_event().unwrap()).collect()
    }

    fn vsync(&mut self) -> Vec<DisplayEvent> {
        self.engine.backend_mut().vsync();
        self.events()
    }

    /// The producer redraws `buffer` with `image`.
    fn redraw(&mut self, buffer: BufferId, image: HostImage) {
        self.engine.begin_write(buffer).unwrap();
        self.blender.set_image(buffer, image);
        self.engine.finish_write(buffer).unwrap();
    }

    /// Frame 0: the overlay composed into `D`, latched. Then the producer of
    /// `D` stops.
    fn first_frame(&mut self) -> SubmissionId {
        let l = layers(D, 10, 12);
        let sub = self.present(&l).unwrap();
        assert_eq!(self.events(), [released(U)]);
        assert_eq!(self.vsync(), [presented(sub)]);
        assert_eq!(self.engine.buffer_blended(D), Some(true));
        sub
    }
}

impl Rig<Rec> {
    fn trace(&mut self) -> Vec<Ev> {
        std::mem::take(&mut self.engine.trace_mut().0)
    }
}

/// The picture rendered flat: `base` with the overlay `top` blended over
/// `layer`'s destination, independently of the engine.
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

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn already_blended(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::AlreadyBlended(buffer)))
}

fn present_err<V>(error: PresentError) -> Result<V, Error> {
    Err(Error::Present(error))
}

// ------------------------------------------------ the refusal that stays

/// 1. Baseline: the producer of `D` stopped and the overlay is redrawn. The
///    same frame description into `D` is refused, as is a moved overlay;
///    nothing is written and nothing is reported.
#[test]
fn stopped_producer_changed_overlay_is_refused_without_fill() {
    let mut r = rig();
    r.first_frame();
    let composed = r.image(D);

    r.redraw(U, overlay_image(1));
    let l = layers(D, 10, 12);
    let plan = r.plan(&l);
    assert_eq!(r.commit(&l, &plan), already_blended(D));
    let moved = layers(D, 20, 30);
    assert_eq!(r.present(&moved), already_blended(D));

    assert_eq!(r.calls(), 1);
    assert_eq!(r.image(D), composed);
    assert!(r.events().is_empty());
    assert_eq!(r.engine.backend().commit_count(), 1);
    assert_eq!(r.engine.buffer_state(D), Some(BufferState::Scanning));
    // D stays refused while its producer stays stopped: the fill does not
    // touch it, and filling D itself is refused while it is on screen.
    assert_eq!(r.fill(D, G), present_err(PresentError::BufferInUse(D)));
    assert_eq!(r.calls(), 1);
}

// ----------------------------------------------------- the client pattern

/// 2. The producer of `D` stops while the overlay keeps changing: every
///    frame, the spare not on screen is filled from `G` and the overlay
///    blended into it. 50 frames, all committed, each spare holding `G`
///    with that frame's overlay, one fill and one blend per frame.
#[test]
fn fill_then_blend_into_spare_keeps_overlay_live() {
    let mut r = rig();
    let first = r.first_frame();
    let mut previous = (D, first);
    for i in 0..50u32 {
        let spare = if i % 2 == 0 { SA } else { SB };
        r.redraw(U, overlay_image(i + 1));
        let before = r.calls();
        assert_eq!(r.fill(spare, G), Ok(W * H));
        assert_eq!(r.image(spare), background());
        assert_eq!(r.engine.buffer_blended(spare), Some(false));
        assert_eq!(r.engine.buffer_state(spare), Some(BufferState::Ready));

        let (x, y) = ((i * 7 % (W - UW)) as i32, (i * 5 % (H - UH)) as i32);
        let l = layers(spare, x, y);
        let sub = r.present(&l).unwrap();
        assert_eq!(r.events(), [released(U)]);
        assert_eq!(r.vsync(), [presented(sub), released(previous.0)]);
        assert_eq!(
            r.image(spare),
            flat(&background(), &overlay_image(i + 1), &l[1])
        );
        assert_eq!(r.engine.backend().scanout(OUT).unwrap()[0].buffer, spare);

        let calls = &r.blender.calls()[before..];
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].dst, spare);
        assert_eq!(calls[0].ops, [fill_op(G, W, H)]);
        assert_eq!(calls[1].dst, spare);
        assert_eq!(calls[1].ops[0].src, U);
        previous = (spare, sub);
    }
    assert_eq!(r.calls(), 1 + 2 * 50);
    assert_eq!(r.engine.backend().commit_count(), 51);
    // D was never written again after frame 0.
    assert_eq!(r.engine.buffer_blended(D), Some(true));
    assert_eq!(r.engine.buffer_state(D), Some(BufferState::Ready));
}

// ------------------------------------------------------------- refusals

/// 3. A spare that is submitted or on screen cannot be filled: writing it
///    would tear.
#[test]
fn fill_into_buffer_on_screen_is_refused() {
    let mut r = rig();
    r.first_frame();
    r.fill(SA, G).unwrap();
    let l = layers(SA, 0, 0);
    let sub = r.present(&l).unwrap();
    let shown = r.image(SA);
    let calls = r.calls();

    assert_eq!(r.engine.buffer_state(SA), Some(BufferState::Submitted));
    assert_eq!(r.fill(SA, G), present_err(PresentError::BufferInUse(SA)));
    r.events();
    assert_eq!(r.vsync(), [presented(sub), released(D)]);
    assert_eq!(r.engine.buffer_state(SA), Some(BufferState::Scanning));
    assert_eq!(r.fill(SA, G), present_err(PresentError::BufferInUse(SA)));

    assert_eq!(r.calls(), calls);
    assert_eq!(r.image(SA), shown);
    assert_eq!(r.engine.buffer_blended(SA), Some(true));
}

/// 4. A spare its producer is writing, one finished with a readiness token,
///    one without `ENGINE_WRITABLE`, a background still being written, an
///    unknown buffer and buffers of different sizes: all refused, nothing
///    written. A background on screen is fine: the fill only reads it.
#[test]
fn fill_into_writable_or_unflagged_buffer_is_refused() {
    let mut r = rig();

    r.engine.begin_write(SA).unwrap();
    assert_eq!(r.fill(SA, G), present_err(PresentError::BufferNotReady(SA)));
    r.engine.finish_write_pending(SA, ReadyToken(9)).unwrap();
    assert_eq!(r.fill(SA, G), present_err(PresentError::BufferNotReady(SA)));

    // G has no flag: the engine may not write it.
    assert_eq!(
        r.fill(G, D),
        present_err(PresentError::BufferNotWritable(G))
    );

    r.engine.begin_write(G).unwrap();
    assert_eq!(r.fill(SB, G), present_err(PresentError::BufferNotReady(G)));
    r.engine.finish_write(G).unwrap();

    assert_eq!(
        r.fill(BufferId(99), G),
        present_err(PresentError::UnknownBuffer(BufferId(99)))
    );
    assert_eq!(
        r.fill(SB, BufferId(98)),
        present_err(PresentError::UnknownBuffer(BufferId(98)))
    );
    // The overlay is smaller than the spare: a copy would leave the rest of
    // the spare as it was.
    assert_eq!(r.fill(SB, U), Err(Error::Blend(BlendError::Unsupported)));
    assert_eq!(r.calls(), 0);
    assert_eq!(r.image(SB), junk());

    // Once the token signals, the spare is fillable.
    r.engine.readiness_signalled(ReadyToken(9));
    assert_eq!(r.fill(SA, G), Ok(W * H));
    assert_eq!(r.image(SA), background());

    // A background on screen: D, scanned out after frame 0.
    r.first_frame();
    assert_eq!(r.fill(SB, D), Ok(W * H));
    assert_eq!(r.image(SB), r.image(D));
    assert_eq!(r.engine.buffer_state(D), Some(BufferState::Scanning));
}

/// 5. No blender: refused before anything changes. The spare keeps its
///    state, its mark and its write stamp: a commit that failed after its
///    blend into it is still retried without a second blend.
#[test]
fn fill_without_blender_is_refused_before_anything_changes() {
    let mut r = rig();
    r.fill(SA, G).unwrap();
    let l = layers(SA, 10, 12);
    let plan = r.plan(&l);
    r.engine.backend_mut().fail_next_commits(1);
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    assert_eq!(r.events(), [released(U)]);
    let composed = r.image(SA);
    let calls = r.calls();

    assert_eq!(
        r.engine.fill_buffer(SA, G, None),
        Err(Error::Blend(BlendError::NoBlender))
    );
    assert_eq!(r.calls(), calls);
    assert_eq!(r.engine.buffer_blended(SA), Some(true));
    assert_eq!(r.engine.buffer_state(SA), Some(BufferState::Ready));
    assert!(r.events().is_empty());

    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.calls(), calls);
    assert_eq!(r.image(SA), composed);
    assert_eq!(r.vsync(), [presented(sub)]);
}

/// 6. The blender fails the fill half-way: the spare is spoiled, refused as
///    a destination even for a plan it was never blended for, until it is
///    filled again; a redraw by its producer recovers it as well.
#[test]
fn failed_fill_spoils_the_spare() {
    let mut r = rig();
    r.blender.fail_next(BlendError::Platform(-12));
    assert_eq!(r.fill(SA, G), Err(Error::Blend(BlendError::Platform(-12))));
    assert_eq!(r.engine.buffer_blended(SA), Some(true));
    assert_eq!(r.engine.buffer_state(SA), Some(BufferState::Ready));
    // A failed fill releases nothing.
    assert!(r.events().is_empty());

    let l = layers(SA, 10, 12);
    assert_eq!(r.present(&l), already_blended(SA));
    assert_eq!(r.calls(), 1);
    assert_eq!(r.engine.backend().commit_count(), 0);

    // Filled again: usable.
    assert_eq!(r.fill(SA, G), Ok(W * H));
    assert_eq!(r.engine.buffer_blended(SA), Some(false));
    r.present(&l).unwrap();
    assert_eq!(r.image(SA), flat(&background(), &overlay_image(0), &l[1]));
    r.vsync();

    // Same with a redraw by its producer instead of a second fill.
    r.blender.fail_next(BlendError::Platform(-12));
    assert_eq!(r.fill(SB, G), Err(Error::Blend(BlendError::Platform(-12))));
    let l = layers(SB, 0, 0);
    assert_eq!(r.present(&l), already_blended(SB));
    r.redraw(SB, base());
    assert_eq!(r.engine.buffer_blended(SB), Some(false));
    r.present(&l).unwrap();
    assert_eq!(r.image(SB), flat(&base(), &overlay_image(0), &l[1]));
}

/// 10. A spare cannot be its own background.
#[test]
fn fill_does_not_accept_the_spare_as_its_own_background() {
    let mut r = rig();
    assert_eq!(
        r.fill(SA, SA),
        present_err(PresentError::DuplicateBuffer(SA))
    );
    assert_eq!(r.calls(), 0);
    assert_eq!(r.image(SA), junk());
    assert_eq!(r.engine.buffer_state(SA), Some(BufferState::Ready));
    assert_eq!(r.engine.buffer_blended(SA), Some(false));
}

// ------------------------------------------------- adversarial orders

/// 7. A commit failure after the blend into a filled spare. The retry of
///    the same plan commits without blending again; later, with the overlay
///    changed, the same spare is refused `AlreadyBlended` until a new fill.
#[test]
fn commit_failure_after_blend_into_the_spare() {
    let mut r = rig();
    r.first_frame();
    r.redraw(U, overlay_image(1));
    r.fill(SA, G).unwrap();
    let l = layers(SA, 10, 12);
    let plan = r.plan(&l);
    let expected = flat(&background(), &overlay_image(1), &l[1]);

    r.engine.backend_mut().fail_next_commits(1);
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    assert_eq!(r.calls(), 3);
    assert_eq!(r.image(SA), expected);
    assert_eq!(r.engine.buffer_blended(SA), Some(true));
    assert_eq!(r.engine.buffer_state(SA), Some(BufferState::Ready));
    assert_eq!(r.events(), [released(U)]);

    // The retry: committed, not blended a second time.
    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.calls(), 3);
    assert_eq!(r.image(SA), expected);
    assert!(r.events().is_empty());
    assert_eq!(r.vsync(), [presented(sub), released(D)]);

    // SB takes the screen so that SA is free again.
    r.redraw(U, overlay_image(2));
    r.fill(SB, G).unwrap();
    let sub2 = r.present(&layers(SB, 0, 0)).unwrap();
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub2), released(SA)]);

    // The overlay changed: SA, still holding frame 1, is refused for the
    // new overlay at the same place, and for the old plan too.
    r.redraw(U, overlay_image(3));
    assert_eq!(r.commit(&l, &plan), already_blended(SA));
    assert_eq!(r.calls(), 5);
    assert_eq!(r.image(SA), expected);

    // A new fill makes it a destination again.
    r.fill(SA, G).unwrap();
    let sub3 = r.commit(&l, &plan).unwrap();
    assert_eq!(r.image(SA), flat(&background(), &overlay_image(3), &l[1]));
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub3), released(SB)]);
}

/// 7b. The same failure, but the overlay changes before the retry: the
///     retry is refused (the spare holds the old overlay), and since the
///     failed commit left the spare off screen it can be filled at once.
#[test]
fn commit_failure_after_blend_then_overlay_changes_before_the_retry() {
    let mut r = rig();
    r.first_frame();
    r.fill(SA, G).unwrap();
    let l = layers(SA, 10, 12);
    let plan = r.plan(&l);
    r.engine.backend_mut().fail_next_commits(1);
    assert!(r.commit(&l, &plan).is_err());
    r.events();

    r.redraw(U, overlay_image(4));
    assert_eq!(r.commit(&l, &plan), already_blended(SA));
    assert_eq!(r.fill(SA, G), Ok(W * H));
    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.image(SA), flat(&background(), &overlay_image(4), &l[1]));
    assert_eq!(r.calls(), 1 + 2 + 2);
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub), released(D)]);
}

/// 8. A commit failure after the blend into the spare, then the producer of
///    `D` comes back. It cannot redraw `D` while `D` is on screen; once the
///    retried spare frame took the screen it does, `D` is composed with the
///    new overlay once, and the spare is released at that latch and can be
///    filled again.
#[test]
fn commit_failure_then_producer_comes_back() {
    let mut r = rig();
    r.first_frame();
    r.redraw(U, overlay_image(1));
    r.fill(SA, G).unwrap();
    let l = layers(SA, 10, 12);
    let plan = r.plan(&l);
    r.engine.backend_mut().fail_next_commits(1);
    assert!(r.commit(&l, &plan).is_err());
    assert_eq!(r.events(), [released(U)]);

    // D is still on screen: its producer must wait.
    assert_eq!(
        r.engine.begin_write(D),
        Err(Error::Present(PresentError::BufferInUse(D)))
    );
    assert_eq!(r.engine.buffer_blended(D), Some(true));

    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.vsync(), [presented(sub), released(D)]);

    // The producer is back: a fresh D, the overlay redrawn.
    r.redraw(D, base());
    assert_eq!(r.engine.buffer_blended(D), Some(false));
    r.redraw(U, overlay_image(2));
    let calls = r.calls();
    let back = layers(D, 30, 20);
    let sub2 = r.present(&back).unwrap();
    assert_eq!(r.calls(), calls + 1);
    assert_eq!(r.blender.calls()[calls].dst, D);
    assert_eq!(r.image(D), flat(&base(), &overlay_image(2), &back[1]));
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub2), released(SA)]);

    // The spare is free and still blended from frame 1; a fill clears it.
    assert_eq!(r.engine.buffer_state(SA), Some(BufferState::Ready));
    assert_eq!(r.engine.buffer_blended(SA), Some(true));
    assert_eq!(r.fill(SA, G), Ok(W * H));
    assert_eq!(r.engine.buffer_blended(SA), Some(false));
    assert_eq!(r.image(SA), background());
}

/// 9. The producer comes back between a fill and the commit: the client
///    presents the original `D` instead. The filled spare stays ready and
///    not blended, nothing is reported for it, and it serves a later frame
///    without another fill.
#[test]
fn producer_comes_back_between_fill_and_commit() {
    let mut r = rig();
    r.first_frame();
    r.redraw(U, overlay_image(1));
    r.fill(SA, G).unwrap();
    let sub = r.present(&layers(SA, 0, 0)).unwrap();
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub), released(D)]);

    // The overlay changes; SB is filled for the next frame.
    r.redraw(U, overlay_image(2));
    assert_eq!(r.fill(SB, G), Ok(W * H));
    // The producer of D is back before that frame is committed.
    r.redraw(D, base());
    let back = layers(D, 5, 6);
    let sub2 = r.present(&back).unwrap();
    assert_eq!(r.image(D), flat(&base(), &overlay_image(2), &back[1]));
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub2), released(SA)]);

    assert_eq!(r.engine.buffer_state(SB), Some(BufferState::Ready));
    assert_eq!(r.engine.buffer_blended(SB), Some(false));
    assert_eq!(r.image(SB), background());

    // SB, filled two frames ago, still serves without a second fill.
    let calls = r.calls();
    let later = layers(SB, 40, 30);
    let sub3 = r.present(&later).unwrap();
    assert_eq!(r.calls(), calls + 1);
    assert_eq!(
        r.image(SB),
        flat(&background(), &overlay_image(2), &later[1])
    );
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub3), released(D)]);
}

/// A fill is a fresh frame of its buffer: it gets a new write stamp, so a
/// blend that read it as a source no longer matches. A commit that failed
/// after blending `U2` into `D` is refused on retry once `U2` was filled.
#[test]
fn fill_of_a_source_invalidates_a_blend_from_it() {
    let mut r = rig();
    let l = [Layer::new(D, FULL, FULL, 0), overlay_of(U2, 8, 8)];
    let plan = r.plan(&l);
    r.engine.backend_mut().fail_next_commits(1);
    assert!(r.commit(&l, &plan).is_err());
    assert_eq!(r.events(), [released(U2)]);
    let composed = r.image(D);

    assert_eq!(r.fill(U2, G2), Ok(UW * UH));
    assert_eq!(r.blender.calls()[1].ops, [fill_op(G2, UW, UH)]);
    assert_eq!(r.commit(&l, &plan), already_blended(D));
    assert_eq!(r.image(D), composed);
    assert_eq!(r.calls(), 2);
}

// ---------------------------------------------------------------- traces

/// 11. With tracing on, a fill is traced as one `Fill` entry when it
///     returns, and the commit after it traces as before: the overlay's
///     release, `Compose`, `Commit`. With tracing off the results and the
///     pixels are the same. (The full order and the refusals are in
///     `precompose_fill_trace.rs`.)
#[test]
fn trace_has_fill_entry_and_compose_then_commit_follow() {
    let mut r = rig();
    r.first_frame();
    r.redraw(U, overlay_image(1));
    r.trace();

    assert_eq!(r.fill(SA, G), Ok(W * H));
    assert_eq!(
        r.trace(),
        [Ev::Fill {
            spare: SA,
            background: G,
            result: Ok(W * H),
        }]
    );

    let l = layers(SA, 10, 12);
    let plan = r.plan(&l);
    r.trace();
    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(
        r.trace(),
        [
            Ev::Released(U, None),
            Ev::Compose {
                submission: sub,
                pixels: u64::from(UW * UH),
            },
            Ev::Commit(Ok(sub)),
        ]
    );
    r.events();
    r.vsync();
    assert!(r.trace().contains(&Ev::Latched(sub)));

    // The same order without a trace.
    let mut q = untraced_rig();
    q.first_frame();
    q.redraw(U, overlay_image(1));
    assert_eq!(q.fill(SA, G), Ok(W * H));
    let plan_q = q.plan(&l);
    assert_eq!(q.commit(&l, &plan_q), Ok(sub));
    assert_eq!(q.image(SA), r.image(SA));
    assert_eq!(q.blender.calls(), r.blender.calls());
}
