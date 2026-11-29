//! Per-frame cost of the readiness check (docs/sync-fences.md §3.1) on the
//! fake backend.
//!
//! Runs the same frame loop three times, three layers per frame on three
//! planes, double-buffered:
//!
//! * `none`: every layer finished with `Engine::finish_write`, no tokens;
//! * `signalled`: every layer finished with a token that the client reports
//!   signalled before the frame is presented (the fake does not wait);
//! * `pending-then-signalled`: every layer finished with a token still
//!   pending at submit; the fake waits for it, a vertical blank finds it
//!   unsignalled, the fake signals it, the next vertical blank latches.
//!
//! Each frame includes writing the buffers, presenting, the vertical blanks
//! and draining the events. The frames run in batches of 100 on a fresh
//! engine each (see `measure`). Timed with `std::time::Instant` only. This is a
//! host measurement of the portable core on the fake backend, not a hardware
//! or board result.
//!
//! Run with
//! `cargo run -p composition-fake --release --example readiness_overhead`.
//! An optional argument sets the number of frames per case.

use std::hint::black_box;
use std::time::{Duration, Instant};

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, ReadyToken, Rect,
    Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const LAYERS: usize = 3;
/// Two sets of buffers: one on screen while the other is drawn.
const SETS: usize = 2;
const DEFAULT_FRAMES: u64 = 100_000;
/// Frames per fresh engine (see [`measure`]).
const BATCH: u64 = 100;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    None,
    Signalled,
    PendingThenSignalled,
}

impl Case {
    const ALL: [Case; 3] = [Case::None, Case::Signalled, Case::PendingThenSignalled];

    fn name(self) -> &'static str {
        match self {
            Case::None => "none",
            Case::Signalled => "signalled",
            Case::PendingThenSignalled => "pending-then-signalled",
        }
    }
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for index in 0..LAYERS {
        let mut plane = PlaneCaps {
            id: PlaneId(30 + index as u32),
            kind: if index == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: Zpos::Fixed(index as i32),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn buffer(set: usize, layer: usize) -> BufferId {
    BufferId((1 + set * LAYERS + layer) as u32)
}

fn engine(case: Case) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(case == Case::PendingThenSignalled);
    let mut engine = Engine::new(backend);
    let info = BufferInfo {
        size: SCREEN,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    for set in 0..SETS {
        for layer in 0..LAYERS {
            engine.register_buffer(buffer(set, layer), info).unwrap();
        }
    }
    engine
}

/// Drains the engine's events; returns how many were `Presented`.
fn drain(engine: &mut Engine<FakeBackend>) -> u32 {
    let mut presented = 0;
    while let Some(event) = engine.poll_event().unwrap() {
        if matches!(event, DisplayEvent::Presented { .. }) {
            presented += 1;
        }
    }
    presented
}

fn frame(engine: &mut Engine<FakeBackend>, case: Case, n: u64) -> u32 {
    let set = (n % SETS as u64) as usize;
    let ready = ReadyToken(n);
    let mut layers = [Layer::new(BufferId(0), FULL, FULL, 0); LAYERS];
    for (index, layer) in layers.iter_mut().enumerate() {
        let id = buffer(set, index);
        engine.begin_write(id).unwrap();
        match case {
            Case::None => engine.finish_write(id).unwrap(),
            Case::Signalled | Case::PendingThenSignalled => {
                engine.finish_write_pending(id, ready).unwrap()
            }
        }
        *layer = Layer::new(id, FULL, FULL, index as i32);
    }
    if case == Case::Signalled {
        // One token shared by the frame's layers.
        assert_eq!(engine.readiness_signalled(ready), LAYERS);
    }
    engine
        .present(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap();
    if case == Case::PendingThenSignalled {
        // Not latched while the token is pending.
        engine.backend_mut().vsync();
        assert_eq!(drain(engine), 0);
        engine.backend_mut().signal_token(ready);
    }
    engine.backend_mut().vsync();
    drain(engine)
}

/// Mean ns per frame over `frames` frames.
///
/// The fake keeps every token it was given or saw signalled in lists it
/// searches linearly and never trims, so one long run measures that list,
/// not the engine. The frames therefore run in batches of [`BATCH`], each on
/// a fresh engine built outside the timed part.
fn measure(case: Case, frames: u64) -> f64 {
    let mut elapsed = Duration::ZERO;
    let mut presented = 0u64;
    let mut done = 0u64;
    while done < frames {
        let count = BATCH.min(frames - done);
        let mut engine = engine(case);
        // One untimed frame so the timed ones all replace a frame on screen.
        assert_eq!(frame(&mut engine, case, 0), 1);
        let start = Instant::now();
        for n in 1..=count {
            presented += u64::from(frame(black_box(&mut engine), case, n));
        }
        elapsed += start.elapsed();
        done += count;
    }
    assert_eq!(presented, frames, "every frame must be presented");
    elapsed.as_nanos() as f64 / frames as f64
}

fn main() {
    let frames = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("frames must be a positive integer"))
        .unwrap_or(DEFAULT_FRAMES)
        .max(1);
    println!(
        "readiness overhead on the fake backend (host, release build expected): \
         {frames} frames in batches of {BATCH}, {LAYERS} layers per frame"
    );
    let base = measure(Case::None, frames);
    for case in Case::ALL {
        let ns = if case == Case::None {
            base
        } else {
            measure(case, frames)
        };
        println!(
            "{:<24} {:>10.1} ns/frame  ({:+.1} ns vs none)",
            case.name(),
            ns,
            ns - base
        );
    }
}
