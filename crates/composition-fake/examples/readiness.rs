//! Readiness token walk-through on the fake backend (docs/sync-fences.md
//! §3.1). Host only: nothing here says anything about hardware.
//!
//! Run: `cargo run -p composition-fake --example readiness`
//!
//! Steps: a buffer whose rendering is still pending is refused by `present`;
//! once its token is signalled it is accepted and latches on vsync; a second
//! token that never signals runs into the readiness timeout and the frame
//! waiting on it is dropped.

use composition_core::{
    BufferId, BufferInfo, Capabilities, Engine, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, ReadyToken, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

/// One 640x480 output with a single primary plane.
fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

/// Present `buffer` alone on the output and describe the outcome.
fn show(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> String {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    match engine.present(&Frame {
        output: OUT,
        layers: &layers,
    }) {
        Ok(submission) => format!("accepted {submission:?}"),
        Err(error) => format!("refused: {error:?}"),
    }
}

fn drain(engine: &mut Engine<FakeBackend>) {
    while let Some(event) = engine.poll_event().unwrap() {
        println!("  event: {event:?}");
    }
}

fn main() {
    let (a, b) = (BufferId(1), BufferId(2));
    let (t1, t2) = (ReadyToken(1), ReadyToken(2));

    let mut engine = Engine::new(FakeBackend::new(caps()));
    for buffer in [a, b] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine.set_readiness_timeout(Some(100));
    engine.advance_time(0);

    // 1. The producer is still rendering A: finish the write with a token
    //    instead of calling `finish_write`. This backend does not wait for
    //    tokens, so `present` refuses the buffer.
    engine.finish_write_pending(a, t1).unwrap();
    println!("1. present(A), token pending -> {}", show(&mut engine, a));

    // 2. The producer signals the token; the same frame is now accepted and
    //    the buffer latches on the next vsync.
    let n = engine.readiness_signalled(t1);
    println!("2. signalled {t1:?} ({n} buffer(s) now ready)");
    println!("   present(A) -> {}", show(&mut engine, a));
    engine.backend_mut().vsync();
    drain(&mut engine);

    // 3. Now let the backend wait for tokens (like a driver with an in-fence)
    //    and give B a token that never signals. The frame is accepted, but
    //    cannot latch; after the readiness timeout the engine drops it.
    engine.backend_mut().set_waits_for_readiness(true);
    engine.finish_write_pending(b, t2).unwrap();
    println!(
        "3. present(B), token pending, backend waits -> {}",
        show(&mut engine, b)
    );
    engine.backend_mut().vsync();
    drain(&mut engine);
    println!("   advancing time past the 100 ms readiness timeout");
    engine.advance_time(150);
    drain(&mut engine);
}
