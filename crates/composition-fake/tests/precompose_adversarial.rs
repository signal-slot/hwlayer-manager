//! Commit side of pre-composition (`docs/precomposition-design.md`, §5,
//! §6.1, §7 and the adversarial orders of §8 step 1): the *blended* buffer
//! rule, the order check / blend / record / backend commit / record
//! submission, the release of the blended layers when the blend returns,
//! readiness before the blend and the `compose` trace entry.
//!
//! Host tests over `FakeBackend` and the host-memory `HostBlender`. The
//! flat reference uses the same pixel function as the blender
//! (`blend_pixel`), so these tests check what the engine asks the blender
//! to do (rectangles, order, alpha, mode, how often), not the blend's
//! arithmetic; that is `composition-blend`'s. Nothing here is a hardware
//! result.

use composition_core::{
    BackendError, BlendError, BlendMode, BlendOp, BufferFlags, BufferId, BufferInfo, BufferState,
    Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadyToken, Rect, Size, SubmissionId, Trace, TraceEvent, Transform, Zpos,
};
use composition_fake::{blend_pixel, FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const FULL: Rect = Rect::new(0, 0, W, H);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

/// Destination buffers (full output, engine-writable).
const D1: BufferId = BufferId(1);
const D2: BufferId = BufferId(3);
/// The overlay's buffer.
const U: BufferId = BufferId(2);
const UW: u32 = 16;
const UH: u32 = 8;

// ------------------------------------------------------------------ setup

/// One plane per output, as on the Armadillo-X2: two visible layers never
/// fit without a composition.
fn caps(replace_pending: bool) -> Capabilities {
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
    caps.replace_pending = replace_pending;
    caps
}

/// What the tests read back from the trace, owned.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Compose {
        submission: SubmissionId,
        destination: usize,
        blended: u32,
        pixels: u64,
        blend_time: Option<u64>,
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
            TraceEvent::Compose {
                output,
                submission,
                destination,
                blended,
                pixels,
                blend_time,
            } => {
                assert_eq!(output, OUT);
                Ev::Compose {
                    submission,
                    destination,
                    blended,
                    pixels,
                    blend_time,
                }
            }
            TraceEvent::Released { buffer, submission } => Ev::Released(buffer, submission),
            TraceEvent::Commit { result, .. } => Ev::Commit(result),
            TraceEvent::Latched { submission, .. } => Ev::Latched(submission),
            _ => Ev::Other,
        });
    }
}

struct Rig {
    engine: Engine<FakeBackend, Rec>,
    blender: HostBlender,
}

fn base(seed: u32) -> HostImage {
    HostImage::from_fn(W, H, |x, y| {
        0xFF00_0000 | ((x * 4 + seed) % 256) | ((y * 5 + seed) % 256) << 8 | (seed * 37 % 256) << 16
    })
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

fn rig(replace_pending: bool) -> Rig {
    let mut engine =
        Engine::new(FakeBackend::new(caps(replace_pending))).with_trace(Rec::default());
    let mut blender = HostBlender::new();
    for (id, seed) in [(D1, 1), (D2, 2)] {
        engine
            .register_buffer_with_flags(id, info(W, H, XRGB), BufferFlags::ENGINE_WRITABLE)
            .unwrap();
        engine.finish_write(id).unwrap();
        blender.set_image(id, base(seed));
    }
    engine.register_buffer(U, info(UW, UH, ARGB)).unwrap();
    engine.finish_write(U).unwrap();
    blender.set_image(U, overlay_image(0));
    Rig { engine, blender }
}

fn overlay(x: i32, y: i32, alpha: u16) -> Layer {
    let mut layer = Layer::new(U, Rect::new(0, 0, UW, UH), Rect::new(x, y, UW, UH), 1);
    layer.blend = BlendMode::Premultiplied;
    layer.alpha = alpha;
    layer
}

fn layers(d: BufferId, x: i32, y: i32, alpha: u16) -> [Layer; 2] {
    [Layer::new(d, FULL, FULL, 0), overlay(x, y, alpha)]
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

impl Rig {
    fn plan(&mut self, layers: &[Layer]) -> Plan {
        let plan = self.engine.validate_with(&frame(layers), mask()).unwrap();
        let composition = plan.composition().expect("a composition");
        assert_eq!(composition.destination_layer(), 0);
        assert_eq!(plan.assignments().len(), 1);
        plan
    }

    fn commit(&mut self, layers: &[Layer], plan: &Plan) -> Result<SubmissionId, Error> {
        self.engine
            .commit_with_blender(&frame(layers), plan, Some(&mut self.blender))
    }

    fn image(&self, buffer: BufferId) -> HostImage {
        self.blender.image(buffer).unwrap().clone()
    }

    fn events(&mut self) -> Vec<DisplayEvent> {
        std::iter::from_fn(|| self.engine.poll_event().unwrap()).collect()
    }

    fn vsync(&mut self) -> Vec<DisplayEvent> {
        self.engine.backend_mut().vsync();
        self.events()
    }

    fn trace(&mut self) -> Vec<Ev> {
        std::mem::take(&mut self.engine.trace_mut().0)
            .into_iter()
            .filter(|e| *e != Ev::Other)
            .collect()
    }

    /// The producer redraws `buffer` with `image`.
    fn redraw(&mut self, buffer: BufferId, image: HostImage) {
        self.engine.begin_write(buffer).unwrap();
        self.blender.set_image(buffer, image);
        self.engine.finish_write(buffer).unwrap();
    }
}

/// The picture rendered flat: `base` with `top` blended over the overlay's
/// destination, independently of the engine.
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

// --------------------------------------------------------------- happy path

#[test]
fn composed_frame_equals_the_flat_render_and_releases_the_overlay_at_blend_return() {
    let mut r = rig(false);
    r.engine.advance_time(1000);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    let expected = flat(&base(1), &overlay_image(0), &l[1]);
    r.trace();

    let sub = r.commit(&l, &plan).unwrap();

    // The blend: one call into D1, one op with the plan's rectangles and
    // the layer's alpha and mode.
    assert_eq!(r.blender.calls().len(), 1);
    let call = &r.blender.calls()[0];
    assert_eq!(call.dst, D1);
    assert_eq!(
        call.ops,
        [BlendOp {
            src: U,
            src_rect: Rect::new(0, 0, UW, UH),
            dst_rect: Rect::new(10, 12, UW, UH),
            alpha: 0xFFFF,
            mode: BlendMode::Premultiplied,
        }]
    );
    assert_eq!(call.result, Ok(UW * UH));
    assert_eq!(r.image(D1), expected);
    // A fully transparent overlay pixel leaves the base, an opaque one
    // replaces it (overlay (0, 0) has alpha 0).
    assert_eq!(r.image(D1).get(10, 12), base(1).get(10, 12));
    assert_eq!(r.image(D1).get(10 + 15, 12), overlay_image(0).get(15, 0));
    assert_eq!(overlay_image(0).get(15, 0) >> 24, 0xFF);
    assert_eq!(r.image(D1).get(0, 0), base(1).get(0, 0));
    assert_ne!(r.image(D1), base(1));

    // U is free as soon as the blend returned, before any latch; D1 waits
    // for its latch as any shown buffer does.
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.engine.buffer_state(U), Some(BufferState::Ready));
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Submitted));
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    assert_eq!(r.engine.buffer_blended(U), Some(false));
    assert_eq!(
        r.trace(),
        [
            Ev::Released(U, None),
            Ev::Compose {
                submission: sub,
                destination: 0,
                blended: 1 << 1,
                pixels: u64::from(UW * UH),
                // The engine's clock does not move during a commit.
                blend_time: Some(0),
            },
            Ev::Commit(Ok(sub)),
        ]
    );

    // Only D1 is on a plane.
    assert_eq!(r.vsync(), [presented(sub)]);
    let scanout = r.engine.backend().scanout(OUT).unwrap();
    assert_eq!(scanout.len(), 1);
    assert_eq!(scanout[0].buffer, D1);
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Scanning));
}

#[test]
fn compose_trace_has_no_blend_time_without_a_clock() {
    let mut r = rig(false);
    let l = layers(D1, 0, 0, 0x8000);
    let plan = r.plan(&l);
    let sub = r.commit(&l, &plan).unwrap();
    assert!(r.trace().contains(&Ev::Compose {
        submission: sub,
        destination: 0,
        blended: 1 << 1,
        pixels: u64::from(UW * UH),
        blend_time: None,
    }));
    // Plane alpha is passed through.
    assert_eq!(r.blender.calls()[0].ops[0].alpha, 0x8000);
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &l[1]));
}

#[test]
fn composition_without_a_blender_is_refused_before_anything_changes() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    assert_eq!(
        r.engine.commit(&frame(&l), &plan),
        Err(Error::Blend(BlendError::NoBlender))
    );
    assert_eq!(
        r.engine.commit_with_blender(&frame(&l), &plan, None),
        Err(Error::Blend(BlendError::NoBlender))
    );
    assert_eq!(r.engine.backend().commit_count(), 0);
    assert_eq!(r.engine.buffer_blended(D1), Some(false));
    assert!(r.events().is_empty());
    // The blender given afterwards still blends: nothing was spoiled.
    r.commit(&l, &plan).unwrap();
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &l[1]));
}

#[test]
fn plan_without_composition_ignores_the_blender() {
    let mut r = rig(false);
    let l = [Layer::new(D1, FULL, FULL, 0)];
    let plan = r.engine.validate_with(&frame(&l), mask()).unwrap();
    assert!(plan.composition().is_none());
    r.commit(&l, &plan).unwrap();
    assert!(r.blender.calls().is_empty());
    assert_eq!(r.engine.buffer_blended(D1), Some(false));
}

#[test]
fn blend_waits_for_the_readiness_of_the_destination_and_every_source() {
    // Even a backend that waits for readiness itself cannot let the engine
    // blend into or from a buffer whose content is not complete.
    let mut r = rig(false);
    r.engine.backend_mut().set_waits_for_readiness(true);
    let l = layers(D1, 10, 12, 0xFFFF);

    r.engine.begin_write(D1).unwrap();
    r.engine.finish_write_pending(D1, ReadyToken(7)).unwrap();
    r.engine.begin_write(U).unwrap();
    r.engine.finish_write_pending(U, ReadyToken(8)).unwrap();
    let plan = r.plan(&l);
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Present(PresentError::BufferNotReady(D1)))
    );
    r.engine.readiness_signalled(ReadyToken(7));
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Present(PresentError::BufferNotReady(U)))
    );
    assert!(r.blender.calls().is_empty());
    assert_eq!(r.engine.backend().commit_count(), 0);
    assert_eq!(r.engine.buffer_blended(D1), Some(false));

    r.engine.readiness_signalled(ReadyToken(8));
    r.commit(&l, &plan).unwrap();
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &l[1]));
}

#[test]
fn blend_into_a_buffer_on_screen_is_refused() {
    // D1 shown flat, then composed into while it is scanned out: writing
    // it would tear.
    let mut r = rig(false);
    let flat_layers = [Layer::new(D1, FULL, FULL, 0)];
    let plan = r.engine.validate(&frame(&flat_layers)).unwrap();
    let shown = r.engine.commit(&frame(&flat_layers), &plan).unwrap();
    assert_eq!(r.vsync(), [presented(shown)]);

    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Present(PresentError::BufferInUse(D1)))
    );
    assert!(r.blender.calls().is_empty());
    assert_eq!(r.image(D1), base(1));
}

// ---------------------------------------------- §8 adversarial orders

/// §8: a commit failure after the blend. The buffer stays blended: a retry
/// of the same plan commits without blending again, and a different plan
/// into it is refused until the producer redraws it.
#[test]
fn adversarial_commit_failure_after_the_blend() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    let expected = flat(&base(1), &overlay_image(0), &l[1]);

    r.engine.backend_mut().fail_next_commits(1);
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), expected);
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Ready));
    // The blend returned: U was released, whatever the backend did.
    assert_eq!(r.events(), [released(U)]);
    r.trace();

    // A different plan (the overlay moved) is refused, nothing written.
    let moved = layers(D1, 30, 20, 0xFFFF);
    let other = r.plan(&moved);
    assert_eq!(r.commit(&moved, &other), already_blended(D1));
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), expected);
    assert_eq!(r.engine.backend().commit_count(), 0);

    // The same plan again: committed, not blended a second time.
    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), expected);
    assert!(r.events().is_empty());
    assert_eq!(
        r.trace()
            .into_iter()
            .filter(|e| matches!(e, Ev::Compose { .. } | Ev::Released(..)))
            .collect::<Vec<_>>(),
        [Ev::Compose {
            submission: sub,
            destination: 0,
            blended: 1 << 1,
            pixels: 0,
            blend_time: None,
        }]
    );
    assert_eq!(r.vsync(), [presented(sub)]);
    assert_eq!(r.engine.backend().scanout(OUT).unwrap()[0].buffer, D1);
}

/// A blend that fails leaves the destination as the blender left it and
/// marks it blended anyway: no plan may blend into it until it is redrawn.
#[test]
fn failed_blend_marks_the_destination_blended() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    r.blender.fail_next(BlendError::Platform(-12));
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Blend(BlendError::Platform(-12)))
    );
    assert_eq!(r.engine.backend().commit_count(), 0);
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    assert_eq!(r.events(), [released(U)]);
    // Not even the same plan: its pixels are not the plan's.
    assert_eq!(r.commit(&l, &plan), already_blended(D1));
    assert_eq!(r.blender.calls().len(), 1);

    r.redraw(D1, base(1));
    assert_eq!(r.engine.buffer_blended(D1), Some(false));
    let plan = r.plan(&l);
    r.commit(&l, &plan).unwrap();
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &l[1]));
}

/// §8: the same buffer offered for two frames. Two plans into D1 without a
/// redraw between them: the second is refused, and D1 keeps the first
/// frame's pixels.
#[test]
fn adversarial_same_buffer_offered_for_two_frames() {
    let mut r = rig(false);
    let first = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&first);
    let expected = flat(&base(1), &overlay_image(0), &first[1]);
    let shown = r.commit(&first, &plan).unwrap();
    assert_eq!(r.vsync(), [released(U), presented(shown)]);

    // Frame N+1 offers D1 again with the overlay elsewhere.
    let second = layers(D1, 40, 30, 0xFFFF);
    let plan2 = r.plan(&second);
    assert_eq!(r.commit(&second, &plan2), already_blended(D1));
    // Same position, other plane alpha: still another plan.
    let faded = layers(D1, 10, 12, 0x4000);
    let plan3 = r.plan(&faded);
    assert_eq!(r.commit(&faded, &plan3), already_blended(D1));
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), expected);
    assert_eq!(r.engine.backend().commit_count(), 1);
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Scanning));

    // The identical frame again is the picture D1 already holds: shown
    // again, not blended again.
    let again = r.commit(&first, &plan).unwrap();
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), expected);
    assert_eq!(r.vsync(), [presented(again)]);
}

/// §8: a producer that does not redraw. Finishing a write it never began
/// is refused, and so is a composition into the buffer while its content
/// is still the engine's, even with the same geometry and a redrawn
/// overlay; after a real redraw it is composed again.
#[test]
fn adversarial_producer_that_does_not_redraw() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    let n = r.commit(&l, &plan).unwrap();
    assert_eq!(r.vsync(), [released(U), presented(n)]);
    // D2 takes over the screen so that D1 is free again.
    let l2 = layers(D2, 0, 0, 0xFFFF);
    let plan2 = r.plan(&l2);
    let n2 = r.commit(&l2, &plan2).unwrap();
    assert_eq!(r.vsync(), [released(U), presented(n2), released(D1)]);
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Ready));
    let composed = r.image(D1);

    // finish_write without begin_write: refused, D1 stays blended.
    assert_eq!(
        r.engine.finish_write(D1),
        Err(Error::Present(PresentError::BufferNotWritable(D1)))
    );
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    let moved = layers(D1, 20, 20, 0xFFFF);
    let plan3 = r.plan(&moved);
    assert_eq!(r.commit(&moved, &plan3), already_blended(D1));

    // The overlay is redrawn but D1 is not: the same frame description, so
    // the same plan fingerprint, but D1 holds the old overlay blended in.
    // Re-blending would blend over those pixels; showing it as it is would
    // show the old overlay. Refused.
    r.redraw(U, overlay_image(5));
    let plan4 = r.plan(&l);
    assert_eq!(plan4, plan);
    assert_eq!(r.commit(&l, &plan4), already_blended(D1));
    assert_eq!(r.blender.calls().len(), 2);
    assert_eq!(r.image(D1), composed);

    // A real redraw makes it a destination again.
    r.redraw(D1, base(1));
    let n4 = r.commit(&l, &plan4).unwrap();
    assert_eq!(r.blender.calls().len(), 3);
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(5), &l[1]));
    assert_eq!(r.vsync(), [released(U), presented(n4), released(D2)]);
}

/// §8: a latch that arrives after the overlay changed. Frame N is composed
/// into D1; the overlay, released when the blend returned, is redrawn while
/// N is still pending; frame N+1 into D2 is validated before N's latch.
/// Each destination holds its own frame's overlay, the releases come in
/// order, and nothing is blended twice.
#[test]
fn adversarial_latch_after_the_overlay_changed() {
    let mut r = rig(false);
    let ln = layers(D1, 10, 12, 0xFFFF);
    let plan_n = r.plan(&ln);
    let n = r.commit(&ln, &plan_n).unwrap();
    assert_eq!(r.engine.backend().pending(OUT), Some(n));
    assert_eq!(r.events(), [released(U)]);

    // The producer redraws the overlay at once: U is not on any plane and
    // the blend is done with it.
    r.redraw(U, overlay_image(9));
    // N+1 is validated before N latches.
    let ln1 = layers(D2, 30, 20, 0xFFFF);
    let plan_n1 = r.plan(&ln1);
    // N's latch arrives now, after the overlay changed.
    assert_eq!(r.vsync(), [presented(n)]);
    let n1 = r.commit(&ln1, &plan_n1).unwrap();
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(n1), released(D1)]);

    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &ln[1]));
    assert_eq!(r.image(D2), flat(&base(2), &overlay_image(9), &ln1[1]));
    let calls: Vec<_> = r.blender.calls().iter().map(|c| c.dst).collect();
    assert_eq!(calls, [D1, D2]);
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    assert_eq!(r.engine.buffer_blended(D2), Some(true));
    // N's frame, offered again now that its overlay changed, is refused.
    assert_eq!(r.commit(&ln, &plan_n), already_blended(D1));
    assert_eq!(r.blender.calls().len(), 2);
}

/// The same order with a backend that replaces a pending commit: N+1 is
/// committed before N's latch, N is dropped and D1 released with it.
#[test]
fn adversarial_latch_after_the_overlay_changed_with_replacement() {
    let mut r = rig(true);
    let ln = layers(D1, 10, 12, 0xFFFF);
    let plan_n = r.plan(&ln);
    let n = r.commit(&ln, &plan_n).unwrap();
    assert_eq!(r.events(), [released(U)]);
    r.redraw(U, overlay_image(9));
    let ln1 = layers(D2, 30, 20, 0xFFFF);
    let plan_n1 = r.plan(&ln1);
    let n1 = r.commit(&ln1, &plan_n1).unwrap();
    assert_eq!(
        r.events(),
        [
            released(U),
            DisplayEvent::Dropped {
                output: OUT,
                submission: n
            },
            released(D1),
        ]
    );
    assert_eq!(r.vsync(), [presented(n1)]);
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &ln[1]));
    assert_eq!(r.image(D2), flat(&base(2), &overlay_image(9), &ln1[1]));
    assert_eq!(r.blender.calls().len(), 2);
    assert_eq!(r.engine.backend().scanout(OUT).unwrap()[0].buffer, D2);
}
