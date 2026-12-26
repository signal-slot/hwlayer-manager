//! The second blend of a two-composition frame fails
//! (`docs/precomposition-q10-multi.md`, §1.5 steps 3-4 and test 4), with
//! ordinary destinations and with filled spares
//! (`docs/precomposition-q10-stopped-producer.md`).
//!
//! The blender fails on its N-th call. The first destination keeps its
//! key (blended), the second is spoiled (blended), nothing is submitted,
//! and the sources of both blends are released once. The same plan is then
//! refused with `AlreadyBlended` for the spoiled destination, writing
//! nothing; once that destination is redrawn or filled again, the same
//! frame commits and only it is blended. Host tests over `FakeBackend` and
//! `HostBlender`; no trace events are asserted. Nothing here is a hardware
//! result.

use composition_core::{
    BlendError, BlendMode, BlendOp, Blender, BufferFlags, BufferId, BufferInfo, BufferState,
    Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect,
    Size, SubmissionId, Transform, Zpos,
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

/// A [`HostBlender`] that fails on its `fail_at`-th call (counted from 1
/// over every call it gets, fills included) with a platform error, after
/// the host blender wrote the first operation of that call.
struct FailNth {
    host: HostBlender,
    count: usize,
    fail_at: Option<usize>,
}

impl Blender for FailNth {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        self.count += 1;
        if self.fail_at == Some(self.count) {
            self.host.fail_next(BlendError::Platform(-5));
        }
        self.host.blend(dst, ops)
    }
}

struct Rig {
    engine: Engine<FakeBackend>,
    blender: FailNth,
}

fn rig_with(max: usize) -> Rig {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    engine.set_max_compositions(max);
    let mut host = HostBlender::new();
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
        host.set_image(id, image);
    }
    Rig {
        engine,
        blender: FailNth {
            host,
            count: 0,
            fail_at: None,
        },
    }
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

impl Rig {
    fn validate(&mut self, layers: &[Layer]) -> Result<Plan, Error> {
        self.engine.validate_with(&frame(layers), mask())
    }

    fn commit(&mut self, layers: &[Layer], plan: &Plan) -> Result<SubmissionId, Error> {
        self.engine
            .commit_with_blender(&frame(layers), plan, Some(&mut self.blender))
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
        self.blender.host.image(buffer).unwrap().clone()
    }

    fn calls(&self) -> usize {
        self.blender.host.calls().len()
    }

    fn events(&mut self) -> Vec<DisplayEvent> {
        std::iter::from_fn(|| self.engine.poll_event().unwrap()).collect()
    }

    fn state(&self, buffer: BufferId) -> Option<BufferState> {
        self.engine.buffer_state(buffer)
    }

    fn blended(&self, buffer: BufferId) -> Option<bool> {
        self.engine.buffer_blended(buffer)
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn blend_err<V>() -> Result<V, Error> {
    Err(Error::Blend(BlendError::Platform(-5)))
}

fn already<V>(buffer: BufferId) -> Result<V, Error> {
    Err(Error::Present(PresentError::AlreadyBlended(buffer)))
}

impl Rig {
    fn redraw(&mut self, buffer: BufferId, image: HostImage) {
        self.engine.begin_write(buffer).unwrap();
        self.blender.host.set_image(buffer, image);
        self.engine.finish_write(buffer).unwrap();
    }

    /// Commits `plan` with the second blend failing and pins the state after
    /// it, for destinations `s` and `t`.
    fn check_failed_frame(&mut self, l: &[Layer; 4], plan: &Plan, s: BufferId, t: BufferId) {
        let before = self.calls();
        assert_eq!(self.commit(l, plan), blend_err());
        let calls = self.blender.host.calls();
        let ran: Vec<BufferId> = calls[before..].iter().map(|c| c.dst).collect();
        assert_eq!(ran, [s, t]);
        assert_eq!(calls[before + 1].result, Err(BlendError::Platform(-5)));
        // The first destination holds its composition and its key.
        assert_eq!(self.blended(s), Some(true));
        // The second is spoiled: it reads as blended.
        assert_eq!(self.blended(t), Some(true));
        assert_eq!(self.state(s), Some(BufferState::Ready));
        assert_eq!(self.state(t), Some(BufferState::Ready));
        // Nothing was submitted.
        assert_eq!(self.engine.backend().commit_count(), 0);
        assert_eq!(self.engine.backend().pending(OUT), None);
        // Both blends ran: both overlays are released, once, in order.
        assert_eq!(self.events(), [released(U1), released(U2)]);
        assert_eq!(self.state(U1), Some(BufferState::Ready));
        assert_eq!(self.state(U2), Some(BufferState::Ready));

        // The same plan again: refused for the spoiled destination, and
        // nothing is written.
        let after = self.calls();
        assert_eq!(self.commit(l, plan), already(t));
        assert_eq!(self.calls(), after);
        assert!(self.events().is_empty());
        assert_eq!(self.engine.backend().commit_count(), 0);
        // So is a fresh validation of the same frame.
        let again = self.validate(l).unwrap();
        assert_eq!(self.commit(l, &again), already(t));
        assert_eq!(self.calls(), after);
    }
}

fn flat_s(l: &[Layer; 4]) -> HostImage {
    flat(&background(), &overlay_image(1), l[1].destination, &l[1])
}

fn flat_t(l: &[Layer; 4]) -> HostImage {
    let d = l[3].destination;
    let local = Rect::new(d.x - RIGHT.x, d.y, d.width, d.height);
    flat(&background_half(), &overlay_image(2), local, &l[3])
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

/// Ordinary destinations: the producers drew `SA` and `TA` with their
/// backgrounds. The second blend of the frame fails; the producer of the
/// spoiled `TA` redraws it and the same frame commits, blending `TA` only.
#[test]
fn second_blend_failure_then_redraw_of_the_second_destination() {
    let mut r = rig();
    r.redraw(SA, background());
    r.redraw(TA, background_half());
    let l = layers(SA, TA, 4);
    let plan = r.validate(&l).unwrap();
    assert_eq!(plan.compositions().len(), 2);
    r.blender.fail_at = Some(2);
    r.check_failed_frame(&l, &plan, SA, TA);
    // SA was composed before the failure.
    assert_eq!(r.image(SA), flat_s(&l));

    r.redraw(TA, background_half());
    assert_eq!(r.blended(TA), Some(false));
    assert_eq!(r.blended(SA), Some(true));
    let plan = r.validate(&l).unwrap();
    let before = r.calls();
    let sub = r.commit(&l, &plan).unwrap();
    // Only TA is blended: SA still holds this very composition.
    let calls = r.blender.host.calls();
    assert_eq!(calls.len(), before + 1);
    assert_eq!((calls[before].dst, calls[before].ops[0].src), (TA, U2));
    assert_eq!(r.events(), [released(U2)]);
    assert_eq!(r.image(SA), flat_s(&l));
    assert_eq!(r.image(TA), flat_t(&l));
    assert_eq!(r.engine.backend().pending(OUT), Some(sub));
    assert_eq!(r.engine.backend().commit_count(), 1);
}

/// Ordinary destinations: the producer redraws the first destination too,
/// so that both are blended again by the next frame.
#[test]
fn second_blend_failure_then_redraw_of_both_destinations() {
    let mut r = rig();
    r.redraw(SA, background());
    r.redraw(TA, background_half());
    let l = layers(SA, TA, 4);
    let plan = r.validate(&l).unwrap();
    r.blender.fail_at = Some(2);
    r.check_failed_frame(&l, &plan, SA, TA);

    r.redraw(SA, background());
    r.redraw(TA, background_half());
    let plan = r.validate(&l).unwrap();
    let before = r.calls();
    r.commit(&l, &plan).unwrap();
    let dsts: Vec<BufferId> = r.blender.host.calls()[before..]
        .iter()
        .map(|c| c.dst)
        .collect();
    assert_eq!(dsts, [SA, TA]);
    assert_eq!(r.events(), [released(U1), released(U2)]);
    assert_eq!(r.image(SA), flat_s(&l));
    assert_eq!(r.image(TA), flat_t(&l));
}

/// Filled spares as both destinations: the second blend (the fourth call
/// of the blender, after two fills) fails. A fill of the spoiled spare
/// makes the same frame commit, blending it only.
#[test]
fn second_blend_failure_with_filled_spares_then_refill() {
    let mut r = rig();
    r.fill_pair(SA, TA);
    r.blender.fail_at = Some(4);
    let l = layers(SA, TA, 4);
    let plan = r.validate(&l).unwrap();
    assert_eq!(plan.compositions().len(), 2);
    r.check_failed_frame(&l, &plan, SA, TA);
    assert_eq!(r.image(SA), flat_s(&l));

    // The spoiled spare is filled again; the other still holds its key.
    assert_eq!(r.fill(TA, GH), Ok(HW * H));
    assert_eq!(r.blended(TA), Some(false));
    assert_eq!(r.blended(SA), Some(true));
    assert_eq!(r.image(TA), background_half());
    let plan = r.validate(&l).unwrap();
    let before = r.calls();
    let sub = r.commit(&l, &plan).unwrap();
    let calls = r.blender.host.calls();
    assert_eq!(calls.len(), before + 1);
    assert_eq!((calls[before].dst, calls[before].ops[0].src), (TA, U2));
    assert_eq!(r.events(), [released(U2)]);
    assert_eq!(r.image(SA), flat_s(&l));
    assert_eq!(r.image(TA), flat_t(&l));
    assert_eq!(r.engine.backend().pending(OUT), Some(sub));
}

/// Filled spares: after the failure the client moves to the other pair of
/// spares, fills them and presents the frame with them. The failed pair
/// stays blended and is refused until filled again.
#[test]
fn second_blend_failure_with_filled_spares_then_other_pair() {
    let mut r = rig();
    r.fill_pair(SA, TA);
    r.blender.fail_at = Some(4);
    let l = layers(SA, TA, 4);
    let plan = r.validate(&l).unwrap();
    r.check_failed_frame(&l, &plan, SA, TA);

    r.fill_pair(SB, TB);
    let l2 = layers(SB, TB, 4);
    let plan = r.validate(&l2).unwrap();
    assert_eq!(plan.compositions().len(), 2);
    let before = r.calls();
    let sub = r.commit(&l2, &plan).unwrap();
    let dsts: Vec<BufferId> = r.blender.host.calls()[before..]
        .iter()
        .map(|c| c.dst)
        .collect();
    assert_eq!(dsts, [SB, TB]);
    assert_eq!(r.image(SB), flat_s(&l2));
    assert_eq!(r.image(TB), flat_t(&l2));
    assert_eq!(r.engine.backend().pending(OUT), Some(sub));
    // The failed pair is still refused as destinations.
    assert_eq!(r.blended(TA), Some(true));
}
