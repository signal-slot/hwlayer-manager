//! SoW §7 bullet 2: "No reuse of a displayed or pending buffer before the
//! backend reports it safe."
//!
//! Host-only, on the fake backend. A buffer is safe for the producer to reuse
//! exactly when the engine has emitted `Released` for it (state `Ready`);
//! nothing here says anything about real hardware timing.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 360);

fn caps(planes: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 360),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        let mut plane = PlaneCaps {
            id: PlaneId(10 + i),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: Zpos::Fixed(i as i32),
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn engine(planes: u32, buffers: &[BufferId]) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(planes)));
    for buffer in buffers {
        engine
            .register_buffer(
                *buffer,
                BufferInfo {
                    size: Size::new(640, 360),
                    format: PixelFormat::ARGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(*buffer).unwrap();
    }
    engine
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    Layer::new(buffer, FULL, FULL, z)
}

fn present(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<(), Error> {
    engine
        .present(&Frame {
            output: OUT,
            layers,
        })
        .map(|_| ())
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn released(events: &[DisplayEvent]) -> Vec<BufferId> {
    events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Released { buffer } => Some(*buffer),
            _ => None,
        })
        .collect()
}

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

#[test]
fn sow7_2_submitted_unlatched_buffer_is_not_free_and_cannot_be_rewritten() {
    let mut engine = engine(1, &[A, B]);
    present(&mut engine, &[layer(A, 0)]).unwrap();

    // Submitted, not latched: no Released, not Ready, the producer cannot
    // start writing into it, and it cannot be unregistered.
    assert!(released(&drain(&mut engine)).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(
        engine.begin_write(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(
        engine.unregister_buffer(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
}

#[test]
fn sow7_2_resubmitting_a_pending_buffer_is_refused_busy_and_changes_nothing() {
    // Recorded behaviour: `Engine::present` does not replace a pending
    // submission; while one is waiting for its latch the output is `Busy`.
    // So a pending buffer cannot be submitted again, and a refused frame
    // leaves state and events untouched.
    let mut engine = engine(1, &[A]);
    present(&mut engine, &[layer(A, 0)]).unwrap();
    assert_eq!(
        present(&mut engine, &[layer(A, 0)]),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(engine.backend().commit_count(), 1);

    engine.backend_mut().vsync();
    assert!(released(&drain(&mut engine)).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn sow7_2_refused_frame_does_not_touch_other_pending_buffers_or_its_own() {
    let mut engine = engine(2, &[A, B, C]);
    present(&mut engine, &[layer(A, 0), layer(B, 1)]).unwrap();
    assert_eq!(
        present(&mut engine, &[layer(A, 0), layer(C, 1)]),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(C), Some(BufferState::Ready));
}

#[test]
fn sow7_2_a_displayed_buffer_may_be_resubmitted_and_is_then_not_released() {
    // Recorded behaviour: a displayed buffer reused in the next frame stays
    // held across the latch (no Released), while the one it replaces is freed.
    let mut engine = engine(2, &[A, B, C]);
    present(&mut engine, &[layer(A, 0), layer(B, 1)]).unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);
    present(&mut engine, &[layer(A, 0), layer(C, 1)]).unwrap();
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert_eq!(released(&events), [B], "{events:?}");
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
}

#[test]
fn sow7_2_displayed_buffer_is_released_only_after_a_later_frame_latches() {
    let mut engine = engine(1, &[A, B]);
    present(&mut engine, &[layer(A, 0)]).unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    // Submitting the next frame does not release the displayed buffer.
    present(&mut engine, &[layer(B, 0)]).unwrap();
    assert!(released(&drain(&mut engine)).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(
        engine.begin_write(A),
        Err(Error::Present(PresentError::BufferInUse(A)))
    );

    // The latch of the later frame releases it.
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert_eq!(released(&events), [A], "{events:?}");
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Scanning));
    // Only now can it be redrawn.
    engine.begin_write(A).unwrap();
    engine.finish_write(A).unwrap();
}

#[test]
fn sow7_2_displayed_buffer_stays_held_while_no_later_frame_latches() {
    let mut engine = engine(1, &[A, B]);
    present(&mut engine, &[layer(A, 0)]).unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);
    for _ in 0..3 {
        engine.backend_mut().vsync();
        assert!(drain(&mut engine).is_empty());
        assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    }
}

/// Small deterministic generator (no dependency).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % bound
    }
}

/// Seeded sequences over 2-3 layers, each with a pool of 3 buffers. The
/// producer's `free` set is built only from `Released` events (and from
/// frames the engine refused). After every step a free buffer must be
/// `Ready`, and a buffer the engine holds (`Submitted` or `Scanning`) must
/// not be free.
fn run_sequence(seed: u64, layers: usize) {
    const POOL: u32 = 3;
    let all: Vec<BufferId> = (0..layers as u32 * POOL)
        .map(|i| BufferId(100 + i))
        .collect();
    let mut engine = engine(layers as u32, &all);
    let mut free: Vec<BufferId> = all.clone();
    let mut rng = Lcg(seed);

    for step in 0..400 {
        match rng.next(4) {
            // Submit: each layer takes a free buffer of its own pool, or is
            // left out of the frame when its pool is exhausted.
            0 | 1 => {
                let mut used = Vec::new();
                let mut frame = Vec::new();
                for l in 0..layers {
                    let candidates: Vec<usize> = free
                        .iter()
                        .enumerate()
                        .filter(|(_, b)| (b.0 - 100) as usize / POOL as usize == l)
                        .map(|(i, _)| i)
                        .collect();
                    if candidates.is_empty() || rng.next(5) == 0 {
                        continue;
                    }
                    let pick = candidates[rng.next(candidates.len() as u64) as usize];
                    let buffer = free.remove(pick);
                    frame.push(layer(buffer, l as i32));
                    used.push(buffer);
                }
                if !frame.is_empty() && present(&mut engine, &frame).is_err() {
                    // A refused frame holds nothing: give the buffers back.
                    free.extend(used);
                }
            }
            // The display latches.
            2 => engine.backend_mut().vsync(),
            // Nothing: the producer only polls.
            _ => {}
        }
        for event in drain(&mut engine) {
            if let DisplayEvent::Released { buffer } = event {
                assert!(
                    !free.contains(&buffer),
                    "seed {seed} step {step}: {buffer:?} released twice"
                );
                free.push(buffer);
            }
        }
        for buffer in &all {
            let state = engine.buffer_state(*buffer).unwrap();
            let is_free = free.contains(buffer);
            if is_free {
                assert_eq!(
                    state,
                    BufferState::Ready,
                    "seed {seed} step {step}: free {buffer:?} is {state:?}"
                );
            }
            if matches!(state, BufferState::Submitted | BufferState::Scanning) {
                assert!(
                    !is_free,
                    "seed {seed} step {step}: {buffer:?} is {state:?} yet free"
                );
            }
        }
    }
}

#[test]
fn sow7_2_seeded_sequences_never_free_a_pending_or_displayed_buffer() {
    for seed in 1..=24u64 {
        run_sequence(seed, 2 + (seed % 2) as usize);
    }
}
