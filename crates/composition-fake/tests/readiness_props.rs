//! Randomized readiness invariants (docs/sync-fences.md §3.1) on the fake
//! backend. Host tests only.
//!
//! Long random sequences of producer, client and backend operations drive an
//! `Engine<FakeBackend>`, for a backend that waits for readiness and one
//! that does not. A shadow model records every submission and checks after
//! each operation:
//!
//! - on a non-waiting backend, no buffer whose readiness is pending, failed
//!   or timed out is ever submitted, latched or on screen;
//! - on a waiting backend, a submission whose token failed or timed out is
//!   dropped, never presented;
//! - after a final flush, every submission has ended in exactly one
//!   terminal event (`Presented` or `Dropped`).
//!
//! The PRNG is a fixed-seed xorshift; a failing seed is printed.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, ReadinessState,
    ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const BUFFERS: [BufferId; 4] = [BufferId(1), BufferId(2), BufferId(3), BufferId(4)];
const TOKENS: u64 = 3;
const STEPS: usize = 400;
const SEEDS_PER_MODE: u64 = 60;

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        // Mix the seed so small seeds do not start in a low-entropy state.
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn buffer(&mut self) -> BufferId {
        BUFFERS[self.below(BUFFERS.len() as u64) as usize]
    }

    /// A slot of the token table.
    fn slot(&mut self) -> usize {
        self.below(TOKENS) as usize
    }
}

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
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

struct Sub {
    buffer: BufferId,
    /// Readiness of the buffer when the frame was accepted.
    at_submit: Option<ReadinessState>,
    done: bool,
}

struct Model {
    waits: bool,
    subs: HashMap<SubmissionId, Sub>,
    terminal_events: usize,
}

type Check = Result<(), String>;

fn drain(engine: &mut Engine<FakeBackend>, model: &mut Model) -> Check {
    while let Some(event) = engine.poll_event().map_err(|e| format!("poll: {e:?}"))? {
        match event {
            DisplayEvent::Presented { submission, .. } => {
                let sub = model
                    .subs
                    .get_mut(&submission)
                    .ok_or(format!("presented unknown {submission:?}"))?;
                if sub.done {
                    return Err(format!("second terminal event for {submission:?}"));
                }
                if !model.waits && sub.at_submit.is_some() {
                    return Err(format!(
                        "non-waiting backend presented {:?} with readiness {:?}",
                        sub.buffer, sub.at_submit
                    ));
                }
                sub.done = true;
                model.terminal_events += 1;
            }
            DisplayEvent::Dropped { submission, .. } => {
                let sub = model
                    .subs
                    .get_mut(&submission)
                    .ok_or(format!("dropped unknown {submission:?}"))?;
                if sub.done {
                    return Err(format!("second terminal event for {submission:?}"));
                }
                sub.done = true;
                model.terminal_events += 1;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Checks the invariants that hold between operations.
fn check_state(engine: &Engine<FakeBackend>, model: &Model) -> Check {
    for (id, sub) in model.subs.iter().filter(|(_, s)| !s.done) {
        let state = engine.readiness(sub.buffer);
        if model.waits {
            if matches!(
                state,
                Some(ReadinessState::Failed(_) | ReadinessState::TimedOut(_))
            ) {
                return Err(format!(
                    "{id:?} on {:?} outlived its failed token ({state:?}): not dropped",
                    sub.buffer
                ));
            }
        } else if state.is_some() {
            return Err(format!(
                "non-waiting backend holds {id:?} on {:?} with readiness {state:?}",
                sub.buffer
            ));
        }
    }
    if !model.waits {
        if let Some(planes) = engine.backend().scanout(OUT) {
            for plane in planes {
                let state = engine.readiness(plane.buffer);
                if state.is_some() {
                    return Err(format!(
                        "non-waiting scanout shows {:?} with readiness {state:?}",
                        plane.buffer
                    ));
                }
            }
        }
    }
    Ok(())
}

fn run(seed: u64, waits: bool, replace_pending: bool) -> Check {
    let mut rng = Rng::new(seed);
    let mut backend = FakeBackend::new(caps(replace_pending));
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in BUFFERS {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    let timeout = rng.below(2) == 0;
    if timeout {
        engine.set_readiness_timeout(Some(1 + rng.below(20)));
    }
    // Each slot names a token; once the slot's token signals, the slot moves
    // on to a fresh one, so a signalled token is never given out again and a
    // failure is only ever reported for a token that did not signal.
    let mut epoch = [0u64; TOKENS as usize];
    let mut used: Vec<ReadyToken> = Vec::new();
    let token = |slot: usize, epoch: &[u64; TOKENS as usize]| {
        ReadyToken(slot as u64 + 1 + TOKENS * epoch[slot])
    };
    let mut model = Model {
        waits,
        subs: HashMap::new(),
        terminal_events: 0,
    };
    let mut now = 0u64;

    for step in 0..STEPS {
        let op = rng.below(12);
        match op {
            0 => {
                let _ = engine.begin_write(rng.buffer());
            }
            1 => {
                let _ = engine.finish_write(rng.buffer());
            }
            2 | 3 => {
                let (b, slot) = (rng.buffer(), rng.slot());
                let t = token(slot, &epoch);
                if !used.contains(&t) {
                    used.push(t);
                }
                let _ = engine.finish_write_pending(b, t);
            }
            4 => {
                let slot = rng.slot();
                engine.readiness_signalled(token(slot, &epoch));
                epoch[slot] += 1;
            }
            5 => {
                let slot = rng.slot();
                let _ = engine.readiness_failed(token(slot, &epoch));
            }
            6 => {
                // The backend learns of a signal by itself. With a timeout
                // the engine may expire the token before it hears of the
                // signal, which contradicts the backend, so it is told too.
                let slot = rng.slot();
                let t = token(slot, &epoch);
                engine.backend_mut().signal_token(t);
                if timeout {
                    engine.readiness_signalled(t);
                }
                epoch[slot] += 1;
            }
            7 => {
                now += rng.below(8);
                engine.advance_time(now);
            }
            8..=10 => {
                let buffer = rng.buffer();
                let layers = [Layer::new(buffer, FULL, FULL, 0)];
                let state = engine.readiness(buffer);
                let result = engine.present(&Frame {
                    output: OUT,
                    layers: &layers,
                });
                if let Ok(id) = result {
                    if !waits && state.is_some() {
                        return Err(format!(
                            "step {step}: non-waiting backend accepted {buffer:?} with {state:?}"
                        ));
                    }
                    if matches!(
                        state,
                        Some(ReadinessState::Failed(_) | ReadinessState::TimedOut(_))
                    ) {
                        return Err(format!("step {step}: accepted {buffer:?} with {state:?}"));
                    }
                    let fresh = model
                        .subs
                        .insert(
                            id,
                            Sub {
                                buffer,
                                at_submit: state,
                                done: false,
                            },
                        )
                        .is_none();
                    if !fresh {
                        return Err(format!("step {step}: submission id {id:?} reused"));
                    }
                }
            }
            _ => engine.backend_mut().vsync(),
        }
        drain(&mut engine, &mut model).map_err(|e| format!("step {step}: {e}"))?;
        check_state(&engine, &model).map_err(|e| format!("step {step}: {e}"))?;
    }

    // Flush: everything signals, the display latches what it can.
    for t in used {
        engine.readiness_signalled(t);
        engine.backend_mut().signal_token(t);
    }
    for _ in 0..8 {
        engine.backend_mut().vsync();
        drain(&mut engine, &mut model).map_err(|e| format!("flush: {e}"))?;
        check_state(&engine, &model).map_err(|e| format!("flush: {e}"))?;
    }
    // A submission still waiting after that is replaced by a good frame, or
    // (without replacement) nothing is left to wait for.
    let open: Vec<_> = model.subs.iter().filter(|(_, s)| !s.done).collect();
    if !open.is_empty() {
        return Err(format!(
            "flush: {} submission(s) without a terminal event: {:?}",
            open.len(),
            open.iter().map(|(id, _)| **id).collect::<Vec<_>>()
        ));
    }
    if model.terminal_events != model.subs.len() {
        return Err(format!(
            "{} terminal events for {} submissions",
            model.terminal_events,
            model.subs.len()
        ));
    }
    Ok(())
}

fn run_mode(waits: bool, replace_pending: bool) {
    for seed in 1..=SEEDS_PER_MODE {
        let outcome = catch_unwind(AssertUnwindSafe(|| run(seed, waits, replace_pending)));
        match outcome {
            Ok(Ok(())) => {}
            Ok(Err(why)) => panic!(
                "readiness props failed: seed {seed} waits={waits} replace_pending={replace_pending}: {why}"
            ),
            Err(panic) => {
                eprintln!(
                    "readiness props panicked: seed {seed} waits={waits} replace_pending={replace_pending}"
                );
                std::panic::resume_unwind(panic);
            }
        }
    }
}

#[test]
fn readiness_props_non_waiting_backend() {
    run_mode(false, false);
    run_mode(false, true);
}

#[test]
fn readiness_props_waiting_backend() {
    run_mode(true, false);
    run_mode(true, true);
}

#[test]
fn readiness_props_xorshift_is_deterministic() {
    let a: Vec<_> = {
        let mut r = Rng::new(7);
        (0..4).map(|_| r.next()).collect()
    };
    let b: Vec<_> = {
        let mut r = Rng::new(7);
        (0..4).map(|_| r.next()).collect()
    };
    assert_eq!(a, b);
    assert_ne!(a[0], a[1]);
}
