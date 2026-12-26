//! Every refusal of [`Engine::fill_buffer`] is traced, once, and changes
//! nothing (`docs/precomposition-q10-stopped-producer.md`, §5, Option 2a).
//!
//! `precompose_fill_trace.rs` covers `DuplicateBuffer`, an unknown spare,
//! `BufferNotWritable`, a size mismatch, `NoBlender` and `BufferInUse`. This
//! file adds the rest of what `fill_buffer` can return before the blender
//! runs: an unknown background, a spare or background still writable or
//! with a pending or failed readiness token (`BufferNotReady`),
//! and the order in which the checks apply. For each, exactly one `Fill`
//! entry is recorded, with the error returned, no blend time, and the time
//! last given to `advance_time`; the buffer states, blended flags, blender
//! calls and pixels are as before.
//!
//! Host tests over `FakeBackend` and `HostBlender`. Nothing here is a
//! hardware result.

use composition_core::{
    BlendMode, BufferFlags, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadyToken, Size, Trace, TraceEvent, Transform, Zpos,
};
use composition_fake::{FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const NOW: u64 = 4_321;

/// Engine-writable spares and the plain background.
const SA: BufferId = BufferId(3);
const SB: BufferId = BufferId(4);
const G: BufferId = BufferId(5);
const GONE: BufferId = BufferId(99);
const GONE2: BufferId = BufferId(98);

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
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

/// One `Fill` entry: time, spare, background, result, blend time.
type Fill = (u64, BufferId, BufferId, Result<u32, Error>, Option<u64>);

#[derive(Default)]
struct Rec {
    fills: Vec<Fill>,
    others: usize,
}

impl Trace for Rec {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        match event {
            TraceEvent::Fill {
                spare,
                background,
                result,
                blend_time,
            } => self.fills.push((at, spare, background, result, blend_time)),
            _ => self.others += 1,
        }
    }
}

struct Rig {
    engine: Engine<FakeBackend, Rec>,
    blender: HostBlender,
}

const BUFFERS: [BufferId; 3] = [SA, SB, G];

fn rig() -> Rig {
    let mut engine = Engine::new(FakeBackend::new(caps())).with_trace(Rec::default());
    let mut blender = HostBlender::new();
    let info = BufferInfo {
        size: Size::new(W, H),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    for (id, flags, colour) in [
        (SA, BufferFlags::ENGINE_WRITABLE, 0xFF12_3456),
        (SB, BufferFlags::ENGINE_WRITABLE, 0xFF65_4321),
        (G, BufferFlags::NONE, 0xFF00_FF00),
    ] {
        engine.register_buffer_with_flags(id, info, flags).unwrap();
        engine.finish_write(id).unwrap();
        blender.set_image(id, HostImage::filled(W, H, colour));
    }
    engine.advance_time(NOW);
    Rig { engine, blender }
}

type Snapshot = Vec<(
    Option<composition_core::BufferState>,
    Option<bool>,
    Option<composition_core::ReadinessState>,
    Option<HostImage>,
)>;

impl Rig {
    fn snapshot(&self) -> Snapshot {
        BUFFERS
            .iter()
            .map(|&b| {
                (
                    self.engine.buffer_state(b),
                    self.engine.buffer_blended(b),
                    self.engine.readiness(b),
                    self.blender.image(b).cloned(),
                )
            })
            .collect()
    }

    /// Fills, expecting the refusal `error`: one traced entry, no blend
    /// time, at `NOW`; nothing changed, the blender was not called.
    fn refused(&mut self, spare: BufferId, background: BufferId, error: PresentError) {
        let before = self.snapshot();
        let calls = self.blender.calls().len();
        let others = self.engine.trace_mut().others;
        self.engine.trace_mut().fills.clear();
        let result = self
            .engine
            .fill_buffer(spare, background, Some(&mut self.blender));
        let error = Error::Present(error);
        assert_eq!(result, Err(error));
        assert_eq!(
            self.engine.trace_mut().fills,
            [(NOW, spare, background, Err(error), None)]
        );
        assert_eq!(self.engine.trace_mut().others, others, "only Fill recorded");
        assert_eq!(self.blender.calls().len(), calls, "blender was called");
        assert_eq!(self.snapshot(), before, "state changed by a refusal");
    }
}

/// The background is not registered.
#[test]
fn unknown_background_is_traced_and_changes_nothing() {
    let mut r = rig();
    r.refused(SA, GONE, PresentError::UnknownBuffer(GONE));
}

/// With both unknown, the spare is the one reported; with a spare equal to
/// an unknown background, the unknown buffer is reported, not a duplicate.
#[test]
fn unknown_buffers_are_reported_in_check_order() {
    let mut r = rig();
    r.refused(GONE, GONE2, PresentError::UnknownBuffer(GONE));
    r.refused(GONE, GONE, PresentError::UnknownBuffer(GONE));
    // A known spare as its own background is a duplicate.
    r.refused(G, G, PresentError::DuplicateBuffer(G));
}

/// Writability is checked before the spare's state: a plain background used
/// as a spare is `BufferNotWritable` even while it is not ready.
#[test]
fn not_writable_comes_before_not_ready() {
    let mut r = rig();
    r.engine.begin_write(G).unwrap();
    r.refused(G, SA, PresentError::BufferNotWritable(G));
}

/// A spare whose producer has begun a write is not ready.
#[test]
fn spare_being_written_is_not_ready() {
    let mut r = rig();
    r.engine.begin_write(SA).unwrap();
    r.refused(SA, G, PresentError::BufferNotReady(SA));
}

/// A spare finished with a token that has not signalled is not ready; nor
/// is one whose token failed.
#[test]
fn spare_with_pending_or_failed_token_is_not_ready() {
    let mut r = rig();
    r.engine.begin_write(SA).unwrap();
    r.engine.finish_write_pending(SA, ReadyToken(7)).unwrap();
    r.refused(SA, G, PresentError::BufferNotReady(SA));

    r.engine.begin_write(SB).unwrap();
    r.engine.finish_write_pending(SB, ReadyToken(8)).unwrap();
    r.engine.readiness_failed(ReadyToken(8)).unwrap();
    r.refused(SB, G, PresentError::BufferNotReady(SB));
}

/// A background still being written, or with a pending token, is not ready.
#[test]
fn background_being_written_or_pending_is_not_ready() {
    let mut r = rig();
    r.engine.begin_write(G).unwrap();
    r.refused(SA, G, PresentError::BufferNotReady(G));
    r.engine.finish_write_pending(G, ReadyToken(9)).unwrap();
    r.refused(SB, G, PresentError::BufferNotReady(G));
}

/// A spare that is not ready is reported before a background that is not.
#[test]
fn spare_not_ready_is_reported_before_background_not_ready() {
    let mut r = rig();
    r.engine.begin_write(SA).unwrap();
    r.engine.begin_write(SB).unwrap();
    r.refused(SA, SB, PresentError::BufferNotReady(SA));
}

/// A spare is also refused while the background is another spare that is
/// not ready; once ready again the same call fills.
#[test]
fn refusal_does_not_stick() {
    let mut r = rig();
    r.engine.begin_write(SB).unwrap();
    r.refused(SA, SB, PresentError::BufferNotReady(SB));
    r.engine.finish_write(SB).unwrap();
    r.engine.trace_mut().fills.clear();
    let result = r.engine.fill_buffer(SA, SB, Some(&mut r.blender));
    assert_eq!(result, Ok(W * H));
    assert_eq!(
        r.engine.trace_mut().fills,
        [(NOW, SA, SB, Ok(W * H), Some(0))]
    );
}
