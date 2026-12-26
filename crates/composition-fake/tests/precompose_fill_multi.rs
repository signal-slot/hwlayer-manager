//! The fill of a spare (`Engine::fill_buffer`,
//! `docs/precomposition-q10-stopped-producer.md`) combined with two
//! compositions per frame (`Engine::set_max_compositions(2)`,
//! `docs/precomposition-q10-multi.md`).
//!
//! Frames have four layers on two planes: a full-output destination `S`
//! with an overlay `U1` over it, and a half-output destination `T` with an
//! overlay `U2` over it. With max 2 the plan has two compositions, `S` and
//! `T` both being filled spares whose producers stopped. Host tests over
//! `FakeBackend` and `HostBlender`; the expected pictures are rendered flat
//! with the same pixel function as the blender, so they check what the
//! engine asks of the blender and its bookkeeping. No trace events are
//! asserted. Nothing here is a hardware result.

use composition_core::{
    BlendError, BlendMode, BlendOp, BufferFlags, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier, OutputCaps,
    OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect,
    Size, SubmissionId, Transform, Zpos, ALPHA_OPAQUE,
};
use composition_fake::{blend_pixel, FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const HW: u32 = W / 2;
const FULL: Rect = Rect::new(0, 0, W, H);
const RIGHT: Rect = Rect::new(HW as i32, 0, HW, H);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const UW: u32 = 12;
const UH: u32 = 8;

/// Full-output spares.
const SA: BufferId = BufferId(1);
const SB: BufferId = BufferId(2);
/// Half-output spares (the right half of the output).
const TA: BufferId = BufferId(3);
const TB: BufferId = BufferId(4);
/// Backgrounds of the two sizes.
const G: BufferId = BufferId(5);
const GH: BufferId = BufferId(6);
/// Overlays.
const U1: BufferId = BufferId(7);
const U2: BufferId = BufferId(8);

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

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..2 {
        caps.planes.push(plane(i + 1, i as i32)).unwrap();
    }
    caps
}

fn background() -> HostImage {
    HostImage::from_fn(W, H, |x, y| {
        0xFF00_0000 | ((x * 3) % 256) << 16 | ((x + y) % 256) << 8 | 0x40
    })
}

fn background_half() -> HostImage {
    HostImage::from_fn(HW, H, |x, y| {
        0xFF00_0000 | ((x * 7 + 5) % 256) | ((y * 3) % 256) << 8 | 0x70 << 16
    })
}

fn junk() -> HostImage {
    HostImage::filled(W, H, 0xFF12_3456)
}

fn junk_half() -> HostImage {
    HostImage::filled(HW, H, 0xFF65_4321)
}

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

struct Rig {
    engine: Engine<FakeBackend>,
    blender: HostBlender,
}

fn rig_with(max: usize) -> Rig {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    engine.set_max_compositions(max);
    let mut blender = HostBlender::new();
    let writable = BufferFlags::ENGINE_WRITABLE;
    for (id, info, flags, image) in [
        (SA, info(W, H, XRGB), writable, junk()),
        (SB, info(W, H, XRGB), writable, junk()),
        (TA, info(HW, H, XRGB), writable, junk_half()),
        (TB, info(HW, H, XRGB), writable, junk_half()),
        (G, info(W, H, XRGB), BufferFlags::NONE, background()),
        (GH, info(HW, H, XRGB), BufferFlags::NONE, background_half()),
        (U1, info(UW, UH, ARGB), BufferFlags::NONE, overlay_image(1)),
        (U2, info(UW, UH, ARGB), BufferFlags::NONE, overlay_image(2)),
    ] {
        engine.register_buffer_with_flags(id, info, flags).unwrap();
        engine.finish_write(id).unwrap();
        blender.set_image(id, image);
    }
    Rig { engine, blender }
}

fn rig() -> Rig {
    rig_with(2)
}

fn overlay_of(buffer: BufferId, x: i32, y: i32) -> Layer {
    let z = if buffer == U1 { 1 } else { 3 };
    let mut layer = Layer::new(buffer, Rect::new(0, 0, UW, UH), Rect::new(x, y, UW, UH), z);
    layer.blend = BlendMode::Premultiplied;
    layer
}

/// `s` (whole output) with `U1` over it, `t` (right half) with `U2` over it.
fn layers(s: BufferId, t: BufferId, x: i32) -> [Layer; 4] {
    [
        Layer::new(s, FULL, FULL, 0),
        overlay_of(U1, x, 6),
        Layer::new(t, Rect::new(0, 0, HW, H), RIGHT, 2),
        overlay_of(U2, RIGHT.x + 8, 20),
    ]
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

fn fill_op(background: BufferId, w: u32, h: u32) -> BlendOp {
    BlendOp {
        src: background,
        src_rect: Rect::new(0, 0, w, h),
        dst_rect: Rect::new(0, 0, w, h),
        alpha: ALPHA_OPAQUE,
        mode: BlendMode::Opaque,
    }
}

impl Rig {
    fn validate(&mut self, layers: &[Layer]) -> Result<Plan, Error> {
        self.engine.validate_with(&frame(layers), mask())
    }

    fn commit(&mut self, layers: &[Layer], plan: &Plan) -> Result<SubmissionId, Error> {
        self.engine
            .commit_with_blender(&frame(layers), plan, Some(&mut self.blender))
    }

    fn present(&mut self, layers: &[Layer]) -> Result<SubmissionId, Error> {
        let plan = self.validate(layers)?;
        self.commit(layers, &plan)
    }

    fn fill(&mut self, spare: BufferId, background: BufferId) -> Result<u32, Error> {
        self.engine
            .fill_buffer(spare, background, Some(&mut self.blender))
    }

    /// Fills both destinations of a frame.
    fn fill_pair(&mut self, s: BufferId, t: BufferId) {
        assert_eq!(self.fill(s, G), Ok(W * H));
        assert_eq!(self.fill(t, GH), Ok(HW * H));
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

    fn state(&self, buffer: BufferId) -> Option<BufferState> {
        self.engine.buffer_state(buffer)
    }

    fn blended(&self, buffer: BufferId) -> Option<bool> {
        self.engine.buffer_blended(buffer)
    }
}

/// `base` with `top` blended over `dest` (in `base`'s pixels).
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

/// What the lower destination must hold: the background with `U1`.
fn flat_s(l: &[Layer; 4]) -> HostImage {
    flat(&background(), &overlay_image(1), l[1].destination, &l[1])
}

/// What the upper destination must hold: its background with `U2`, the
/// overlay's rectangle in the destination's own pixels.
fn flat_t(l: &[Layer; 4]) -> HostImage {
    let d = l[3].destination;
    let local = Rect::new(d.x - RIGHT.x, d.y, d.width, d.height);
    flat(&background_half(), &overlay_image(2), local, &l[3])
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

fn present_err<V>(error: PresentError) -> Result<V, Error> {
    Err(Error::Present(error))
}

// ------------------------------------------------------------------- tests

/// 1. A frame whose destination is a filled spare and that needs two
///    compositions under max 2: both destinations are filled spares, the
///    plan has two compositions, and the blender sees fill, fill, blend,
///    blend with the pictures of the flat render.
#[test]
fn filled_spares_as_destinations_of_two_compositions() {
    let mut r = rig();
    r.fill_pair(SA, TA);
    for spare in [SA, TA] {
        assert_eq!(r.blended(spare), Some(false));
        assert_eq!(r.state(spare), Some(BufferState::Ready));
    }
    assert_eq!(r.image(SA), background());
    assert_eq!(r.image(TA), background_half());
    assert!(r.events().is_empty());

    let l = layers(SA, TA, 4);
    let plan = r.validate(&l).unwrap();
    let [low, high] = plan.compositions() else {
        panic!("two compositions expected: {:?}", plan.compositions());
    };
    assert_eq!((low.destination_layer(), low.sources()[0].layer), (0, 1));
    assert_eq!((high.destination_layer(), high.sources()[0].layer), (2, 3));
    let placed: Vec<usize> = plan.assignments().iter().map(|a| a.layer).collect();
    assert_eq!(placed, [0, 2]);

    let sub = r.commit(&l, &plan).unwrap();
    // Two fills, then the lower destination's blend before the upper's.
    let calls = r.blender.calls();
    assert_eq!(calls.len(), 4);
    assert_eq!(
        (calls[0].dst, calls[0].ops.as_slice()),
        (SA, &[fill_op(G, W, H)][..])
    );
    assert_eq!(
        (calls[1].dst, calls[1].ops.as_slice()),
        (TA, &[fill_op(GH, HW, H)][..])
    );
    assert_eq!((calls[2].dst, calls[2].ops[0].src), (SA, U1));
    assert_eq!((calls[3].dst, calls[3].ops[0].src), (TA, U2));
    assert_eq!(r.image(SA), flat_s(&l));
    assert_eq!(r.image(TA), flat_t(&l));
    assert_eq!(r.blended(SA), Some(true));
    assert_eq!(r.blended(TA), Some(true));
    assert_eq!(r.events(), [released(U1), released(U2)]);
    assert_eq!(r.vsync(), [presented(sub)]);
    assert_eq!(r.state(SA), Some(BufferState::Scanning));
    assert_eq!(r.state(TA), Some(BufferState::Scanning));
    let scan: Vec<BufferId> = r
        .engine
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| p.buffer)
        .collect();
    assert_eq!(scan, [SA, TA]);
}

/// 2. Two spares per destination alternate over several frames while the
///    producers of both destinations stay stopped: each frame fills the pair
///    that is off screen, the overlays move, and the pair on screen keeps
///    its picture until it is released.
#[test]
fn two_spare_pairs_alternate_over_many_frames() {
    let mut r = rig();
    let mut on_screen: Option<([BufferId; 2], SubmissionId)> = None;
    for i in 0..20u32 {
        let (s, t) = if i % 2 == 0 { (SA, TA) } else { (SB, TB) };
        let before = r.calls();
        r.fill_pair(s, t);
        let l = layers(s, t, (i * 5 % (W - UW)) as i32);
        let shown = on_screen.map(|(pair, _)| (pair, r.image(pair[0]), r.image(pair[1])));

        let sub = r.present(&l).unwrap();
        assert_eq!(r.calls(), before + 4);
        assert_eq!(r.events(), [released(U1), released(U2)]);
        assert_eq!(r.image(s), flat_s(&l));
        assert_eq!(r.image(t), flat_t(&l));
        // The pair on screen was not touched while this frame was prepared.
        if let Some((pair, a, b)) = shown {
            assert_eq!((r.image(pair[0]), r.image(pair[1])), (a, b));
        }
        let mut latched = vec![presented(sub)];
        if let Some((pair, _)) = on_screen {
            latched.extend(pair.map(released));
        }
        assert_eq!(r.vsync(), latched);
        on_screen = Some(([s, t], sub));
    }
    assert_eq!(r.engine.backend().commit_count(), 20);
}

/// 3. A fill refused because the spare is still on screen changes nothing:
///    not the picture, the state, the mark, the blender calls, the events.
///    The same holds for a spare submitted but not yet latched.
#[test]
fn fill_of_a_spare_still_on_screen_changes_nothing() {
    let mut r = rig();
    r.fill_pair(SA, TA);
    let l = layers(SA, TA, 4);
    let sub = r.present(&l).unwrap();
    r.events();
    let (sa, ta, calls) = (r.image(SA), r.image(TA), r.calls());

    // Submitted, then scanning: refused both times.
    for round in 0..2 {
        for (spare, background) in [(SA, G), (TA, GH)] {
            assert_eq!(
                r.fill(spare, background),
                present_err(PresentError::BufferInUse(spare))
            );
        }
        let expected = if round == 0 {
            BufferState::Submitted
        } else {
            BufferState::Scanning
        };
        assert_eq!(r.state(SA), Some(expected));
        assert_eq!(r.state(TA), Some(expected));
        assert!(r.events().is_empty());
        if round == 0 {
            assert_eq!(r.vsync(), [presented(sub)]);
        }
    }
    assert_eq!(r.calls(), calls);
    assert_eq!((r.image(SA), r.image(TA)), (sa, ta));
    assert_eq!(r.blended(SA), Some(true));
    assert_eq!(r.blended(TA), Some(true));

    // The other pair is idle: filling it works, and the next frame is made
    // from it.
    r.fill_pair(SB, TB);
    let l2 = layers(SB, TB, 20);
    let sub2 = r.present(&l2).unwrap();
    assert_eq!(r.image(SB), flat_s(&l2));
    assert_eq!(r.image(TB), flat_t(&l2));
    r.events();
    assert_eq!(r.vsync(), [presented(sub2), released(SA), released(TA)]);
    // Only now the first pair may be filled again.
    assert_eq!(r.fill(SA, G), Ok(W * H));
    assert_eq!(r.fill(TA, GH), Ok(HW * H));
}

/// 4. A spoiled spare (the blender failed its fill) is refused as a
///    destination of a two-composition frame until it is refilled, whichever
///    of the two destinations it is; the refusal writes nothing and the
///    frame commits once the spare is refilled.
#[test]
fn spoiled_spare_is_refused_in_a_two_composition_frame_until_refilled() {
    for spoil_upper in [false, true] {
        let mut r = rig();
        let (bad, bad_bg) = if spoil_upper { (TA, GH) } else { (SA, G) };
        r.fill_pair(SB, TB);
        let (s, t) = (SA, TA);
        // The failing one is filled second, so the first fill is intact.
        if spoil_upper {
            assert_eq!(r.fill(s, G), Ok(W * H));
            r.blender.fail_next(BlendError::Platform(-12));
            assert_eq!(
                r.fill(bad, bad_bg),
                Err(Error::Blend(BlendError::Platform(-12)))
            );
        } else {
            r.blender.fail_next(BlendError::Platform(-12));
            assert_eq!(
                r.fill(bad, bad_bg),
                Err(Error::Blend(BlendError::Platform(-12)))
            );
            assert_eq!(r.fill(t, GH), Ok(HW * H));
        }
        assert_eq!(r.blended(bad), Some(true));
        assert_eq!(r.state(bad), Some(BufferState::Ready));
        assert!(r.events().is_empty());

        let l = layers(s, t, 4);
        let calls = r.calls();
        let plan = r.validate(&l).unwrap();
        assert_eq!(plan.compositions().len(), 2);
        assert_eq!(
            r.commit(&l, &plan),
            present_err(PresentError::AlreadyBlended(bad))
        );
        assert_eq!(
            r.present(&l),
            present_err(PresentError::AlreadyBlended(bad))
        );
        // Nothing blended, nothing submitted, no overlay released.
        assert_eq!(r.calls(), calls);
        assert_eq!(r.engine.backend().commit_count(), 0);
        assert!(r.events().is_empty());
        assert_eq!(r.state(U1), Some(BufferState::Ready));
        assert_eq!(r.state(U2), Some(BufferState::Ready));

        // The pair that was filled cleanly still presents.
        let l_ok = layers(SB, TB, 4);
        let sub = r.present(&l_ok).unwrap();
        assert_eq!(r.image(SB), flat_s(&l_ok));
        assert_eq!(r.image(TB), flat_t(&l_ok));
        r.events();
        r.vsync();
        let _ = sub;

        // Refilled, the spoiled spare is usable again.
        assert_eq!(
            r.fill(bad, bad_bg),
            Ok(if spoil_upper { HW * H } else { W * H })
        );
        assert_eq!(r.blended(bad), Some(false));
        r.present(&l).unwrap();
        assert_eq!(r.image(s), flat_s(&l));
        assert_eq!(r.image(t), flat_t(&l));
    }
}

/// 5. Max 1 against max 2 for the same frame: the filled spares do not
///    change the planner's verdict. Max 1 refuses the frame (no blender
///    call, spares stay filled and unmarked); max 2 commits it with the
///    same spares.
#[test]
fn max_one_against_max_two_for_the_same_frame() {
    let l = layers(SA, TA, 4);
    let mut one = rig_with(1);
    one.fill_pair(SA, TA);
    let calls = one.calls();
    assert_eq!(one.engine.max_compositions(), 1);
    let refused = one.validate(&l);
    assert!(
        matches!(refused, Err(Error::Plan(PlanError::NoPlane { .. }))),
        "{refused:?}"
    );
    assert!(matches!(
        one.present(&l),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    assert_eq!(one.calls(), calls);
    assert_eq!(one.engine.backend().commit_count(), 0);
    for spare in [SA, TA] {
        assert_eq!(one.blended(spare), Some(false));
        assert_eq!(one.state(spare), Some(BufferState::Ready));
    }
    assert!(one.events().is_empty());
    // One composition is enough for a frame without the upper run, and
    // blends into the filled lower spare only.
    let lower = [l[0], l[1], l[2]];
    let plan = one.validate(&lower).unwrap();
    assert_eq!(plan.compositions().len(), 1);

    // The same engine opted in to 2 takes the same frame with the same
    // spares, already filled.
    one.engine.set_max_compositions(2);
    let plan = one.validate(&l).unwrap();
    assert_eq!(plan.compositions().len(), 2);
    let sub = one.commit(&l, &plan).unwrap();
    assert_eq!(one.calls(), calls + 2);
    assert_eq!(one.image(SA), flat_s(&l));
    assert_eq!(one.image(TA), flat_t(&l));
    assert_eq!(one.events(), [released(U1), released(U2)]);
    assert_eq!(one.vsync(), [presented(sub)]);

    // Back to 1: the next frame is refused again, whatever the spares hold.
    one.engine.set_max_compositions(1);
    one.fill_pair(SB, TB);
    assert!(matches!(
        one.validate(&layers(SB, TB, 8)),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    assert_eq!(one.image(SB), background());

    // A fresh max-2 engine gives the same result as the opted-in one.
    let mut two = rig();
    two.fill_pair(SA, TA);
    two.present(&l).unwrap();
    assert_eq!(two.image(SA), one.image(SA));
    assert_eq!(two.image(TA), one.image(TA));
}
