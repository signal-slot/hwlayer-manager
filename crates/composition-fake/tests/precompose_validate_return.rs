//! What a client can do with the composition `validate` returns before it
//! commits (`docs/precomposition-q10-validate.md`, §10 a of
//! `docs/precomposition-design.md`): validating changes no buffer state, a
//! client that drops the composed plan and shows another frame gets no
//! blend, and a plan that was blended or half committed stays bound to its
//! frame until the producer redraws.
//!
//! Host tests over `FakeBackend` and the host-memory `HostBlender`, set up
//! as in `precompose_adversarial.rs`. Nothing here is a hardware result.

use composition_core::{
    BackendError, BlendMode, BufferFlags, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier, OutputCaps,
    OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size,
    SubmissionId, Trace, TraceEvent, Transform, Zpos,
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

#[derive(Debug, PartialEq)]
struct Snapshot {
    states: [Option<BufferState>; 3],
    blended: [Option<bool>; 3],
    commits: u32,
    blends: usize,
    images: [HostImage; 3],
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

    /// Everything a validate must leave alone.
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            states: [D1, D2, U].map(|b| self.engine.buffer_state(b)),
            blended: [D1, D2, U].map(|b| self.engine.buffer_blended(b)),
            commits: self.engine.backend().commit_count(),
            blends: self.blender.calls().len(),
            images: [D1, D2, U].map(|b| self.image(b)),
        }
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

fn no_compose(trace: &[Ev]) -> bool {
    !trace
        .iter()
        .any(|e| matches!(e, Ev::Compose { .. } | Ev::Released(..)))
}

// ------------------------------------------------------------- tests

/// Validating, any number of times, with or without a composition, changes
/// no buffer, writes no pixel, commits nothing, queues no event and leaves
/// no `compose` or release in the trace.
#[test]
fn validate_with_a_composition_changes_nothing() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let before = r.snapshot();
    r.trace();
    for _ in 0..3 {
        let plan = r.plan(&l);
        let c = plan.composition().unwrap();
        assert_eq!(c.sources().len(), 1);
        assert_eq!(c.sources()[0].layer, 1);
        assert_eq!(c.sources()[0].destination, Rect::new(10, 12, UW, UH));
    }
    assert_eq!(r.snapshot(), before);
    assert!(r.events().is_empty());
    assert!(no_compose(&r.trace()));
    assert_eq!(r.image(D1), base(1));
}

/// The client reads the composition and declines it by validating again with
/// an empty mask: the frame does not fit one plane, so it is refused, and
/// still nothing changed. The composition is a proposal, not a reservation.
#[test]
fn declining_by_revalidating_with_an_empty_mask_changes_nothing() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let _plan = r.plan(&l);
    let before = r.snapshot();
    assert!(r.engine.validate(&frame(&l)).is_err());
    assert!(r
        .engine
        .validate_with(&frame(&l), LayerMask::EMPTY)
        .is_err());
    assert_eq!(r.snapshot(), before);
    assert!(no_compose(&r.trace()));
    assert_eq!(r.engine.buffer_blended(D1), Some(false));
}

/// The client declines the composed plan and shows a different frame (the
/// overlay dropped, one layer): no buffer becomes blended, no `Released`
/// comes early (U is not released: the overlay was never blended), and the
/// trace has no `compose`. The dropped plan can still be used afterwards.
#[test]
fn declining_the_plan_and_committing_another_frame_blends_nothing() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let composed = r.plan(&l);
    r.trace();

    let other = [Layer::new(D2, FULL, FULL, 0)];
    let plan = r.engine.validate(&frame(&other)).unwrap();
    assert!(plan.composition().is_none());
    // The composed plan does not belong to this frame.
    assert_eq!(r.commit(&other, &composed), Err(Error::PlanMismatch));
    let sub = r.commit(&other, &plan).unwrap();
    assert!(r.blender.calls().is_empty());
    assert_eq!(r.engine.buffer_blended(D1), Some(false));
    assert_eq!(r.engine.buffer_blended(D2), Some(false));
    assert_eq!(r.engine.buffer_blended(U), Some(false));
    assert_eq!(r.image(D1), base(1));
    assert_eq!(r.image(D2), base(2));
    assert!(r.events().is_empty());
    assert!(no_compose(&r.trace()));
    assert_eq!(r.vsync(), [presented(sub)]);
    // U was never released: it is not a layer of the frame shown.
    assert_eq!(r.engine.buffer_state(U), Some(BufferState::Ready));

    // The dropped plan is still good for its own frame: D1 was not spoiled.
    let sub2 = r.commit(&l, &composed).unwrap();
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &l[1]));
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub2), released(D2)]);
}

/// Declining with a frame that keeps the overlay but moves it: the client
/// validated the first composition, drew something else (here: the overlay
/// elsewhere), validates again. The first plan is never blended, so D1 is
/// free for the second.
#[test]
fn client_that_redraws_and_validates_again_blends_only_the_second_plan() {
    let mut r = rig(false);
    let first = layers(D1, 10, 12, 0xFFFF);
    let p1 = r.plan(&first);
    r.redraw(U, overlay_image(7));
    let second = layers(D1, 30, 20, 0xFFFF);
    let p2 = r.plan(&second);
    assert_ne!(p1, p2);
    let sub = r.commit(&second, &p2).unwrap();
    assert_eq!(r.vsync(), [released(U), presented(sub)]);
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(7), &second[1]));
    // The first plan, committed late, is refused: D1 now holds another
    // composition.
    assert_eq!(r.commit(&first, &p1), already_blended(D1));
    assert_eq!(r.blender.calls().len(), 1);
}

/// Validate twice for the same frame, then commit the older plan. Plans of
/// one frame are equal values and either commits; the second commit of the
/// frame is the picture D1 already holds, shown again, not blended again.
#[test]
fn validate_twice_then_commit_the_older_plan() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let older = r.plan(&l);
    let newer = r.plan(&l);
    assert_eq!(older, newer);
    let sub = r.commit(&l, &older).unwrap();
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.events(), [released(U)]);
    assert_eq!(r.vsync(), [presented(sub)]);
    // The newer plan is the same frame: D1 already holds exactly that
    // composition, so it is shown again and not blended again, even though
    // D1 is on screen (the blend is skipped, so nothing is written).
    let again = r.commit(&l, &newer).unwrap();
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &l[1]));
    assert!(r.events().is_empty());
    assert_eq!(r.vsync(), [presented(again)]);
}

/// Validate frame A, validate frame B (another overlay position, same
/// destination), commit B, then the older plan A: A is refused.
#[test]
fn validate_a_then_b_commit_b_then_a() {
    let mut r = rig(false);
    let a = layers(D1, 10, 12, 0xFFFF);
    let b = layers(D1, 30, 20, 0xFFFF);
    let pa = r.plan(&a);
    let pb = r.plan(&b);
    let sub = r.commit(&b, &pb).unwrap();
    assert_eq!(r.vsync(), [released(U), presented(sub)]);
    assert_eq!(r.commit(&a, &pa), already_blended(D1));
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &b[1]));
    // A plan is also bound to its frame.
    assert_eq!(r.commit(&b, &pa), Err(Error::PlanMismatch));
}

/// A plan validated before the destination's producer starts redrawing: the
/// commit is refused while it draws (not ready) and goes through after.
#[test]
fn plan_validated_before_the_destination_is_redrawn() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    r.engine.begin_write(D1).unwrap();
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Present(PresentError::BufferNotReady(D1)))
    );
    assert!(r.blender.calls().is_empty());
    r.blender.set_image(D1, base(4));
    r.engine.finish_write(D1).unwrap();
    r.commit(&l, &plan).unwrap();
    assert_eq!(r.image(D1), flat(&base(4), &overlay_image(0), &l[1]));
}

/// A commit failure after the blend, followed by the client choosing a
/// different frame: the failed frame's destination stays blended and any
/// other composition into it is `AlreadyBlended` until the producer redraws
/// it (`begin_write`). Frames on other buffers are not affected.
#[test]
fn commit_failure_then_a_different_frame() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    let expected = flat(&base(1), &overlay_image(0), &l[1]);
    r.engine.backend_mut().fail_next_commits(1);
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    // The blend returned: U was released although nothing is shown.
    assert_eq!(r.events(), [released(U)]);
    r.trace();

    // The client now prefers another composition into D1: refused.
    let moved = layers(D1, 30, 20, 0xFFFF);
    let p = r.plan(&moved);
    assert_eq!(r.commit(&moved, &p), already_blended(D1));
    // The same frame validated afresh (no state is consulted by validate)
    // is the retry and goes through without a second blend.
    let again = r.plan(&l);
    assert_eq!(again, plan);
    assert_eq!(r.image(D1), expected);
    assert_eq!(r.blender.calls().len(), 1);

    // A frame on D2 instead: unaffected, blended once into D2.
    let other = layers(D2, 30, 20, 0xFFFF);
    let p2 = r.plan(&other);
    let sub = r.commit(&other, &p2).unwrap();
    assert_eq!(r.blender.calls().len(), 2);
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    r.vsync();
    assert_eq!(r.engine.backend().scanout(OUT).unwrap()[0].buffer, D2);
    let _ = sub;

    // D1 is composed into again only after the producer redraws it.
    r.engine.begin_write(D1).unwrap();
    assert_eq!(r.engine.buffer_blended(D1), Some(false));
    r.blender.set_image(D1, base(1));
    r.engine.finish_write(D1).unwrap();
    let p3 = r.plan(&moved);
    r.commit(&moved, &p3).unwrap();
    assert_eq!(r.image(D1), flat(&base(1), &overlay_image(0), &moved[1]));
    assert_eq!(r.blender.calls().len(), 3);
}

/// A commit failure after the blend, then the client declines composing
/// altogether and shows a flat frame of D2: no further blend, D1 stays
/// blended (its pixels are the engine's) and is not released by the flat
/// frame.
#[test]
fn commit_failure_then_a_flat_frame() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let plan = r.plan(&l);
    r.engine.backend_mut().fail_next_commits(1);
    assert!(r.commit(&l, &plan).is_err());
    assert_eq!(r.events(), [released(U)]);
    r.trace();

    let flat_frame = [Layer::new(D2, FULL, FULL, 0)];
    let p = r.engine.validate(&frame(&flat_frame)).unwrap();
    let sub = r.commit(&flat_frame, &p).unwrap();
    assert_eq!(r.blender.calls().len(), 1);
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Ready));
    assert!(no_compose(&r.trace()));
    assert_eq!(r.vsync(), [presented(sub)]);
    assert!(r.events().is_empty());
}

/// A producer that stops: the client validated a composition into D1, D1's
/// producer never redraws after an earlier blend, so the second composition
/// is `AlreadyBlended` however often the client validates, and the client
/// learns that only at commit (validate does not look at blended state).
#[test]
fn validate_does_not_see_the_blended_rule() {
    let mut r = rig(false);
    let l = layers(D1, 10, 12, 0xFFFF);
    let p = r.plan(&l);
    r.commit(&l, &p).unwrap();
    r.vsync();
    // D2 on screen, D1 free again but blended.
    let l2 = layers(D2, 0, 0, 0xFFFF);
    let p2 = r.plan(&l2);
    r.commit(&l2, &p2).unwrap();
    r.vsync();
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Ready));
    assert_eq!(r.engine.buffer_blended(D1), Some(true));
    let moved = layers(D1, 20, 20, 0xFFFF);
    for _ in 0..2 {
        // Validate succeeds with a composition ...
        assert!(r.plan(&moved).composition().is_some());
    }
    // ... and the commit is what refuses it.
    let p3 = r.plan(&moved);
    assert_eq!(r.commit(&moved, &p3), already_blended(D1));
}
