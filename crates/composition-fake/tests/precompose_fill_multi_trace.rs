//! Trace order of a fill and a commit with two compositions per frame
//! (`Engine::set_max_compositions(2)`, `TraceEvent::Fill`).
//!
//! * `Fill` of both destinations comes first, then one `Compose` per
//!   composition (lower destination first), then `Commit`.
//! * The `Fill` entry carries the spare, the background and the pixel count.
//! * A fill in the next frame has its own entry before that frame's
//!   `Compose` entries.
//! * With tracing off nothing is recorded.
//!
//! Host tests over `FakeBackend` and `HostBlender`. Nothing here is a
//! hardware result.

use composition_core::{
    BlendMode, BufferFlags, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier,
    Frame, Layer, LayerMask, Modifier, NoTrace, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, Rect, Size, SubmissionId, Trace, TraceEvent, Transform, Zpos,
};
use composition_fake::{FakeBackend, HostBlender, HostImage};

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

struct Rig<T: Trace> {
    engine: Engine<FakeBackend, T>,
    blender: HostBlender,
}

fn rig_with<T: Trace>(max: usize, trace: T) -> Rig<T> {
    let mut engine = Engine::new(FakeBackend::new(caps())).with_trace(trace);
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

fn rig<T: Trace>(trace: T) -> Rig<T> {
    rig_with(2, trace)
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

/// One owned trace entry of the kinds under test.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Fill {
        spare: BufferId,
        background: BufferId,
        result: Result<u32, Error>,
    },
    Compose(SubmissionId),
    Commit(Result<SubmissionId, Error>),
}

/// A `Vec` sink keeping the entries of the kinds under test.
#[derive(Default)]
struct Rec(Vec<Ev>);

impl Trace for Rec {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        match event {
            TraceEvent::Fill {
                spare,
                background,
                result,
                ..
            } => self.0.push(Ev::Fill {
                spare,
                background,
                result,
            }),
            TraceEvent::Compose { submission, .. } => self.0.push(Ev::Compose(submission)),
            TraceEvent::Commit { result, .. } => self.0.push(Ev::Commit(result)),
            _ => {}
        }
    }
}

/// An attached sink that is switched off: `record` must never be called.
#[derive(Default)]
struct Off(usize);

impl Trace for Off {
    fn enabled(&self) -> bool {
        false
    }

    fn record(&mut self, _at: u64, _event: TraceEvent<'_>) {
        self.0 += 1;
    }
}

fn fill_ev(spare: BufferId, background: BufferId, pixels: u32) -> Ev {
    Ev::Fill {
        spare,
        background,
        result: Ok(pixels),
    }
}

impl<T: Trace> Rig<T> {
    fn fill(&mut self, spare: BufferId, background: BufferId) -> Result<u32, Error> {
        self.engine
            .fill_buffer(spare, background, Some(&mut self.blender))
    }

    fn present(&mut self, layers: &[Layer]) -> Result<SubmissionId, Error> {
        let plan = self.engine.validate_with(&frame(layers), mask())?;
        assert_eq!(plan.compositions().len(), 2);
        self.engine
            .commit_with_blender(&frame(layers), &plan, Some(&mut self.blender))
    }

    fn next_frame(&mut self) {
        self.engine.backend_mut().vsync();
        while self.engine.poll_event().unwrap().is_some() {}
    }
}

impl Rig<Rec> {
    fn trace(&mut self) -> Vec<Ev> {
        std::mem::take(&mut self.engine.trace_mut().0)
    }
}

/// Fill both destinations, commit the two-composition frame: both `Fill`
/// entries, then two `Compose` entries, then `Commit`.
#[test]
fn fill_then_two_composes_then_commit() {
    let mut r = rig(Rec::default());
    assert_eq!(r.fill(SA, G), Ok(W * H));
    assert_eq!(r.fill(TA, GH), Ok(HW * H));
    let sub = r.present(&layers(SA, TA, 4)).unwrap();
    let trace = r.trace();
    assert_eq!(trace.len(), 5, "{trace:?}");
    assert_eq!(trace[0], fill_ev(SA, G, W * H));
    assert_eq!(trace[1], fill_ev(TA, GH, HW * H));
    // One Compose per composition, both of this submission.
    assert_eq!(trace[2], Ev::Compose(sub));
    assert_eq!(trace[3], Ev::Compose(sub));
    assert_eq!(trace[4], Ev::Commit(Ok(sub)));
}

/// The entry names the spare and the background and counts the pixels of
/// the spare (the two spares differ in size).
#[test]
fn fill_entry_matches_the_fill() {
    let mut r = rig(Rec::default());
    let full = r.fill(SB, G).unwrap();
    let half = r.fill(TB, GH).unwrap();
    assert_eq!((full, half), (W * H, HW * H));
    assert_eq!(r.trace(), [fill_ev(SB, G, full), fill_ev(TB, GH, half)]);
}

/// A second frame with the other spares: its fills come before its own
/// `Compose` entries, after the first frame's `Commit`.
#[test]
fn next_frame_fill_precedes_its_composes() {
    let mut r = rig(Rec::default());
    r.fill(SA, G).unwrap();
    r.fill(TA, GH).unwrap();
    let first = r.present(&layers(SA, TA, 4)).unwrap();
    r.next_frame();
    r.next_frame();
    r.trace();

    r.fill(SB, G).unwrap();
    r.fill(TB, GH).unwrap();
    let second = r.present(&layers(SB, TB, 6)).unwrap();
    assert_ne!(first, second);
    assert_eq!(
        r.trace(),
        [
            fill_ev(SB, G, W * H),
            fill_ev(TB, GH, HW * H),
            Ev::Compose(second),
            Ev::Compose(second),
            Ev::Commit(Ok(second)),
        ]
    );
}

/// Tracing off: `NoTrace` and a disabled sink record nothing, and the
/// results and pictures are those of the traced engine.
#[test]
fn nothing_is_recorded_with_tracing_off() {
    fn run<T: Trace>(r: &mut Rig<T>) -> SubmissionId {
        r.fill(SA, G).unwrap();
        r.fill(TA, GH).unwrap();
        r.present(&layers(SA, TA, 4)).unwrap()
    }

    let mut traced = rig(Rec::default());
    let expected = run(&mut traced);
    assert_eq!(traced.trace().len(), 5);

    let mut off = rig(Off::default());
    assert_eq!(run(&mut off), expected);
    assert_eq!(off.engine.trace_mut().0, 0, "a disabled sink was called");
    assert_eq!(off.blender.calls(), traced.blender.calls());

    let mut none = rig(NoTrace);
    assert_eq!(run(&mut none), expected);
    for b in [SA, TA] {
        assert_eq!(none.blender.image(b), traced.blender.image(b));
        assert_eq!(off.blender.image(b), traced.blender.image(b));
    }
}
