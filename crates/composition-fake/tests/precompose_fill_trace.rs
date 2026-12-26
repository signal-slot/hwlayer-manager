//! The trace entry of [`Engine::fill_buffer`]: [`TraceEvent::Fill`]
//! (`docs/precomposition-q10-stopped-producer.md`, §5, Option 2a).
//!
//! * A client that fills a spare, validates a frame with it as the
//!   destination and commits sees `Fill`, then the validation's entries,
//!   then `Compose` and `Commit`.
//! * The entry is recorded through the trace sink only: nothing with
//!   [`NoTrace`] (the default) or with a sink whose `enabled` is `false`,
//!   and the results and pixels are the same with or without a trace.
//! * Refusals are traced too, with their error and no blend time, as are
//!   blender failures; `blend_time` is set when the blender ran and the
//!   client set a clock.
//!
//! Host tests over `FakeBackend` and the recording `HostBlender`. Nothing
//! here is a hardware result.

use composition_core::{
    BlendError, BlendMode, BufferFlags, BufferId, BufferInfo, Capabilities, Engine, Error,
    FormatModifier, Frame, Layer, LayerMask, Modifier, NoTrace, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Trace, TraceEvent,
    Transform, Zpos,
};
use composition_fake::{FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const FULL: Rect = Rect::new(0, 0, W, H);
const UW: u32 = 16;
const UH: u32 = 8;

/// The usual destination, engine-writable.
const D: BufferId = BufferId(1);
/// The overlay's buffer.
const U: BufferId = BufferId(2);
/// Two spares, engine-writable, full output.
const SA: BufferId = BufferId(3);
const SB: BufferId = BufferId(4);
/// The background the spares are filled from.
const G: BufferId = BufferId(5);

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
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        plane_alpha: true,
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    for format in [PixelFormat::XRGB8888, PixelFormat::ARGB8888] {
        plane.formats.push(FormatModifier::linear(format)).unwrap();
    }
    caps.planes.push(plane).unwrap();
    caps
}

/// One owned trace entry: its kind, and for `Fill` its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Fill {
        at: u64,
        spare: BufferId,
        background: BufferId,
        result: Result<u32, Error>,
        blend_time: Option<u64>,
    },
    Check,
    Validate,
    Compose(SubmissionId),
    Commit(Result<SubmissionId, Error>),
    Released(BufferId),
    Other,
}

/// A `Vec` sink, keeping every entry.
#[derive(Default)]
struct Rec(Vec<Ev>);

impl Trace for Rec {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        self.0.push(match event {
            TraceEvent::Fill {
                spare,
                background,
                result,
                blend_time,
            } => Ev::Fill {
                at,
                spare,
                background,
                result,
                blend_time,
            },
            TraceEvent::Check { .. } => Ev::Check,
            TraceEvent::Validate { .. } => Ev::Validate,
            TraceEvent::Compose { submission, .. } => Ev::Compose(submission),
            TraceEvent::Commit { result, .. } => Ev::Commit(result),
            TraceEvent::Released { buffer, .. } => Ev::Released(buffer),
            _ => Ev::Other,
        });
    }
}

/// A sink that is attached but switched off: the engine must not call
/// `record` at all.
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

struct Rig<T: Trace> {
    engine: Engine<FakeBackend, T>,
    blender: HostBlender,
}

fn info(w: u32, h: u32, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(w, h),
        format,
        modifier: Modifier::LINEAR,
    }
}

fn overlay() -> HostImage {
    HostImage::from_fn(UW, UH, |x, y| {
        let a = (x * 17 + y * 3) % 256;
        a << 24 | ((x * 9 * a) / 255) << 16 | ((y * 31 * a / 255) % 256) << 8
    })
}

fn rig<T: Trace>(trace: T) -> Rig<T> {
    let mut engine = Engine::new(FakeBackend::new(caps())).with_trace(trace);
    let mut blender = HostBlender::new();
    let full = info(W, H, PixelFormat::XRGB8888);
    let writable = BufferFlags::ENGINE_WRITABLE;
    for (id, info, flags, image) in [
        (D, full, writable, HostImage::filled(W, H, 0xFF20_3040)),
        (
            U,
            info(UW, UH, PixelFormat::ARGB8888),
            BufferFlags::NONE,
            overlay(),
        ),
        (SA, full, writable, HostImage::filled(W, H, 0xFF12_3456)),
        (SB, full, writable, HostImage::filled(W, H, 0xFF65_4321)),
        (
            G,
            full,
            BufferFlags::NONE,
            HostImage::from_fn(W, H, |x, y| 0xFF00_0000 | (x % 256) << 16 | (y % 256) << 8),
        ),
    ] {
        engine.register_buffer_with_flags(id, info, flags).unwrap();
        engine.finish_write(id).unwrap();
        blender.set_image(id, image);
    }
    Rig { engine, blender }
}

fn layers(d: BufferId) -> [Layer; 2] {
    let mut top = Layer::new(U, Rect::new(0, 0, UW, UH), Rect::new(8, 4, UW, UH), 1);
    top.blend = BlendMode::Premultiplied;
    [Layer::new(d, FULL, FULL, 0), top]
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

impl<T: Trace> Rig<T> {
    fn fill(&mut self, spare: BufferId, background: BufferId) -> Result<u32, Error> {
        self.engine
            .fill_buffer(spare, background, Some(&mut self.blender))
    }

    /// Validates and commits the frame with `d` as the destination.
    fn present(&mut self, d: BufferId) -> Result<SubmissionId, Error> {
        let l = layers(d);
        let plan = self
            .engine
            .validate_with(&frame(&l), LayerMask::EMPTY.with(1))?;
        assert!(plan.composition().is_some());
        self.engine
            .commit_with_blender(&frame(&l), &plan, Some(&mut self.blender))
    }
}

impl Rig<Rec> {
    fn trace(&mut self) -> Vec<Ev> {
        std::mem::take(&mut self.engine.trace_mut().0)
    }
}

fn filled(at: u64, spare: BufferId, result: Result<u32, Error>, blend_time: Option<u64>) -> Ev {
    Ev::Fill {
        at,
        spare,
        background: G,
        result,
        blend_time,
    }
}

/// Fill, validate, commit: `Fill` comes first, then the validation's
/// `Check` and `Validate`, then the overlay's release, `Compose` and
/// `Commit`, each once.
#[test]
fn fill_then_validate_then_commit_traces_fill_compose_commit_in_order() {
    let mut r = rig(Rec::default());
    assert_eq!(r.fill(SA, G), Ok(W * H));
    let sub = r.present(SA).unwrap();
    assert_eq!(
        r.trace(),
        [
            filled(0, SA, Ok(W * H), None),
            Ev::Check,
            Ev::Validate,
            Ev::Released(U),
            Ev::Compose(sub),
            Ev::Commit(Ok(sub)),
        ]
    );

    // The second frame, into the other spare, traces the same order.
    r.engine.backend_mut().vsync();
    while r.engine.poll_event().unwrap().is_some() {}
    r.trace();
    assert_eq!(r.fill(SB, G), Ok(W * H));
    let sub = r.present(SB).unwrap();
    let kinds: Vec<Ev> = r
        .trace()
        .into_iter()
        .filter(|e| matches!(e, Ev::Fill { .. } | Ev::Compose(_) | Ev::Commit(_)))
        .collect();
    assert_eq!(
        kinds,
        [
            filled(0, SB, Ok(W * H), None),
            Ev::Compose(sub),
            Ev::Commit(Ok(sub)),
        ]
    );
}

/// With a clock set, the entry carries the time and a blend time; without
/// one, the blend time is `None` (as for `Compose`).
#[test]
fn fill_entry_carries_the_time_and_a_blend_time_once_a_clock_is_set() {
    let mut r = rig(Rec::default());
    assert_eq!(r.fill(SA, G), Ok(W * H));
    assert_eq!(r.trace(), [filled(0, SA, Ok(W * H), None)]);

    r.engine.advance_time(1_000);
    assert_eq!(r.fill(SB, G), Ok(W * H));
    // The host blender cannot move the engine's clock: the blend took no
    // time in the unit of `advance_time`.
    assert_eq!(r.trace(), [filled(1_000, SB, Ok(W * H), Some(0))]);
}

/// Refusals are traced: one `Fill` entry each, with the error the call
/// returned and no blend time, since the blender was not called. A blender
/// failure is traced with its error and, with a clock, a blend time.
#[test]
fn refusals_and_failures_are_traced_with_their_error() {
    let mut r = rig(Rec::default());
    r.engine.advance_time(7);
    let refusals: [(BufferId, BufferId, Error); 5] = [
        (SA, SA, Error::Present(PresentError::DuplicateBuffer(SA))),
        (
            BufferId(99),
            G,
            Error::Present(PresentError::UnknownBuffer(BufferId(99))),
        ),
        // G has no flag: the engine may not write it.
        (G, SA, Error::Present(PresentError::BufferNotWritable(G))),
        // The overlay is smaller than the spare.
        (SA, U, Error::Blend(BlendError::Unsupported)),
        (SB, G, Error::Blend(BlendError::NoBlender)),
    ];
    for (spare, background, error) in refusals {
        let result = if error == Error::Blend(BlendError::NoBlender) {
            r.engine.fill_buffer(spare, background, None)
        } else {
            r.fill(spare, background)
        };
        assert_eq!(result, Err(error));
        assert_eq!(
            r.trace(),
            [Ev::Fill {
                at: 7,
                spare,
                background,
                result: Err(error),
                blend_time: None,
            }]
        );
    }
    assert!(r.blender.calls().is_empty());

    r.blender.fail_next(BlendError::Platform(-12));
    let failed = Err(Error::Blend(BlendError::Platform(-12)));
    assert_eq!(r.fill(SA, G), failed);
    assert_eq!(r.trace(), [filled(7, SA, failed, Some(0))]);

    // A spare on screen cannot be filled: refused, traced.
    assert_eq!(r.fill(SB, G), Ok(W * H));
    r.present(SB).unwrap();
    r.trace();
    let in_use = Err(Error::Present(PresentError::BufferInUse(SB)));
    assert_eq!(r.fill(SB, G), in_use);
    assert_eq!(r.trace(), [filled(7, SB, in_use, None)]);
}

/// Tracing off: neither [`NoTrace`] nor an attached sink whose `enabled` is
/// `false` gets an entry, for a fill, a refusal or a failure; the results
/// and the pixels are those of the traced engine.
#[test]
fn nothing_is_recorded_with_tracing_off() {
    fn run<T: Trace>(r: &mut Rig<T>) -> Vec<Result<u32, Error>> {
        r.engine.advance_time(3);
        let mut results = vec![r.fill(SA, G), r.fill(SA, SA)];
        results.push(r.engine.fill_buffer(SB, G, None));
        r.blender.fail_next(BlendError::Platform(-5));
        results.push(r.fill(SB, G));
        results.push(r.fill(SB, G));
        results.push(r.present(SA).map(|s| s.0 as u32));
        results
    }

    let mut traced = rig(Rec::default());
    let expected = run(&mut traced);
    assert_eq!(
        traced
            .trace()
            .iter()
            .filter(|e| matches!(e, Ev::Fill { .. }))
            .count(),
        5
    );

    let mut off = rig(Off::default());
    assert_eq!(run(&mut off), expected);
    assert_eq!(off.engine.trace_mut().0, 0, "a disabled sink was called");
    assert_eq!(off.blender.calls(), traced.blender.calls());
    for b in [SA, SB] {
        assert_eq!(off.blender.image(b), traced.blender.image(b));
    }

    let mut none = rig(NoTrace);
    assert_eq!(run(&mut none), expected);
    assert_eq!(none.blender.calls(), traced.blender.calls());
    for b in [SA, SB] {
        assert_eq!(none.blender.image(b), traced.blender.image(b));
    }
}
