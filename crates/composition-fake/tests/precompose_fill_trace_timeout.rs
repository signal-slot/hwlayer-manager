//! A fill refused because a readiness token timed out is traced, once, and
//! changes nothing (`docs/precomposition-q10-stopped-producer.md`, §5).
//!
//! `set_readiness_timeout` makes a pending token fail by itself once
//! `advance_time` passes its deadline; the buffer is then
//! `ReadinessState::TimedOut`, and `fill_buffer` refuses it with
//! `BufferNotReady` like any other not-ready buffer. This is the one
//! refusal `precompose_fill_trace.rs` and `precompose_fill_trace_refusals.rs`
//! leave out. Exactly one `Fill` entry is recorded, with the error, no
//! blend time and the time last given to `advance_time`; buffer states,
//! blended flags, readiness, blender calls and pixels are as before. With
//! tracing off nothing is recorded.
//!
//! Host tests over `FakeBackend` and `HostBlender`. Nothing here is a
//! hardware result.

use composition_core::{
    BlendMode, BufferFlags, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadinessState, ReadyToken, Size, Trace, TraceEvent, Transform, Zpos,
};
use composition_fake::{FakeBackend, HostBlender, HostImage};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 48;
const NOW: u64 = 4_321;
/// Ticks a token may stay pending, and the time the clock is moved to.
const TIMEOUT: u64 = 50;
const LATER: u64 = NOW + 1_000;

/// Engine-writable spares and the plain background.
const SA: BufferId = BufferId(3);
const SB: BufferId = BufferId(4);
const G: BufferId = BufferId(5);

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
    /// Time last given to `advance_time`.
    now: u64,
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
    engine.set_readiness_timeout(Some(TIMEOUT));
    Rig {
        engine,
        blender,
        now: NOW,
    }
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
    /// time, at `self.now`; nothing changed, the blender was not called.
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
            [(self.now, spare, background, Err(error), None)]
        );
        assert_eq!(self.engine.trace_mut().others, others, "only Fill recorded");
        assert_eq!(self.blender.calls().len(), calls, "blender was called");
        assert_eq!(self.snapshot(), before, "state changed by a refusal");
    }
}

/// Finishes `buffer` with `token` and moves the clock past the timeout.
fn time_out(r: &mut Rig, buffer: BufferId, token: ReadyToken) {
    r.engine.begin_write(buffer).unwrap();
    r.engine.finish_write_pending(buffer, token).unwrap();
    r.engine.advance_time(LATER);
    r.now = LATER;
    assert_eq!(
        r.engine.readiness(buffer),
        Some(ReadinessState::TimedOut(token))
    );
}

/// A spare whose token timed out is refused, traced at the later time.
#[test]
fn spare_with_timed_out_token_is_refused_and_traced() {
    let mut r = rig();
    time_out(&mut r, SA, ReadyToken(7));
    r.refused(SA, G, PresentError::BufferNotReady(SA));
    // A late signal does not make it ready; the refusal stays.
    assert_eq!(r.engine.readiness_signalled(ReadyToken(7)), 0);
    r.refused(SA, G, PresentError::BufferNotReady(SA));
}

/// A background whose token timed out is refused, naming the background.
#[test]
fn background_with_timed_out_token_is_refused_and_traced() {
    let mut r = rig();
    time_out(&mut r, G, ReadyToken(8));
    r.refused(SA, G, PresentError::BufferNotReady(G));
}

/// The spare is reported before a timed-out background.
#[test]
fn timed_out_spare_is_reported_before_timed_out_background() {
    let mut r = rig();
    r.engine.begin_write(SB).unwrap();
    r.engine.finish_write_pending(SB, ReadyToken(2)).unwrap();
    time_out(&mut r, SA, ReadyToken(1));
    r.refused(SA, SB, PresentError::BufferNotReady(SA));
}

/// Writing the buffer again clears the timeout; the same fill then runs.
#[test]
fn timeout_does_not_stick_after_a_new_write() {
    let mut r = rig();
    time_out(&mut r, SA, ReadyToken(7));
    r.refused(SA, G, PresentError::BufferNotReady(SA));
    r.engine.begin_write(SA).unwrap();
    r.engine.finish_write(SA).unwrap();
    r.engine.trace_mut().fills.clear();
    let result = r.engine.fill_buffer(SA, G, Some(&mut r.blender));
    assert_eq!(result, Ok(W * H));
    assert_eq!(
        r.engine.trace_mut().fills,
        [(LATER, SA, G, Ok(W * H), Some(0))]
    );
}

/// Before the deadline the token is still pending and the refusal is the
/// same; the entry carries the earlier time.
#[test]
fn pending_before_deadline_is_traced_at_that_time() {
    let mut r = rig();
    r.engine.begin_write(SA).unwrap();
    r.engine.finish_write_pending(SA, ReadyToken(7)).unwrap();
    r.engine.advance_time(NOW + TIMEOUT / 2);
    r.now = NOW + TIMEOUT / 2;
    assert_eq!(
        r.engine.readiness(SA),
        Some(ReadinessState::Pending(ReadyToken(7)))
    );
    r.refused(SA, G, PresentError::BufferNotReady(SA));
}

/// With tracing off nothing is recorded, and the refusal is the same.
#[test]
fn nothing_is_recorded_with_tracing_off() {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    let mut blender = HostBlender::new();
    let info = BufferInfo {
        size: Size::new(W, H),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    for (id, flags) in [(SA, BufferFlags::ENGINE_WRITABLE), (G, BufferFlags::NONE)] {
        engine.register_buffer_with_flags(id, info, flags).unwrap();
        engine.finish_write(id).unwrap();
        blender.set_image(id, HostImage::filled(W, H, 0xFF00_0000));
    }
    engine.advance_time(NOW);
    engine.set_readiness_timeout(Some(TIMEOUT));
    engine.begin_write(SA).unwrap();
    engine.finish_write_pending(SA, ReadyToken(7)).unwrap();
    engine.advance_time(LATER);
    assert_eq!(
        engine.readiness(SA),
        Some(ReadinessState::TimedOut(ReadyToken(7)))
    );
    let before = engine.buffer_state(SA);
    let result = engine.fill_buffer(SA, G, Some(&mut blender));
    assert_eq!(
        result,
        Err(Error::Present(PresentError::BufferNotReady(SA)))
    );
    assert_eq!(engine.buffer_state(SA), before);
    assert!(blender.calls().is_empty());
}
