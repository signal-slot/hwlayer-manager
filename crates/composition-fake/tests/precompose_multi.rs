//! Several pre-compositions per frame, opt-in, and the verdict on blends
//! into a layer other than the lowest of its run
//! (`docs/precomposition-q10-multi.md`, the test list of its
//! Recommendation (i)).
//!
//! Host tests over `FakeBackend` and the host-memory `HostBlender`, modelled
//! on `precompose_adversarial.rs`. The flat reference uses the same pixel
//! function as the blender (`blend_pixel`), so these tests check what the
//! engine asks the blender to do (which destinations, in which order, how
//! often) and its bookkeeping, not the blend's arithmetic. Nothing here is
//! a hardware result.

use composition_core::limits::{MAX_COMPOSITIONS, MAX_EVENTS};
use composition_core::planner::{plan_with_compose, plan_with_mask};
use composition_core::{
    BlendError, BlendMode, BlendOp, Blender, BufferFlags, BufferId, BufferInfo, BufferLookup,
    BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    LayerMask, Modifier, OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, RejectReasons, SearchLimits, Size, SubmissionId, Trace,
    TraceEvent, Transform, Verdict, Zpos,
};
use composition_fake::{blend_pixel, FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const FULL: Rect = Rect::new(0, 0, W, H);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

/// Lower destination: the whole output.
const D1: BufferId = BufferId(1);
/// Upper destination: the right half of the output.
const D2: BufferId = BufferId(2);
/// Overlays over D1 and over D2.
const U1: BufferId = BufferId(3);
const U2: BufferId = BufferId(4);
/// Buffers of an idle frame that shows neither destination.
const S1: BufferId = BufferId(5);

const D2_RECT: Rect = Rect::new(W as i32 / 2, 0, W / 2, H);
const UW: u32 = 12;
const UH: u32 = 8;

// ------------------------------------------------------------------ setup

fn plane(id: u32, z: i32) -> PlaneCaps {
    let mut plane = PlaneCaps {
        id: PlaneId(id),
        kind: if z == 0 {
            PlaneKind::Primary
        } else {
            PlaneKind::Overlay
        },
        outputs: 1,
        zpos: Zpos::Fixed(z),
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
    plane
}

/// `planes` fixed planes, stacked in id order.
fn caps(planes: usize) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        caps.planes.push(plane(i as u32 + 1, i as i32)).unwrap();
    }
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
    },
    Released(BufferId),
    Commit(Result<SubmissionId, Error>),
    Other,
}

#[derive(Default)]
struct Rec(Vec<Ev>);

impl Trace for Rec {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        self.0.push(match event {
            TraceEvent::Compose {
                submission,
                destination,
                blended,
                pixels,
                ..
            } => Ev::Compose {
                submission,
                destination,
                blended,
                pixels,
            },
            TraceEvent::Released { buffer, .. } => Ev::Released(buffer),
            TraceEvent::Commit { result, .. } => Ev::Commit(result),
            _ => Ev::Other,
        });
    }
}

/// A `HostBlender` that can be told to fail (half-way, as
/// `HostBlender::fail_next` does) on one destination.
struct Blend {
    host: HostBlender,
    fail_on: Option<BufferId>,
}

impl Blender for Blend {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        if self.fail_on == Some(dst) {
            self.fail_on = None;
            self.host.fail_next(BlendError::Platform(-5));
        }
        self.host.blend(dst, ops)
    }
}

struct Rig {
    engine: Engine<FakeBackend, Rec>,
    blender: Blend,
}

fn base(seed: u32) -> HostImage {
    HostImage::from_fn(W, H, |x, y| {
        0xFF00_0000 | ((x * 4 + seed) % 256) | ((y * 5 + seed) % 256) << 8 | (seed * 37 % 256) << 16
    })
}

fn half(seed: u32) -> HostImage {
    HostImage::from_fn(W / 2, H, |x, y| {
        0xFF00_0000 | ((x * 7 + seed) % 256) | ((y * 3 + seed) % 256) << 8 | (seed * 53 % 256) << 16
    })
}

/// A premultiplied overlay whose alpha varies from transparent to opaque,
/// with two opaque ops' worth of variety.
fn overlay_image(seed: u32) -> HostImage {
    HostImage::from_fn(UW, UH, |x, y| {
        let a = (x * 23 + y * 5 + seed * 11) % 256;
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

fn rig_with(planes: usize, max: usize) -> Rig {
    let mut engine = Engine::new(FakeBackend::new(caps(planes))).with_trace(Rec::default());
    engine.set_max_compositions(max);
    let mut host = HostBlender::new();
    let writable = BufferFlags::ENGINE_WRITABLE;
    engine
        .register_buffer_with_flags(D1, info(W, H, XRGB), writable)
        .unwrap();
    engine
        .register_buffer_with_flags(D2, info(W / 2, H, XRGB), writable)
        .unwrap();
    engine.register_buffer(U1, info(UW, UH, ARGB)).unwrap();
    engine.register_buffer(U2, info(UW, UH, ARGB)).unwrap();
    engine.register_buffer(S1, info(W, H, XRGB)).unwrap();
    for id in [D1, D2, U1, U2, S1] {
        engine.finish_write(id).unwrap();
    }
    host.set_image(D1, base(1));
    host.set_image(D2, half(2));
    host.set_image(U1, overlay_image(1));
    host.set_image(U2, overlay_image(2));
    host.set_image(S1, base(9));
    Rig {
        engine,
        blender: Blend {
            host,
            fail_on: None,
        },
    }
}

/// Two planes, two compositions allowed.
fn rig() -> Rig {
    rig_with(2, 2)
}

fn overlay(buffer: BufferId, x: i32, y: i32, z: i32) -> Layer {
    let mut layer = Layer::new(buffer, Rect::new(0, 0, UW, UH), Rect::new(x, y, UW, UH), z);
    layer.blend = BlendMode::Premultiplied;
    layer
}

/// D1 with U1 over it, D2 over the right half with U2 over it. Layer 2
/// (D2) is not in the mask, so it can only be a destination: one
/// composition leaves three layers for two planes.
fn layers(u1_x: i32) -> [Layer; 4] {
    [
        Layer::new(D1, FULL, FULL, 0),
        overlay(U1, u1_x, 6, 1),
        Layer::new(D2, Rect::new(0, 0, W / 2, H), D2_RECT, 2),
        overlay(U2, D2_RECT.x + 8, 20, 3),
    ]
}

/// D1, U1 and D2: one composition is enough on two planes.
fn one_run_layers() -> [Layer; 3] {
    let l = layers(4);
    [l[0], l[1], l[2]]
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn mask() -> LayerMask {
    LayerMask::EMPTY.with(1).with(3)
}

impl Rig {
    fn validate(&mut self, layers: &[Layer]) -> Result<Plan, Error> {
        self.engine.validate_with(&frame(layers), mask())
    }

    fn commit(&mut self, layers: &[Layer], plan: &Plan) -> Result<SubmissionId, Error> {
        self.engine
            .commit_with_blender(&frame(layers), plan, Some(&mut self.blender))
    }

    fn calls(&self) -> Vec<BufferId> {
        self.blender.host.calls().iter().map(|c| c.dst).collect()
    }

    fn image(&self, buffer: BufferId) -> HostImage {
        self.blender.host.image(buffer).unwrap().clone()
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

    fn redraw(&mut self, buffer: BufferId, image: HostImage) {
        self.engine.begin_write(buffer).unwrap();
        self.blender.host.set_image(buffer, image);
        self.engine.finish_write(buffer).unwrap();
    }

    /// Shows a frame of S1 alone and latches it, so that every other buffer
    /// is idle again.
    fn idle(&mut self) {
        let l = [Layer::new(S1, FULL, FULL, 0)];
        let plan = self.engine.validate(&frame(&l)).unwrap();
        self.engine.commit(&frame(&l), &plan).unwrap();
        self.vsync();
        self.trace();
    }

    fn blended(&self, buffer: BufferId) -> bool {
        self.engine.buffer_blended(buffer).unwrap()
    }
}

/// `base` with `top` blended over `dest`, given in `base`'s pixels.
fn flat(base: &HostImage, top: &HostImage, dest: Rect, layer: &Layer) -> HostImage {
    let mut out = base.clone();
    for y in 0..dest.height {
        for x in 0..dest.width {
            let (ox, oy) = (dest.x as u32 + x, dest.y as u32 + y);
            let pixel = blend_pixel(out.get(ox, oy), top.get(x, y), layer.alpha, layer.blend);
            out.set(ox, oy, pixel);
        }
    }
    out
}

/// What D1 must hold after its composition.
fn flat1(l: &[Layer; 4], u1: &HostImage) -> HostImage {
    flat(&base(1), u1, l[1].destination, &l[1])
}

/// What D2 must hold after its composition (U2's rectangle in D2's pixels).
fn flat2(l: &[Layer; 4], d2: &HostImage) -> HostImage {
    let d = l[3].destination;
    let local = Rect::new(d.x - D2_RECT.x, d.y, d.width, d.height);
    flat(d2, &overlay_image(2), local, &l[3])
}

/// The whole output rendered flat from the four layers, independently of
/// the engine.
fn flat_screen(l: &[Layer; 4]) -> HostImage {
    let mut out = flat1(l, &overlay_image(1));
    let upper = flat2(l, &half(2));
    for y in 0..D2_RECT.height {
        for x in 0..D2_RECT.width {
            out.set(D2_RECT.x as u32 + x, y, upper.get(x, y) | 0xFF00_0000);
        }
    }
    out
}

/// The output as the fake scans it out: each plane's buffer, bottom first,
/// at the rectangles of the frame's layer that shows it.
fn scanned(r: &Rig, l: &[Layer]) -> HostImage {
    let mut out = HostImage::filled(W, H, 0);
    for plane in r.engine.backend().scanout(OUT).unwrap() {
        let image = r.image(plane.buffer);
        let layer = l.iter().find(|layer| layer.buffer == plane.buffer).unwrap();
        let (s, d) = (layer.source, layer.destination);
        for y in 0..d.height {
            for x in 0..d.width {
                let pixel = image.get(s.x as u32 + x, s.y as u32 + y);
                out.set(d.x as u32 + x, d.y as u32 + y, pixel | 0xFF00_0000);
            }
        }
    }
    out
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn no_plane_reasons(result: Result<Plan, PlanError>) -> RejectReasons {
    match result {
        Err(PlanError::NoPlane { reasons, .. }) => reasons,
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

// ------------------------------------------------------------------- tests

/// Test 1 of the note.
#[test]
fn default_still_refuses_two_separated_runs() {
    let l = layers(4);
    let mut r = rig_with(2, 1);
    assert_eq!(r.engine.max_compositions(), 1);
    let refused = r.validate(&l);
    assert!(
        matches!(refused, Err(Error::Plan(PlanError::NoPlane { .. }))),
        "{refused:?}"
    );
    // A fresh engine starts at 1; out-of-range values are clamped.
    let mut fresh = Engine::new(FakeBackend::new(caps(2)));
    assert_eq!(fresh.max_compositions(), 1);
    fresh.set_max_compositions(0);
    assert_eq!(fresh.max_compositions(), 1);
    fresh.set_max_compositions(99);
    assert_eq!(fresh.max_compositions(), MAX_COMPOSITIONS);
    // Back to 1 after 2: refused again, and the opt-in rescues it.
    r.engine.set_max_compositions(2);
    assert_eq!(r.validate(&l).unwrap().compositions().len(), 2);
    r.engine.set_max_compositions(1);
    assert_eq!(r.validate(&l), refused);
    assert!(r.calls().is_empty());
}

/// Test 2 of the note.
#[test]
fn two_compositions_in_one_frame() {
    let mut r = rig();
    r.engine.advance_time(1000);
    let l = layers(4);
    let plan = r.validate(&l).unwrap();
    assert_eq!(plan.compositions().len(), 2);
    assert_eq!(plan.composition(), Some(&plan.compositions()[0]));
    let [low, high] = plan.compositions() else {
        unreachable!()
    };
    assert_eq!(low.destination_layer(), 0);
    assert_eq!(low.sources().len(), 1);
    assert_eq!(low.sources()[0].layer, 1);
    assert_eq!(high.destination_layer(), 2);
    assert_eq!(high.sources()[0].layer, 3);
    // U2's rectangle in D2's own pixels.
    assert_eq!(high.sources()[0].destination, Rect::new(8, 20, UW, UH));
    assert!(plan.blends(1) && plan.blends(3) && !plan.blends(0) && !plan.blends(2));
    let placed: Vec<usize> = plan.assignments().iter().map(|a| a.layer).collect();
    assert_eq!(placed, [0, 2]);
    r.trace();

    let sub = r.commit(&l, &plan).unwrap();

    // Bottom destination first, once each.
    assert_eq!(r.calls(), [D1, D2]);
    assert_eq!(r.image(D1), flat1(&l, &overlay_image(1)));
    assert_eq!(r.image(D2), flat2(&l, &half(2)));
    assert!(r.blended(D1) && r.blended(D2));
    // The overlays are free when the blends return, before any latch, in
    // composition-then-source order.
    assert_eq!(r.events(), [released(U1), released(U2)]);
    let px = u64::from(UW * UH);
    assert_eq!(
        r.trace(),
        [
            Ev::Released(U1),
            Ev::Released(U2),
            Ev::Compose {
                submission: sub,
                destination: 0,
                blended: 1 << 1,
                pixels: px,
            },
            Ev::Compose {
                submission: sub,
                destination: 2,
                blended: 1 << 3,
                pixels: px,
            },
            Ev::Commit(Ok(sub)),
        ]
    );
    r.vsync();
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Scanning));
    assert_eq!(r.engine.buffer_state(D2), Some(BufferState::Scanning));
    assert_eq!(scanned(&r, &l), flat_screen(&l));
}

/// Test 3 of the note.
#[test]
fn opt_in_keeps_a_one_composition_plan() {
    let l = one_run_layers();
    let mut one = rig_with(2, 1);
    let mut two = rig_with(2, 2);
    let a = one.validate(&l).unwrap();
    let b = two.validate(&l).unwrap();
    assert_eq!(a.compositions().len(), 1);
    assert_eq!(a, b);
    // And it commits as one: one blend, one compose entry.
    two.trace();
    let sub = two.commit(&l, &b).unwrap();
    assert_eq!(two.calls(), [D1]);
    let composes = two
        .trace()
        .into_iter()
        .filter(|e| matches!(e, Ev::Compose { .. }))
        .count();
    assert_eq!(composes, 1);
    assert_eq!(two.engine.backend().pending(OUT), Some(sub));
}

/// Test 4 of the note.
#[test]
fn second_blend_fails_after_the_first_succeeded() {
    let mut r = rig();
    let l = layers(4);
    let plan = r.validate(&l).unwrap();
    r.blender.fail_on = Some(D2);
    r.trace();

    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Blend(BlendError::Platform(-5)))
    );
    assert_eq!(r.calls(), [D1, D2]);
    // D1 holds its composition; D2 is spoiled; nothing was submitted.
    assert_eq!(r.image(D1), flat1(&l, &overlay_image(1)));
    assert!(r.blended(D1) && r.blended(D2));
    assert_eq!(r.engine.backend().commit_count(), 0);
    assert_eq!(r.engine.backend().pending(OUT), None);
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Ready));
    assert_eq!(r.engine.buffer_state(D2), Some(BufferState::Ready));
    // Both blends read their overlay: both are released, once.
    assert_eq!(r.events(), [released(U1), released(U2)]);
    let t = r.trace();
    assert!(!t.iter().any(|e| matches!(e, Ev::Compose { .. })));
    assert_eq!(
        t.last(),
        Some(&Ev::Commit(Err(Error::Blend(BlendError::Platform(-5)))))
    );

    // The same plan again: D2 is refused, nothing is blended.
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Present(PresentError::AlreadyBlended(D2)))
    );
    assert_eq!(r.calls().len(), 2);
    assert!(r.events().is_empty());

    // Once D2 is redrawn the same frame commits, blending D2 only: D1
    // still holds this very composition.
    r.redraw(D2, half(2));
    let plan = r.validate(&l).unwrap();
    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.calls(), [D1, D2, D2]);
    assert_eq!(r.events(), [released(U2)]);
    assert_eq!(r.engine.backend().pending(OUT), Some(sub));
    r.vsync();
    assert_eq!(scanned(&r, &l), flat_screen(&l));
}

/// Test 5 of the note.
#[test]
fn commit_failure_after_both_blends_then_retry() {
    let mut r = rig();
    let l = layers(4);
    let plan = r.validate(&l).unwrap();
    r.engine.backend_mut().fail_next_commits(1);

    assert!(matches!(r.commit(&l, &plan), Err(Error::Backend(_))));
    assert_eq!(r.calls(), [D1, D2]);
    assert!(r.blended(D1) && r.blended(D2));
    assert_eq!(r.events(), [released(U1), released(U2)]);
    assert_eq!(r.engine.backend().pending(OUT), None);
    r.trace();

    // The retry blends nothing and succeeds.
    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.calls().len(), 2);
    assert!(r.events().is_empty());
    // Both compose entries are traced, with no pixels written this time.
    let composes: Vec<Ev> = r
        .trace()
        .into_iter()
        .filter(|e| matches!(e, Ev::Compose { .. }))
        .collect();
    assert_eq!(
        composes,
        [
            Ev::Compose {
                submission: sub,
                destination: 0,
                blended: 1 << 1,
                pixels: 0,
            },
            Ev::Compose {
                submission: sub,
                destination: 2,
                blended: 1 << 3,
                pixels: 0,
            },
        ]
    );
    assert_eq!(
        r.vsync(),
        [DisplayEvent::Presented {
            output: OUT,
            submission: sub
        }]
    );
    // Not blended twice.
    assert_eq!(scanned(&r, &l), flat_screen(&l));
    // The latch of the next frame releases both destinations as usual.
    r.idle();
    assert_eq!(r.engine.buffer_state(D1), Some(BufferState::Ready));
    assert_eq!(r.engine.buffer_state(D2), Some(BufferState::Ready));
}

/// Test 6 of the note.
#[test]
fn producer_redraws_only_one_destination() {
    let mut r = rig();
    let l = layers(4);
    let plan = r.validate(&l).unwrap();
    r.commit(&l, &plan).unwrap();
    r.vsync();
    r.idle();
    r.events();

    // D1's producer draws again, D2's does not.
    r.redraw(D1, base(1));
    let plan = r.validate(&l).unwrap();
    let sub = r.commit(&l, &plan).unwrap();
    assert_eq!(r.calls(), [D1, D2, D1]);
    assert_eq!(r.events(), [released(U1)]);
    assert_eq!(r.engine.backend().pending(OUT), Some(sub));
    r.vsync();
    assert_eq!(scanned(&r, &l), flat_screen(&l));
    r.idle();
    r.events();

    // Anything else in the frame changes: the blended key covers the whole
    // frame, so D2, not redrawn, is refused although its own composition
    // is the same. Nothing is written, D1 included.
    r.redraw(D1, base(1));
    let moved = layers(10);
    let plan = r.validate(&moved).unwrap();
    assert_eq!(plan.compositions().len(), 2);
    assert_eq!(
        r.commit(&moved, &plan),
        Err(Error::Present(PresentError::AlreadyBlended(D2)))
    );
    assert_eq!(r.calls().len(), 3);
    assert!(!r.blended(D1));
    assert!(r.events().is_empty());
}

/// Test 7 of the note.
#[test]
fn a_failed_check_writes_nothing() {
    // The upper composition's overlay is still being drawn: refused when
    // the second composition is checked, after the first passed its check.
    let mut r = rig();
    let l = layers(4);
    let plan = r.validate(&l).unwrap();
    r.engine.begin_write(U2).unwrap();
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Present(PresentError::BufferNotReady(U2)))
    );
    assert!(r.calls().is_empty());
    assert!(!r.blended(D1) && !r.blended(D2));
    assert!(r.events().is_empty());
    assert_eq!(r.engine.backend().commit_count(), 0);

    // The upper destination itself not ready.
    let mut r = rig();
    let plan = r.validate(&l).unwrap();
    r.engine.begin_write(D2).unwrap();
    assert_eq!(
        r.commit(&l, &plan),
        Err(Error::Present(PresentError::BufferNotReady(D2)))
    );
    assert!(r.calls().is_empty());
    assert!(!r.blended(D1) && !r.blended(D2));
    assert!(r.events().is_empty());
}

/// Test 8 of the note.
#[test]
fn a_shared_source_is_released_once_after_both_blends() {
    let mut r = rig();
    let mut l = layers(4);
    l[3].buffer = U1;
    let plan = r.validate(&l).unwrap();
    assert_eq!(plan.compositions().len(), 2);
    r.trace();
    r.commit(&l, &plan).unwrap();
    assert_eq!(r.calls(), [D1, D2]);
    // Both blends read U1, and it is released once. The trace has no blend
    // entry; that the release follows the last blend is the commit's order
    // (all blends, then the releases), pinned for two different sources by
    // `two_compositions_in_one_frame`.
    assert_eq!(r.events(), [released(U1)]);
    assert_eq!(r.blender.host.calls()[1].ops[0].src, U1);
    let t = r.trace();
    assert_eq!(t.iter().filter(|e| matches!(e, Ev::Released(_))).count(), 1);
    assert_eq!(t[0], Ev::Released(U1));
}

/// A rig with `n` idle frames of S1 latched and none of their events
/// taken; S1 stays on screen, so each adds one `Presented` and nothing
/// else.
fn filled_rig(n: usize) -> Rig {
    let mut r = rig();
    let l = [Layer::new(S1, FULL, FULL, 0)];
    for _ in 0..n {
        let plan = r.engine.validate(&frame(&l)).unwrap();
        r.engine.commit(&frame(&l), &plan).unwrap();
        r.engine.backend_mut().vsync();
    }
    r
}

/// Test 9 of the note.
#[test]
fn event_room_counts_every_composition() {
    let l = layers(4);
    // The first fill at which the two-composition commit is refused.
    let mut found = None;
    for n in 0..MAX_EVENTS {
        let mut r = filled_rig(n);
        let plan = r.validate(&l).unwrap();
        match r.commit(&l, &plan) {
            Ok(_) => {}
            Err(error) => {
                found = Some((n, r, error));
                break;
            }
        }
    }
    let (n, r, error) = found.expect("the queue never filled");
    assert_eq!(error, Error::Present(PresentError::EventQueueFull));
    // Nothing written.
    assert!(r.calls().is_empty());
    assert!(!r.blended(D1) && !r.blended(D2));
    // At the same fill, the room is enough for either composition alone:
    // a frame of D1 and U1 over S1 (one composition, one source) commits.
    let mut single = filled_rig(n);
    let one = [
        l[0],
        l[1],
        Layer::new(S1, Rect::new(0, 0, W / 2, H), D2_RECT, 2),
    ];
    let plan = single.validate(&one).unwrap();
    assert_eq!(plan.compositions().len(), 1);
    single.commit(&one, &plan).unwrap();
    assert_eq!(single.calls(), [D1]);
}

fn six_layer_buffers() -> Vec<(BufferId, BufferInfo, BufferFlags)> {
    let w = BufferFlags::ENGINE_WRITABLE;
    let mut v = Vec::new();
    for i in 0..3u32 {
        v.push((BufferId(10 + 2 * i), info(W, H, XRGB), w));
        v.push((BufferId(11 + 2 * i), info(UW, UH, ARGB), BufferFlags::NONE));
    }
    v
}

struct Lookup(Vec<(BufferId, BufferInfo, BufferFlags)>);

impl BufferLookup for Lookup {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|e| e.0 == buffer).map(|e| e.1)
    }
    fn buffer_flags(&self, buffer: BufferId) -> BufferFlags {
        self.0
            .iter()
            .find(|e| e.0 == buffer)
            .map_or(BufferFlags::NONE, |e| e.2)
    }
}

/// Test 10 of the note, first half.
#[test]
fn three_runs_with_two_allowed_is_no_plane() {
    let buffers = Lookup(six_layer_buffers());
    let mut l = Vec::new();
    for i in 0..3 {
        l.push(Layer::new(BufferId(10 + 2 * i), FULL, FULL, 2 * i as i32));
        l.push(overlay(
            BufferId(11 + 2 * i),
            4 * i as i32,
            4,
            2 * i as i32 + 1,
        ));
    }
    let m = LayerMask::EMPTY.with(1).with(3).with(5);
    let f = frame(&l);
    let run = |planes: usize, max: usize| {
        plan_with_compose(
            &f,
            &caps(planes),
            &buffers,
            SearchLimits::default(),
            m,
            max,
            |_| Verdict::Accept,
        )
    };
    // Three planes would take three compositions, which the capacity does
    // not allow; any larger allowance is clamped.
    assert!(no_plane_reasons(run(3, 2)).contains(RejectReasons::IN_USE));
    assert_eq!(run(3, 2), run(3, usize::MAX));
    assert_eq!(run(3, 1), run(3, 0));
    // Four planes take two compositions and two plain layers. The lowest
    // pair of runs wins.
    let plan = run(4, 2).unwrap();
    let d: Vec<usize> = plan
        .compositions()
        .iter()
        .map(|c| c.destination_layer())
        .collect();
    assert_eq!(d, [0, 2]);
}

/// Test 10 of the note, second half.
#[test]
fn a_tight_budget_ends_in_limit_exceeded() {
    let r = rig();
    let l = layers(4);
    let f = frame(&l);
    let lookup = Lookup(vec![
        (D1, info(W, H, XRGB), BufferFlags::ENGINE_WRITABLE),
        (D2, info(W / 2, H, XRGB), BufferFlags::ENGINE_WRITABLE),
        (U1, info(UW, UH, ARGB), BufferFlags::NONE),
        (U2, info(UW, UH, ARGB), BufferFlags::NONE),
    ]);
    drop(r);
    let mut limit_seen = false;
    let mut ok_seen = false;
    for steps in 0..200 {
        let limits = SearchLimits {
            steps,
            backend_checks: 32,
        };
        let default = plan_with_mask(&f, &caps(2), &lookup, limits, mask(), |_| Verdict::Accept);
        let opt = plan_with_compose(&f, &caps(2), &lookup, limits, mask(), 2, |_| {
            Verdict::Accept
        });
        match &opt {
            Ok(plan) => {
                assert_eq!(plan.compositions().len(), 2);
                ok_seen = true;
            }
            Err(PlanError::LimitExceeded) => {
                // The pair search ran out where the default had already
                // given up with NoPlane, or the default ran out too.
                assert!(matches!(
                    default,
                    Err(PlanError::LimitExceeded | PlanError::NoPlane { .. })
                ));
                limit_seen |= matches!(default, Err(PlanError::NoPlane { .. }));
            }
            other => panic!("steps {steps}: {other:?}"),
        }
    }
    assert!(limit_seen, "no budget ran out in the pair search");
    assert!(ok_seen);
    // No backend check left for the pair: refused, not planned.
    let opt = plan_with_compose(
        &f,
        &caps(2),
        &lookup,
        SearchLimits {
            steps: 20_000,
            backend_checks: 0,
        },
        mask(),
        2,
        |_| Verdict::Accept,
    );
    assert!(opt.is_err());
}

/// A tiny deterministic generator for the property test.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// Test 11 of the note.
#[test]
fn opt_in_only_rescues_refused_frames() {
    let mut rng = Lcg(0x5eed_0c10);
    let mut rescued = 0;
    let mut same = 0;
    for _ in 0..3000 {
        let count = 2 + rng.below(6) as usize;
        let planes = 1 + rng.below(3) as usize;
        let mut buffers = Vec::new();
        let mut l = Vec::new();
        for i in 0..count {
            let id = BufferId(100 + i as u32);
            let big = rng.below(2) == 0;
            let (w, h) = if big { (W, H) } else { (UW, UH) };
            let writable = rng.below(3) != 0;
            let flags = if writable {
                BufferFlags::ENGINE_WRITABLE
            } else {
                BufferFlags::NONE
            };
            let format = if big && rng.below(2) == 0 { XRGB } else { ARGB };
            buffers.push((id, info(w, h, format), flags));
            let (x, y) = if big {
                (0, 0)
            } else {
                (rng.below(W - UW + 8) as i32, rng.below(H - UH) as i32)
            };
            let mut layer = Layer::new(id, Rect::new(0, 0, w, h), Rect::new(x, y, w, h), i as i32);
            layer.blend = if format == XRGB {
                BlendMode::Opaque
            } else {
                BlendMode::Premultiplied
            };
            l.push(layer);
        }
        let m = LayerMask::from_bits(rng.next() | 0b10);
        let lookup = Lookup(buffers);
        let c = caps(planes);
        let f = frame(&l);
        let limits = SearchLimits::default();
        let default = plan_with_mask(&f, &c, &lookup, limits, m, |_| Verdict::Accept);
        let opt = plan_with_compose(&f, &c, &lookup, limits, m, 2, |_| Verdict::Accept);
        match (&default, &opt) {
            (Ok(a), Ok(b)) => {
                assert_eq!(a, b);
                same += 1;
            }
            (Ok(_), Err(e)) => panic!("the opt-in lost a plan: {e:?}"),
            (Err(_), Ok(plan)) => {
                rescued += 1;
                assert_eq!(plan.compositions().len(), 2);
                let mut seen = Vec::new();
                for composition in plan.compositions() {
                    let d = composition.destination_layer();
                    assert!(lookup
                        .buffer_flags(l[d].buffer)
                        .contains(BufferFlags::ENGINE_WRITABLE));
                    // D is the lowest of its run: the sources are the layers
                    // right above it (z = index here), in order.
                    for (k, source) in composition.sources().iter().enumerate() {
                        assert_eq!(source.layer, d + 1 + k);
                        assert!(m.contains(source.layer));
                        assert!(!plan.assignments().iter().any(|a| a.layer == source.layer));
                    }
                    assert!(plan.assignments().iter().any(|a| a.layer == d));
                    for layer in
                        std::iter::once(d).chain(composition.sources().iter().map(|s| s.layer))
                    {
                        assert!(!seen.contains(&layer), "compositions overlap");
                        seen.push(layer);
                    }
                }
                assert!(
                    plan.compositions()[0].destination_layer()
                        < plan.compositions()[1].destination_layer()
                );
            }
            (Err(a), Err(b)) => match (a, b) {
                (
                    PlanError::NoPlane { layer, reasons },
                    PlanError::NoPlane {
                        layer: layer2,
                        reasons: reasons2,
                    },
                ) => {
                    assert_eq!(layer, layer2);
                    assert!(reasons2.contains(*reasons));
                    assert!(reasons
                        .union(RejectReasons::COMPOSE_BELOW)
                        .contains(*reasons2));
                    assert!(!reasons.contains(RejectReasons::COMPOSE_BELOW));
                }
                (a, b) => assert_eq!(
                    core::mem::discriminant(a),
                    core::mem::discriminant(b),
                    "{a:?} / {b:?}"
                ),
            },
        }
    }
    assert!(rescued > 0, "no frame was rescued");
    assert!(same > 0);
}

/// Test 12 of the note: the part 2 verdict.
#[test]
fn non_lowest_destination_is_never_planned() {
    // L0 is small and not writable, inside L1; L1 is writable and covers
    // the output; L2 is an overlay. One plane: only blending L0 *under* L1
    // and L2 over it could place the frame.
    for (format, blend) in [(ARGB, BlendMode::Premultiplied), (XRGB, BlendMode::Opaque)] {
        let lookup = Lookup(vec![
            (BufferId(1), info(UW, UH, ARGB), BufferFlags::NONE),
            (
                BufferId(2),
                info(W, H, format),
                BufferFlags::ENGINE_WRITABLE,
            ),
            (BufferId(3), info(UW, UH, ARGB), BufferFlags::NONE),
        ]);
        let mut middle = Layer::new(BufferId(2), FULL, FULL, 1);
        middle.blend = blend;
        let l = [
            overlay(BufferId(1), 2, 2, 0),
            middle,
            overlay(BufferId(3), 20, 20, 2),
        ];
        let f = frame(&l);
        let all = LayerMask::ALL;
        let default = no_plane_reasons(plan_with_mask(
            &f,
            &caps(1),
            &lookup,
            SearchLimits::default(),
            all,
            |_| Verdict::Accept,
        ));
        assert!(!default.contains(RejectReasons::COMPOSE_BELOW));
        let opt = no_plane_reasons(plan_with_compose(
            &f,
            &caps(1),
            &lookup,
            SearchLimits::default(),
            all,
            2,
            |_| Verdict::Accept,
        ));
        assert!(opt.contains(RejectReasons::COMPOSE_BELOW), "{opt:?}");
        assert!(opt.contains(RejectReasons::COMPOSE_WRITABLE));
        assert_eq!(opt, default | RejectReasons::COMPOSE_BELOW);
        // With two planes the upper run alone is the plan: L1 is the
        // lowest of its run and L0 gets its own plane.
        let plan = plan_with_compose(
            &f,
            &caps(2),
            &lookup,
            SearchLimits::default(),
            all,
            2,
            |_| Verdict::Accept,
        )
        .unwrap();
        assert_eq!(plan.compositions().len(), 1);
        assert_eq!(plan.compositions()[0].destination_layer(), 1);
    }
    assert_eq!(
        format!("{:?}", RejectReasons::COMPOSE_BELOW),
        "COMPOSE_BELOW"
    );
}
